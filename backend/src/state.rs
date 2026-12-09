use std::{sync::Arc, time::Instant};

use sqlx::PgPool;

use crate::{
    config::Config,
    middleware::rate_limit::RateLimiter,
    services::{analytics::Analytics, api_keys::ApiKeys, github::GithubService},
};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub github: GithubService,
    pub db: Option<PgPool>,
    pub limiter: RateLimiter,
    pub api_keys: ApiKeys,
    pub analytics: Analytics,
    pub started_at: Instant,
}
