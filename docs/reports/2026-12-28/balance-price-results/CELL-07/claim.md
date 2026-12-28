# Model Claim Evaluation

- Claim: `BP-07-test`
- Type: `structure`
- Metric: `path_reaction`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 3775.000000 |
| `clusters` | 432.000000 |
| `effect` | -0.206853 |
| `effect_lcb` | -0.396908 |
| `effect_ratio` | 0.959733 |
| `lcb_method` | hac_bartlett |
| `coverage` | 0.113238 |
| `rank_ic` | — |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | — |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.989581 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
