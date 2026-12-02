-- Run notes and tags. An annotation is profile-owned and append-only; the
-- shared run row and its canonical digest are never updated.
CREATE SCHEMA IF NOT EXISTS runs;

CREATE TABLE IF NOT EXISTS runs.annotations (
    profile_id text NOT NULL,
    run_id     text NOT NULL REFERENCES runs.runs (run_id) ON DELETE CASCADE,
    version    bigint NOT NULL CHECK (version > 0),
    owner      text NOT NULL,
    note       text NOT NULL,
    tags       text[] NOT NULL DEFAULT '{}',
    created_at text NOT NULL,
    PRIMARY KEY (profile_id, run_id, version)
);

CREATE INDEX IF NOT EXISTS runs_annotations_run_idx
    ON runs.annotations (profile_id, run_id, version DESC);
