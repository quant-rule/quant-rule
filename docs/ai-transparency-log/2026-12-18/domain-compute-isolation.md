# AI Transparency Log — Domain Compute Isolation

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `domain-compute-isolation`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-18/domain-compute-isolation.md`
- Branch: `feat/wp2-compute-scope`

## Intent and boundary

Implement WP2 per-model compute isolation so all fifteen domain artifacts compute only their bound dependency closure. No indicator formula, event formula, claim, baseline, confirmation data, or legacy `price-core` behavior changed.

## Implemented

- Added `ComputeScope` and registry-generated event-type lookup; added scoped `TimeframeModel`/`ModelRun` computation and pipeline scope selection for candidate domain lines.
- Added scoped gating for base readings/pivots, MACD/ADX, progression/context/session, core and extended event detectors, extended reading families, and domain-extra readings; added empty-series constructors.
- Added equivalence/isolation/determinism/causality/cross-asset/price-core tests and updated the multi-model contract documentation.

## Verification

Observed 2026-12-18: scoped equivalence and determinism/causality tests passed for all 14 single-series domain lines; model_bundle tests (33) passed including cross-asset closed-base and price-core full-equality checks. `tools/gate.sh` passed full.
