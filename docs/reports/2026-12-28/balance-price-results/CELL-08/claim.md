# Model Claim Evaluation

- Claim: `BP-08-poc-skew`
- Type: `context`
- Metric: `interaction_delta`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 2080.000000 |
| `clusters` | — |
| `effect` | -0.048319 |
| `effect_lcb` | -0.125188 |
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

- Interaction delta compares the target direction claim's causal barrier outcome inside and outside the declared state gate.
- Same-bar target and stop ambiguity is excluded, never resolved in the favourable direction.
- It is context only and never selects a side.
