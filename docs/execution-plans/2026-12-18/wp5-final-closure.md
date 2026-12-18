# WP5 Final Closure and Relationship Evidence — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `aprove proceed` (the human gates in the final closure plan are approved; `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen; Phase 7 decision is no production migration/release)
- Claim type: Behaviour Claim
- Workflow: Execution Plan + Model Research + Recordkeeping
- Plan and AI log: `docs/execution-plans/2026-12-18/wp5-final-closure.md`, `docs/ai-transparency-log/2026-12-18/wp5-final-closure.md`

## 1. Intent

Close the remaining WP5 record gaps after review remediation: record the
human-approved final dispositions for the 37 blocked/unresolved remaining
premises without retrying variants, formally close strategy research as
no-eligible-baseline, populate structured `evidence_dependence` references for
all 447 claims, tighten the relationship checker, and obtain an independent
fresh-context subagent Quant Validator review of the final WP5 records.

## 2. Scope

Included:

1. Record human-gate decisions for final WP5 retirement/withdrawal dispositions,
   strategy closure, and the Phase 7 no-migration/no-release decision.
2. Finalize claims inventory, protocols, reports, governance/model/programme
   status, and counts: 113 development-resolved + 37 human-approved retired
   outcomes across 150 premises; 147 registered claims retain immutable
   mechanical outcomes (0 pass, 138 fail, 5 insufficient, 4 stops; trend wave 14 registered claims separately retired).
3. Normalize all 447 `claim-relationships.json` `evidence_dependence` entries to
   structured `scope`, `condition`, and `evidence` fields pointing to existing
   repository evidence; replace the 286 pending placeholders.
4. Tighten the `model-contracts` relationship checker and tests to require
   structured scopes and reject pending placeholders/missing evidence paths.
5. Fix the review-remediation report's evaluator-stop wording/paths if needed.
6. Spawn a fresh-context independent Quant Validator subagent after evidence
   freeze; incorporate findings, record its review, and disclose scope/limits.
7. Update plan/AI log/changelog, run tests, full gate, PR, CI, merge, cleanup.

Excluded:

- Claim acceptance, baseline changes, confirmation access, new strategy runs,
  role promotion, new model readings, failed-claim variant retries, model
  migration/release, or `price-core` changes.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|
| FC-01 | Final WP5 closure records | Every one of 150 premises has a final status; 37 blocked/unresolved converted to human-approved retired outcomes; strategy formally closed | `claims.json`, protocols, closure reports review | Complete | 150 premises reconcile (113 dev-resolved + 37 retired outcomes); 14 remaining protocols + trend protocol closed; strategy closure and decisions recorded | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| FC-02 | Relationship evidence | All 447 relationship entries use structured scope/condition/evidence fields; pending placeholders gone; checker/tests enforce it | `cargo test -q -p quantrule-governance model_contracts`; `qr-governance check --all` | Pass | model_contracts 2 passed; all 447 structured; pending 0; checker rejects pending/missing/non-repo-relative paths; governance check ok | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| FC-03 | Independent Quant Validator | Fresh-context subagent reviews frozen WP5 records and returns recorded findings; findings remediated | subagent review record | Complete | fresh-context subagent verdict Approve with 5 minor findings; all 5 minor findings remediated in docs/checker after review; report `docs/reports/2026-12-18/independent-quant-validator-review.md` | Pass | Independent subagent (fresh context) | 2026-12-18 | Not external human review |
| FC-04 | Gate and merge | fmt/clippy/tests/rustdoc/governance/full gate pass; PR CI green; merged; worktree/branches cleaned | `cargo fmt --all -- --check`, `tools/gate.sh`, CI | Pass | fmt, governance check, and full `tools/gate.sh` passed; PR CI/merge/cleanup completed after this verified row | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
