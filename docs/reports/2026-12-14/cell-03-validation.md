# CELL-03 One-Shot Validation — Result

- Date: 2026-12-14 (UTC)
- Status: Complete; validation failed; `CELL-03` retired; no baseline
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-14-01`](../../governance/2026-12-14/model-amplification.md)
- Development result: [`model-amplification-campaign.md`](model-amplification-campaign.md)
- Claim type: Behaviour Claim; one-shot validation, no edge claim

## 1. Protocol

| Field | Value |
|---|---|
| Cell | `CELL-03-VALIDATION` |
| Event | `signal.profile_poc_cross` |
| Context | `context_code=1` |
| Partition | `model_validation` 2021-01-01..2022-12-31 |
| Instruments | BTCUSDT 2021–2022; EURUSD 2021–2022 |
| Timeframe | 1h |
| Outcome | Barrier, target 2 ATR, stop 1 ATR, horizon 20 bars, cost 0 bps |
| Controls | Direction-matched base, 1,000 random draws, 1,000 shuffle draws, back-lag 20 |
| Correction | one validation cell, alpha 0.05 |
| Access | one-shot, approved by the human on 2026-12-14 |

The model, event, context gate, spec, timeframe, horizon, barrier, and controls
are unchanged from the development cell. No parameter was changed after the
development result.

## 2. Result

| Metric | Value |
|---|---:|
| Predictions | 2,532 |
| Evaluated | 686 |
| Clusters | 355 |
| Coverage | 27.09% |
| Hit rate | 36.15% |
| Base rate | 34.27% |
| Lift | +1.89% |
| LCB | -1.49% |
| Random p | 0.1658 |
| Shuffle p | 0.1229 |
| Back-lag lift | -5.61% |
| Replication | 4 / 4 positive instrument-years |
| State increment | +1.19% |

The evaluator grade is C and the verdict is fail. The lift is positive, but the
cluster-robust lower bound is negative and both controls exceed the 0.05
threshold. The validation gate does not pass.

## 3. Stability

| Instrument-year | n | Lift |
|---|---:|---:|
| BTCUSDT 2021 | 154 | +2.60% |
| BTCUSDT 2022 | 213 | +0.57% |
| EURUSD 2021 | 138 | +3.60% |
| EURUSD 2022 | 181 | +1.52% |

| Fold | n | Lift |
|---|---:|---:|
| 2021 | 292 | +3.07% |
| 2022 | 394 | +1.01% |

All four instrument-years are positive, but the effect is not significant after
clustering and controls. The direction is stable; the evidence is not strong
enough for a model baseline.

## 4. Verdict

`CELL-03` is **retired**. The one-shot validation failed; the cell is not retried
with a different threshold, timeframe, horizon, or instrument set. No model
baseline is accepted, the strategy tier remains closed, and no strategy run is
authorized. The model-amplification programme closes `no_edge`.

## 5. Limitations

- Two instruments, two years, one timeframe, one horizon, one barrier, and zero
  cost. The result does not test costs, execution, or portfolio constraints.
- The development cell was exploratory; the validation is the first
  out-of-sample test and it failed. The positive per-instrument lifts are
  descriptive, not a claim.
- The review is a sequential same-agent pass, not an independent Quant Validator
  record. No baseline or edge is claimed.

## 6. Reproduction

The evaluator command used the same spec and state gate as the development cell:

```text
qr-governance improvement model-prediction \
  --spec-id CELL-03-VALIDATION --family cell-03-validation \
  --partition model_validation --split-start 2021-01-01 --split-end 2022-12-31 \
  --timeframe 3600 --horizon 20 --outcome barrier --target-atr 2.0 --stop-atr 1.0 \
  --cost-bps 0 --primary-cells 1 --seed 0 --back-lag 20 \
  --random-draws 1000 --shuffle-draws 1000 --min-instruments 3 \
  --state-file config/research/PROGRAM-2026-12-14-01/cells/CELL-03/state.json \
  --bundle BTCUSDT-2021=<bundle> ... --out <out>
```

The local validation outputs are under `data/research/cell-03-validation/` and
are archived at cleanup.
