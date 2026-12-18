-- A coupled multi-model run records its reference-only model selection
-- manifest. The column is nullable and additive, so the previous image reads
-- and writes the row during the rollback window.
ALTER TABLE runs.runs ADD COLUMN IF NOT EXISTS model_selection jsonb;
