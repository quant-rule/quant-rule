-- A stage's lease term must not be reused when a content-addressed stage is
-- erased and re-created.
--
-- The stage row keeps the term of its current incarnation. This tombstone keeps
-- the last term for the stage identity even after the row is erased, so the
-- next incarnation claims a term above every stale attempt. The claim locks the
-- run row and this tombstone in one transaction and records the new term in
-- both.
CREATE TABLE IF NOT EXISTS stage.lease_epochs (
    stage_run_id text PRIMARY KEY,
    last_term    bigint NOT NULL DEFAULT 0
);

-- Seed the tombstone from the live rows so a stage that already used term N
-- cannot be erased and re-created at term 1 after the upgrade.
INSERT INTO stage.lease_epochs (stage_run_id, last_term)
SELECT stage_run_id, lease_term FROM stage.runs
ON CONFLICT (stage_run_id) DO UPDATE
    SET last_term = GREATEST(stage.lease_epochs.last_term, EXCLUDED.last_term);
