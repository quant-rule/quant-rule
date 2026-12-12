-- Durable reconciliation marks and a deliberate baseline-head repair.
--
-- Reconciliation now records every dataset reference it registered, so each
-- periodic pass reads only the rows it has not processed yet. The mark is
-- written after the data-service call succeeds; a crash between the call and
-- the mark repeats an idempotent registration, never an orphan.
--
-- The baseline repair is idempotent: it chains any rows that somehow reached
-- the table with `supersedes = NULL` outside the acceptance path, then restores
-- the append-only trigger and the two partial unique indexes. Migration 0024
-- introduced that shape; this pass reasserts it for a database restored from an
-- older snapshot.

CREATE TABLE IF NOT EXISTS runs.reconcile_registered (
    kind         text NOT NULL,
    record_key   text NOT NULL,
    registered_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (kind, record_key)
);

CREATE INDEX IF NOT EXISTS reconcile_registered_kind_idx
    ON runs.reconcile_registered (kind, registered_at);

DROP TRIGGER IF EXISTS baselines_append_only ON research.baselines;

WITH ordered AS (
    SELECT profile_id, baseline_id,
           lag(baseline_id) OVER (
               PARTITION BY profile_id, tier
               ORDER BY accepted_on, created_at, baseline_id
           ) AS previous
      FROM research.baselines
)
UPDATE research.baselines AS baseline
   SET supersedes = ordered.previous
  FROM ordered
 WHERE baseline.profile_id = ordered.profile_id
   AND baseline.baseline_id = ordered.baseline_id
   AND baseline.supersedes IS NULL
   AND ordered.previous IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS baselines_one_root_per_tier
    ON research.baselines (profile_id, tier)
    WHERE supersedes IS NULL;
CREATE UNIQUE INDEX IF NOT EXISTS baselines_superseded_once
    ON research.baselines (profile_id, tier, supersedes)
    WHERE supersedes IS NOT NULL;

CREATE TRIGGER baselines_append_only
    BEFORE UPDATE OR DELETE ON research.baselines
    FOR EACH ROW EXECUTE FUNCTION research.reject_append_only();
