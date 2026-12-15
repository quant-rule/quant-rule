# Model Hundred-Premise Exploratory Campaign — Continuation

- Date: 2026-12-15 (UTC)
- Program ID: `PROGRAM-2026-12-15-02`
- Status: Closed; `CELL-15` and `CELL-57` validated; model baseline `MODEL-2026-12-15-01` accepted; `CELL-52` retired
- Owner: human
- Approved by: human instruction, 2026-12-15 (UTC), to continue until 100 premises exist; exact 90 additional cells selected by the Quant Researcher before the first run
- Coordinator: agent operator (sequential Quant Researcher / Quant Validator passes)
- Contract: [research-mandate.md](../2026-11-04/research-mandate.md), [program-charter-template.md](../2026-11-04/program-charter-template.md)
- Boundary: [decision-layers.md](../../architecture/decision-layers.md)
- Continuation of: [`PROGRAM-2026-12-15-01`](model-ten-premise-campaign.md) (10 premises)
- Claim type: Behaviour Claim; model-tier exploratory campaign, no edge claim

## 1. Premise

The first ten-premise campaign produced one development candidate (`CELL-10`) whose
validation preflight was underpowered. The human instructed the programme to
continue until 100 distinct pre-registered premises have been evaluated. This
programme adds 90 new premises spanning previously untested model readings,
event magnitude, event direction, and state-gated context interactions on
`model_dev`. The cumulative 100-premise correction is Bonferroni over 100 cells.

## 2. Economic rationale

The 90 new cells test distinct measurements against one of four declared
mechanisms: (a) continuous readings rank forward absolute movement or realized
range; (b) a named event precedes wider range or larger movement than non-event
bars; (c) a named directional event continues in its own direction; or (d) a
registered state gate changes the directional effect of a target event. Every
cell is one claim and one output; no cell is retuned after its result.

## 3. Tier and frozen inputs

