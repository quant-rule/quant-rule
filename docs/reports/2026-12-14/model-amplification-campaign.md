# Model-Amplification Campaign — Development Result

- Date: 2026-12-14 (UTC)
- Status: Complete; `development_only` candidate; validation not opened
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-14-01`](../../governance/2026-12-14/model-amplification.md)
- Data change: [`DATA-2026-12-14-BTCUSDT-MODEL-DEV-01`](../../config/2026-12-14/data-change-BTCUSDT-MODEL-DEV-01.md)
- Phase 0: [`model-information-diagnosis-v2.md`](model-information-diagnosis-v2.md)
- Claim type: Behaviour Claim; development-only model research, no edge claim

## 1. Question and boundary

The Phase 0 v2 result found no event family with event-timed information. The
approved campaign tested three pre-registered timing hypotheses on the existing
readings. It did not add a model event, open `model_validation`, run a strategy,
read P&L, or accept a baseline.

## 2. Inputs and protocol

| Field | Value |
|---|---|
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` |
| Partition | `model_dev` 2018-01-01..2020-12-31, 1h |
| Instruments | BTCUSDT 2018–2020; EURUSD 2018–2019 |
| Bars | 38,394 |
| Spec | 69 signal-role events plus five volume-profile context events; prediction `signal.profile_poc_cross` |
| Outcome | Barrier, target 2 ATR, stop 1 ATR, horizon 20 bars, cost 0 bps |
| Controls | Direction-matched base, 1,000 random draws, 1,000 shuffle draws, back-lag 20 |
| Correction | Bonferroni over 3 cells; corrected alpha 0.0167 |
| Selection | n ≥ 200, clusters ≥ 20, lift > 0, LCB > 0, controls ≤ 0.0167, timing pass, ≥ 3 positive instrument-years |

The exact cell configs are committed under
`config/research/PROGRAM-2026-12-14-01/cells/`. The committed spec is
`cells/spec-btcusdt.json`; the EURUSD copy substitutes its instrument. The three
cells are exploratory and are not counted as confirmatory evidence.

## 3. Results

| Cell | Hypothesis | n | Clusters | Lift | LCB | Random p | Shuffle p | Back-lag lift | Replication | Screen |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `CELL-01` | POC cross + same-level POC test within 5 bars; entry at the test bar | 2,433 | 508 | +1.31% | -1.55% | 0.0879 | 0.1868 | -2.22% | 4 / 5 | Fail |
| `CELL-02` | VA breakout still outside VAH/VAL two bars later; entry at t+2 | 2,733 | 540 | +5.23% | +2.01% | 0.0010 | 0.0010 | +22.17% | 5 / 5 | Fail (timing) |
| `CELL-03` | POC cross in `context_code=1`; entry at the cross | 788 | 457 | +6.26% | +2.36% | 0.0010 | 0.0130 | -4.32% | 5 / 5 | Pass |

`CELL-01` does not clear the lift or control screen. `CELL-02` has a strong
nominal lift and controls, but the same direction is +22.17% 20 bars earlier;
it is a persistent value-area state, not a timing event. `CELL-03` is the only
screen pass: it clears the corrected controls, has a negative back-lag, and is
positive in every instrument-year.

### CELL-03 stability

| Instrument-year | n | Lift |
|---|---:|---:|
| BTCUSDT 2018 | 178 | +4.05% |
| BTCUSDT 2019 | 158 | +5.99% |
| BTCUSDT 2020 | 140 | +9.23% |
| EURUSD 2018 | 174 | +8.01% |
| EURUSD 2019 | 138 | +4.22% |

| Fold | n | Lift |
|---|---:|---:|
| 2018 | 352 | +6.01% |
| 2019 | 296 | +5.16% |
| 2020 | 140 | +9.23% |

The state increment over the unconditional POC cross is +4.51%; the
unconditional event has a -0.12% LCB, so the context condition is the source of
the improvement. Coverage is 22.85% of the POC-cross predictions (788 of 3,448).
The evaluator grade is A under the campaign flags, but this is an exploratory
screen, not a baseline.

## 4. Interpretation

- `context_code=1` is a registered context state; `signal.profile_poc_cross` is
  a registered signal event. The result is a **conditional model signal
  candidate**, not a new model measurement. No Model Change is required to
  publish it.
- The exact condition is: a POC cross while `context_code=1`, entered at the
  cross bar. It is event-timed, not the persistent `poc_distance_atr` or
  `va_position` state.
- The result is development-only. It has not been tested on `model_validation`,
  has no independent Quant Validator record, and is not a model baseline or a
  strategy.
- `CELL-02` is retired; it is not retried with a different acceptance window.
  `CELL-01` is retired; it is not retried with a different retest window.

## 5. Next action

The next step is a **one-shot primary validation cell** for `CELL-03` on
`model_validation` 2021-01-01..2022-12-31:

| Field | Value |
|---|---|
| Validation cell | `CELL-03-VALIDATION` |
| Event | `signal.profile_poc_cross` |
| Context | `context_code=1` |
| Instruments | BTCUSDT, EURUSD |
| Timeframe / outcome | 1h, 20-bar barrier, 2 ATR target, 1 ATR stop, cost 0 |
| Access | one-shot; requires human approval |
| Baseline | none until the validation passes and the human accepts it |

No validation run has been opened. The campaign stops here; a validation run
requires explicit human approval and a new record.

## 6. Limitations

- Two instruments and five instrument-years; the candidate is not confirmed on
  new data.
- One timeframe, one horizon, one barrier, and zero cost. Costs and execution
  are not part of this screen.
- The state gate was suggested by the v2 context-gate table; the cell was
  pre-registered before this run, but the exploratory selection is not
  confirmatory evidence.
- The review is a sequential same-agent pass, not an independent Quant Validator
  record. No edge or baseline is claimed.

## 7. Reproduction

```text
qr-governance improvement model-condition \
  --bundle <bundle> --condition config/research/PROGRAM-2026-12-14-01/cells/CELL-01/condition.json \
  --registry docs/registry/indicators.json --out <cell-dir>

qr-governance improvement model-prediction \
  --spec-id PROGRAM-2026-12-14-01-<CELL> --family <family> \
  --partition model_dev --split-start 2018-01-01 --split-end 2020-12-31 \
  --timeframe 3600 --horizon 20 --outcome barrier --target-atr 2.0 --stop-atr 1.0 \
  --cost-bps 0 --primary-cells 3 --seed 0 --back-lag 20 \
  --random-draws 1000 --shuffle-draws 1000 --min-instruments 3 \
  --bundle <instrument>-<year>=<cell-dir> ... --out <out>
```

`CELL-02` and `CELL-03` prediction files are generated from the cell configs;
`CELL-03` uses `--state-file cells/CELL-03/state.json`. The local outputs are
under `data/research/model-amplification/` and are archived at cleanup.
