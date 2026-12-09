use axum::{
    body::Bytes,
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use hmac::{Hmac, Mac};
use serde::Serialize;
use sha2::Sha256;

use crate::{
    errors::{AppError, AppResult},
    models::api_response::{ApiResponse, API_VERSION},
    routes::health::VERSION,
    state::AppState,
};

#[derive(Serialize)]
pub struct Index {
    pub name: &'static str,
    pub version: &'static str,
    pub api_version: &'static str,
    pub base_url: String,
    pub documentation: String,
    pub openapi: String,
    pub endpoints: Vec<&'static str>,
}

/// `GET /` and `GET /v1` – API index.
pub async fn index(State(state): State<AppState>) -> impl IntoResponse {
    Json(ApiResponse::ok(Index {
        name: "Sumox Studios API",
        version: VERSION,
        api_version: API_VERSION,
        base_url: state.config.base_url.clone(),
        documentation: format!("{}/docs/api", state.config.site_url),
        openapi: format!("{}/v1/openapi.json", state.config.base_url),
        endpoints: vec![
            "GET /v1/org",
            "GET /v1/org/stats",
            "GET /v1/repos",
            "GET /v1/repos/{name}",
            "GET /v1/repos/{name}/stats",
            "GET /v1/repos/{name}/readme",
            "GET /v1/repos/{name}/releases",
            "GET /v1/repos/{name}/languages",
            "GET /v1/status",
            "GET /v1/health",
            "GET /v1/version",
            "GET /v1/openapi.json",
            "POST /v1/contact",
        ],
    }))
}

pub async fn not_found() -> AppError {
    AppError::NotFound("The requested endpoint does not exist".into())
}

/// Constant-time comparison to avoid leaking token contents through timing.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[derive(Serialize)]
pub struct Invalidated {
    pub invalidated: bool,
    pub shared_entries_removed: u64,
}

/// `POST /v1/admin/cache/invalidate` – clears cached GitHub data. Requires `ADMIN_TOKEN`.
pub async fn invalidate_cache(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    let Some(expected) = state.config.admin_token.as_deref() else {
        return Err(AppError::NotFound(
            "The requested endpoint does not exist".into(),
        ));
    };
    let provided = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        return Err(AppError::Unauthorized);
    }
    let removed = state.github.cache().invalidate_all().await;
    tracing::info!(removed, "cache invalidated by admin request");
    Ok(Json(ApiResponse::ok(Invalidated {
        invalidated: true,
        shared_entries_removed: removed,
    })))
}

const INVALIDATING_EVENTS: &[&str] = &[
    "push",
    "release",
    "repository",
    "public",
    "star",
    "fork",
    "create",
    "delete",
    "watch",
];

#[derive(Serialize)]
pub struct WebhookAck {
    pub event: String,
    pub cache_invalidated: bool,
}

/// `POST /v1/webhooks/github` – GitHub organization webhook. Verifies the
/// `X-Hub-Signature-256` HMAC and invalidates cached data on relevant events.
pub async fn github_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<impl IntoResponse> {
    let Some(secret) = state.config.github_webhook_secret.as_deref() else {
        return Err(AppError::NotFound(
            "The requested endpoint does not exist".into(),
        ));
    };
    let signature = headers
        .get("x-hub-signature-256")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("sha256="))
        .and_then(|v| hex::decode(v).ok())
        .ok_or(AppError::Unauthorized)?;
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(AppError::internal)?;
    mac.update(&body);
    mac.verify_slice(&signature)
        .map_err(|_| AppError::Unauthorized)?;

    let event = headers
        .get("x-github-event")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .to_string();
    let relevant = INVALIDATING_EVENTS.contains(&event.as_str());
    if relevant {
        state.github.cache().invalidate_all().await;
        tracing::info!(event = %event, "cache invalidated by github webhook");
    }
    Ok((
        StatusCode::ACCEPTED,
        Json(ApiResponse::ok(WebhookAck {
            event,
            cache_invalidated: relevant,
        })),
    ))
}

#[cfg(test)]
mod tests {
    use super::constant_time_eq;

    #[test]
    fn compares_in_constant_time() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"abcd"));
    }
}
