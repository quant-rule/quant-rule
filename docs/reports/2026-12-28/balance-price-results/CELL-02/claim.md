# Model Claim Evaluation

- Claim: `BP-02-reclaim`
- Type: `direction`
- Metric: `barrier_net`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 2124.000000 |
| `clusters` | 447.000000 |
| `effect` | 0.003224 |
| `effect_lcb` | -0.030240 |
| `effect_ratio` | — |
| `lcb_method` | — |
| `coverage` | — |
| `rank_ic` | — |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | — |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | — |

## Limitations

- Direction/context evaluation reuses the registered model-prediction barrier evaluator.
- Event predictions use direction_code at available_bar_index; indicator predictions use the sign of the registered reading.
- Context claims resolve target_claim to its registered event or indicator prediction source.
- No execution, position sizing, or P&L is evaluated.
