# Model Claim Evaluation

- Claim: `BP-06-downside-risk`
- Type: `risk`
- Metric: `downside_atr`
- Partition: `model_dev`
- Horizon: 20 bars
- Verdict: `fail`

| Field | Value |
|---|---:|
| `n` | 33006.000000 |
| `clusters` | 214.000000 |
| `effect` | -0.018807 |
| `effect_lcb` | -0.051594 |
| `effect_ratio` | — |
| `lcb_method` | moving_block_bootstrap |
| `coverage` | 0.990071 |
| `rank_ic` | -0.018807 |
| `rank_ic_lcb` | -0.051594 |
| `top_bottom_ratio` | 0.973574 |
| `top_bottom_ratio_lcb` | 0.827955 |
| `monotonicity` | -0.600000 |
| `random_p` | 0.715711 |

## Limitations

- Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.
- Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.
- A missing reading or a non-positive ATR yields no entry, not a fabricated zero.
- Permutation draws were raised to the minimum resolution required by the corrected alpha.
