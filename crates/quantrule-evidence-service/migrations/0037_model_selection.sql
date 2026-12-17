-- A strategy stage may consume one or many frozen model artifacts.
-- The selected artifact identities are stored in their canonical sorted order;
-- the stage record keeps their selection digest in input_digest. The migration
-- is reversible by dropping stage.selection_artifacts and restoring the
-- single-input kind/input constraints.

DO $$
DECLARE constraint_row record;
BEGIN
    FOR constraint_row IN
        SELECT conname
          FROM pg_constraint
         WHERE conrelid = 'stage.runs'::regclass
           AND contype = 'c'
           AND (
               pg_get_constraintdef(oid) LIKE '%input_kind%'
               OR pg_get_constraintdef(oid) LIKE '%kind = ''model''%'
           )
    LOOP
        EXECUTE format('ALTER TABLE stage.runs DROP CONSTRAINT %I', constraint_row.conname);
    END LOOP;
END $$;

ALTER TABLE stage.runs
    ADD CONSTRAINT stage_runs_input_kind_check
    CHECK (input_kind IN ('data_version', 'model_artifact', 'model_artifacts', 'decisions_artifact'));

ALTER TABLE stage.runs
    ADD CONSTRAINT stage_runs_kind_input_check
    CHECK (
        (kind = 'model' AND input_kind = 'data_version')
        OR (kind = 'strategy' AND input_kind IN ('model_artifact', 'model_artifacts'))
        OR (kind = 'portfolio' AND input_kind = 'decisions_artifact')
    );

ALTER TABLE stage.runs
    ADD CONSTRAINT stage_runs_model_dataset_check
    CHECK (kind <> 'model' OR data_version = input_digest);

CREATE TABLE IF NOT EXISTS stage.selection_artifacts (
    stage_run_id     text NOT NULL REFERENCES stage.runs (stage_run_id) ON DELETE CASCADE,
    ordinal          integer NOT NULL CHECK (ordinal >= 0),
    model_artifact_id text NOT NULL,
    PRIMARY KEY (stage_run_id, ordinal)
);
