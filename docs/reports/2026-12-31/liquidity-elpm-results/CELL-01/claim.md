# Model Claim Evaluation

- Claim: `LP-01-abs-imbalance`
- Type: `magnitude`
- Metric: `range_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 33138.000000 |
| `clusters` | 215.000000 |
| `effect` | -0.392036 |
| `effect_lcb` | -0.663793 |
| `effect_ratio` | 0.926441 |
| `lcb_method` | hac_bartlett |
| `coverage` | 0.994031 |
| `rank_ic` | -0.114540 |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | 0.866885 |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.998958 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
