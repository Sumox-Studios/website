//! Records aggregated usage for every API request (route template, method, status,
//! latency). Raw paths, IPs and query strings are never recorded.

use std::time::Instant;

use axum::{
    extract::{MatchedPath, Request, State},
    middleware::Next,
    response::Response,
};

use crate::{
    middleware::security::ClientContext, services::analytics::UsageEvent, state::AppState,
};

pub async fn track_usage(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let start = Instant::now();
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_string())
        .unwrap_or_else(|| "unmatched".to_string());
    let method = req.method().as_str().to_string();
    let authenticated = req
        .extensions()
        .get::<ClientContext>()
        .is_some_and(|c| c.api_key_id.is_some());

    let res = next.run(req).await;

    let duration = start.elapsed();
    let status = res.status().as_u16();
    tracing::info!(
        target: "sumox_api::access",
        method = %method,
        route = %route,
        status,
        duration_ms = duration.as_millis() as u64,
        "request"
    );
    if route.starts_with("/v1") {
        state.analytics.record(UsageEvent {
            route,
            method,
            status,
            duration_ms: duration.as_millis() as u64,
            authenticated,
            at: chrono::Utc::now(),
        });
    }
    res
}
