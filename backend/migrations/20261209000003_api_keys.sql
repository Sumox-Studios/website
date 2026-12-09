-- Optional API keys that grant a higher rate limit. Keys are never required for the
-- public endpoints. Only the SHA-256 hash of a key is stored.
CREATE TABLE IF NOT EXISTS api_keys (
    id                    UUID PRIMARY KEY,
    name                  VARCHAR(100) NOT NULL,
    key_prefix            VARCHAR(16)  NOT NULL,
    key_hash              CHAR(64)     NOT NULL UNIQUE,
    rate_limit_per_minute INTEGER      NOT NULL DEFAULT 600 CHECK (rate_limit_per_minute > 0),
    contact_email         VARCHAR(254),
    revoked_at            TIMESTAMPTZ,
    last_used_at          TIMESTAMPTZ,
    created_at            TIMESTAMPTZ  NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_api_keys_active ON api_keys (key_hash) WHERE revoked_at IS NULL;
