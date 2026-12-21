-- Add a profile-scoped reconciliation mark table.
--
-- 0034 keyed runs.reconcile_registered by (kind, record_key), so a shared run,
-- stage, or improvement id marked for one profile was skipped for every other
-- profile. The old global table is left untouched for rollback compatibility;
-- new code reads and writes this additive profile-scoped table. Legacy global
-- marks are intentionally ignored, so the next bounded sweep re-registers every
-- reference idempotently under its own profile without deleting any rows.

CREATE TABLE IF NOT EXISTS runs.profile_reconcile_marks (
    profile_id     text NOT NULL,
    kind           text NOT NULL,
    record_key     text NOT NULL,
    registered_at  timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (profile_id, kind, record_key)
);

CREATE INDEX IF NOT EXISTS profile_reconcile_marks_profile_kind_idx
    ON runs.profile_reconcile_marks (profile_id, kind, registered_at);
