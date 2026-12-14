# Model-Amplification Campaign — AI Transparency Log

- Date: 2026-12-14 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/reports/2026-12-14/model-amplification-campaign.md`
- Claim type: Behaviour Claim; development-only model research, no edge claim

## Intent and boundary

The human approved `PROGRAM-2026-12-14-01` and asked to proceed. The campaign
tested three pre-registered timing cells on the admissible `model_dev` series:
BTCUSDT 2018–2020 and EURUSD 2018–2019. It did not open `model_validation`, run
a strategy, read P&L, add a model event, or accept a baseline. The correction
was Bonferroni over three cells; the screen was declared before the first run.

## Method

- A temporary untracked example called the existing, tested
  `AppService::run_model_report` use case to build five model bundles with a
  spec of 69 signal-role events plus five volume-profile context events, and
  `signal.profile_poc_cross` as the prediction.
- `CELL-01` used the existing `improvement model-condition` sequence command:
  POC cross followed within 5 bars by a same-level POC test; entry at the test
  bar in the cross direction.
- `CELL-02` generated the entry at t+2 after a value-area breakout when the
  close was still outside VAH/VAL in the event direction.
- `CELL-03` used the existing POC-cross prediction with the registered
  `quantrule.model-state-gate/v1` gate `context_code=1`.
- All evaluations used the existing `improvement model-prediction` evaluator:
  5 bundles, 1,000 random and 1,000 shuffle draws, 20-bar back-lag, 20-bar
  barrier, 2 ATR target, 1 ATR stop, zero cost, `--primary-cells 3`.

## Results

- `CELL-01`: n 2,433; 508 clusters; +1.31% lift; -1.55% LCB; random p 0.0879;
  shuffle p 0.1868; back-lag -2.22%; 4/5 positive instrument-years. Fail.
- `CELL-02`: n 2,733; 540 clusters; +5.23% lift; +2.01% LCB; controls 0.0010;
  back-lag +22.17%; 5/5 positive. Fail on timing; it is a persistent value-area
  state.
- `CELL-03`: n 788; 457 clusters; +6.26% lift; +2.36% LCB; random p 0.0010;
  shuffle p 0.0130; back-lag -4.32%; 5/5 positive; state increment +4.51%;
  coverage 22.85% of POC crosses. Pass the screen.
- `CELL-03` per-instrument lifts: BTCUSDT 2018 +4.05%, 2019 +5.99%, 2020
  +9.23%; EURUSD 2018 +8.01%, 2019 +4.22%. Folds: 2018 +6.01%, 2019 +5.16%,
  2020 +9.23%.

## Learning

- A conditional signal can pass while every family aggregate fails. The family
  view hid the POC-cross condition; the finer cell found it.
- A strong lift is not a timing edge. `CELL-02` had the largest nominal lift and
  controls, but its back-lag lift was four times its own lift.
- The exploratory screen is not a baseline. `CELL-03` is `development_only`;
  `model_validation` remains unopened and requires a new human decision.
- The v2 context-gate table suggested `context_code=1`; the cell was
  pre-registered before this run, but the selection remains exploratory. No
  confirmatory or edge claim is made.
- The review is a sequential same-agent pass, not an independent Quant Validator
  record. No baseline is accepted.

## Next

A one-shot `model_validation` cell for `CELL-03` is prepared as the next step,
but it is not run. The human must approve validation access. If the validation
passes, a Quant Validator record and a baseline decision follow; if it fails,
the candidate is retired and no strategy run opens.
