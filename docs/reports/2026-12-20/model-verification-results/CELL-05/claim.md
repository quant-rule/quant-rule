# Model Claim Evaluation

- Claim: `signal.volatility_asymmetry_low`
- Type: `magnitude`
- Metric: `abs_return_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 955.000000 |
| `clusters` | 608.000000 |
| `effect` | 0.064381 |
| `effect_lcb` | -0.129848 |
| `effect_ratio` | 1.025717 |
| `lcb_method` | cluster_contrast |
| `coverage` | 0.028647 |
| `rank_ic` | — |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | — |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.238462 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
