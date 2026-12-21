-- Seed the current accepted model baseline recorded in docs/improvement/baselines.md.
--
-- The 2026-12-12 reset retired the pre-reset model rows and left no current
-- baseline in a fresh ledger. This row records the accepted
-- MODEL-2026-12-15-01 magnitude claim set and its exact model identity so the
-- baseline read and the v12 strategy gate resolve it without manual repair.
-- The pre-reset chain stays append-only; this row supersedes its head.

INSERT INTO research.baselines
    (profile_id, baseline_id, tier, model_version, run_id, improvement_id,
     accepted_by, accepted_on, scope, supersedes, created_at)
VALUES
    ('default', 'MODEL-2026-12-15-01', 'model', 'model:price-core@2026-12-13',
     'MODEL-2026-12-15-01', NULL,
     'Human', '2026-12-15',
     'Magnitude claim set CELL-15 (rvol_fast -> abs_return_atr) and CELL-57 (signal.rvol_expansion -> range_atr); validation on model_validation 2021-2022, 1h, 20-bar horizon, 0 bps',
     'MODEL-2026-11-04-10..11', '2026-12-15T00:00:00Z')
ON CONFLICT DO NOTHING;