| Field | Value |
|---|---|
| Tier | `model` |
| Changed | model claim set under evaluation |
| Frozen | data, strategy, execution, portfolio, analytics |
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` |
| Partition | `model_dev` 2018-01-01..2020-12-31, 1h |
| Instruments | BTCUSDT 2018–2020; EURUSD 2018–2019 |
| Bundles | Five archived `campaign:<instrument>:<year>` bundles |
| Outcome | 20-bar forward window; direction barrier 1 ATR target / 1 ATR stop; reading outcomes per typed claim |
| Costs | 0 bps; model-tier information test only |
| Seed | 0; 2,000 random and 2,000 shuffle draws for direction/context |
| Validation | `model_validation` not opened by this program; no confirmation cell declared |

### 3.1 Prior records and diagnosis

| Field | Value |
|---|---|
| Prior programme | `PROGRAM-2026-12-15-01` closed `development_only`; `CELL-10` validation preflight underpowered |
| Prior diagnosis | [model-information-diagnosis-v2.md](../../reports/2026-12-14/model-information-diagnosis-v2.md) |
| Evidence advisory | evaluator remediation verified 2026-12-15; old typed pilot numeric results advised |
| Assessment dossier | `ASSESS-2026-12-15-01` awaiting expert diagnosis |

## 4. Cells

Exact claims are frozen in `config/research/PROGRAM-2026-12-15-02/claims.json`;
the manifest is `config/research/PROGRAM-2026-12-15-02/program.json`. Cell IDs
continue the global premise numbering from `CELL-11` to `CELL-100`.

| Cell | Claim | Type | Detail |
|---|---|---|---|
| `CELL-11` | `di_plus` | magnitude | `di_plus` → `abs_return_atr` min 0.05 |
| `CELL-12` | `di_minus` | magnitude | `di_minus` → `abs_return_atr` min 0.05 |
| `CELL-13` | `adx_slope` | magnitude | `adx_slope` → `abs_return_atr` min 0.05 |
| `CELL-14` | `vwap_slope` | magnitude | `vwap_slope` → `abs_return_atr` min 0.05 |
| `CELL-15` | `rvol_fast` | magnitude | `rvol_fast` → `abs_return_atr` min 0.05 |
| `CELL-16` | `rvol_slow` | magnitude | `rvol_slow` → `abs_return_atr` min 0.05 |
| `CELL-17` | `extended_rvol_ratio` | magnitude | `extended_rvol_ratio` → `abs_return_atr` min 0.05 |
| `CELL-18` | `volume_oscillator` | magnitude | `volume_oscillator` → `abs_return_atr` min 0.05 |
| `CELL-19` | `obv_slope` | magnitude | `obv_slope` → `abs_return_atr` min 0.05 |
| `CELL-20` | `cmf_slope` | magnitude | `cmf_slope` → `abs_return_atr` min 0.05 |
| `CELL-21` | `mfi` | magnitude | `mfi` → `abs_return_atr` min 0.05 |
| `CELL-22` | `atr_slope` | magnitude | `atr_slope` → `abs_return_atr` min 0.05 |
| `CELL-23` | `aroon_up` | magnitude | `aroon_up` → `abs_return_atr` min 0.05 |
| `CELL-24` | `aroon_down` | magnitude | `aroon_down` → `abs_return_atr` min 0.05 |
| `CELL-25` | `aroon_osc` | magnitude | `aroon_osc` → `abs_return_atr` min 0.05 |
| `CELL-26` | `roc` | magnitude | `roc` → `abs_return_atr` min 0.05 |
| `CELL-27` | `momentum_atr_slope` | magnitude | `momentum_atr_slope` → `abs_return_atr` min 0.05 |
| `CELL-28` | `upside_share` | magnitude | `upside_share` → `abs_return_atr` min 0.05 |
| `CELL-29` | `macd_signal` | magnitude | `macd_signal` → `abs_return_atr` min 0.05 |
| `CELL-30` | `macd_histogram` | magnitude | `macd_histogram` → `abs_return_atr` min 0.05 |
| `CELL-31` | `atr_ratio` | magnitude | `atr_ratio` → `range_atr` min 0.1 |
| `CELL-32` | `va_position` | magnitude | `va_position` → `range_atr` min 0.1 |
| `CELL-33` | `profile_skew` | magnitude | `profile_skew` → `range_atr` min 0.1 |
| `CELL-34` | `profile_concentration` | magnitude | `profile_concentration` → `range_atr` min 0.1 |
| `CELL-35` | `poc_migration` | magnitude | `poc_migration` → `range_atr` min 0.1 |
| `CELL-36` | `keltner_position` | magnitude | `keltner_position` → `range_atr` min 0.1 |
| `CELL-37` | `donchian_position` | magnitude | `donchian_position` → `range_atr` min 0.1 |
| `CELL-38` | `fib_position` | magnitude | `fib_position` → `range_atr` min 0.1 |
| `CELL-39` | `fib_nearest_ratio` | magnitude | `fib_nearest_ratio` → `range_atr` min 0.1 |
| `CELL-40` | `fib_nearest_atr` | magnitude | `fib_nearest_atr` → `range_atr` min 0.1 |
| `CELL-41` | `band_width_atr` | magnitude | `band_width_atr` → `range_atr` min 0.1 |
| `CELL-42` | `band_position` | magnitude | `band_position` → `range_atr` min 0.1 |
| `CELL-43` | `band_touches` | magnitude | `band_touches` → `range_atr` min 0.1 |
| `CELL-44` | `band_age` | magnitude | `band_age` → `range_atr` min 0.1 |
| `CELL-45` | `level_touches` | magnitude | `level_touches` → `range_atr` min 0.1 |
| `CELL-46` | `level_age` | magnitude | `level_age` → `range_atr` min 0.1 |
| `CELL-47` | `upper_wick_ratio` | magnitude | `upper_wick_ratio` → `range_atr` min 0.1 |
| `CELL-48` | `lower_wick_ratio` | magnitude | `lower_wick_ratio` → `range_atr` min 0.1 |
| `CELL-49` | `close_position` | magnitude | `close_position` → `range_atr` min 0.1 |
| `CELL-50` | `range_position` | magnitude | `range_position` → `range_atr` min 0.1 |
| `CELL-51` | `bars_since_high` | magnitude | `bars_since_high` → `range_atr` min 0.1 |
| `CELL-52` | `bars_since_low` | magnitude | `bars_since_low` → `range_atr` min 0.1 |
| `CELL-53` | `signal.mfi_threshold` | magnitude | event `signal.mfi_threshold` → `range_atr` min 0.1 |
| `CELL-54` | `signal.obv_cross` | magnitude | event `signal.obv_cross` → `range_atr` min 0.1 |
| `CELL-55` | `signal.ad_cross` | magnitude | event `signal.ad_cross` → `range_atr` min 0.1 |
| `CELL-56` | `signal.cmf_cross` | magnitude | event `signal.cmf_cross` → `range_atr` min 0.1 |
| `CELL-57` | `signal.rvol_expansion` | magnitude | event `signal.rvol_expansion` → `range_atr` min 0.1 |
| `CELL-58` | `signal.profile_va_breakout` | magnitude | event `signal.profile_va_breakout` → `range_atr` min 0.1 |
| `CELL-59` | `signal.vwap_reclaim` | magnitude | event `signal.vwap_reclaim` → `range_atr` min 0.1 |
| `CELL-60` | `signal.vwap_rejection` | magnitude | event `signal.vwap_rejection` → `range_atr` min 0.1 |
| `CELL-61` | `signal.rvol_ratio` | magnitude | event `signal.rvol_ratio` → `range_atr` min 0.1 |
| `CELL-62` | `divergence.cmf_regular_bearish` | magnitude | event `divergence.cmf_regular_bearish` → `range_atr` min 0.1 |
| `CELL-63` | `divergence.climax_bullish` | magnitude | event `divergence.climax_bullish` → `abs_return_atr` min 0.05 |
| `CELL-64` | `divergence.atr_bullish` | magnitude | event `divergence.atr_bullish` → `abs_return_atr` min 0.05 |
| `CELL-65` | `divergence.profile_poc_bullish` | magnitude | event `divergence.profile_poc_bullish` → `abs_return_atr` min 0.05 |
| `CELL-66` | `level.fib_test` | direction | event `level.fib_test` → `barrier_net` |
| `CELL-67` | `level.band_test` | direction | event `level.band_test` → `barrier_net` |
| `CELL-68` | `signal.momentum_slope_flip` | direction | event `signal.momentum_slope_flip` → `barrier_net` |
| `CELL-69` | `signal.macd_histogram_slope_flip` | direction | event `signal.macd_histogram_slope_flip` → `barrier_net` |
| `CELL-70` | `signal.rsi_threshold` | direction | event `signal.rsi_threshold` → `barrier_net` |
| `CELL-71` | `signal.momentum_threshold` | direction | event `signal.momentum_threshold` → `barrier_net` |
| `CELL-72` | `signal.macd_line_signal_cross` | direction | event `signal.macd_line_signal_cross` → `barrier_net` |
| `CELL-73` | `signal.macd_zero_cross` | direction | event `signal.macd_zero_cross` → `barrier_net` |
| `CELL-74` | `signal.di_cross` | direction | event `signal.di_cross` → `barrier_net` |
| `CELL-75` | `signal.rsi_zone_change` | direction | event `signal.rsi_zone_change` → `barrier_net` |
| `CELL-76` | `signal.trend_continuation` | direction | event `signal.trend_continuation` → `barrier_net` |
| `CELL-77` | `signal.ema_stack_change` | direction | event `signal.ema_stack_change` → `barrier_net` |
| `CELL-78` | `signal.lower_high_sequence` | direction | event `signal.lower_high_sequence` → `barrier_net` |
| `CELL-79` | `signal.lower_low_sequence` | direction | event `signal.lower_low_sequence` → `barrier_net` |
| `CELL-80` | `divergence.rvol_bullish` | direction | event `divergence.rvol_bullish` → `barrier_net` |
| `CELL-81` | `ctx_momentum_slope_flip_rsi_zone_0` | context | `rsi_zone`=[0] on `signal.momentum_slope_flip` |
| `CELL-82` | `ctx_momentum_slope_flip_vol_regime_1` | context | `vol_regime`=[1] on `signal.momentum_slope_flip` |
| `CELL-83` | `ctx_macd_histogram_slope_flip_rsi_zone_0` | context | `rsi_zone`=[0] on `signal.macd_histogram_slope_flip` |
| `CELL-84` | `ctx_macd_histogram_slope_flip_vol_regime_1` | context | `vol_regime`=[1] on `signal.macd_histogram_slope_flip` |
| `CELL-85` | `ctx_momentum_slope_flip_di_state_m1` | context | `di_state`=[-1] on `signal.momentum_slope_flip` |
| `CELL-86` | `ctx_rsi_threshold_vol_regime_1` | context | `vol_regime`=[1] on `signal.rsi_threshold` |
| `CELL-87` | `ctx_momentum_slope_flip_adx_regime_1` | context | `adx_regime`=[1] on `signal.momentum_slope_flip` |
| `CELL-88` | `ctx_obv_cross_rsi_zone_0` | context | `rsi_zone`=[0] on `signal.obv_cross` |
| `CELL-89` | `ctx_rsi_threshold_rsi_zone_0` | context | `rsi_zone`=[0] on `signal.rsi_threshold` |
| `CELL-90` | `ctx_momentum_slope_flip_adx_regime_0` | context | `adx_regime`=[0] on `signal.momentum_slope_flip` |
| `CELL-91` | `ctx_macd_histogram_slope_flip_di_state_m1` | context | `di_state`=[-1] on `signal.macd_histogram_slope_flip` |
| `CELL-92` | `ctx_mfi_threshold_rsi_zone_0` | context | `rsi_zone`=[0] on `signal.mfi_threshold` |
| `CELL-93` | `ctx_macd_histogram_slope_flip_adx_regime_0` | context | `adx_regime`=[0] on `signal.macd_histogram_slope_flip` |
| `CELL-94` | `ctx_momentum_slope_flip_di_state_1` | context | `di_state`=[1] on `signal.momentum_slope_flip` |
| `CELL-95` | `ctx_mfi_threshold_vol_regime_1` | context | `vol_regime`=[1] on `signal.mfi_threshold` |
| `CELL-96` | `ctx_obv_cross_vol_regime_1` | context | `vol_regime`=[1] on `signal.obv_cross` |
| `CELL-97` | `ctx_macd_histogram_slope_flip_adx_regime_1` | context | `adx_regime`=[1] on `signal.macd_histogram_slope_flip` |
| `CELL-98` | `ctx_ad_cross_rsi_zone_0` | context | `rsi_zone`=[0] on `signal.ad_cross` |
| `CELL-99` | `ctx_macd_histogram_slope_flip_di_state_1` | context | `di_state`=[1] on `signal.macd_histogram_slope_flip` |
| `CELL-100` | `ctx_momentum_slope_flip_context_code_2` | context | `context_code`=[2] on `signal.momentum_slope_flip` |

Rules: every cell is pre-registered before the first run; no cell changes after
its result; a failed cell is retired and not retried as a variant; all cells are
exploratory and receive no confirmatory credit.

## 5. Partitions and data budget

| Partition | Window | Use |
|---|---|---|
| `model_dev` | 2018-01-01..2020-12-31 | Exploration and screening |
| `model_validation` | 2021-01-01..2022-12-31 | Not opened |

## 6. Correction

| Field | Value |
|---|---|
| Method | `bonferroni` |
| Primary cells | 100 cumulative (`CELL-01`..`CELL-100`) |
| Family-wise alpha | 0.05 |
| Corrected alpha | 0.0005 |
| Notes | Direction/context pass `--primary-cells 100` (controls ≤ 0.0005). Reading magnitude cells require evaluator 95% LCB > 0 and a campaign-corrected 99.95% contrast LCB > 0 (z = 3.480756) from the reported contrast SE. Event magnitude also requires random p ≤ 0.0005 with 2,000 draws. |

## 7. Green criteria

| Criterion | Reading magnitude | Event magnitude | Direction/context |
|---|---|---|---|
| Sample | n ≥ 200, clusters ≥ 20 | n ≥ 200, clusters ≥ 20 | n ≥ 200, clusters ≥ 20 |
| Effect | effect ≥ `min_effect` | effect ≥ `min_effect` | evaluator grade A and declared threshold |
| Uncertainty | 95% LCB > 0 and 99.95% LCB > 0 | 95% LCB > 0 and 99.95% LCB > 0 | evaluator corrected LCB > 0 |
| Controls | n/a | random p ≤ 0.0005 | random p ≤ 0.0005 and shuffle p ≤ 0.0005 |
| Timing | n/a | n/a | back-lag rule passes |
| Replication | positive across both instruments and all folds | positive across both instruments and all folds | replication ≥ 2 distinct instruments, both positive; folds positive |
| Verdict | evaluator verdict pass | evaluator verdict pass | evaluator verdict pass |

A passing cell is a development candidate, not a baseline; validation access and
baseline acceptance remain human decisions.

## 8. Concurrency and ownership

| Field | Value |
|---|---|
| Max parallel cells | 3 evaluator processes |
| Worktree root | `/home/zantgo/Proyectos/quant-rule--model-ten-premise-assessment` |
| Cell ownership | one output directory per cell under local `data/research/tmp` |
| Shared read-only files | archived model bundles, registry, claims file |
| Shared write policy | none; every cell writes only its own output directory |

## 9. Stop rule

- Stop when all 90 additional cells are evaluated (100 cumulative premises).
- Stop earlier if a prerequisite, bundle, or evaluator is missing or the human stops it.
- No cell is retried with a different threshold, timeframe, filter, or instrument set.
- A stop does not open the strategy tier or accept a baseline.

## 10. Validation access

| Field | Value |
|---|---|
| Access | `one_shot`; approved by human instruction 2026-12-15 (`continue continue continue`) |
| Promoted cells | `CELL-15`, `CELL-52`, `CELL-57` |
| Prior partition use | `PROGRAM-2026-12-14-01` `CELL-03` and `PROGRAM-2026-12-15-01` `CELL-10` preflight used `model_validation` 2021–2022; disclosed reuse |
| Correction | three validation cells; Bonferroni alpha 0.05/3 = 0.01667; corrected LCB z = 2.394 |
| Result | `CELL-15` pass; `CELL-57` pass; `CELL-52` fail corrected LCB and retired; baseline `MODEL-2026-12-15-01` accepted by human 2026-12-15 |
| Further access | none; no variant retry |

## 11. Human approval

- Approved by: human instruction on 2026-12-15 (UTC) to continue until 100 premises exist
- Scope: 90 additional exploratory model-tier cells on `model_dev`, cumulative 100-cell correction, budget, selection rule, and stop rule
- Not authorized: validation access, strategy or portfolio run, baseline acceptance, model code/config change, or a different cell after a result

## 12. Closeout

| Field | Value |
|---|---|
| Verdict | `candidate`; 100 cumulative premises evaluated; validation `CELL-15` and `CELL-57` pass, `CELL-52` retired |
| Accepted baseline | `MODEL-2026-12-15-01` (human acceptance 2026-12-15, instruction `continue continue continue`); magnitude claim set `CELL-15` + `CELL-57` |
| Validated claims | `CELL-15` `rvol_fast` magnitude (validation effect +0.1862 ATR, corrected LCB +0.1010); `CELL-57` `signal.rvol_expansion` magnitude (validation effect +0.2760 ATR, corrected LCB +0.1396) |
| Retired | `CELL-52` fails validation corrected LCB; other 97 premises including `CELL-10` fail the cumulative screen |
| Validation | one-shot on `model_validation` 2021–2022; three-cell Bonferroni alpha 0.01667; `MODEL-2026-12-15-01` accepted by human instruction 2026-12-15 (`continue continue continue`) |
| Evidence | [`model-hundred-premise-campaign.md`](../../reports/2026-12-15/model-hundred-premise-campaign.md), [`model-hundred-premise-validation.md`](../../reports/2026-12-15/model-hundred-premise-validation.md), [`model-baseline-acceptance.md`](../../reports/2026-12-15/model-baseline-acceptance.md) |
| Strategy tier | Open for Strategy Research with a human-owned hypothesis; no strategy baseline or run |

The two validated magnitude claims are now accepted as model baseline
`MODEL-2026-12-15-01` and registered in the validation contract. Strategy
Research still requires a human-owned strategy hypothesis, feasibility
preflight, and pre-registration; no strategy run is submitted. The assessments
`ASSESS-2026-12-15-01` and `ASSESS-2026-12-15-02` are superseded by
`ASSESS-2026-12-15-03`.
