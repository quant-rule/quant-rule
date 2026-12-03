-- Durable stage/signal citation releases.
--
-- The run erase transaction writes one row per profile citation it removes, so
-- a failed eviction from the stage or data service is retried by the
-- reconciler. A `404` from the data service confirms the signal is already
-- gone; a stage release deletes its row idempotently.

CREATE TABLE IF NOT EXISTS runs.artifact_reference_releases (
    profile_id   text NOT NULL,
    artifact_kind text NOT NULL CHECK (artifact_kind IN ('stage', 'signal')),
    artifact_id  text NOT NULL CHECK (length(artifact_id) = 71),
    reference_id text NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    released_at  timestamptz,
    attempts     integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    last_error   text,
    PRIMARY KEY (profile_id, artifact_kind, artifact_id, reference_id)
);

CREATE INDEX IF NOT EXISTS artifact_reference_releases_pending_idx
    ON runs.artifact_reference_releases (created_at, profile_id, artifact_kind,
                                         artifact_id, reference_id)
    WHERE released_at IS NULL;
