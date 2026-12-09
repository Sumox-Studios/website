-- Aggregated API usage analytics. One row per (minute, route, method, status) so the
-- table stays small regardless of traffic. No personal data is stored.
CREATE TABLE IF NOT EXISTS api_usage (
    bucket            TIMESTAMPTZ  NOT NULL,
    route             VARCHAR(100) NOT NULL,
    method            VARCHAR(10)  NOT NULL,
    status            SMALLINT     NOT NULL,
    request_count     BIGINT       NOT NULL DEFAULT 0,
    total_duration_ms BIGINT       NOT NULL DEFAULT 0,
    max_duration_ms   INTEGER      NOT NULL DEFAULT 0,
    authenticated     BIGINT       NOT NULL DEFAULT 0,
    PRIMARY KEY (bucket, route, method, status)
);

CREATE INDEX IF NOT EXISTS idx_api_usage_route ON api_usage (route, bucket DESC);
