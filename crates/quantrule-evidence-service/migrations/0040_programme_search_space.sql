-- Programme version 2 records the complete search space covered by the
-- programme-wide multiplicity correction. Version 1 remains immutable history;
-- no confirmatory access or claim acceptance is created.

INSERT INTO research.programme_versions
    (profile_id, programme_id, version, manifest, error_budget, consumed_budget,
     confirmatory_access, frozen_at)
VALUES
    ('default', 'PROGRAM-2026-12-17-01', 2,
     '{"schema":"quantrule.research-programme/v1","programme_id":"PROGRAM-2026-12-17-01","version":2,"parent_version":1,"error_control":"hierarchical FWER Bonferroni","family_definition":"full recorded search ledger: 150 primary cells, 147 remaining-wave registered claims including 28 support claims, 14 trend registered claims, 126 prior campaign cells, and 447 legacy validation records","acceptance_rule":"model primary family plus programme-wide correction over the full recorded search space","error_budget":0.05,"consumed_budget":0.0,"model_families":15,"primary_cells":150,"frozen_date":"2026-12-19","confirmatory_access":false}'::jsonb,
     0.05, 0.0, false, '2026-12-19T00:00:00Z')
ON CONFLICT (profile_id, programme_id, version) DO NOTHING;
