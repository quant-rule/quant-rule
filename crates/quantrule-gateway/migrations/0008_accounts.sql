-- Email accounts, sessions, agent tokens, and profile ownership.
--
-- The schema is additive: an existing deployment keeps its profiles and data,
-- and the legacy `default` profile stays unowned until the configured owner
-- verifies an email. A token is never stored: only its SHA-256 is.

CREATE SCHEMA IF NOT EXISTS gateway;

CREATE TABLE IF NOT EXISTS gateway.users (
    user_id            text PRIMARY KEY,
    email              text NOT NULL,
    email_normalized   text NOT NULL UNIQUE,
    status             text NOT NULL DEFAULT 'active',
    created_at         timestamptz NOT NULL DEFAULT now(),
    email_verified_at  timestamptz
);

CREATE TABLE IF NOT EXISTS gateway.sessions (
    session_id    text PRIMARY KEY,
    user_id       text NOT NULL REFERENCES gateway.users(user_id) ON DELETE CASCADE,
    token_hash    text NOT NULL UNIQUE,
    kind          text NOT NULL,
    label         text,
    created_at    timestamptz NOT NULL DEFAULT now(),
    last_used_at  timestamptz,
    expires_at    timestamptz NOT NULL,
    revoked_at    timestamptz
);

CREATE INDEX IF NOT EXISTS sessions_user_idx
    ON gateway.sessions (user_id, created_at DESC);

CREATE TABLE IF NOT EXISTS gateway.login_tokens (
    login_id    text PRIMARY KEY,
    email       text NOT NULL,
    user_id     text REFERENCES gateway.users(user_id) ON DELETE SET NULL,
    link_hash   text NOT NULL UNIQUE,
    code_hash   text NOT NULL,
    purpose     text NOT NULL DEFAULT 'login',
    created_at  timestamptz NOT NULL DEFAULT now(),
    expires_at  timestamptz NOT NULL,
    consumed_at timestamptz,
    attempts    integer NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS login_tokens_email_idx
    ON gateway.login_tokens (email, created_at DESC);

CREATE TABLE IF NOT EXISTS gateway.login_requests (
    request_id       bigserial PRIMARY KEY,
    email_normalized text NOT NULL,
    requested_at     timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS login_requests_email_idx
    ON gateway.login_requests (email_normalized, requested_at DESC);

CREATE TABLE IF NOT EXISTS gateway.email_preferences (
    user_id  text NOT NULL REFERENCES gateway.users(user_id) ON DELETE CASCADE,
    kind     text NOT NULL,
    enabled  boolean NOT NULL DEFAULT false,
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, kind)
);

CREATE TABLE IF NOT EXISTS gateway.email_log (
    email_id    text PRIMARY KEY,
    user_id     text NOT NULL REFERENCES gateway.users(user_id) ON DELETE CASCADE,
    kind        text NOT NULL,
    subject_id  text NOT NULL,
    status      text NOT NULL,
    attempts    integer NOT NULL DEFAULT 0,
    last_error  text,
    created_at  timestamptz NOT NULL DEFAULT now(),
    sent_at     timestamptz,
    UNIQUE (user_id, kind, subject_id)
);

CREATE INDEX IF NOT EXISTS email_log_status_idx
    ON gateway.email_log (status, created_at);

ALTER TABLE gateway.profiles
    ADD COLUMN IF NOT EXISTS owner_user_id text
        REFERENCES gateway.users(user_id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS profiles_owner_idx
    ON gateway.profiles (owner_user_id, profile_id);

-- The default profile remains unowned; the configured legacy owner claims it
-- after the email is verified. A profile is never invisible because of a lost
-- owner: ON DELETE SET NULL returns it to the claimable state.
