# Model Claim Evaluation

- Claim: `BP-09-test-volume`
- Type: `context`
- Metric: `interaction_delta`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 3775.000000 |
| `clusters` | — |
| `effect` | 0.029035 |
| `effect_lcb` | -0.290305 |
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

- Interaction delta compares the target claim's forward outcome inside and outside the declared state gate.
- It is context only and never selects a side.
