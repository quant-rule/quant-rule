# Dependency-Graph Cache Fingerprint — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `everything one by one until all is done`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-17/dependency-cache-fingerprint.md`, `docs/ai-transparency-log/2026-12-17/dependency-cache-fingerprint.md`

## 1. Intent

Implement dependency-graph-selective model artifact cache identity. Each domain model line gets a generated fingerprint over its bound indicator definitions, transitive indicator inputs, and owned events; the artifact cache key and model-service bundle prefix use that fingerprint instead of the global registry version label, while full provenance retains the global registry version and complete identity.

## 2. Scope

- Generate per-model dependency fingerprints in `quantrule-model/build.rs` from active indicator/event registry definitions and expose `portfolio::model_dependency_fingerprint` / crate re-export.
- Add `dependency_fingerprint` to `ComputationIdentity`; include it in manifest hash, identity hash, and selective artifact cache key; add tests showing unrelated model keys are unchanged while dependency changes invalidate only the affected model.
- Use the per-model dependency token in the model-service bundle prefix; add prefix isolation tests.
- Update architecture/config cache contract documentation and changelog.

## 3. Verification

`cargo test -q -p quantrule-app artifact::model_bundle`, `cargo test -q -p quantrule-model-service`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| DC-01 | Fingerprints | All 15 model lines have distinct generated fingerprints; cache key is selective | app cache tests, model-service tests | Pass | 6 cache + 39 model-service tests passed | Pass | Sequential same-agent verifier | 2026-12-17 | Not independent |
| DC-02 | Model-service prefix | Bundle prefix uses dependency token and changes only for affected model | model-service tests | Pass | passed | Pass | Sequential same-agent verifier | 2026-12-17 | |
| DC-03 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent, not independent |
