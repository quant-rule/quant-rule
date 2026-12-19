-- Programme version 3 corrects the multiplicity scope used for programme
-- decisions: the full recorded 884-opportunity search ledger, alpha 0.05/884.
-- Versions 1 and 2 remain immutable history; no confirmatory access or claim
-- acceptance is created.

INSERT INTO research.programme_versions
    (profile_id, programme_id, version, manifest, error_budget, consumed_budget,
     confirmatory_access, frozen_at)
VALUES
    ('default', 'PROGRAM-2026-12-17-01', 3,
     '{"schema":"quantrule.research-programme/v1","programme_id":"PROGRAM-2026-12-17-01","version":3,"parent_version":2,"error_control":"hierarchical FWER Bonferroni over the full recorded search ledger","family_definition":"full recorded search ledger: 150 primary cells, 147 remaining-wave registered claims including 28 support claims, 14 trend registered claims, 126 prior campaign cells, and 447 legacy validation records (884 opportunities)","acceptance_rule":"model primary family plus programme-wide full-search correction","error_budget":0.05,"consumed_budget":0.0,"model_families":15,"primary_cells":150,"recorded_opportunities":884,"full_search_alpha":0.00005656108597285068,"frozen_date":"2026-12-19","confirmatory_access":false}'::jsonb,
     0.05, 0.0, false, '2026-12-19T00:00:00Z')
ON CONFLICT (profile_id, programme_id, version) DO NOTHING;
