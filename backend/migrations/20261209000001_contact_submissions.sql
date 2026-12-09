-- Contact form submissions sent through POST /v1/contact.
CREATE TABLE IF NOT EXISTS contact_submissions (
    id          UUID PRIMARY KEY,
    name        VARCHAR(100)  NOT NULL,
    email       VARCHAR(254)  NOT NULL,
    subject     VARCHAR(150)  NOT NULL,
    message     TEXT          NOT NULL CHECK (char_length(message) <= 5000),
    -- Salted SHA-256 of the client IP. Raw IP addresses are never stored.
    ip_hash     CHAR(64)      NOT NULL,
    user_agent  VARCHAR(512),
    status      VARCHAR(20)   NOT NULL DEFAULT 'new'
                CHECK (status IN ('new', 'read', 'replied', 'archived', 'spam')),
    created_at  TIMESTAMPTZ   NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_contact_submissions_created_at
    ON contact_submissions (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_contact_submissions_status
    ON contact_submissions (status);
