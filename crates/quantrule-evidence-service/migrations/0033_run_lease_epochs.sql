-- A run's lease term must not be reused when a content-addressed run is erased
-- and re-created.
--
-- The run row keeps the term of its current incarnation. This tombstone keeps
-- the last term for the content identity even after the row is erased, so the
-- next incarnation starts above every stale attempt. The claim locks this row,
-- chooses a term above both the live row and the tombstone, and records it in
-- the same transaction as the claim.
CREATE TABLE IF NOT EXISTS runs.run_lease_epochs (
    run_id text PRIMARY KEY,
    last_term bigint NOT NULL DEFAULT 0
);

-- Seed the tombstone from the live rows so a run that already used term N
-- cannot be erased and re-created at term 1 after the upgrade.
INSERT INTO runs.run_lease_epochs (run_id, last_term)
SELECT run_id, lease_term FROM runs.runs
ON CONFLICT (run_id) DO UPDATE
    SET last_term = GREATEST(runs.run_lease_epochs.last_term, EXCLUDED.last_term);
