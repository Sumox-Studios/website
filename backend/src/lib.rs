//! Sumox Studios public API.

pub mod config;
pub mod errors;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod services;
pub mod state;

use std::{sync::Arc, time::Instant};

use axum::{
    http::{HeaderName, StatusCode},
    middleware::from_fn_with_state,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    limit::RequestBodyLimitLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use crate::{
    config::Config,
    errors::AppError,
    middleware::{rate_limit::RateLimiter, security},
    routes::{api, contact, github, health, openapi},
    services::{analytics::Analytics, api_keys::ApiKeys, cache::Cache, github::GithubService},
    state::AppState,
};

/// Builds the shared application state. Database and Redis are optional so the API
/// keeps serving public GitHub data even when they are unavailable.
pub fn build_state(
    config: Config,
    db: Option<sqlx::PgPool>,
    redis: Option<redis::aio::ConnectionManager>,
) -> Result<AppState, reqwest::Error> {
    let cache = Cache::new(redis.clone(), config.cache_ttl, config.cache_stale_ttl);
    let github = GithubService::new(
        config.github_api_url.clone(),
        config.github_org.clone(),
        config.github_token.clone(),
        config.upstream_timeout,
        cache,
    )?;
    let analytics = match &db {
        Some(pool) => Analytics::start(pool.clone()),
        None => Analytics::disabled(),
    };
    Ok(AppState {
        api_keys: ApiKeys::new(db.clone()),
        limiter: RateLimiter::new(redis),
        github,
        db,
        analytics,
        config: Arc::new(config),
        started_at: Instant::now(),
    })
}

async fn method_not_allowed_fallback() -> AppError {
    AppError::MethodNotAllowed
}

pub fn router(state: AppState) -> Router {
    let v1 = Router::new()
        .route("/", get(api::index))
        .route("/org", get(github::organization))
        .route("/org/stats", get(github::organization_stats))
        .route("/repos", get(github::list_repositories))
        .route("/repos/{name}", get(github::repository))
        .route("/repos/{name}/stats", get(github::repository_stats))
        .route("/repos/{name}/readme", get(github::readme))
        .route("/repos/{name}/releases", get(github::releases))
        .route("/repos/{name}/languages", get(github::languages))
        .route("/status", get(health::status))
        .route("/health", get(health::health))
        .route("/version", get(health::version))
        .route("/openapi.json", get(openapi::openapi))
        .route("/contact", post(contact::submit))
        .route("/admin/cache/invalidate", post(api::invalidate_cache))
        .route("/webhooks/github", post(api::github_webhook));

    let request_id = HeaderName::from_static("x-request-id");
    let timeout = state.config.request_timeout;
    let hsts = state.config.enable_hsts;

    Router::new()
        .route("/", get(api::index))
        .route("/health", get(health::liveness))
        .nest("/v1", v1)
        .fallback(api::not_found)
        .method_not_allowed_fallback(method_not_allowed_fallback)
        .route_layer(from_fn_with_state(
            state.clone(),
            middleware::usage::track_usage,
        ))
        .layer(from_fn_with_state(
            state.clone(),
            middleware::rate_limit::rate_limit,
        ))
        .layer(RequestBodyLimitLayer::new(64 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::GATEWAY_TIMEOUT,
            timeout,
        ))
        .layer(CompressionLayer::new())
        .layer(security::cors_layer(&state.config))
        .layer(from_fn_with_state(hsts, security::security_headers))
        .layer(CatchPanicLayer::custom(|_| {
            AppError::Internal("handler panicked".into()).into_response()
        }))
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::new(request_id.clone()))
        .layer(SetRequestIdLayer::new(request_id, MakeRequestUuid))
        .with_state(state)
}
