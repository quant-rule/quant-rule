-- Consumer references to diagnostic stage artifacts.
--
-- A signal computed from a model stage and a promoted run citing that stage
-- both need the stage to survive retention. The stage schema owns the row, so
-- the citation lives beside it and stage retention can decide without reading
-- another schema. The row is a promise, not a copy: deleting the stage is
-- refused while a citation remains.
CREATE TABLE IF NOT EXISTS stage.artifact_references (
    profile_id   text NOT NULL,
    artifact_id  text NOT NULL CHECK (length(artifact_id) = 71),
    reference_id text NOT NULL,
    kind         text NOT NULL CHECK (kind IN ('run', 'signal')),
    created_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (profile_id, artifact_id, reference_id)
);

CREATE INDEX IF NOT EXISTS stage_artifact_references_artifact_idx
    ON stage.artifact_references (artifact_id);
