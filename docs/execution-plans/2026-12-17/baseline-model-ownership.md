# Baseline Model Ownership — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `everything one by one until all is done`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-17/baseline-model-ownership.md`, `docs/ai-transparency-log/2026-12-17/baseline-model-ownership.md`

## 1. Intent

Carry an optional exact model identity on accepted baseline records, so strategy v12 selection and multi-model stage submission verify that a declared baseline belongs to the selected model rather than merely existing in the ledger. Legacy/price-core baselines may keep the field null.

## 2. Scope

- Add optional `model_version` to `BaselineRecord` (serde default/skip if None), validate non-empty when present, persist in migration `0038_baseline_model_version.sql` with ledger checksum, and load/insert through Postgres and memory stores.
- Enforce exact baseline `model_version` match in strategy selection reads and multi-model stage submission (`model-baseline-mismatch`).
- Update strategy test fixtures with matching model identities and add a mismatch regression test; update contract docs.

## 3. Verification

`cargo test -q -p quantrule-evidence-service --test models --test governance --test stages`, `cargo test -q -p quantrule-runtime --test migration_contract`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| BM-01 | Baseline ownership | Accepted baseline carries optional model identity through stores and migration | evidence tests, migration contract test | Pass | 120 lib + 26 targeted evidence + 5 migration contract tests passed | Pass | Sequential same-agent verifier | 2026-12-17 | Not independent |
| BM-02 | Strategy validation | Mismatched baseline model identity is rejected; matching baselines pass | `cargo test -q -p quantrule-evidence-service --test models --test stages` | Pass | Passed | Pass | Sequential same-agent verifier | 2026-12-17 | |
| BM-03 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent, not independent |
