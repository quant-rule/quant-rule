# Model-Service Scoped Computation — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-18/model-service-scoped-compute.md`, `docs/ai-transparency-log/2026-12-18/model-service-scoped-compute.md`

## 1. Intent

Close the production-path gap in WP2: the model service's flat object and bundle compute paths must use the same bound `ComputeScope` computation as the application pipeline, while legacy lines keep the full computation.

## 2. Scope

- Add scoped cancellable run helpers on `ModelRun` and the application pipeline; add model-id scope lookup.
- Route model-service bundle build and flat compute report through the scoped run when the config names a candidate domain model line.
- Add a model-service domain-line compute test and update changelog/master notes.

## 3. Verification

`cargo test -q -p quantrule-model-service`, `cargo test -q -p quantrule-app --lib artifact::model_bundle`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| MS-01 | Scoped model-service path | Flat object and bundle builds use scoped computation for domain lines; legacy unchanged | model-service tests | Pass | 20 lib tests + integration tests passed including domain-line compute | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| MS-02 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
