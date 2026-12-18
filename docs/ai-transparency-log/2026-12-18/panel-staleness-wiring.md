# AI Transparency Log — Panel Staleness Wiring

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `panel-staleness-wiring`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-18/panel-staleness-wiring.md`
- Branch: `feat/wp1-panel-staleness-wiring`

## Intent and boundary

Wire the bounded panel as-of staleness policy through model-spec v2 and publish resolved observation staleness. Default zero keeps exact common-timestamp behavior and existing default artifact bytes unchanged; no formula, claim, or baseline changed.

## Implemented

- Added `ModelSpecV2.panel_max_staleness_secs`, validation rejecting a non-zero bound without a panel, and `PanelConfig` wiring in `SpecRun::compute`.
- Parsed `panel.max_staleness_secs` in v2 specs.
- Added `PanelReadings.staleness_secs`, emitted resolved staleness in `panel.csv`, and recorded the bound/policy in provenance and canonical bundle input.
- Added parser, validation, run wiring, and staleness tests; updated canonical OHLCV documentation/changelog.

## Verification

Observed 2026-12-18: spec v2 (18), panel (30), parser (10), and model_bundle (31) tests passed. `tools/gate.sh` passed full.
