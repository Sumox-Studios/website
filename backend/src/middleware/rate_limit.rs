//! Fixed-window rate limiting per client (IP address or API key). Counters live in
//! Redis when available so limits hold across replicas, with an in-memory fallback.

use std::{
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use axum::{
    extract::{Request, State},
    http::{header, HeaderValue},
    middleware::Next,
    response::{IntoResponse, Response},
};
use moka::future::Cache as MokaCache;
use redis::aio::ConnectionManager;

use crate::{
    errors::AppError,
    middleware::security::{client_ip, hash_ip, peer_addr, ClientContext},
    services::api_keys::looks_like_key,
    state::AppState,
};

#[derive(Clone)]
pub struct RateLimiter {
    redis: Option<ConnectionManager>,
    memory: MokaCache<String, Arc<AtomicU32>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub allowed: bool,
    pub limit: u32,
    pub remaining: u32,
    pub reset_secs: u64,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl RateLimiter {
    pub fn new(redis: Option<ConnectionManager>) -> Self {
        Self {
            redis,
            memory: MokaCache::builder()
                .max_capacity(100_000)
                .time_to_live(Duration::from_secs(3_700))
                .build(),
        }
    }

    pub async fn check(&self, key: &str, limit: u32, window_secs: u64) -> Decision {
        let now = now_secs();
        let window = now / window_secs;
        let reset_secs = (window + 1) * window_secs - now;
        let bucket = format!("sumox:rl:{key}:{window_secs}:{window}");

        let count = match self.redis.clone() {
            Some(mut conn) => {
                let res: redis::RedisResult<(u64, i64)> = redis::pipe()
                    .atomic()
                    .incr(&bucket, 1u64)
                    .expire(&bucket, (window_secs + 1) as i64)
                    .query_async(&mut conn)
                    .await;
                match res {
                    Ok((n, _)) => n.min(u32::MAX as u64) as u32,
                    Err(err) => {
                        tracing::warn!(error = %err, "redis rate limit failed, using memory");
                        self.memory_incr(bucket).await
                    }
                }
            }
            None => self.memory_incr(bucket).await,
        };

        Decision {
            allowed: count <= limit,
            limit,
            remaining: limit.saturating_sub(count),
            reset_secs,
        }
    }

    async fn memory_incr(&self, bucket: String) -> u32 {
        let counter = self
            .memory
            .get_with(bucket, async { Arc::new(AtomicU32::new(0)) })
            .await;
        counter.fetch_add(1, Ordering::Relaxed).saturating_add(1)
    }
}

fn extract_api_key(req: &Request) -> Option<String> {
    if let Some(v) = req.headers().get("x-api-key").and_then(|v| v.to_str().ok()) {
        return Some(v.trim().to_string());
    }
    req.headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|v| v.trim().to_string())
        .filter(|v| looks_like_key(v))
}

fn exempt(path: &str) -> bool {
    matches!(path, "/health" | "/v1/health")
}

pub fn apply_headers(res: &mut Response, d: &Decision) {
    let h = res.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&d.limit.to_string()) {
        h.insert("x-ratelimit-limit", v);
    }
    if let Ok(v) = HeaderValue::from_str(&d.remaining.to_string()) {
        h.insert("x-ratelimit-remaining", v);
    }
    if let Ok(v) = HeaderValue::from_str(&d.reset_secs.to_string()) {
        h.insert("x-ratelimit-reset", v);
    }
}

pub async fn rate_limit(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let ip = client_ip(req.headers(), peer_addr(&req), state.config.trust_proxy);
    let ip_hash = hash_ip(&ip, &state.config.ip_hash_salt);

    let mut api_key_id = None;
    let mut limit = state.config.rate_limit_per_minute;
    let mut bucket = format!("ip:{ip_hash}");

    if let Some(key) = extract_api_key(&req) {
        match state.api_keys.lookup(&key).await {
            Some(info) => {
                api_key_id = Some(info.id);
                limit = info.rate_limit_per_minute;
                bucket = format!("key:{}", info.id);
            }
            None => return AppError::Unauthorized.into_response(),
        }
    }

    req.extensions_mut().insert(ClientContext {
        ip,
        ip_hash,
        api_key_id,
    });

    if exempt(req.uri().path()) || req.method() == axum::http::Method::OPTIONS {
        return next.run(req).await;
    }

    let decision = state.limiter.check(&bucket, limit, 60).await;
    if !decision.allowed {
        let mut res = AppError::RateLimited {
            retry_after_secs: decision.reset_secs.max(1),
        }
        .into_response();
        apply_headers(&mut res, &decision);
        return res;
    }

    let mut res = next.run(req).await;
    apply_headers(&mut res, &decision);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn memory_limiter_blocks_after_limit() {
        let limiter = RateLimiter::new(None);
        for i in 0..3 {
            let d = limiter.check("t", 3, 60).await;
            assert!(d.allowed, "request {i} should pass");
        }
        let d = limiter.check("t", 3, 60).await;
        assert!(!d.allowed);
        assert_eq!(d.remaining, 0);
        assert!(d.reset_secs <= 60);
    }
}
