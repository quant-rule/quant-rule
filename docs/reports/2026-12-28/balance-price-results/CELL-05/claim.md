# Model Claim Evaluation

- Claim: `BP-05-stretch`
- Type: `magnitude`
- Metric: `range_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 33006.000000 |
| `clusters` | 214.000000 |
| `effect` | 0.221333 |
| `effect_lcb` | 0.001713 |
| `effect_ratio` | 1.044027 |
| `lcb_method` | hac_bartlett |
| `coverage` | 0.990071 |
| `rank_ic` | 0.057454 |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | 1.098724 |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.017365 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
