//! Optional API keys. A valid key raises the caller's rate limit; requests without a
//! key are always accepted under the anonymous limit.

use std::time::Duration;

use moka::future::Cache as MokaCache;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

pub const KEY_PREFIX: &str = "sk_sumox_";

#[derive(Debug, Clone)]
pub struct ApiKeyInfo {
    pub id: Uuid,
    pub rate_limit_per_minute: u32,
}

#[derive(Clone)]
pub struct ApiKeys {
    db: Option<PgPool>,
    cache: MokaCache<String, Option<ApiKeyInfo>>,
}

pub fn hash_key(key: &str) -> String {
    hex::encode(Sha256::digest(key.as_bytes()))
}

/// Cheap structural check before any lookup.
pub fn looks_like_key(key: &str) -> bool {
    key.len() >= KEY_PREFIX.len() + 24
        && key.len() <= 128
        && key.starts_with(KEY_PREFIX)
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl ApiKeys {
    pub fn new(db: Option<PgPool>) -> Self {
        Self {
            db,
            cache: MokaCache::builder()
                .max_capacity(10_000)
                .time_to_live(Duration::from_secs(60))
                .build(),
        }
    }

    pub async fn lookup(&self, key: &str) -> Option<ApiKeyInfo> {
        if !looks_like_key(key) {
            return None;
        }
        let db = self.db.as_ref()?;
        let hash = hash_key(key);
        if let Some(cached) = self.cache.get(&hash).await {
            return cached;
        }
        let row: Result<Option<(Uuid, i32)>, sqlx::Error> = sqlx::query_as(
            "UPDATE api_keys SET last_used_at = now()
             WHERE key_hash = $1 AND revoked_at IS NULL
             RETURNING id, rate_limit_per_minute",
        )
        .bind(&hash)
        .fetch_optional(db)
        .await;
        let info = match row {
            Ok(r) => r.map(|(id, limit)| ApiKeyInfo {
                id,
                rate_limit_per_minute: limit.max(1) as u32,
            }),
            Err(err) => {
                tracing::warn!(error = %err, "api key lookup failed");
                return None;
            }
        };
        self.cache.insert(hash, info.clone()).await;
        info
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_shape() {
        assert!(looks_like_key("sk_sumox_abcdefghijklmnopqrstuvwxyz0123"));
        assert!(!looks_like_key("sk_sumox_short"));
        assert!(!looks_like_key("sk_other_abcdefghijklmnopqrstuvwxyz0123"));
        assert!(!looks_like_key("sk_sumox_abcdefghijklmnopqrstuvwxyz01-3"));
        assert_eq!(hash_key("abc").len(), 64);
    }
}
