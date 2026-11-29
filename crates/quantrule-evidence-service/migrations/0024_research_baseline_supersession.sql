-- One current accepted baseline per tier.
--
-- The baseline table is append-only. This forward migration is the one
-- controlled data repair: it chains the existing rows in acceptance order, then
-- restores the append-only trigger. The unique indexes keep one chain root per
-- tier and let each baseline be superseded once, so a new acceptance has one
-- current predecessor and one current tail.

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
