# Model Claim Evaluation

- Claim: `BP-04-compression`
- Type: `magnitude`
- Metric: `range_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 32940.000000 |
| `clusters` | 212.000000 |
| `effect` | -0.070956 |
| `effect_lcb` | -0.327224 |
| `effect_ratio` | 0.986288 |
| `lcb_method` | hac_bartlett |
| `coverage` | 0.988091 |
| `rank_ic` | -0.029372 |
| `rank_ic_lcb` | — |
| `top_bottom_ratio` | 0.944647 |
| `top_bottom_ratio_lcb` | — |
| `monotonicity` | — |
| `random_p` | 0.715050 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
