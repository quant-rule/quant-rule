# Research Condition Gates — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Reconciled: Status set to Verified 2026-12-19 after all verification rows were `Pass` and the work merged; see the 2026-12-19 master plan VR reconciliation.
- Approved: Human, 2026-12-18 (UTC), instruction `foix everything` (WP5 development execution)
- Claim type: Behaviour Claim
- Workflow: Model Research + Execution Plan
- Plan and AI log: `docs/execution-plans/2026-12-18/research-condition-gates.md`, `docs/ai-transparency-log/2026-12-18/research-condition-gates.md`

## 1. Intent

Close the evaluator gaps exposed by the approved 150-premise inventory before evaluating the remaining 14 waves on `model_dev`: interaction claims cannot yet consume `state_all` clauses, state clauses cannot express opposite-prediction or cross-column agreement, event-magnitude claims cannot filter on a reading state, interaction claims do not expose campaign-corrected bounds or `expected_direction: decrease`, and risk claims on events have no verdict path.

## 2. Scope

Included:

1. Extend context `state_all` clauses with `oppose_prediction`, `match_column`, and `oppose_column` (each clause uses exactly one mode; all columns must be registered and present).
2. Make `interaction_delta` evaluate `state_all` clauses (including direction-target `match_prediction`/`oppose_prediction`), emit corrected-alpha bounds and `campaign_verdict`, and honor `expected_direction: decrease`.
3. Allow event magnitude claims to filter event entries with `state_column`/`state_values` or single-column bounds.
4. Add a directional risk-event verdict path using effect, corrected confidence bound, randomization control, and declared coverage; preserve the rank-IC/ratio calibration path for indicator risk claims.
5. Add focused unit tests and update evaluator contracts, docs, and `CHANGELOG.md`.

Excluded:

- No claim acceptance, baseline change, confirmation data, model formula change, or role promotion.
- No change to `price-core` or runtime model artifacts.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| CG-01 | State clauses | New clause modes validate and evaluate in model-prediction context gates | `cargo test -q -p quantrule-governance model_prediction`; validation tests | Tests pass | 15 model_prediction tests and 15 validation tests passed; governance suite 391 passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| CG-02 | Interaction delta | `state_all`, corrected verdict, and decrease direction work | `cargo test -q -p quantrule-governance model_claim` | Tests pass | 32 model_claim tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| CG-03 | Risk/event magnitude | Risk-event directional verdict and event state filter covered | `cargo test -q -p quantrule-governance model_claim` | Tests pass | 32 model_claim tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| CG-04 | Full gate | Docs/changelog updated; fmt, governance and full gate pass | `cargo fmt --all -- --check`, `tools/gate.sh` | All pass | fmt, governance check, and full `tools/gate.sh` passed (full gate with worktree target) | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
