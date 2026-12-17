-- Multi-model research governance: programme error budgets, append-only
-- experiment ledger, separate evidence/validator/acceptance records, and frozen
-- research probes. Evidence is immutable; acceptance never rewrites it.

CREATE TABLE IF NOT EXISTS research.programme_versions (
    profile_id         text NOT NULL,
    programme_id       text NOT NULL,
    version            integer NOT NULL CHECK (version > 0),
    manifest           jsonb NOT NULL CHECK (jsonb_typeof(manifest) = 'object'),
    error_budget       double precision NOT NULL CHECK (error_budget > 0 AND error_budget <= 1),
    consumed_budget    double precision NOT NULL DEFAULT 0 CHECK (consumed_budget >= 0 AND consumed_budget <= error_budget),
    confirmatory_access boolean NOT NULL DEFAULT false,
    frozen_at          timestamptz NOT NULL,
    PRIMARY KEY (profile_id, programme_id, version)
);

CREATE OR REPLACE FUNCTION research.reject_programme_change() RETURNS trigger AS $$
BEGIN
    IF NEW.manifest IS DISTINCT FROM OLD.manifest
       OR NEW.error_budget IS DISTINCT FROM OLD.error_budget
       OR NEW.programme_id IS DISTINCT FROM OLD.programme_id
       OR NEW.version IS DISTINCT FROM OLD.version
       OR NEW.frozen_at IS DISTINCT FROM OLD.frozen_at THEN
        RAISE EXCEPTION 'a research programme version is immutable';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS programme_versions_immutable ON research.programme_versions;
CREATE TRIGGER programme_versions_immutable
    BEFORE UPDATE ON research.programme_versions
    FOR EACH ROW EXECUTE FUNCTION research.reject_programme_change();

CREATE TABLE IF NOT EXISTS research.experiment_ledger (
    profile_id         text NOT NULL,
    experiment_id      text NOT NULL,
    preregistered_at   timestamptz NOT NULL,
    config_hash        text NOT NULL,
    code_hash          text NOT NULL,
    parent_hypothesis  text,
    partition          text NOT NULL,
    result_ref         text,
    amendment_of       text,
    payload            jsonb NOT NULL CHECK (jsonb_typeof(payload) = 'object'),
    created_at         timestamptz NOT NULL,
    PRIMARY KEY (profile_id, experiment_id)
);

CREATE INDEX IF NOT EXISTS experiment_ledger_chronological_idx
    ON research.experiment_ledger (profile_id, preregistered_at, experiment_id);

CREATE OR REPLACE FUNCTION research.reject_append_only_row() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'an append-only research row is immutable';
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS experiment_ledger_append_only ON research.experiment_ledger;
CREATE TRIGGER experiment_ledger_append_only
    BEFORE UPDATE OR DELETE ON research.experiment_ledger
    FOR EACH ROW EXECUTE FUNCTION research.reject_append_only_row();

CREATE TABLE IF NOT EXISTS research.evidence_records (
    profile_id   text NOT NULL,
    evidence_id  text NOT NULL,
    claim_id     text NOT NULL,
    record       jsonb NOT NULL CHECK (jsonb_typeof(record) = 'object'),
    created_at   timestamptz NOT NULL,
    PRIMARY KEY (profile_id, evidence_id)
);

CREATE OR REPLACE FUNCTION research.reject_evidence_change() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'an evidence record is immutable';
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS evidence_records_immutable ON research.evidence_records;
CREATE TRIGGER evidence_records_immutable
    BEFORE UPDATE OR DELETE ON research.evidence_records
    FOR EACH ROW EXECUTE FUNCTION research.reject_evidence_change();

CREATE TABLE IF NOT EXISTS research.validator_decisions (
    profile_id   text NOT NULL,
    decision_id  text NOT NULL,
    evidence_id  text NOT NULL,
    decision     jsonb NOT NULL CHECK (jsonb_typeof(decision) = 'object'),
    created_at   timestamptz NOT NULL,
    PRIMARY KEY (profile_id, decision_id),
    FOREIGN KEY (profile_id, evidence_id) REFERENCES research.evidence_records (profile_id, evidence_id)
);

