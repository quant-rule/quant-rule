# Canonical Metadata Foundation and Panel Compatibility — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APROVE PROCEED`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-18/canonical-metadata-foundation.md`, `docs/ai-transparency-log/2026-12-18/canonical-metadata-foundation.md`

## 1. Intent

Begin WP1 of the closure programme by adding the typed canonical OHLCV metadata record with explicit availability arithmetic, validating it from `DataConfig` before model artifacts are built, and rejecting panel metadata whose timestamp/adjustment/calendar semantics conflict with the evaluated run. This closes the metadata contract foundation; explicit per-candle storage and non-zero staleness alignment remain tracked in the master WP1 row.

## 2. Scope

- Add `quantrule_data::CanonicalMetadata`, `TimestampConvention`, `AdjustmentPolicy`, validation errors, `bar_bounds`, `available_at`, `is_available`, and unit tests.
- Add `DataConfig::canonical_metadata` and validate canonical metadata at the model bundle boundary.
- Reject panel `panel.metadata` timestamp convention, adjustment policy, or session calendar conflicts in `load_panel_series`.
- Update canonical OHLCV documentation.

## 3. Verification

`cargo test -q -p quantrule-data`, `cargo test -q -p quantrule-app artifact::model_bundle::domain_tests`, `cargo test -q -p quantrule-app config::spec::v2`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| CM-01 | Metadata type | Explicit availability/bar bound arithmetic and validation tests pass | `cargo test -q -p quantrule-data` | Pass | 143 + 2 doctests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| CM-02 | Config/bundle validation | DataConfig constructs canonical metadata; model bundle refuses invalid metadata | app tests | Pass | 8 domain bundle tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | |
| CM-03 | Panel conflict rejection | Incompatible panel metadata is rejected before alignment | spec/model tests | Pass | spec tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | |
| CM-04 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
