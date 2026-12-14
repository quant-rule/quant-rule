# CELL-03 One-Shot Validation — AI Transparency Log

- Date: 2026-12-14 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/reports/2026-12-14/cell-03-validation.md`
- Claim type: Behaviour Claim; one-shot validation, no edge claim

## Intent and boundary

The human approved one-shot validation access for `CELL-03`. The validation used
`model_validation` 2021-01-01..2022-12-31 for BTCUSDT and EURUSD, with the same
spec, event (`signal.profile_poc_cross`), context gate (`context_code=1`),
timeframe, horizon, barrier, controls, and back-lag as the development cell. No
parameter was changed after the development result. No strategy run or baseline
decision was made.

## Evidence

- Four model bundles were built for BTCUSDT 2021/2022 and EURUSD 2021/2022.
- Predictions: 2,532; evaluated: 686; clusters: 355; coverage: 27.09%.
- Lift: +1.89%; LCB: -1.49%; random p: 0.1658; shuffle p: 0.1229; back-lag:
  -5.61%; state increment: +1.19%.
- All four instrument-years were positive: BTCUSDT 2021 +2.60%, 2022 +0.57%;
  EURUSD 2021 +3.60%, 2022 +1.52%. Folds: 2021 +3.07%, 2022 +1.01%.
- The evaluator grade is C and the verdict is fail. The positive lift is not
  significant after clustering and controls.
- `qr-governance check --all` and `tools/gate.sh --changed main` are run after
  the records; the result is recorded in the report.

## Learning

- A development screen pass can fail out-of-sample. The direction was stable,
  but the cluster-robust LCB and controls did not survive.
- The validation was one-shot and is not retried with a different threshold,
  timeframe, horizon, or instrument set. `CELL-03` is retired.
- No model baseline is accepted; the strategy tier remains closed. The
  model-amplification programme closes `no_edge`.
- The review is a sequential same-agent pass, not an independent Quant Validator
  record. No baseline or edge is claimed.
