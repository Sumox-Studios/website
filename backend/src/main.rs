use std::{net::SocketAddr, time::Duration};

use sqlx::postgres::PgPoolOptions;
use sumox_api::{
    build_state,
    config::{Config, LogFormat},
    router,
    services::api_keys::{hash_key, KEY_PREFIX},
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

fn init_tracing(format: LogFormat) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("sumox_api=info,tower_http=info,warn"));
    let registry = tracing_subscriber::registry().with(filter);
    match format {
        LogFormat::Json => registry
            .with(tracing_subscriber::fmt::layer().json())
            .init(),
        LogFormat::Pretty => registry.with(tracing_subscriber::fmt::layer()).init(),
    }
}

async fn connect_db(config: &Config) -> Option<sqlx::PgPool> {
    let url = config.database_url.as_ref()?;
    for attempt in 1..=10 {
        match PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(Duration::from_secs(5))
            .connect(url)
            .await
        {
            Ok(pool) => return Some(pool),
            Err(err) => {
                tracing::warn!(attempt, error = %err, "database connection failed, retrying");
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
    tracing::error!("database unavailable; contact form and analytics are disabled");
    None
}

async fn connect_redis(config: &Config) -> Option<redis::aio::ConnectionManager> {
    let url = config.redis_url.as_ref()?;
    let client = match redis::Client::open(url.as_str()) {
        Ok(c) => c,
        Err(err) => {
            tracing::error!(error = %err, "invalid REDIS_URL; using in-memory cache");
            return None;
        }
    };
    match tokio::time::timeout(
        Duration::from_secs(10),
        redis::aio::ConnectionManager::new(client),
    )
    .await
    {
        Ok(Ok(conn)) => Some(conn),
        Ok(Err(err)) => {
            tracing::warn!(error = %err, "redis unavailable; using in-memory cache");
            None
        }
        Err(_) => {
            tracing::warn!("redis connection timed out; using in-memory cache");
            None
        }
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = terminate => {} }
    tracing::info!("shutting down");
}

/// `sumox-api create-api-key <name> [rate_limit_per_minute]` creates an optional API key.
async fn create_api_key(
    config: &Config,
    args: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let name = args
        .first()
        .ok_or("usage: sumox-api create-api-key <name> [rate_limit_per_minute]")?;
    let limit: i32 = args.get(1).map(|v| v.parse()).transpose()?.unwrap_or(600);
    let url = config
        .database_url
        .as_ref()
        .ok_or("DATABASE_URL is required")?;
    let pool = PgPoolOptions::new().max_connections(1).connect(url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    let secret = format!(
        "{KEY_PREFIX}{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let id = uuid::Uuid::new_v4();
    sqlx::query(
        "INSERT INTO api_keys (id, name, key_prefix, key_hash, rate_limit_per_minute) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(name)
    .bind(&secret[..16])
    .bind(hash_key(&secret))
    .bind(limit)
    .execute(&pool)
    .await?;
    println!("API key created (id {id}). Store it now, it cannot be shown again:\n{secret}");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    let config = Config::from_env()?;
    init_tracing(config.log_format);

    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("create-api-key") => return create_api_key(&config, &args[1..]).await,
        Some("healthcheck") => {
            // Used by the container HEALTHCHECK; avoids shipping curl in the image.
            let addr = format!("http://127.0.0.1:{}/health", config.port);
            let ok = reqwest::Client::new()
                .get(addr)
                .timeout(Duration::from_secs(3))
                .send()
                .await
                .map(|r| r.status().is_success())
                .unwrap_or(false);
            std::process::exit(if ok { 0 } else { 1 });
        }
        Some(other) => return Err(format!("unknown command: {other}").into()),
        None => {}
    }

    if config.github_token.is_none() {
        tracing::warn!("GITHUB_TOKEN not set: GitHub allows 60 unauthenticated requests per hour");
    }

    let db = connect_db(&config).await;
    if let Some(pool) = &db {
        sqlx::migrate!("./migrations").run(pool).await?;
        tracing::info!("database migrations applied");
    }
    let redis = connect_redis(&config).await;

    let addr = config.socket_addr()?;
    let state = build_state(config, db, redis)?;
    let app = router(state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "Sumox Studios API listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}
