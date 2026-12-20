# Model Claim Evaluation

- Claim: `signal.keltner_position`
- Type: `magnitude`
- Metric: `range_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 2419.000000 |
| `clusters` | 1397.000000 |
| `effect` | 0.099008 |
| `effect_lcb` | -0.036667 |
| `effect_ratio` | 1.019273 |
| `lcb_method` | cluster_contrast |
| `coverage` | 0.072562 |
| `rank_ic` | — |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | — |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.080045 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