DROP TRIGGER IF EXISTS validator_decisions_append_only ON research.validator_decisions;
CREATE TRIGGER validator_decisions_append_only
    BEFORE UPDATE OR DELETE ON research.validator_decisions
    FOR EACH ROW EXECUTE FUNCTION research.reject_append_only_row();

CREATE TABLE IF NOT EXISTS research.acceptance_decisions (
    profile_id    text NOT NULL,
    acceptance_id text NOT NULL,
    claim_id      text NOT NULL,
    evidence_id   text NOT NULL,
    decision_id   text NOT NULL,
    baseline_id   text NOT NULL,
    accepted_by   text NOT NULL,
    accepted_on   date NOT NULL,
    scope         text NOT NULL,
    record        jsonb NOT NULL CHECK (jsonb_typeof(record) = 'object'),
    created_at    timestamptz NOT NULL,
    PRIMARY KEY (profile_id, acceptance_id),
    FOREIGN KEY (profile_id, evidence_id) REFERENCES research.evidence_records (profile_id, evidence_id),
    FOREIGN KEY (profile_id, decision_id) REFERENCES research.validator_decisions (profile_id, decision_id)
);

DROP TRIGGER IF EXISTS acceptance_decisions_append_only ON research.acceptance_decisions;
CREATE TRIGGER acceptance_decisions_append_only
    BEFORE UPDATE OR DELETE ON research.acceptance_decisions
    FOR EACH ROW EXECUTE FUNCTION research.reject_append_only_row();

CREATE TABLE IF NOT EXISTS research.research_probes (
    profile_id    text NOT NULL,
    probe_id      text NOT NULL,
    model_id      text NOT NULL,
    manifest      jsonb NOT NULL CHECK (jsonb_typeof(manifest) = 'object'),
    manifest_hash text NOT NULL,
    frozen_at     timestamptz NOT NULL,
    PRIMARY KEY (profile_id, probe_id)
);

CREATE OR REPLACE FUNCTION research.reject_probe_change() RETURNS trigger AS $$
BEGIN
    IF NEW.manifest IS DISTINCT FROM OLD.manifest
       OR NEW.manifest_hash IS DISTINCT FROM OLD.manifest_hash
       OR NEW.model_id IS DISTINCT FROM OLD.model_id THEN
        RAISE EXCEPTION 'a frozen research probe is immutable';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS research_probes_immutable ON research.research_probes;
CREATE TRIGGER research_probes_immutable
    BEFORE UPDATE ON research.research_probes
    FOR EACH ROW EXECUTE FUNCTION research.reject_probe_change();

DROP TRIGGER IF EXISTS research_probes_no_delete ON research.research_probes;
CREATE TRIGGER research_probes_no_delete
    BEFORE DELETE ON research.research_probes
    FOR EACH ROW EXECUTE FUNCTION research.reject_append_only_row();

-- Freeze the first research programme version for PROGRAM-2026-12-17-01.
INSERT INTO research.programme_versions
    (profile_id, programme_id, version, manifest, error_budget, consumed_budget,
     confirmatory_access, frozen_at)
VALUES
    ('default', 'PROGRAM-2026-12-17-01', 1,
     '{"schema":"quantrule.research-programme/v1","programme_id":"PROGRAM-2026-12-17-01","version":1,"parent_version":null,"error_control":"hierarchical FWER Bonferroni","family_definition":"15 model families x 10 primary cells","acceptance_rule":"model primary family plus programme-wide correction","model_families":15,"primary_cells":150}'::jsonb,
     0.05, 0.0, false, '2026-12-17T00:00:00Z')
ON CONFLICT (profile_id, programme_id, version) DO NOTHING;
