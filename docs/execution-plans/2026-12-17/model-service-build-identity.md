# Model-Service Catalog and Build Identity — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `everything one by one until all is done`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-17/model-service-build-identity.md`, `docs/ai-transparency-log/2026-12-17/model-service-build-identity.md`

## 1. Intent

Close the artifact computation-identity gap where model artifacts used the config `data_version` label and crate version strings instead of the immutable catalog digest and execution image identity. The model service knows both values; propagate them into model bundle provenance and computation identity.

## 2. Scope

- Add `model_bundle_from_with_identity` accepting explicit catalog data identity, source/build identity, and runtime identity; keep `model_bundle_from` defaults for other callers.
- Use explicit identity in domain and cross-asset computation identity; record `canonical_input.data_identity`.
- Model-service `bundle::build` supplies the catalog digest, model-service/image build identity, and runtime/image identity.
- Add an app provenance test and update contract documentation/changelog.

## 3. Verification

`cargo test -q -p quantrule-app artifact::model_bundle`, `cargo test -q -p quantrule-model-service`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| BI-01 | Explicit identity | Supplied catalog/data/build/runtime identity appears in artifact provenance and identity hash | `cargo test -q -p quantrule-app artifact::model_bundle::domain_tests` | Pass | 8 passed | Pass | Sequential same-agent verifier | 2026-12-17 | Not independent |
| BI-02 | Model-service wiring | Model-service passes catalog and image identity to bundle writer | `cargo test -q -p quantrule-model-service` | Pass | 39 passed | Pass | Sequential same-agent verifier | 2026-12-17 | |
| BI-03 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent, not independent |
