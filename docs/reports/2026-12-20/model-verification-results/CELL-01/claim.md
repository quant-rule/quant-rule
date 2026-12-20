# Model Claim Evaluation

- Claim: `signal.keltner_breakout`
- Type: `magnitude`
- Metric: `range_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 1224.000000 |
| `clusters` | 825.000000 |
| `effect` | 0.117328 |
| `effect_lcb` | -0.077751 |
| `effect_ratio` | 1.022839 |
| `lcb_method` | cluster_contrast |
| `coverage` | 0.036716 |
| `rank_ic` | — |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | — |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.117837 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
