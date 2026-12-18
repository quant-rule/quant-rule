# Engine Metadata Binding — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-18/engine-metadata-binding.md`, `docs/ai-transparency-log/2026-12-18/engine-metadata-binding.md`

## 1. Intent

Carry the validated canonical metadata into the data-engine `TimeframeSet` at the pipeline boundary and make model loading refuse invalid canonical metadata before computation.

## 2. Scope

- Attach optional `CanonicalMetadata` to `TimeframeSet` with attach/getter methods.
- Validate `DataConfig::canonical_metadata` in `run_model_with_ladder` and attach it to the loaded set; add a `PipelineError::Metadata` path through model/backtest error mapping.
- Update documentation/changelog; add focused tests as needed.

## 3. Verification

`cargo test -q -p quantrule-data`, `cargo test -q -p quantrule-app artifact::model_bundle::domain_tests`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| EM-01 | Metadata binding | Loaded sets carry metadata; invalid metadata blocks model loading | data/app tests | Pass | 143 data tests, 8 domain bundle tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| EM-02 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
