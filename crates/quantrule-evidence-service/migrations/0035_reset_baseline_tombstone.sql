-- Record the human's 2026-12-12 improvement reset as one append-only tombstone.
--
-- The three pre-reset model baselines seeded by migration 0016 stay in
-- research.baselines so the append-only history is not rewritten. This row is
-- the human correction that retires them: the evidence service treats an
-- acceptance before 2026-12-12 as historical, and `invalidation list` returns
-- the reset as the current tombstone. No existing row is updated or deleted.

INSERT INTO research.invalidations
    (profile_id, invalidation_id, date, "commit", removed, reason, superseded_by, created_at)
VALUES
    ('default', 'RESET-2026-12-12', '2026-12-12', 'reset/2026-12-12',
     'MODEL-2026-11-04-04..05, MODEL-2026-11-04-06..07, MODEL-2026-11-04-10..11',
     'Retired by the 2026-12-12 price-core reset; pre-reset baselines are historical and not current evidence',
     NULL, '2026-12-12T00:00:00Z')
ON CONFLICT (profile_id, invalidation_id) DO NOTHING;
