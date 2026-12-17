# AI Transparency Log — Domain Availability Metadata and Live Contract Records

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `domain-availability-contract-records`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/domain-availability-contract-records.md`
- Branch: `feat/close-remaining-gaps`

## Intent and boundary

Close implementation-level availability metadata and live contract-record gaps without changing frozen `price-core` bytes, accepting claims, consuming confirmation data, or performing a migration/release.

## Implemented

- Domain readings now include per-row `available_at`; domain event artifacts include `occurred_at`/`available_at` timestamps; legacy price-core CSV paths remain unchanged.
- Added `docs/registry/contracts.json` covering 86 active indicators, 174 active events, and 109 non-legacy claims; `model-contracts` checker validates live coverage, required schema fields, and forbidden cross-schema fields.
- Updated registry/contract documentation and added a focused artifacts test for availability values.

## Verification

Observed 2026-12-17: `cargo test -q -p quantrule-app artifact::model_bundle` (29 passed), `cargo test -q -p quantrule-governance --lib model_contracts` (1 passed), and `qr-governance check --all` (`governance check ok`). `tools/gate.sh` passed full (workspace tests, fmt, clippy `-D warnings`, rustdoc, governance check, web 335 tests, vite build).

## Learning

- Legacy price-core event/read CSV bytes must stay frozen, so domain availability columns are emitted by domain-specific renderers rather than by mutating the legacy rendering functions.
- The immutable v3 validation history cannot be rewritten; the contract-record file is a separate derived artifact whose completeness is checked against active registry and non-legacy validation records.
