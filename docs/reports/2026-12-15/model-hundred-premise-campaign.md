# Model Hundred-Premise Campaign — Evidence Result

- Date: 2026-12-15 (UTC)
- Status: Complete; 100 cumulative premises evaluated; three development candidates (`CELL-15`, `CELL-52`, `CELL-57`); no baseline
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-15-02`](../../governance/2026-12-15/model-hundred-premise-campaign.md) (continuation of `PROGRAM-2026-12-15-01`)
- Pre-registration: [`claims.json`](../../../config/research/PROGRAM-2026-12-15-02/claims.json), [`program.json`](../../../config/research/PROGRAM-2026-12-15-02/program.json)
- Claim type: Behaviour Claim; exploratory model research, no edge claim
- Addendum (2026-12-15): one-shot validation of the three candidates is recorded in [`model-hundred-premise-validation.md`](model-hundred-premise-validation.md). `CELL-15` and `CELL-57` pass; `CELL-52` fails the validation-corrected LCB and is retired.

## 1. Purpose and boundary

Evaluate 90 additional pre-registered model-tier premises so the cumulative programme covers 100 distinct premises on `model_dev`. The cumulative Bonferroni correction covers all 100 cells (alpha 0.0005). No strategy or portfolio run is opened, `model_validation` is not opened by this programme, and no baseline is accepted. The Quant Researcher and Quant Validator passes are sequential same-agent passes, not independent review.

## 2. Inputs and protocol

| Field | Value |
|---|---|
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` |
| Model config SHA-256 | `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Bundles | Five archived `campaign:<instrument>:<year>` model bundles; spec SHA-256 `769c4634240e353f9ad135b59c85d01983713bb171275a80ea3869eca68eea2c` |
| Partition | `model_dev` 2018-01-01..2020-12-31, 1h |
| Instruments | BTCUSDT 2018–2020; EURUSD 2018–2019 |
| Outcome | 20-bar forward window; direction barrier 1 ATR target / 1 ATR stop; reading outcomes per typed claim |
| Controls | 2,000 random and 2,000 shuffle draws for direction/context; 2,000 random draws for event magnitude |
| Cost / seed | 0 bps / 0 |
| Cumulative correction | Bonferroni over 100 cells; alpha 0.0005; reading magnitudes also require 99.95% contrast LCB > 0 (z = 3.480756) |
| Source SHA-256 | BTCUSDT `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1`; EURUSD `52dd8d1656fffdcb81921dc0dc27c175a6b74f42100c1d139eabee4142cafd50` |

The two prior ten-premise cells `CELL-04`/`CELL-05` passed only the nominal 95% bound and failed the ten-cell campaign correction; `CELL-10` fails the cumulative 100-cell control threshold (p = 0.000999 > 0.0005) and remains `development_only` after its underpowered validation preflight. The 90 new cells are `CELL-11`..`CELL-100`. One pre-run configuration correction renamed the thirteen event-magnitude claim IDs to their registered event IDs so the evaluator registry lookup works; no outcome had been evaluated for those cells before the rename.

## 3. Results — new 90 cells

Magnitude effect is high-half minus low-half mean forward outcome in ATR (indicator) or event minus non-event baseline (event). Direction effect is lift; context effect is state increment. Screens apply the cumulative 100-cell correction and declared replication rule.

| Cell | Claim | Type | n | Clusters | Effect | LCB95 | Corrected LCB / grade | Screen |
|---|---|---|---:|---:|---:|---:|---|---|
| `CELL-11` | `di_plus` | magnitude (indicator) | 33,337 | 1,872 | -0.0560 ATR | -0.2187 | -0.344850 / fail | fail |
| `CELL-12` | `di_minus` | magnitude (indicator) | 33,337 | 1,872 | -0.2177 ATR | -0.3786 | -0.503360 / fail | fail |
| `CELL-13` | `adx_slope` | magnitude (indicator) | 33,271 | 1,868 | 0.2084 ATR | 0.0715 | -0.034780 / pass | fail |
| `CELL-14` | `vwap_slope` | magnitude (indicator) | 33,186 | 1,863 | 0.2023 ATR | 0.0071 | -0.144445 / pass | fail |
| `CELL-15` | `rvol_fast` | magnitude (indicator) | 33,337 | 1,872 | 0.1661 ATR | 0.1050 | 0.057617 / pass | pass |
| `CELL-16` | `rvol_slow` | magnitude (indicator) | 33,176 | 1,863 | 0.1056 ATR | 0.0060 | -0.071390 / pass | fail |
| `CELL-17` | `extended_rvol_ratio` | magnitude (indicator) | 33,176 | 1,863 | 0.0326 ATR | -0.0942 | -0.192564 / fail | fail |
| `CELL-18` | `volume_oscillator` | magnitude (indicator) | 33,317 | 1,872 | -0.0889 ATR | -0.1977 | -0.282139 / fail | fail |
| `CELL-19` | `obv_slope` | magnitude (indicator) | 33,226 | 1,868 | 0.2435 ATR | 0.0621 | -0.078573 / pass | fail |
| `CELL-20` | `cmf_slope` | magnitude (indicator) | 33,226 | 1,868 | -0.0450 ATR | -0.1921 | -0.306244 / fail | fail |
| `CELL-21` | `mfi` | magnitude (indicator) | 33,337 | 1,872 | 0.1440 ATR | -0.0109 | -0.131165 / fail | fail |
| `CELL-22` | `atr_slope` | magnitude (indicator) | 32,955 | 1,848 | -0.0495 ATR | -0.1746 | -0.271597 / fail | fail |
| `CELL-23` | `aroon_up` | magnitude (indicator) | 33,297 | 1,868 | 0.0638 ATR | -0.0952 | -0.218580 / fail | fail |
| `CELL-24` | `aroon_down` | magnitude (indicator) | 33,297 | 1,868 | -0.1196 ATR | -0.2731 | -0.392251 / fail | fail |
| `CELL-25` | `aroon_osc` | magnitude (indicator) | 33,297 | 1,868 | 0.1580 ATR | -0.0202 | -0.158516 / fail | fail |
| `CELL-26` | `roc` | magnitude (indicator) | 33,313 | 1,868 | 0.0841 ATR | -0.0891 | -0.223401 / fail | fail |
| `CELL-27` | `momentum_atr_slope` | magnitude (indicator) | 33,301 | 1,868 | 0.0043 ATR | -0.0835 | -0.151748 / fail | fail |
| `CELL-28` | `upside_share` | magnitude (indicator) | 33,313 | 1,868 | 0.0921 ATR | -0.0780 | -0.209992 / fail | fail |
| `CELL-29` | `macd_signal` | magnitude (indicator) | 33,256 | 1,868 | 0.0840 ATR | -0.1157 | -0.270595 / fail | fail |
| `CELL-30` | `macd_histogram` | magnitude (indicator) | 33,256 | 1,868 | -0.0382 ATR | -0.1897 | -0.307292 / fail | fail |
| `CELL-31` | `atr_ratio` | magnitude (indicator) | 33,256 | 1,868 | -0.4090 ATR | -0.5646 | -0.685351 / fail | fail |
| `CELL-32` | `va_position` | magnitude (indicator) | 33,006 | 1,853 | 0.2965 ATR | 0.0459 | -0.148622 / pass | fail |
| `CELL-33` | `profile_skew` | magnitude (indicator) | 33,006 | 1,853 | 0.1189 ATR | -0.1029 | -0.275025 / fail | fail |
| `CELL-34` | `profile_concentration` | magnitude (indicator) | 33,006 | 1,853 | 0.1757 ATR | -0.0625 | -0.247403 / fail | fail |
| `CELL-35` | `poc_migration` | magnitude (indicator) | 32,586 | 1,828 | -0.1008 ATR | -0.3614 | -0.563626 / fail | fail |
| `CELL-36` | `keltner_position` | magnitude (indicator) | 33,317 | 1,872 | 0.2346 ATR | 0.0385 | -0.113571 / pass | fail |
| `CELL-37` | `donchian_position` | magnitude (indicator) | 33,317 | 1,872 | 0.2709 ATR | 0.0701 | -0.085649 / pass | fail |
| `CELL-38` | `fib_position` | magnitude (indicator) | 33,142 | 1,867 | 0.0796 ATR | -0.0745 | -0.194046 / fail | fail |
| `CELL-39` | `fib_nearest_ratio` | magnitude (indicator) | 33,142 | 1,867 | -0.0694 ATR | -0.2243 | -0.344406 / fail | fail |
| `CELL-40` | `fib_nearest_atr` | magnitude (indicator) | 33,142 | 1,867 | -0.0781 ATR | -0.2253 | -0.339596 / fail | fail |
| `CELL-41` | `band_width_atr` | magnitude (indicator) | 33,193 | 1,863 | -0.3201 ATR | -0.5590 | -0.744442 / fail | fail |
| `CELL-42` | `band_position` | magnitude (indicator) | 33,130 | 1,861 | -0.0942 ATR | -0.3538 | -0.555297 / fail | fail |
| `CELL-43` | `band_touches` | magnitude (indicator) | 33,193 | 1,863 | -0.3143 ATR | -0.5780 | -0.782536 / fail | fail |
| `CELL-44` | `band_age` | magnitude (indicator) | 33,193 | 1,863 | 0.0993 ATR | -0.1587 | -0.358811 / fail | fail |
| `CELL-45` | `level_touches` | magnitude (indicator) | 33,337 | 1,872 | -0.3241 ATR | -0.5376 | -0.703263 / fail | fail |
| `CELL-46` | `level_age` | magnitude (indicator) | 26,451 | 1,831 | 0.0122 ATR | -0.1313 | -0.242618 / fail | fail |
| `CELL-47` | `upper_wick_ratio` | magnitude (indicator) | 33,337 | 1,872 | -0.0614 ATR | -0.1406 | -0.202074 / fail | fail |
| `CELL-48` | `lower_wick_ratio` | magnitude (indicator) | 33,337 | 1,872 | -0.0303 ATR | -0.1246 | -0.197716 / fail | fail |
| `CELL-49` | `close_position` | magnitude (indicator) | 33,337 | 1,872 | 0.0053 ATR | -0.0607 | -0.111973 / fail | fail |
| `CELL-50` | `range_position` | magnitude (indicator) | 33,317 | 1,872 | 0.2709 ATR | 0.0701 | -0.085649 / pass | fail |
| `CELL-51` | `bars_since_high` | magnitude (indicator) | 33,317 | 1,872 | 0.0558 ATR | -0.1323 | -0.278182 / fail | fail |
| `CELL-52` | `bars_since_low` | magnitude (indicator) | 33,317 | 1,872 | 0.3491 ATR | 0.1618 | 0.016561 / pass | pass |
| `CELL-53` | `signal.mfi_threshold` | magnitude (event) | 5,217 | 1,657 | 0.1976 ATR | 0.0860 | -0.000647 / pass rp=0.000500 | fail |
| `CELL-54` | `signal.obv_cross` | magnitude (event) | 4,928 | 1,468 | 0.1033 ATR | -0.0307 | -0.134629 / fail rp=0.010995 | fail |
| `CELL-55` | `signal.ad_cross` | magnitude (event) | 4,376 | 1,376 | 0.0145 ATR | -0.1293 | -0.240866 / fail rp=0.379810 | fail |
| `CELL-56` | `signal.cmf_cross` | magnitude (event) | 3,538 | 1,214 | 0.0938 ATR | -0.0529 | -0.166769 / fail rp=0.043978 | fail |
| `CELL-57` | `signal.rvol_expansion` | magnitude (event) | 2,867 | 1,623 | 0.2900 ATR | 0.1602 | 0.059452 / pass rp=0.000500 | pass |
| `CELL-58` | `signal.profile_va_breakout` | magnitude (event) | 2,629 | 969 | 0.1677 ATR | -0.0232 | -0.171283 / fail rp=0.007496 | fail |
| `CELL-59` | `signal.vwap_reclaim` | magnitude (event) | 1,479 | 1,223 | -0.1813 ATR | -0.3144 | -0.417735 / fail rp=0.975012 | fail |
| `CELL-60` | `signal.vwap_rejection` | magnitude (event) | 2,406 | 1,164 | 0.0934 ATR | -0.0956 | -0.242201 / fail rp=0.092954 | fail |
| `CELL-61` | `signal.rvol_ratio` | magnitude (event) | 1,413 | 1,178 | -0.0193 ATR | -0.1721 | -0.290545 / fail rp=0.568216 | fail |
| `CELL-62` | `divergence.cmf_regular_bearish` | magnitude (event) | 383 | 365 | 0.1178 ATR | -0.2126 | -0.468997 / fail rp=0.240380 | fail |
| `CELL-63` | `divergence.climax_bullish` | magnitude (event) | 564 | 535 | -0.2270 ATR | -0.4269 | -0.582036 / fail rp=0.973013 | fail |
| `CELL-64` | `divergence.atr_bullish` | magnitude (event) | 536 | 502 | -0.0272 ATR | -0.2508 | -0.424366 / fail rp=0.576212 | fail |
| `CELL-65` | `divergence.profile_poc_bullish` | magnitude (event) | 373 | 359 | -0.2228 ATR | -0.4728 | -0.666710 / fail rp=0.940030 | fail |
| `CELL-66` | `level.fib_test` | direction | 22,194 | 262 | 0.0104 | -0.0062 | grade C; LCB -0.0062; rp=0.000500; sp=0.001499 | fail |
| `CELL-67` | `level.band_test` | direction | 4,291 | 300 | -0.0210 | -0.0659 | grade D; LCB -0.0659; rp=0.998001; sp=0.997001 | fail |
| `CELL-68` | `signal.momentum_slope_flip` | direction | 9,705 | 208 | -0.0101 | -0.0266 | grade D; LCB -0.0266; rp=0.983508; sp=0.969015 | fail |
| `CELL-69` | `signal.macd_histogram_slope_flip` | direction | 8,722 | 181 | -0.0038 | -0.0243 | grade D; LCB -0.0243; rp=0.786607; sp=0.703148 | fail |
| `CELL-70` | `signal.rsi_threshold` | direction | 5,817 | 437 | -0.0113 | -0.0303 | grade D; LCB -0.0303; rp=0.966017; sp=0.954523 | fail |
| `CELL-71` | `signal.momentum_threshold` | direction | 2,956 | 648 | 0.0036 | -0.0309 | grade C; LCB -0.0309; rp=0.338331; sp=0.267366 | fail |
| `CELL-72` | `signal.macd_line_signal_cross` | direction | 2,568 | 695 | -0.0054 | -0.0367 | grade D; LCB -0.0367; rp=0.721139; sp=0.669165 | fail |
| `CELL-73` | `signal.macd_zero_cross` | direction | 1,107 | 606 | 0.0090 | -0.0397 | grade C; LCB -0.0397; rp=0.295852; sp=0.328836 | fail |
| `CELL-74` | `signal.di_cross` | direction | 2,516 | 633 | -0.0054 | -0.0348 | grade D; LCB -0.0348; rp=0.706647; sp=0.690155 | fail |
| `CELL-75` | `signal.rsi_zone_change` | direction | 1,035 | 498 | 0.0085 | -0.0493 | grade C; LCB -0.0493; rp=0.312844; sp=0.115942 | fail |
| `CELL-76` | `signal.trend_continuation` | direction | 635 | 462 | 0.0114 | -0.0597 | grade C; LCB -0.0597; rp=0.313843; sp=0.210895 | fail |
| `CELL-77` | `signal.ema_stack_change` | direction | 380 | 347 | -0.0047 | -0.0939 | grade D; LCB -0.0939; rp=0.599700; sp=0.649675 | fail |
| `CELL-78` | `signal.lower_high_sequence` | direction | 491 | 348 | -0.0437 | -0.1224 | grade D; LCB -0.1224; rp=0.979510; sp=1.000000 | fail |
| `CELL-79` | `signal.lower_low_sequence` | direction | 399 | 270 | 0.0684 | -0.0231 | grade C; LCB -0.0231; rp=0.003498; sp=1.000000 | fail |
| `CELL-80` | `divergence.rvol_bullish` | direction | 634 | 535 | -0.0200 | -0.0918 | grade D; LCB -0.0918; rp=0.858071; sp=1.000000 | fail |
| `CELL-81` | `ctx_momentum_slope_flip_rsi_zone_0` | context | 8,824 | 247 | 0.0011 | — | grade D; state LCB -0.0242; rp=0.967516; sp=0.948526 | fail |
| `CELL-82` | `ctx_momentum_slope_flip_vol_regime_1` | context | 8,363 | 290 | -0.0012 | — | grade D; state LCB -0.0268; rp=0.987006; sp=0.978011 | fail |
| `CELL-83` | `ctx_macd_histogram_slope_flip_rsi_zone_0` | context | 7,887 | 299 | 0.0065 | — | grade C; state LCB -0.0127; rp=0.298851; sp=0.270865 | fail |
| `CELL-84` | `ctx_macd_histogram_slope_flip_vol_regime_1` | context | 7,540 | 276 | -0.0009 | — | grade D; state LCB -0.0210; rp=0.816592; sp=0.733633 | fail |
| `CELL-85` | `ctx_momentum_slope_flip_di_state_m1` | context | 5,206 | 450 | -0.0068 | — | grade D; state LCB -0.0366; rp=0.995502; sp=0.986507 | fail |
| `CELL-86` | `ctx_rsi_threshold_vol_regime_1` | context | 4,989 | 477 | -0.0004 | — | grade D; state LCB -0.0315; rp=0.959020; sp=0.956022 | fail |
| `CELL-87` | `ctx_momentum_slope_flip_adx_regime_1` | context | 4,986 | 458 | -0.0044 | — | grade D; state LCB -0.0338; rp=0.982509; sp=0.974013 | fail |
| `CELL-88` | `ctx_obv_cross_rsi_zone_0` | context | 4,802 | 616 | -0.0002 | — | grade D; state LCB -0.0194; rp=0.604198; sp=0.501749 | fail |
| `CELL-89` | `ctx_rsi_threshold_rsi_zone_0` | context | 4,782 | 488 | -0.0046 | — | grade D; state LCB -0.0378; rp=0.989005; sp=0.990005 | fail |
| `CELL-90` | `ctx_momentum_slope_flip_adx_regime_0` | context | 4,712 | 450 | 0.0048 | — | grade D; state LCB -0.0252; rp=0.787606; sp=0.759120 | fail |
| `CELL-91` | `ctx_macd_histogram_slope_flip_di_state_m1` | context | 4,673 | 483 | 0.0012 | — | grade D; state LCB -0.0228; rp=0.642179; sp=0.575712 | fail |
| `CELL-92` | `ctx_mfi_threshold_rsi_zone_0` | context | 4,609 | 523 | 0.0040 | — | grade D; state LCB -0.0264; rp=0.765617; sp=0.709645 | fail |
| `CELL-93` | `ctx_macd_histogram_slope_flip_adx_regime_0` | context | 4,508 | 441 | 0.0055 | — | grade C; state LCB -0.0165; rp=0.391804; sp=0.369815 | fail |
| `CELL-94` | `ctx_momentum_slope_flip_di_state_1` | context | 4,499 | 464 | 0.0082 | — | grade D; state LCB -0.0235; rp=0.607696; sp=0.588206 | fail |
| `CELL-95` | `ctx_mfi_threshold_vol_regime_1` | context | 4,468 | 491 | -0.0026 | — | grade D; state LCB -0.0326; rp=0.950025; sp=0.899050 | fail |
| `CELL-96` | `ctx_obv_cross_vol_regime_1` | context | 4,284 | 600 | -0.0020 | — | grade D; state LCB -0.0226; rp=0.680660; sp=0.630185 | fail |
| `CELL-97` | `ctx_macd_histogram_slope_flip_adx_regime_1` | context | 4,214 | 433 | -0.0058 | — | grade D; state LCB -0.0322; rp=0.908546; sp=0.874063 | fail |
| `CELL-98` | `ctx_ad_cross_rsi_zone_0` | context | 4,102 | 603 | -0.0035 | — | grade D; state LCB -0.0326; rp=0.932034; sp=0.939030 | fail |
| `CELL-99` | `ctx_macd_histogram_slope_flip_di_state_1` | context | 4,049 | 499 | 0.0011 | — | grade D; state LCB -0.0243; rp=0.644178; sp=0.689155 | fail |
| `CELL-100` | `ctx_momentum_slope_flip_context_code_2` | context | 4,035 | 630 | -0.0021 | — | grade D; state LCB -0.0341; rp=0.962519; sp=0.945027 | fail |

## 4. Development candidates

Three cells pass the cumulative 100-premise exploratory screen. All are `development_only`; no validation access is requested or opened by this report.

### 4.1 `CELL-15` — `rvol_fast` magnitude

Fast relative-volume ratio ranks forward `abs_return_atr` (high minus low half): effect **+0.1661 ATR**, 95% LCB **+0.1050**, cumulative 99.95% LCB **+0.0576**, ratio 1.0686, n 33,337, clusters 1,872, min effect 0.05, coverage 1.000. Per-bundle effects are positive: BTCUSDT 2018 +0.1300, 2019 +0.2420, 2020 +0.2007; EURUSD 2018 +0.1333, 2019 +0.0642; rank IC is positive in all five bundles. Evaluator verdict pass.

### 4.2 `CELL-52` — `bars_since_low` magnitude

Bars since the path-window low ranks forward `range_atr` (high minus low half): effect **+0.3491 ATR**, 95% LCB **+0.1618**, cumulative 99.95% LCB **+0.0166**, ratio 1.0703, n 33,317, clusters 1,872, min effect 0.1, coverage 0.9994. Per-bundle effects are positive: BTCUSDT 2018 +0.2723, 2019 +0.2299, 2020 +0.2342; EURUSD 2018 +0.5427, 2019 +0.8618; rank IC is positive in all five bundles. Evaluator verdict pass.

### 4.3 `CELL-57` — `signal.rvol_expansion` magnitude

The registered `signal.rvol_expansion` event precedes higher forward `range_atr` than non-event bars: effect **+0.2900 ATR**, 95% LCB **+0.1602**, cumulative 99.95% LCB **+0.0595**, ratio 1.0565, n 2,867, clusters 1,623, min effect 0.1, coverage 8.60%, random p 0.00049975 ≤ 0.0005. Per-bundle event-minus-non-event effects are positive: BTCUSDT 2018 +0.1513, 2019 +0.1706, 2020 +0.2169; EURUSD 2018 +0.7536, 2019 +0.7498. Evaluator verdict pass.

The three candidates are dense magnitude/event claims, not directional claims; their claims are pre-registered in the programme claims file and are not yet typed/registered in `docs/registry/validation.json`. They cannot become a baseline or open Strategy Research without human validation access and claim registration.

## 5. Verdict and route

All 100 premises have been evaluated. The cumulative screen leaves three development candidates (`CELL-15`, `CELL-52`, `CELL-57`) and retires the other 97, including the prior `CELL-10`. No validated prediction or model baseline exists; the strategy tier remains closed. The previous draft assessment `ASSESS-2026-12-15-01` was built before this 100-premise continuation and is superseded by the refreshed dossier `ASSESS-2026-12-15-02`. Human decisions remain: validation access for the candidates, claim typing/registration, or stop/no-edge.

## 6. Limitations

- Two instruments, five instrument-years, 1h only, one 20-bar horizon, zero cost; no execution or P&L.
- Reading magnitude claims have no random control; stability is reported by bundle effects and rank IC, not by a strategy fold.
- `CELL-57` event magnitude is conditioned on 2,867 event bars (8.6% coverage) and event-magnitude instrument rank IC is not meaningful for a direction-coded event value; stability uses per-bundle conditional differences.
- No independent Quant Validator record; the passes are sequential same-agent review.
- Local raw outputs are under `/home/zantgo/quant-rule-data/tmp/model-hundred-premise-2026-12-15/out/` and are not tracked; the tables above are the durable record.

## 7. Reproduction

```text
qr-governance improvement model-claim \
  --bundle BTCUSDT-2018=<bundle> --bundle BTCUSDT-2019=<bundle> \
  --bundle BTCUSDT-2020=<bundle> --bundle EURUSD-2018=<bundle> \
  --bundle EURUSD-2019=<bundle> --claim-id <claim-id> \
  --claims config/research/PROGRAM-2026-12-15-02/claims.json \
  --registry docs/registry/indicators.json \
  --partition model_dev --split-start 2018-01-01 --split-end 2020-12-31 \
  --timeframe 3600 --cost-bps 0 --seed 0 --primary-cells 100 \
  --random-draws 2000 --shuffle-draws 2000 --min-instruments 2 \
  --out <cell-out>
```

`CELL-15`, `CELL-52`, and `CELL-57` were rerun to a second output directory and `claim.json` was byte-identical for each. Local raw outputs are archived under the data root and are not tracked.
