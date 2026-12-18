-- Optional exact model identity ownership for an accepted baseline.
-- Legacy/price-core baselines may leave this null; a multi-model strategy
-- baseline must name the selected model identity it belongs to.

ALTER TABLE research.baselines
    ADD COLUMN IF NOT EXISTS model_version text;
