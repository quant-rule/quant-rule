-- Programme version 4 reconciles the full recorded search space to 887
-- opportunities: 150 primary cells, 147 remaining-wave registered claims
-- including 28 support claims, 14 trend registered claims, 129 prior campaign
-- cells (3 + 10 + 90 + 26), and 447 legacy validation records. The count is a
-- conservative envelope over overlapping scopes and never understates the
-- recorded search. Versions 1-3 remain immutable history; no confirmatory
-- access or claim acceptance is created.

INSERT INTO research.programme_versions
    (profile_id, programme_id, version, manifest, error_budget, consumed_budget,
     confirmatory_access, frozen_at)
VALUES
    ('default', 'PROGRAM-2026-12-17-01', 4,
     '{"schema":"quantrule.research-programme/v1","programme_id":"PROGRAM-2026-12-17-01","version":4,"parent_version":3,"error_control":"hierarchical FWER Bonferroni over the full recorded search ledger","family_definition":"full recorded search ledger: 150 primary cells, 147 remaining-wave registered claims including 28 support claims, 14 trend registered claims, 129 prior campaign cells (3 + 10 + 90 + 26), and 447 legacy validation records (887 opportunities, conservative envelope over overlapping scopes)","acceptance_rule":"model primary family plus programme-wide full-search correction","error_budget":0.05,"consumed_budget":0.0,"model_families":15,"primary_cells":150,"prior_campaign_cells":129,"recorded_opportunities":887,"full_search_alpha":0.000056369785794813985,"frozen_date":"2026-12-19","confirmatory_access":false}'::jsonb,
     0.05, 0.0, false, '2026-12-19T00:00:00Z')
ON CONFLICT (profile_id, programme_id, version) DO NOTHING;
