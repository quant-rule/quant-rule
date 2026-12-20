# Model Claim Evaluation

- Claim: `signal.structure_change`
- Type: `magnitude`
- Metric: `range_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 2113.000000 |
| `clusters` | 1330.000000 |
| `effect` | -0.110365 |
| `effect_lcb` | -0.243364 |
| `effect_ratio` | 0.978516 |
| `lcb_method` | cluster_contrast |
| `coverage` | 0.063383 |
| `rank_ic` | — |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | — |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.932887 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
