# AI Transparency Log — Per-Series Candle Availability

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `candle-availability`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-18/candle-availability.md`
- Branch: `feat/wp1-candle-availability`

## Intent and boundary

Expose explicit per-candle availability through each timeframe series metadata and timeframe interval. No model readings, formulas, claims, baselines, or confirmation access changed.

## Implemented

- `TimeframeSet::attach_metadata` propagates canonical metadata to every `TimeframeSeries`.
- Added `TimeframeSeries::candle_available_at` and `TimeframeSet::candle_available_at` using timeframe seconds and declared timestamp convention.
- Added M1/H1 availability test and updated canonical OHLCV documentation/changelog.

## Verification

Observed 2026-12-18: `cargo test -q -p quantrule-data` passed (144 tests + 2 doctests). `tools/gate.sh` passed full.
