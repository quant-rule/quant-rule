# Per-Panel Source Canonical Metadata — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `everything one by one until all is done`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-17/panel-source-metadata.md`, `docs/ai-transparency-log/2026-12-17/panel-source-metadata.md`

## 1. Intent

Extend `quantrule.model-spec/v2` panel declarations so each panel instrument can declare its own canonical metadata (price/volume denomination, timestamp convention, adjustment policy, universe version, session calendar) instead of only inheriting the evaluated run configuration. Provenance records per-source metadata and its source.

## 2. Scope

- Add optional `panel.metadata` object parsing and validation in `crates/quantrule-app/src/config/spec/v2.rs`; reject unknown instruments, unknown fields, empty strings, and invalid timestamp conventions.
- Propagate per-instrument metadata to `panel_provenance` with explicit `metadata_source` (`panel.metadata` or `run-config`).
- Add parsing tests and update canonical OHLCV contract documentation.

## 3. Verification

`cargo test -q -p quantrule-app config::spec::v2`, `cargo test -q -p quantrule-app artifact::model_bundle`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| PM-01 | Panel metadata parser | Per-instrument metadata parses and validates; invalid values/unknown instruments reject | `cargo test -q -p quantrule-app config::spec::v2` | Pass | 9 passed | Pass | Sequential same-agent verifier | 2026-12-17 | Not independent |
| PM-02 | Provenance | Provenance applies declared metadata and records source | `cargo test -q -p quantrule-app artifact::model_bundle` | Pass | 29 passed | Pass | Sequential same-agent verifier | 2026-12-17 | |
| PM-03 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent, not independent |
