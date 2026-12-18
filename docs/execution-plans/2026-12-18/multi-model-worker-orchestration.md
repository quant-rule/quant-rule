# Multi-Model Worker Orchestration — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-18/multi-model-worker-orchestration.md`, `docs/ai-transparency-log/2026-12-18/multi-model-worker-orchestration.md`

## 1. Intent

Implement real coupled-run multi-model orchestration: a multi-model config declares selected model identities, the backtest worker fans out reference-only model bundle requests concurrently, folds verified artifacts deterministically, records a reference-only selection manifest, blocks publication on a missing required model, and exposes the result in both clients with an additive rollback-safe migration.

## 2. Scope

- Add `models` to `quantrule.run/v4` with validation against `model_id` and v12 strategy selection; add `RunConfig::selected_models` and bundle model-selection parsing.
- Extend `ModelClient::bundle_for_model`, the model-service `/internal/v1/model/bundle` request (`model_id` override), and the memory fake.
- Add worker concurrent fan-out/fan-in with deterministic ordering, per-model artifact slots, selection manifest (`model/selection.json`), failure blocking, and `RunComputed.model_selection`/`RunRecord.model_selection`/`RunDetail.model_selection`.
- Add evidence migration `0039_run_model_selection` (nullable jsonb, rollback-compatible), migration ledger pin, Toml/JSON serialization support, and multi-model run submission validation.
- Show the selection in shell `run status` output and the browser run detail; update contract views/generated clients, docs, changelog.
- Add synthetic 15-model, failure, determinism, scale-invariance, evidence submit/detail, shell, and model-service override tests.

## 3. Verification

Targeted worker/model-service/evidence/shell/app/runtime tests, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| MW-01 | Multi-model config | v4 models validated; mismatch to model_id or v12 strategy rejected | app config tests | Pass | `config::selection` and `config::tests` passed | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| MW-02 | Worker fan-out/fan-in | Concurrent reference-only requests; sorted deterministic fold; missing required model blocks publish; 15 synthetic models scale-invariant | backtest worker tests | Pass | 66 worker tests incl. 3 multi-model + 3 multi module tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| MW-03 | Persistence and clients | Migration 39 + ledger; run submit/detail selection; shell and browser display | evidence/shell/model-service tests | Pass | evidence all tests, shell 2 run-detail tests, model-service override test, generated contract check passed | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| MW-04 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full (335 web tests) | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
