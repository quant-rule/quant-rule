-- The research-decision email intent.
--
-- A decision and its notification commit in one transaction, so a broker
-- outage cannot lose the email. The gateway dedupes with its email log.
CREATE TABLE IF NOT EXISTS research.outbox (
    event_id      bigserial PRIMARY KEY,
    profile_id    text NOT NULL,
    improvement_id text NOT NULL,
    decision      text NOT NULL,
    attempts      integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    last_error    text,
    created_at    timestamptz NOT NULL DEFAULT now(),
    published_at  timestamptz,
    UNIQUE (profile_id, improvement_id),
    FOREIGN KEY (profile_id, improvement_id)
        REFERENCES research.improvement_runs (profile_id, improvement_id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS research_outbox_pending_idx
    ON research.outbox (event_id) WHERE published_at IS NULL;
