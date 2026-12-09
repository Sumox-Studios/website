//! Two-tier cache for upstream (GitHub) data: an in-process cache that is always
//! available, backed by Redis when `REDIS_URL` is configured so that several API
//! replicas share entries. Entries carry their store time so callers can decide
//! between fresh and stale data (stale data is served when GitHub is unavailable).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use moka::future::Cache as MokaCache;
use redis::{aio::ConnectionManager, AsyncCommands};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

const REDIS_PREFIX: &str = "sumox:cache:";

#[derive(Clone)]
pub struct Cache {
    memory: MokaCache<String, String>,
    redis: Option<ConnectionManager>,
    fresh_ttl: Duration,
    stale_ttl: Duration,
}

#[derive(Serialize, Deserialize)]
struct Envelope<T> {
    stored_at: u64,
    value: T,
}

pub struct CacheHit<T> {
    pub value: T,
    pub fresh: bool,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Cache {
    pub fn new(redis: Option<ConnectionManager>, fresh_ttl: Duration, stale_ttl: Duration) -> Self {
        let stale_ttl = stale_ttl.max(fresh_ttl);
        Self {
            memory: MokaCache::builder()
                .max_capacity(2_000)
                .time_to_live(stale_ttl)
                .build(),
            redis,
            fresh_ttl,
            stale_ttl,
        }
    }

    pub fn has_redis(&self) -> bool {
        self.redis.is_some()
    }

    pub fn redis(&self) -> Option<ConnectionManager> {
        self.redis.clone()
    }

    async fn read_raw(&self, key: &str) -> Option<String> {
        if let Some(v) = self.memory.get(key).await {
            return Some(v);
        }
        let mut conn = self.redis.clone()?;
        match conn
            .get::<_, Option<String>>(format!("{REDIS_PREFIX}{key}"))
            .await
        {
            Ok(Some(v)) => {
                self.memory.insert(key.to_string(), v.clone()).await;
                Some(v)
            }
            Ok(None) => None,
            Err(err) => {
                tracing::warn!(error = %err, "redis read failed, using memory cache only");
                None
            }
        }
    }

    /// Returns a cached value if it is still within the stale window.
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<CacheHit<T>> {
        let raw = self.read_raw(key).await?;
        let env: Envelope<T> = serde_json::from_str(&raw).ok()?;
        let age = now_secs().saturating_sub(env.stored_at);
        if age > self.stale_ttl.as_secs() {
            return None;
        }
        Some(CacheHit {
            value: env.value,
            fresh: age < self.fresh_ttl.as_secs(),
        })
    }

    pub async fn set<T: Serialize>(&self, key: &str, value: &T) {
        let env = Envelope {
            stored_at: now_secs(),
            value,
        };
        let Ok(raw) = serde_json::to_string(&env) else {
            return;
        };
        self.memory.insert(key.to_string(), raw.clone()).await;
        if let Some(mut conn) = self.redis.clone() {
            let res: redis::RedisResult<()> = conn
                .set_ex(
                    format!("{REDIS_PREFIX}{key}"),
                    raw,
                    self.stale_ttl.as_secs(),
                )
                .await;
            if let Err(err) = res {
                tracing::warn!(error = %err, "redis write failed");
            }
        }
    }

    /// Removes every cached upstream entry. Returns the number of Redis keys removed.
    pub async fn invalidate_all(&self) -> u64 {
        self.memory.invalidate_all();
        let Some(mut conn) = self.redis.clone() else {
            return 0;
        };
        let mut removed = 0u64;
        let mut cursor: u64 = 0;
        loop {
            let res: redis::RedisResult<(u64, Vec<String>)> = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(format!("{REDIS_PREFIX}*"))
                .arg("COUNT")
                .arg(200)
                .query_async(&mut conn)
                .await;
            match res {
                Ok((next, keys)) => {
                    if !keys.is_empty() {
                        let n: redis::RedisResult<u64> = conn.del(&keys).await;
                        removed += n.unwrap_or(0);
                    }
                    if next == 0 {
                        break;
                    }
                    cursor = next;
                }
                Err(err) => {
                    tracing::warn!(error = %err, "redis invalidation failed");
                    break;
                }
            }
        }
        removed
    }

    pub async fn ping_redis(&self) -> Option<bool> {
        let mut conn = self.redis.clone()?;
        let res: redis::RedisResult<String> = redis::cmd("PING").query_async(&mut conn).await;
        Some(res.is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stores_and_reads_values() {
        let cache = Cache::new(None, Duration::from_secs(60), Duration::from_secs(120));
        cache.set("k", &vec![1, 2, 3]).await;
        let hit = cache.get::<Vec<i32>>("k").await.unwrap();
        assert!(hit.fresh);
        assert_eq!(hit.value, vec![1, 2, 3]);
        cache.invalidate_all().await;
        cache.memory.run_pending_tasks().await;
        assert!(cache.get::<Vec<i32>>("k").await.is_none());
    }

    #[tokio::test]
    async fn zero_fresh_ttl_marks_entries_stale() {
        let cache = Cache::new(None, Duration::from_secs(0), Duration::from_secs(120));
        cache.set("k", &1u8).await;
        let hit = cache.get::<u8>("k").await.unwrap();
        assert!(!hit.fresh);
    }
}
