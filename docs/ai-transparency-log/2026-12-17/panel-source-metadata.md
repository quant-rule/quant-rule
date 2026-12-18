# AI Transparency Log — Per-Panel Source Canonical Metadata

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `panel-source-metadata`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/panel-source-metadata.md`
- Branch: `feat/panel-source-metadata`

## Intent and boundary

Allow specific panel instruments to declare their own canonical metadata under `quantrule.model-spec/v2` instead of inheriting all fields from the evaluated run config. No data, claim, baseline, confirmation partition, or production migration was changed.

## Implemented

- Added `panel.metadata` parsing with optional price/volume denomination, timestamp convention, adjustment policy, universe version, and session calendar fields.
- Rejected unknown panel instruments, unknown metadata fields, empty values, and invalid timestamp conventions.
- Updated `panel_provenance` to apply declared per-instrument metadata and record `metadata_source`.
- Updated canonical OHLCV documentation and added parser fixture coverage.

## Verification

Observed 2026-12-17: `cargo test -q -p quantrule-app config::spec::v2` (9 passed). `cargo test -q -p quantrule-app artifact::model_bundle` (29 passed) and `tools/gate.sh` passed full.
