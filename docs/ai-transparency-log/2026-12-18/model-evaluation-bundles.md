# AI Transparency Log — Model Evaluation Bundles

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `model-evaluation-bundles`; no issue assigned
- Plan: `docs/execution-plans/2026-12-18/model-evaluation-bundles.md`
- Branch: `feat/wp5-research-execution`

## Intent and boundary

Unblock WP5 model-tier development evaluation of closed domain artifacts and
execute the preregistered trend wave on `model_dev` only. No claim is accepted,
no baseline is created, no confirmation or validation partition is read.

## Observed findings

- A trend artifact generated for BTCUSDT 2018 contains only trend columns and
  owned events; `readings.csv` has no `atr` column.
- All trend direction/context evaluations returned zero entries, and event
  magnitude claims failed with "the claim has no evaluable entries" because the
  evaluator requires ATR for barrier and ATR-normalized outcomes.

## Implemented

- Added `evaluation-bundle` join tool with deterministic ordering, conflict checks, and source/output digests (`crates/quantrule-governance/src/improvement/evaluation_bundle.rs`).
- Added `crates/quantrule-app/examples/model_report.rs` research helper around `AppService::run_model_report`; retired shell command was not reintroduced.
- Routed indicator-state direction claims through the registered `model-prediction` evaluator and removed the divergent ad-hoc implementation.
- Added campaign-corrected bounds and `campaign_verdict` to `model-claim`; event random control now follows `expected_direction`.
- Generated five trend and five volatility model-dev artifacts, composed five evaluation bundles, evaluated all 14 trend claims, retired the failed trend cells, updated relationship evidence scopes and the trend report.


## Verification

- `cargo test -q -p quantrule-governance model_claim` — 27 passed.
- `cargo test -q -p quantrule-governance evaluation_bundle` — 4 passed.
- Trend claims evaluated with `primary-cells 150`, 2,000 random/shuffle draws, seed 0; one rerun byte-identical (`cmp`).
- `cargo fmt --all -- --check` passed; `qr-governance check --all` returned `governance check ok`; `tools/gate.sh` passed full (335 web tests).
- Sequential same-agent review, not independent Quant Validator.

