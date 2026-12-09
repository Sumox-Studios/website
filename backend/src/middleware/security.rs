//! Security headers, CORS policy and client identification.

use std::net::{IpAddr, SocketAddr};

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, Method},
    middleware::Next,
    response::Response,
};
use sha2::{Digest, Sha256};
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::config::Config;

/// Identity of the caller, attached to request extensions by the rate limiter.
#[derive(Debug, Clone)]
pub struct ClientContext {
    pub ip: IpAddr,
    pub ip_hash: String,
    pub api_key_id: Option<uuid::Uuid>,
}

pub fn hash_ip(ip: &IpAddr, salt: &str) -> String {
    let mut h = Sha256::new();
    h.update(salt.as_bytes());
    h.update(b":");
    h.update(ip.to_string().as_bytes());
    hex::encode(h.finalize())
}

/// Determines the client IP. Forwarding headers are honoured only when
/// `TRUST_PROXY` is enabled, i.e. the API runs behind a trusted reverse proxy.
pub fn client_ip(headers: &HeaderMap, peer: Option<SocketAddr>, trust_proxy: bool) -> IpAddr {
    if trust_proxy {
        let forwarded = headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(',').next())
            .and_then(|v| v.trim().parse::<IpAddr>().ok());
        if let Some(ip) = forwarded {
            return ip;
        }
        if let Some(ip) = headers
            .get("x-real-ip")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<IpAddr>().ok())
        {
            return ip;
        }
    }
    peer.map(|p| p.ip()).unwrap_or(IpAddr::from([127, 0, 0, 1]))
}

pub fn peer_addr(req: &Request) -> Option<SocketAddr> {
    req.extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0)
}

/// Adds security headers suitable for a JSON API to every response.
pub async fn security_headers(State(hsts): State<bool>, req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    let set = |h: &mut HeaderMap, k: &'static str, v: &'static str| {
        h.insert(HeaderName::from_static(k), HeaderValue::from_static(v));
    };
    set(h, "x-content-type-options", "nosniff");
    set(h, "x-frame-options", "DENY");
    set(h, "referrer-policy", "no-referrer");
    set(
        h,
        "content-security-policy",
        "default-src 'none'; frame-ancestors 'none'; base-uri 'none'",
    );
    set(h, "cross-origin-resource-policy", "cross-origin");
    set(
        h,
        "permissions-policy",
        "camera=(), microphone=(), geolocation=()",
    );
    set(h, "x-api-version", "v1");
    if hsts {
        set(
            h,
            "strict-transport-security",
            "max-age=63072000; includeSubDomains",
        );
    }
    if !h.contains_key(header::CACHE_CONTROL) {
        set(h, "cache-control", "no-store");
    }
    res
}

/// Read-only endpoints are open to every origin. State-changing endpoints (the contact
/// form) are only callable from browsers on the origins listed in `CORS_ALLOWED_ORIGINS`.
pub fn cors_layer(config: &Config) -> CorsLayer {
    let allowed: Vec<String> = config.cors_allowed_origins.clone();
    let allow_any_write = allowed.iter().any(|o| o == "*");
    CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(move |origin, parts| {
            if allow_any_write {
                return true;
            }
            let origin_ok = origin
                .to_str()
                .map(|o| allowed.iter().any(|a| a.eq_ignore_ascii_case(o)))
                .unwrap_or(false);
            if origin_ok {
                return true;
            }
            let method = if parts.method == Method::OPTIONS {
                parts
                    .headers
                    .get(header::ACCESS_CONTROL_REQUEST_METHOD)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|m| m.parse::<Method>().ok())
                    .unwrap_or(Method::OPTIONS)
            } else {
                parts.method.clone()
            };
            method == Method::GET || method == Method::HEAD
        }))
        .allow_methods([Method::GET, Method::HEAD, Method::POST, Method::OPTIONS])
        .allow_headers([
            header::CONTENT_TYPE,
            header::ACCEPT,
            header::AUTHORIZATION,
            HeaderName::from_static("x-api-key"),
        ])
        .expose_headers([
            HeaderName::from_static("x-ratelimit-limit"),
            HeaderName::from_static("x-ratelimit-remaining"),
            HeaderName::from_static("x-ratelimit-reset"),
            HeaderName::from_static("x-request-id"),
            header::RETRY_AFTER,
        ])
        .max_age(std::time::Duration::from_secs(86_400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_ip_respects_trust_proxy() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.7, 10.0.0.1"),
        );
        let peer: SocketAddr = "10.0.0.2:1234".parse().unwrap();
        assert_eq!(
            client_ip(&headers, Some(peer), true),
            "203.0.113.7".parse::<IpAddr>().unwrap()
        );
        assert_eq!(client_ip(&headers, Some(peer), false), peer.ip());
    }

    #[test]
    fn ip_hash_is_stable_and_salted() {
        let ip: IpAddr = "203.0.113.7".parse().unwrap();
        assert_eq!(hash_ip(&ip, "a"), hash_ip(&ip, "a"));
        assert_ne!(hash_ip(&ip, "a"), hash_ip(&ip, "b"));
    }
}
