//! Aggregated API usage analytics. Request events are sent over a channel, folded into
//! per-minute buckets in memory and flushed to PostgreSQL periodically, so request
//! handling never waits on the database.

use std::{collections::HashMap, time::Duration};

use chrono::{DateTime, DurationRound, TimeDelta, Utc};
use sqlx::PgPool;
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub struct UsageEvent {
    pub route: String,
    pub method: String,
    pub status: u16,
    pub duration_ms: u64,
    pub authenticated: bool,
    pub at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct Analytics {
    tx: Option<mpsc::Sender<UsageEvent>>,
}

#[derive(Default)]
struct Agg {
    count: i64,
    total_ms: i64,
    max_ms: i32,
    authenticated: i64,
}

type Key = (DateTime<Utc>, String, String, i16);

impl Analytics {
    pub fn disabled() -> Self {
        Self { tx: None }
    }

    pub fn start(db: PgPool) -> Self {
        let (tx, rx) = mpsc::channel(10_000);
        tokio::spawn(run(db, rx));
        Self { tx: Some(tx) }
    }

    pub fn record(&self, event: UsageEvent) {
        if let Some(tx) = &self.tx {
            // Dropping events under extreme load is preferable to slowing requests down.
            let _ = tx.try_send(event);
        }
    }
}

async fn run(db: PgPool, mut rx: mpsc::Receiver<UsageEvent>) {
    let mut buckets: HashMap<Key, Agg> = HashMap::new();
    let mut ticker = tokio::time::interval(Duration::from_secs(30));
    loop {
        tokio::select! {
            maybe = rx.recv() => match maybe {
                Some(ev) => {
                    let bucket = ev.at.duration_trunc(TimeDelta::minutes(1)).unwrap_or(ev.at);
                    let agg = buckets
                        .entry((bucket, ev.route, ev.method, ev.status as i16))
                        .or_default();
                    agg.count += 1;
                    agg.total_ms += ev.duration_ms as i64;
                    agg.max_ms = agg.max_ms.max(ev.duration_ms.min(i32::MAX as u64) as i32);
                    agg.authenticated += ev.authenticated as i64;
                }
                None => {
                    flush(&db, &mut buckets).await;
                    break;
                }
            },
            _ = ticker.tick() => flush(&db, &mut buckets).await,
        }
    }
}

async fn flush(db: &PgPool, buckets: &mut HashMap<Key, Agg>) {
    for ((bucket, route, method, status), agg) in buckets.drain() {
        let res = sqlx::query(
            "INSERT INTO api_usage (bucket, route, method, status, request_count, total_duration_ms, max_duration_ms, authenticated)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (bucket, route, method, status) DO UPDATE SET
                request_count = api_usage.request_count + EXCLUDED.request_count,
                total_duration_ms = api_usage.total_duration_ms + EXCLUDED.total_duration_ms,
                max_duration_ms = GREATEST(api_usage.max_duration_ms, EXCLUDED.max_duration_ms),
                authenticated = api_usage.authenticated + EXCLUDED.authenticated",
        )
        .bind(bucket)
        .bind(&route)
        .bind(&method)
        .bind(status)
        .bind(agg.count)
        .bind(agg.total_ms)
        .bind(agg.max_ms)
        .bind(agg.authenticated)
        .execute(db)
        .await;
        if let Err(err) = res {
            tracing::warn!(error = %err, "failed to write api usage");
        }
    }
}
