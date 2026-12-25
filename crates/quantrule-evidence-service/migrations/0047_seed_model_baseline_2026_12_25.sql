-- Seed the revalidated model baseline for the 2026-12-25 model edition.
--
-- The accepted 2026-12-24 baseline belongs to model:price-core@2026-12-24. The
-- 2026-12-25 audit remediation freezes model:price-core@2026-12-25 and
-- registry 2026-12-25.1; the same magnitude claim set was revalidated on the
-- corrected implementation (docs/reports/2026-12-25/model-baseline-revalidation.md).
-- This row supersedes the previous current baseline without rewriting it,
-- keeping the baseline table append-only and one current head per tier.

INSERT INTO research.baselines
    (profile_id, baseline_id, tier, model_version, run_id, improvement_id,
     accepted_by, accepted_on, scope, supersedes, created_at)
SELECT
    'default', 'MODEL-2026-12-25-01', 'model', 'model:price-core@2026-12-25',
    'MODEL-2026-12-25-01', NULL,
    'Human', '2026-12-25',
    'Revalidated magnitude claim set CLM-0038 (rvol_fast -> abs_return_atr) and CLM-0172 (signal.rvol_expansion -> range_atr) under model:price-core@2026-12-25 and registry 2026-12-25.1; validation on model_validation 2021-2022, 1h, 20-bar horizon, 0 bps',
    'MODEL-2026-12-24-01', '2026-12-25T00:00:00Z'
WHERE EXISTS (
    SELECT 1 FROM research.baselines
     WHERE profile_id = 'default' AND tier = 'model'
       AND baseline_id = 'MODEL-2026-12-24-01'
)
AND NOT EXISTS (
    SELECT 1 FROM research.baselines
     WHERE profile_id = 'default' AND tier = 'model'
       AND supersedes = 'MODEL-2026-12-24-01'
)
ON CONFLICT DO NOTHING;
