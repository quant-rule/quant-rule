# Model Claim Evaluation

- Claim: `signal.volatility_asymmetry_high`
- Type: `magnitude`
- Metric: `abs_return_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `pass`

| Field | Value |
|---|---:|
| `n` | 1021.000000 |
| `clusters` | 678.000000 |
| `effect` | 0.240835 |
| `effect_lcb` | 0.002319 |
| `effect_ratio` | 1.096203 |
| `lcb_method` | cluster_contrast |
| `coverage` | 0.030627 |
| `rank_ic` | — |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | — |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.005351 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
