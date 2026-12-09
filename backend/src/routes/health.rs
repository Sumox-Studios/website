use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;

use crate::{
    models::api_response::{ApiResponse, Meta, API_VERSION},
    services::github::RateLimitSnapshot,
    state::AppState,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize)]
pub struct Liveness {
    pub status: &'static str,
}

/// `GET /health` – lightweight liveness probe used by Docker and Dokploy.
pub async fn liveness() -> impl IntoResponse {
    Json(ApiResponse::ok(Liveness { status: "ok" }))
}

#[derive(Serialize)]
pub struct DependencyCheck {
    pub name: &'static str,
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
}

#[derive(Serialize)]
pub struct Health {
    pub status: &'static str,
    pub version: &'static str,
    pub uptime_seconds: u64,
    pub checks: Vec<DependencyCheck>,
}

/// `GET /v1/health` – health of the API and its dependencies.
pub async fn health(State(state): State<AppState>) -> impl IntoResponse {
    let mut checks = Vec::new();
    let mut unhealthy = false;
    let mut degraded = false;

    match &state.db {
        Some(db) => {
            let start = std::time::Instant::now();
            let ok = tokio::time::timeout(
                std::time::Duration::from_secs(3),
                sqlx::query("SELECT 1").execute(db),
            )
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false);
            if !ok {
                unhealthy = true;
            }
            checks.push(DependencyCheck {
                name: "database",
                status: if ok { "up" } else { "down" },
                latency_ms: Some(start.elapsed().as_millis() as u64),
            });
        }
        None => {
            degraded = true;
            checks.push(DependencyCheck {
                name: "database",
                status: "not_configured",
                latency_ms: None,
            });
        }
    }

    let start = std::time::Instant::now();
    match state.github.cache().ping_redis().await {
        Some(ok) => {
            if !ok {
                degraded = true;
            }
            checks.push(DependencyCheck {
                name: "redis",
                status: if ok { "up" } else { "down" },
                latency_ms: Some(start.elapsed().as_millis() as u64),
            });
        }
        None => checks.push(DependencyCheck {
            name: "redis",
            status: "not_configured",
            latency_ms: None,
        }),
    }

    let status = if unhealthy {
        "unhealthy"
    } else if degraded {
        "degraded"
    } else {
        "healthy"
    };
    let code = if unhealthy {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::OK
    };
    (
        code,
        Json(ApiResponse::ok(Health {
            status,
            version: VERSION,
            uptime_seconds: state.started_at.elapsed().as_secs(),
            checks,
        })),
    )
}

#[derive(Serialize)]
pub struct GithubStatus {
    pub status: &'static str,
    pub organization: String,
    pub authenticated: bool,
    pub rate_limit: RateLimitSnapshot,
}

#[derive(Serialize)]
pub struct Status {
    pub status: &'static str,
    pub api_version: &'static str,
    pub version: &'static str,
    pub uptime_seconds: u64,
    pub github: GithubStatus,
    pub cache: &'static str,
    pub rate_limit_per_minute: u32,
}

/// `GET /v1/status` – operational status of the public API.
pub async fn status(State(state): State<AppState>) -> impl IntoResponse {
    let github_ok = state.github.organization().await.is_ok();
    Json(ApiResponse::new(
        Status {
            status: if github_ok { "operational" } else { "degraded" },
            api_version: API_VERSION,
            version: VERSION,
            uptime_seconds: state.started_at.elapsed().as_secs(),
            github: GithubStatus {
                status: if github_ok {
                    "operational"
                } else {
                    "unavailable"
                },
                organization: state.github.org_login().to_string(),
                authenticated: state.github.is_authenticated(),
                rate_limit: state.github.rate_limit(),
            },
            cache: if state.github.cache().has_redis() {
                "redis"
            } else {
                "memory"
            },
            rate_limit_per_minute: state.config.rate_limit_per_minute,
        },
        Meta::new(),
    ))
}

#[derive(Serialize)]
pub struct Version {
    pub name: &'static str,
    pub version: &'static str,
    pub api_version: &'static str,
    pub commit: Option<&'static str>,
}

/// `GET /v1/version`
pub async fn version() -> impl IntoResponse {
    Json(ApiResponse::ok(Version {
        name: "Sumox Studios API",
        version: VERSION,
        api_version: API_VERSION,
        commit: option_env!("GIT_SHA").filter(|s| !s.is_empty()),
    }))
}
