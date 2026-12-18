# Domain Compute Isolation — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-18/domain-compute-isolation.md`, `docs/ai-transparency-log/2026-12-18/domain-compute-isolation.md`

## 1. Intent

Make every domain-model artifact compute only its bound dependency closure instead of projecting a full model run. `price-core` and non-candidate legacy lines keep the full computation.

## 2. Scope

- Add `ComputeScope` (owned indicators, transitive closure, owned event codes, event-type ownership) and registry-generated event types.
- Add scoped readings/pivot/empty-series support in the model engine and pass a scope through pipeline model runs for candidate domain lines.
- Gate base readings, MACD/ADX, progression, context, session, base/extended event detectors, extended reading families, and extended event families by bound closure.
- Add scoped-vs-full equivalence, unbound-family isolation, determinism/reordering, causality-prefix, cross-asset closed-base, and price-core full-equality tests.
- Update model contract/changelog/master verification row.

## 3. Verification

Targeted `quantrule-model` and `quantrule-app` tests, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| CI-01 | Scoped closure | All 14 single-series domain lines match filtered full-run columns/events and compute no unowned event | `cargo test -q -p quantrule-app --lib every_single_series_domain_model_scoped_run_matches_the_filtered_full_run` | Pass | 1 passed | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| CI-02 | Determinism/causality | Repeated/reordered runs equal and shortened-prefix outputs equal full prefix | `cargo test -q -p quantrule-app --lib scoped_domain_computation_is_deterministic_and_causal` | Pass | 1 passed | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| CI-03 | Legacy compatibility | Cross-asset base run is empty; price-core equals full computation | model_bundle tests | Pass | 33 model_bundle tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| CI-04 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
