//! Runtime configuration loaded from environment variables.

use std::{env, net::SocketAddr, time::Duration};

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    /// Public base URL of this API (e.g. `https://api.sumox.net`). Used in the OpenAPI document.
    pub base_url: String,
    /// Public URL of the website (used for links in API metadata).
    pub site_url: String,
    pub github_org: String,
    pub github_token: Option<String>,
    pub github_api_url: String,
    pub github_webhook_secret: Option<String>,
    pub database_url: Option<String>,
    pub redis_url: Option<String>,
    pub cors_allowed_origins: Vec<String>,
    /// Requests per minute for anonymous clients.
    pub rate_limit_per_minute: u32,
    /// Contact form submissions allowed per client per hour.
    pub contact_rate_limit_per_hour: u32,
    /// How long GitHub data is considered fresh.
    pub cache_ttl: Duration,
    /// How long stale GitHub data may still be served when GitHub is unavailable.
    pub cache_stale_ttl: Duration,
    pub request_timeout: Duration,
    pub upstream_timeout: Duration,
    /// Trust `X-Forwarded-For` / `X-Real-IP` (enable behind Traefik / Dokploy).
    pub trust_proxy: bool,
    /// Token for administrative endpoints (cache invalidation). Disabled when unset.
    pub admin_token: Option<String>,
    /// Salt used to hash client IP addresses before they are stored.
    pub ip_hash_salt: String,
    pub enable_hsts: bool,
    pub log_format: LogFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

fn var(key: &str) -> Option<String> {
    env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn parse<T: std::str::FromStr>(key: &str, default: T) -> Result<T, ConfigError> {
    match var(key) {
        Some(raw) => raw
            .parse::<T>()
            .map_err(|_| ConfigError::Invalid(key.to_string())),
        None => Ok(default),
    }
}

fn parse_bool(key: &str, default: bool) -> Result<bool, ConfigError> {
    match var(key).map(|v| v.to_ascii_lowercase()) {
        None => Ok(default),
        Some(v) if matches!(v.as_str(), "1" | "true" | "yes" | "on") => Ok(true),
        Some(v) if matches!(v.as_str(), "0" | "false" | "no" | "off") => Ok(false),
        Some(_) => Err(ConfigError::Invalid(key.to_string())),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("environment variable {0} has an invalid value")]
    Invalid(String),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let github_org = var("GITHUB_ORG").unwrap_or_else(|| "Sumox-Studios".to_string());
        if !crate::models::repository::is_valid_github_name(&github_org) {
            return Err(ConfigError::Invalid("GITHUB_ORG".into()));
        }
        let rate_limit_per_minute: u32 = parse("RATE_LIMIT_PER_MINUTE", 60)?;
        if rate_limit_per_minute == 0 {
            return Err(ConfigError::Invalid("RATE_LIMIT_PER_MINUTE".into()));
        }

        Ok(Self {
            host: var("API_HOST").unwrap_or_else(|| "0.0.0.0".into()),
            port: parse("API_PORT", 8080)?,
            base_url: var("API_BASE_URL")
                .unwrap_or_else(|| "https://api.sumox.net".into())
                .trim_end_matches('/')
                .to_string(),
            site_url: var("SITE_URL")
                .or_else(|| var("NEXT_PUBLIC_SITE_URL"))
                .unwrap_or_else(|| "https://www.sumox.net".into())
                .trim_end_matches('/')
                .to_string(),
            github_org,
            github_token: var("GITHUB_TOKEN"),
            github_api_url: var("GITHUB_API_URL")
                .unwrap_or_else(|| "https://api.github.com".into())
                .trim_end_matches('/')
                .to_string(),
            github_webhook_secret: var("GITHUB_WEBHOOK_SECRET"),
            database_url: var("DATABASE_URL"),
            redis_url: var("REDIS_URL"),
            cors_allowed_origins: var("CORS_ALLOWED_ORIGINS")
                .map(|v| {
                    v.split(',')
                        .map(|s| s.trim().trim_end_matches('/').to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
            rate_limit_per_minute,
            contact_rate_limit_per_hour: parse("CONTACT_RATE_LIMIT_PER_HOUR", 5)?,
            cache_ttl: Duration::from_secs(parse("CACHE_TTL_SECONDS", 300)?),
            cache_stale_ttl: Duration::from_secs(parse("CACHE_STALE_TTL_SECONDS", 86_400)?),
            request_timeout: Duration::from_secs(parse("REQUEST_TIMEOUT_SECONDS", 15)?),
            upstream_timeout: Duration::from_secs(parse("GITHUB_TIMEOUT_SECONDS", 10)?),
            trust_proxy: parse_bool("TRUST_PROXY", false)?,
            admin_token: var("ADMIN_TOKEN").filter(|t| t.len() >= 32),
            ip_hash_salt: var("IP_HASH_SALT").unwrap_or_else(|| "sumox-default-salt".into()),
            enable_hsts: parse_bool("ENABLE_HSTS", true)?,
            log_format: match var("LOG_FORMAT").as_deref() {
                Some("json") => LogFormat::Json,
                _ => LogFormat::Pretty,
            },
        })
    }

    pub fn socket_addr(&self) -> Result<SocketAddr, ConfigError> {
        format!("{}:{}", self.host, self.port)
            .parse()
            .map_err(|_| ConfigError::Invalid("API_HOST/API_PORT".into()))
    }

    /// A configuration suitable for tests: no database, no Redis, permissive limits.
    pub fn for_tests(github_api_url: String) -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 0,
            base_url: "http://localhost:8080".into(),
            site_url: "http://localhost:3000".into(),
            github_org: "Sumox-Studios".into(),
            github_token: None,
            github_api_url,
            github_webhook_secret: Some("test-secret".into()),
            database_url: None,
            redis_url: None,
            cors_allowed_origins: vec!["http://localhost:3000".into()],
            rate_limit_per_minute: 1000,
            contact_rate_limit_per_hour: 5,
            cache_ttl: Duration::from_secs(60),
            cache_stale_ttl: Duration::from_secs(600),
            request_timeout: Duration::from_secs(10),
            upstream_timeout: Duration::from_secs(5),
            trust_proxy: true,
            admin_token: Some("a".repeat(40)),
            ip_hash_salt: "test".into(),
            enable_hsts: false,
            log_format: LogFormat::Pretty,
        }
    }
}
