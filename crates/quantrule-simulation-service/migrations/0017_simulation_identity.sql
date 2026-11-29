-- The recorded simulation identity.
--
-- Every new run names the bundle's data, model, and registry identity and the
-- declared strategy_dev partition. Rows written before this migration keep an
-- explicit unknown/strategy_dev marker; the migration never invents a value.

ALTER TABLE simulation.runs
    ADD COLUMN data_version text NOT NULL DEFAULT 'unknown',
    ADD COLUMN model_version text NOT NULL DEFAULT 'unknown',
    ADD COLUMN registry_version text NOT NULL DEFAULT 'unknown',
    ADD COLUMN partition text NOT NULL DEFAULT 'strategy_dev';
