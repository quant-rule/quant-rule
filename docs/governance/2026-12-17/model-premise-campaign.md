# Model Premise Campaign — Approved Research-Specification Inventory

- Date: 2026-12-17 (UTC)
- Program ID: `PROGRAM-2026-12-17-01`
- Status: Closed research-specification inventory; the trend wave and remaining 14 waves were evaluated once on `model_dev` under frozen protocols (147 remaining-wave registered claims mechanically observed: 0 pass, 138 fail, 5 insufficient, 4 stop; the separate trend wave has 14 registered claims also retired/failed) and all 150 premises have final dispositions: 113 development-resolved and 37 human-approved retired outcomes without new evidence (21 pre-outcome, 12 claim-mismatch/overlap, 4 evaluator stop); strategy research formally closed `no_eligible_baseline/no_edge`; Phase 7 decision remains on frozen `price-core` with no migration/release; **no confirmation or validation partition was authorized**
- Owner: human
- Approval: Human, 2026-12-17 (UTC), instruction `aproved proceed with everyhthing do not stop until no action remains`
- Claim type: ADR (Architecture Decision) / research-specification inventory
- Contracts: [`model-portfolio.md`](../../architecture/model-portfolio.md), [`multi-model-contracts.md`](../../model/2026-12-17/multi-model-contracts.md), [`model-portfolio.md`](../../config/2026-12-17/model-portfolio.md)
- Predecessor evidence boundary: `PROGRAM-2026-12-15-02` (100-premise campaign) and `PROGRAM-2026-12-16-01` (RVOL characterization); retired claims are not silently re-registered as variants
- Screening: [`model-premise-screening.md`](../../reports/2026-12-17/model-premise-screening.md) — 3 overlaps replaced; all other 147 premises clear
- Target outcome: save run evidence for an Expert Assessment dossier after all executable waves are completed

## 1. Purpose and boundary

This record freezes the **150-premise research-specification inventory** (10
premises for each of the 15 candidate domain models) approved by the human.
It is a premise inventory, not an executable charter yet: exact cell configs,
claim definitions, correction execution, data cohort, and evaluator wiring must
be frozen wave by wave before any outcome is read. No outcome, claim
acceptance, baseline, confirmation-data access, or production migration is
claimed by this record.

All 15 domain artifacts are executable: fourteen single-series (`trend`,
`momentum`, `volatility`, `risk`, `volume`, `participation`, `flow`,
`liquidity`, `price-action`, `structure`, `progression`, `path`, `session`,
`calendar`) and `cross-asset` over a point-in-time panel run. The NEW
indicators/events named
by the inventory are implemented and registered in wave two: `supertrend`,
`ichimoku`, `bollinger_bands` MAD envelope, `chaikin_volatility`, `stochastic`,
`cci`, `tsi`, `historical_extreme_range_ratio`, `adverse_close_streak`,
`anchored_vwap`, `rvol_time_of_day`, `high_activity_limited_progress`,
`force_index`, `chaikin_oscillator`, `close_location_volume_pressure`,
`price_impact_proxy`, `volume_per_range`, `confirmed_pivot_rejection`,
`chart_pattern`, `equal_highs_lows`, `measured_move_targets`, `run_length`,
`pullback_depth`, `bar_overlap_ratio`, `range_compression_ratio`,
`choppiness_index`, `relative_strength_slope`, `leadership_rotation`,
`cross_asset_spread`, `time_of_day_baseline`, `session_opening_gap`,
`session_overlap`, `opening_range_extension`, and
`calendar_seasonality_baseline`. Amendment 1 replaces the three exact
retired overlaps (`TR-08`/`CELL-02`, `SE-02`/`CELL-09`, `ST-03`/legacy
`CLM-0084`); failed hypotheses are never retried as variants. Amendment 2
updates PA-01, PA-02, PA-03, and PA-08 to the canonical observation/resolution
events; "absorption" remains a labelled hypothesis only.

## 2. Common defaults for charter drafting

- Partition: `model_dev` 2018-01-01..2020-12-31 (exploration only; validation
  and confirmation partitions stay closed until separate one-shot approval).
- Timeframe: `1h`; horizon: 20 forward bars; costs: 0 bps for model
  information tests; seed: recorded deterministic seed per protocol.
- Cohort and bundle identity: frozen in each wave protocol before outcomes;
  current `trend`/`volatility` vertical slice uses existing canonical OHLCV
  inputs only.
- Campaign correction (version 4 reconciliation): hierarchical FWER Bonferroni
  over the full recorded search ledger of 887 opportunities — per-model family
  alpha `0.05/15 = 0.003333...` and applied per-premise/full-search alpha
  `0.05/887 = 0.000056369785794813985`. Historical protocol evaluations used
  the original 150-cell alpha `0.05/150 = 0.000333...`; versions 2 and 3
  recorded smaller envelopes before the final search-space resolution. No
  development pass existed, so the stricter correction cannot create one.
  Exploratory cells receive no confirmatory credit.
- Data budget: `model_dev` cohort BTCUSDT 2018–2020 and EURUSD 2018–2019 at
  1h (five instrument-years); validation and confirmation remain closed.
- Iteration cap and stop rule: one evaluator pass per cell; no retune or
  variant after a result. Stop before outcomes if an indicator, event, domain
  artifact, evaluator metric, or claim/config field is missing; record the
  blocker or underpowered/pending stop, never a pass.
- Claim shorthand: **D** direction/`barrier_net`; **M** magnitude/`abs_return_atr`
  or `range_atr`; **R** risk/`downside_atr`, `drawdown_atr`, or `tail_loss_atr`;
  **C** context/`lift_delta` or `interaction_delta` on the named target; **S**
  structure/`path_reaction`.
- `Existing` = current registry indicator/event; `NEW` = originally approved-
  backlog indicator/event; wave-two entries are now registered and marked as
  implemented in the claim inventory. All context claims remain filter-only;
  diagnostic readings never enter a strategy decision.

## 3. Premise inventory

### 3.1 `trend` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| TR-01 | `ema_stack` sign predicts `barrier_net` in the same direction. | D / barrier_net | Existing |
| TR-02 | `signal.ema_pair_cross` raises forward `abs_return_atr` versus matched non-event bars. | M / abs_return | Existing |
| TR-03 | `signal.macd_line_signal_cross` raises forward `range_atr` versus non-event bars. | M / range | Existing |
| TR-04 | `signal.macd_zero_cross` with `macd_state` aligned improves continuation lift. | C / lift_delta on `macd_zero_cross` | Existing |
| TR-05 | `adx_regime=1` and `adx_slope>0` increases `signal.di_cross` directional lift. | C / lift_delta on `di_cross` | Existing |
| TR-06 | Agreement of `ema_stack` and `di_state` increases `signal.trend_continuation` directional lift over disagreement. | C / lift_delta on `trend_continuation` | Existing |
| TR-07 | `signal.di_cross` raises forward `range_atr` versus non-event bars. | M / range | Existing |
| TR-08 | `adx_regime=1` increases `signal.ema_stack_change` directional continuation lift relative to `adx_regime=0`. | C / lift_delta on `ema_stack_change` | Existing (replacement for retired `CELL-02` overlap) |
| TR-09 | A `supertrend` flip predicts `barrier_net` in the flip direction. | D / barrier_net | NEW `supertrend` |
| TR-10 | An `ichimoku` cloud break predicts `barrier_net` in the break direction. | D / barrier_net | NEW `ichimoku` |

### 3.2 `momentum` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| MO-01 | `divergence.rsi_regular_bullish` predicts positive `barrier_net`. | D / barrier_net | Existing |
| MO-02 | `divergence.rsi_hidden_bullish` predicts positive continuation `barrier_net`. | D / barrier_net | Existing |
| MO-03 | `divergence.rsi_regular_bearish` predicts negative `barrier_net`. | D / barrier_net | Existing |
| MO-04 | `divergence.rsi_hidden_bearish` predicts negative continuation `barrier_net`. | D / barrier_net | Existing |
| MO-05 | `signal.rsi_zone_change` into an extreme zone raises forward `range_atr` versus non-event bars. | M / range | Existing |
| MO-06 | `signal.momentum_zero_cross` raises forward `abs_return_atr` versus non-event bars. | M / abs_return | Existing |
| MO-07 | `momentum_atr` sign agreement with `momentum_atr_slope` increases the `signal.momentum_threshold` effect. | C / interaction_delta on `momentum_threshold` | Existing |
| MO-08 | Extreme `rsi_zone` reverses `signal.momentum_zero_cross` continuation lift relative to neutral. | C / lift_delta on `momentum_zero_cross` | Existing |
| MO-09 | A `stochastic` %K/%D cross predicts `barrier_net` in the cross direction. | D / barrier_net | NEW `stochastic` |
| MO-10 | A `tsi` cross confirming a `cci` threshold cross raises forward `range_atr` versus unconfirmed `cci`. | C / interaction_delta on `cci` event | NEW `tsi`, `cci` |

### 3.3 `volatility` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| VO-01 | `signal.atr_compression` lowers forward `range_atr` versus matched non-event bars. | M / range | Existing |
| VO-02 | `signal.atr_expansion` raises forward `range_atr` versus matched non-event bars. | M / range | Existing |
| VO-03 | `signal.atr_regime` transitions raise forward `abs_return_atr` versus non-event bars. | M / abs_return | Existing |
| VO-04 | `signal.range_expansion` raises forward `range_atr` versus non-event bars. | M / range | Existing |
| VO-05 | `signal.range_contraction` lowers forward `range_atr` versus non-event bars. | M / range | Existing |
| VO-06 | `signal.compression_breakout` raises forward `range_atr` versus matched coiling non-breakout baseline. | M / range | Existing |
| VO-07 | `vol_regime` expansion increases the forward `range_atr` effect of `signal.momentum_threshold`. | C / interaction_delta on `momentum_threshold` | Existing |
| VO-08 | `context_code=1` expanding ranks higher forward `abs_return_atr` than coiling context codes. | M / abs_return | Existing |
| VO-09 | Low `bollinger_bands` bandwidth followed by a close outside the band raises forward `range_atr` versus inside close. | M / range | NEW `bollinger_bands` (ADR required) |
| VO-10 | High `chaikin_volatility` half ranks higher forward `abs_return_atr` than low half. | M / abs_return | NEW `chaikin_volatility` |

### 3.4 `risk` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| RI-01 | High `downside_risk` half predicts higher forward `downside_atr`. | R / downside_atr | Existing |
| RI-02 | High `downside_risk` half predicts higher forward `drawdown_atr`. | R / drawdown_atr | Existing |
| RI-03 | `risk_regime=3` predicts higher forward `tail_loss_atr` than lower regimes. | R / tail_loss_atr | Existing |
| RI-04 | `risk_regime=1` predicts lower forward `tail_loss_atr` than higher regimes. | R / tail_loss_atr | Existing |
| RI-05 | `signal.risk_expansion` predicts higher forward `downside_atr` than non-event bars. | R / downside_atr | Existing |
| RI-06 | `signal.risk_contraction` predicts lower forward `drawdown_atr` than non-event bars. | R / drawdown_atr | Existing |
| RI-07 | `signal.drawdown_threshold` predicts higher forward `drawdown_atr` than non-event bars. | R / drawdown_atr | Existing |
| RI-08 | `signal.drawdown_recovery` predicts lower forward `tail_loss_atr` than non-event bars. | R / tail_loss_atr | Existing |
| RI-09 | High `atr` half predicts higher forward `downside_atr` than low half. | R / downside_atr | Existing |
| RI-10 | High `historical_extreme_range_ratio` predicts higher forward `tail_loss_atr` than low half. | R / tail_loss_atr | NEW `historical_extreme_range_ratio` |

### 3.5 `volume` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| VL-01 | `signal.vwap_reclaim` predicts positive `barrier_net`. | D / barrier_net | Existing |
| VL-02 | `signal.vwap_rejection` predicts negative `barrier_net` in the rejection direction. | D / barrier_net | Existing |
| VL-03 | `signal.profile_va_breakout` predicts continuation `barrier_net`. | D / barrier_net | Existing |
| VL-04 | `signal.profile_poc_cross` predicts continuation `barrier_net`. | D / barrier_net | Existing |
| VL-05 | `level.vwap_test` is followed by stronger path reaction than a matched non-test baseline. | S / path_reaction | Existing |
| VL-06 | `level.profile_poc_test` is followed by stronger path reaction than a matched non-test baseline. | S / path_reaction | Existing |
| VL-07 | `divergence.vwap_regular_bullish` predicts positive reversal `barrier_net`. | D / barrier_net | Existing |
| VL-08 | `divergence.profile_poc_bullish` predicts positive reversal `barrier_net`. | D / barrier_net | Existing |
| VL-09 | `signal.profile_poc_cross` outside the value area has higher continuation lift than inside. | C / lift_delta on `profile_poc_cross` | Existing |
| VL-10 | An `anchored_vwap` reclaim at a confirmed swing anchor produces larger positive `barrier_net` than a session-VWAP reclaim alone. | D / barrier_net | NEW `anchored_vwap` |

### 3.6 `participation` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| PA-01 | `signal.high_activity_resolution_break` predicts directional continuation `barrier_net`. | D / barrier_net | Implemented `high_activity_limited_progress` (canonical observation/resolution; absorption is a labelled hypothesis) |
| PA-02 | `signal.high_activity_resolution_rejection` predicts reversal `barrier_net`. | D / barrier_net | Implemented `high_activity_limited_progress` |
| PA-03 | `level.high_activity_limited_progress_test` produces stronger path reaction than a matched non-event baseline. | S / path_reaction | Implemented `high_activity_limited_progress` |
| PA-04 | `signal.climax_reversal` predicts directional reversal `barrier_net`. | D / barrier_net | Existing |
| PA-05 | `signal.climax_continuation` predicts directional continuation `barrier_net`. | D / barrier_net | Existing |
| PA-06 | `signal.volume_oscillator_cross` raises forward `range_atr` versus non-event bars. | M / range | Existing |
| PA-07 | `rvol_regime=1` increases `signal.climax_continuation` directional lift. | C / lift_delta on `climax_continuation` | Existing |
| PA-08 | `signal.high_activity_limited_progress` has a larger forward `range_atr` effect under high `rvol_regime` than low regime. | C / interaction_delta on `high_activity_limited_progress` | Implemented `high_activity_limited_progress` |
| PA-09 | `divergence.climax_bullish` predicts positive reversal `barrier_net`. | D / barrier_net | Existing |
| PA-10 | High `rvol_time_of_day` ranks higher forward `range_atr` than low half. | M / range | NEW `rvol_time_of_day` |

### 3.7 `flow` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| FL-01 | `signal.obv_cross` predicts `barrier_net` in the cross direction. | D / barrier_net | Existing |
| FL-02 | `signal.cmf_cross` predicts `barrier_net` in the cross direction. | D / barrier_net | Existing |
| FL-03 | `signal.ad_cross` predicts `barrier_net` in the cross direction. | D / barrier_net | Existing |
| FL-04 | `signal.mfi_threshold` predicts `barrier_net` in the threshold-cross direction. | D / barrier_net | Existing |
| FL-05 | `divergence.obv_regular_bullish` predicts positive reversal `barrier_net`. | D / barrier_net | Existing |
| FL-06 | `divergence.obv_hidden_bullish` predicts positive continuation `barrier_net`. | D / barrier_net | Existing |
| FL-07 | `divergence.cmf_regular_bearish` predicts negative reversal `barrier_net`. | D / barrier_net | Existing |
| FL-08 | `divergence.mfi_regular_bullish` predicts positive reversal `barrier_net`. | D / barrier_net | Existing |
| FL-09 | Same-sign `cmf_slope` increases `signal.obv_cross` directional lift relative to disagreement. | C / lift_delta on `obv_cross` | Existing |
| FL-10 | Agreement of `force_index` cross and `chaikin_oscillator` sign raises forward `abs_return_atr` versus disagreement. | C / interaction_delta on `force_index` | NEW `force_index`, `chaikin_oscillator` |

### 3.8 `liquidity` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| LQ-01 | High `close_location_volume_pressure` half predicts positive `barrier_net`. | D / barrier_net | NEW `close_location_volume_pressure` |
| LQ-02 | High `close_location_volume_pressure` half ranks higher forward `range_atr` than low half. | M / range | NEW `close_location_volume_pressure` |
| LQ-03 | High `price_impact_proxy` half ranks higher forward `range_atr` than low half. | M / range | NEW `price_impact_proxy` (formula contract pending) |
| LQ-04 | High `price_impact_proxy` increases the `signal.momentum_threshold` forward `range_atr` effect. | C / interaction_delta on `momentum_threshold` | NEW `price_impact_proxy` |
| LQ-05 | Low `volume_per_range` half ranks higher forward `abs_return_atr` than high half. | M / abs_return | NEW `volume_per_range` |
| LQ-06 | `confirmed_pivot_rejection_high` predicts bearish reversal `barrier_net`. | D / barrier_net | NEW `confirmed_pivot_rejection` |
| LQ-07 | `confirmed_pivot_rejection_low` predicts bullish reversal `barrier_net`. | D / barrier_net | NEW `confirmed_pivot_rejection` |
| LQ-08 | A rejection event aligned against `close_location_volume_pressure` has higher reversal lift than an aligned event. | C / lift_delta on rejection event | NEW `confirmed_pivot_rejection`, `close_location_volume_pressure` |
| LQ-09 | High `volume_per_range` raises the forward `range_atr` of a confirmed-pivot rejection relative to low. | C / interaction_delta on rejection event | NEW `volume_per_range`, `confirmed_pivot_rejection` |
| LQ-10 | High `price_impact_proxy` with low `volume_per_range` increases directional continuation after a confirmed-pivot rejection. | C / interaction_delta on rejection event | NEW `price_impact_proxy`, `volume_per_range` |

These are OHLCV proxies only: not order-book liquidity, actual order-flow imbalance, or executed stop-triggered sweeps.

### 3.9 `price-action` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| PR-01 | `signal.candle_momentum` predicts continuation `barrier_net`. | D / barrier_net | Existing |
| PR-02 | `signal.candle_rejection` predicts reversal `barrier_net`. | D / barrier_net | Existing |
| PR-03 | `signal.candle_marubozu` predicts continuation `barrier_net`. | D / barrier_net | Existing |
| PR-04 | `signal.candle_doji` raises forward `range_atr` versus non-event bars. | M / range | Existing |
| PR-05 | `signal.pattern_engulfing` predicts continuation `barrier_net` in its event direction. | D / barrier_net | Existing |
| PR-06 | `signal.pattern_hammer` predicts bullish reversal `barrier_net`. | D / barrier_net | Existing |
| PR-07 | `signal.pattern_star` predicts bearish reversal `barrier_net`. | D / barrier_net | Existing |
| PR-08 | `signal.pattern_three_soldiers` predicts bullish continuation `barrier_net`. | D / barrier_net | Existing |
| PR-09 | `signal.pattern_three_crows` predicts bearish continuation `barrier_net`. | D / barrier_net | Existing |
| PR-10 | A confirmed double-top or head-and-shoulders neckline break predicts bearish `barrier_net`. | D / barrier_net | NEW `chart_pattern` |

### 3.10 `structure` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| ST-01 | `level.test` produces stronger path reaction than a matched non-test baseline. | S / path_reaction | Existing |
| ST-02 | `level.cross` produces continuation path reaction in the cross direction. | S / path_reaction | Existing |
| ST-03 | `level.donchian_test` is followed by stronger path reaction than a matched non-test baseline. | S / path_reaction | Existing (replacement for retired legacy `level.break` overlap) |
| ST-04 | `level.strength_test` produces stronger path reaction than a single-touch level. | S / path_reaction | Existing |
| ST-05 | `level.bos` produces continuation path reaction in the structure direction. | S / path_reaction | Existing |
| ST-06 | `level.choch` produces reversal path reaction against the prior structure. | S / path_reaction | Existing |
| ST-07 | `signal.donchian_breakout` raises forward `range_atr` versus non-event bars. | M / range | Existing |
| ST-08 | `signal.donchian_position` agreement with `signal.donchian_breakout` improves its forward `range_atr` effect. | C / interaction_delta on `donchian_breakout` | Existing |
| ST-09 | Agreement of `swing_structure` state with `aroon_osc` sign increases `signal.trend_continuation` directional lift. | C / lift_delta on `trend_continuation` | Existing |
| ST-10 | A confirmed `equal_highs_lows` cluster test produces a stronger path reaction than a single-pivot test. | S / path_reaction | NEW `equal_highs_lows` |

### 3.11 `progression` — 10 premises

| # | Premise | Type / target | Source |
|---:|---|---|---|
| PG-01 | High `progress` half ranks higher forward `range_atr` than low half. | M / range | Existing |
| PG-02 | Later `progression_stage_code` stages have lower forward `abs_return_atr` than earlier stages. | M / abs_return | Existing |
| PG-03 | `leg_direction` aligned with `ema_stack` increases `signal.trend_continuation` directional lift. | C / lift_delta on `trend_continuation` | Existing |
| PG-04 | `progress > 1.0` reverses the `signal.momentum_threshold` continuation lift relative to `progress <= 1.0`. | C / interaction_delta on `momentum_threshold` | Existing |
| PG-05 | Active progression lifecycle raises the `signal.range_expansion` forward `range_atr` effect relative to invalidated leg. | C / interaction_delta on `range_expansion` | Existing |
| PG-06 | `measured_move_targets` target-hit state lowers forward `range_atr` relative to pending target. | M / range | NEW `measured_move_targets` |
| PG-07 | `measured_move_targets` hit before invalidation increases `signal.ema_pair_cross` direction lift. | C / lift_delta on `ema_pair_cross` | NEW `measured_move_targets` |
| PG-08 | Positive one-bar `progress` change ranks higher forward `abs_return_atr` than negative change. | M / abs_return | Existing |
| PG-09 | `leg_direction` agreement with `macd_state` increases `signal.macd_zero_cross` continuation lift. | C / lift_delta on `macd_zero_cross` | Existing |
| PG-10 | `measured_move_targets` extension-level test produces stronger path reaction than a non-extension level. | S / path_reaction | NEW `measured_move_targets` |

### 3.12 `path` — 10 premises

`path_efficiency` and `direction_changes` remain diagnostic and are not used as strategy inputs.

| # | Premise | Type / target | Source |
|---:|---|---|---|
| PT-01 | Fresh `bars_since_high` increases bearish `signal.momentum_zero_cross` continuation lift. | C / lift_delta on `momentum_zero_cross` | Existing |
| PT-02 | Fresh `bars_since_low` increases bullish `signal.momentum_zero_cross` continuation lift. | C / lift_delta on `momentum_zero_cross` | Existing |
| PT-03 | A stale high extreme with `range_position` near high increases bearish reversal lift relative to fresh extremes. | C / interaction_delta on `momentum_zero_cross` | Existing |
| PT-04 | A stale low extreme with `range_position` near low increases bullish reversal lift relative to fresh extremes. | C / interaction_delta on `momentum_zero_cross` | Existing |
| PT-05 | Long `run_length` increases `signal.momentum_threshold` directional continuation lift. | C / lift_delta on `momentum_threshold` | NEW `run_length` |
| PT-06 | Shallow `pullback_depth` increases `signal.trend_continuation` directional lift relative to deep pullbacks. | C / lift_delta on `trend_continuation` | NEW `pullback_depth` |
| PT-07 | High `bar_overlap_ratio` reduces `signal.trend_continuation` directional lift relative to low overlap. | C / lift_delta on `trend_continuation` | NEW `bar_overlap_ratio` |
| PT-08 | Low `range_compression_ratio` increases the `signal.range_expansion` forward `range_atr` effect. | C / interaction_delta on `range_expansion` | NEW `range_compression_ratio` |
| PT-09 | Low `bar_overlap_ratio` combined with long `run_length` increases `signal.ema_pair_cross` directional lift. | C / lift_delta on `ema_pair_cross` | NEW `bar_overlap_ratio`, `run_length` |
| PT-10 | High `choppiness_index` reduces `signal.momentum_zero_cross` continuation lift. | C / lift_delta on `momentum_zero_cross` | NEW `choppiness_index` (ADR required for log) |

### 3.13 `cross-asset` — 10 premises

All premises require coupling panel readings/events into the domain model and
point-in-time panel alignment; `co_movement`/`dispersion` require the
source-level statistical-equivalence audit.

| # | Premise | Type / target | Source |
|---:|---|---|---|
| CA-01 | Positive `signal.relative_strength_cross` predicts positive `barrier_net`. | D / barrier_net | Existing panel; promotion required |
| CA-02 | Positive `signal.lead_lag_cross` predicts positive `barrier_net`. | D / barrier_net | Existing panel; promotion required |
| CA-03 | High `breadth` half ranks higher forward `range_atr` than low half. | M / range | Existing panel; promotion required |
| CA-04 | High `co_movement` reduces `signal.trend_continuation` directional lift relative to low. | C / lift_delta on `trend_continuation` | Existing panel; promotion required |
| CA-05 | High `dispersion` ranks higher forward `range_atr` than low dispersion. | M / range | Existing panel; promotion required |
| CA-06 | Positive `relative_strength_slope` predicts positive `barrier_net`. | D / barrier_net | NEW `relative_strength_slope` |
| CA-07 | Active `leadership_rotation` predicts reversal `barrier_net` in the rotated instrument. | D / barrier_net | NEW `leadership_rotation` |
| CA-08 | Extreme `cross_asset_spread` increases reversal lift of `signal.ema_pair_cross` relative to moderate spread. | C / interaction_delta on `ema_pair_cross` | NEW `cross_asset_spread` |
| CA-09 | `signal.relative_strength_cross` aligned with `signal.breadth_cross` has higher directional lift than disagreement. | C / lift_delta on `relative_strength_cross` | Existing panel; promotion required |
| CA-10 | Positive `lead_lag` increases the `signal.momentum_threshold` forward `range_atr` effect. | C / interaction_delta on `momentum_threshold` | Existing panel; promotion required |

### 3.14 `session` — 10 premises

Only London opening-range breakout/fade are coupled currently; other session
events remain spec-only diagnostics and require promotion.

| # | Premise | Type / target | Source |
|---:|---|---|---|
| SE-01 | `signal.opening_range_breakout` predicts continuation `barrier_net`. | D / barrier_net | Existing |
| SE-02 | `signal.opening_range_breakout` raises forward `range_atr` versus matched non-event bars. | M / range | Existing (replacement for retired `CELL-09` overlap) |
| SE-03 | High `opening_range_atr` increases `signal.opening_range_breakout` directional lift. | C / lift_delta on `opening_range_breakout` | Existing |
| SE-04 | High `session_range_atr` increases the `signal.opening_range_breakout` forward `range_atr` effect. | C / interaction_delta on `opening_range_breakout` | Existing |
| SE-05 | Overnight return aligned with opening-range breakout direction increases continuation lift. | C / lift_delta on `opening_range_breakout` | Existing |
| SE-06 | Overnight/intraday return disagreement increases `signal.opening_range_fade` reversal lift. | C / lift_delta on `opening_range_fade` | Existing |
| SE-07 | High `time_of_day_baseline` range increases `signal.opening_range_breakout` forward `range_atr`. | C / interaction_delta on `opening_range_breakout` | NEW `time_of_day_baseline` |
| SE-08 | `session_opening_gap` aligned with opening-range breakout direction predicts higher `barrier_net` than opposed gap. | D / barrier_net | NEW `session_opening_gap` |
| SE-09 | High `session_overlap` changes `signal.opening_range_fade` reversal lift relative to low overlap. | C / lift_delta on `opening_range_fade` | NEW `session_overlap` |
| SE-10 | `opening_range_extension` beyond the range raises continuation `barrier_net` versus unextended breakout. | D / barrier_net | NEW `opening_range_extension` |

### 3.15 `calendar` — 10 premises

All calendar claims are context-only and never select a side; `calendar_bucket`
needs context-role promotion.

| # | Premise | Type / target | Source |
|---:|---|---|---|
| CL-01 | `calendar_bucket` Monday differs from other weekdays in `signal.ema_pair_cross` directional lift. | C / lift_delta on `ema_pair_cross` | Existing `calendar_bucket`; promotion needed |
| CL-02 | `calendar_bucket` January differs from other months in `signal.momentum_zero_cross` directional lift. | C / lift_delta on `momentum_zero_cross` | Existing `calendar_bucket`; promotion needed |
| CL-03 | High `calendar_seasonality_baseline` weekday range increases the `signal.range_expansion` forward `range_atr` effect. | C / interaction_delta on `range_expansion` | NEW `calendar_seasonality_baseline` |
| CL-04 | Low `calendar_seasonality_baseline` weekday range changes the `signal.atr_compression` forward `range_atr` effect. | C / interaction_delta on `atr_compression` | NEW `calendar_seasonality_baseline` |
| CL-05 | High `calendar_seasonality_baseline` month range increases `signal.opening_range_breakout` directional lift. | C / lift_delta on `opening_range_breakout` | NEW `calendar_seasonality_baseline` |
| CL-06 | Month-turn `calendar_seasonality_baseline` changes the `signal.rvol_expansion` forward `range_atr` effect. | C / interaction_delta on `rvol_expansion` | NEW `calendar_seasonality_baseline` |
| CL-07 | Quarter-end versus mid-quarter changes `signal.high_activity_resolution_break` continuation lift. | C / lift_delta on `high_activity_resolution_break` | NEW `calendar_seasonality_baseline` (legacy `absorption_break` alias renamed; pre-outcome blocker) |
| CL-08 | Weekday `calendar_bucket` changes `signal.climax_reversal` reversal lift. | C / lift_delta on `climax_reversal` | Existing `calendar_bucket`; promotion needed |
| CL-09 | High-volatility month `calendar_seasonality_baseline` changes `signal.rsi_threshold` directional lift. | C / lift_delta on `rsi_threshold` | NEW `calendar_seasonality_baseline` |
| CL-10 | Weekday `calendar_seasonality_baseline` changes `signal.vwap_reclaim` continuation lift. | C / lift_delta on `vwap_reclaim` | NEW `calendar_seasonality_baseline` |

## 4. Readiness gates before execution

1. **Deduplicate against retired evidence.** Complete: the screening record
   compares all 150 premises with the 10-premise, 100-premise, RVOL, legacy
   validation, baseline, and invalidation records; the 3 exact overlaps are
   replaced in amendment 1, and no retired cell is re-registered as a variant.
2. **Model and indicator implementation.** Implement only the domain artifacts
   and `NEW` indicators required by an approved wave; each follows Model Change
   with registry, tests, claims, and verification evidence. `price-core`
   remains frozen.
3. **Wave protocol and claims.** Freeze exact cell configs, claim definitions,
   cohort, horizon, correction, budget, stop rule, and source identity in
   `config/research/PROGRAM-2026-12-17-01/` before any outcome is read.
4. **Data and evaluator checks.** Confirm immutable data versions, continuity,
   causality, determinism, and evaluator support. No confirmation/validation
   partition is opened without separate one-shot approval.
5. **Evidence capture for assessment.** Each executed wave writes its complete
   results — including failures, underpowered stops, retired premises, and
   limitations — under `docs/reports/<date>/` and the program research output;
   after all executable waves, freeze the snapshot and assemble the Expert
   Assessment dossier in Markdown and PDF.

## 5. Current execution status

**Closed for development on `model_dev`; all 150 premises have final dispositions; confirmation stays closed.**
Trend and the remaining 14 waves were frozen and evaluated once on `model_dev`
under their protocols. Across the remaining waves 147 primary/support claims
were mechanically observed: 0 development pass, 138 fail, 5 insufficient, 4
evaluator stop. Post-review closure records 103 remaining premises resolved for
development (113 with trend) and 37 human-approved retired outcomes without new
evidence (21 pre-outcome, 12 claim-mismatch/overlap, 4 evaluator stop). No
claim was accepted and no model baseline changed; strategy research is formally
closed as `no_eligible_baseline/no_edge`. Phase 7 decision: remain on frozen
`model:price-core@2026-12-13` / `MODEL-2026-12-15-01`, with no production
migration or release. Evidence:
`docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md` and
`docs/reports/2026-12-18/strategy-research-closure.md`.


## Amendment 3 — 2026-12-19 full-search correction and charter completion

Programme version 3 (migration `0041_programme_search_space_v3`) recorded the
historical search ledger alpha `0.05/884 = 0.00005656108597285068` across
all 15 protocols, `claims.json`, and the result summary. The 21 pre-outcome
blocker cells now carry concrete null hypotheses, target variables, and
declared directions; their retired dispositions are preserved. Raw claim
results and evaluation manifests are committed under
`docs/reports/2026-12-18/model-premise-results/` and the experiment ledger
references those repository-relative evidence files. No claim was accepted,
no baseline changed, and no confirmation partition was accessed.

## Amendment 4 — 2026-12-19 final search-space reconciliation

Programme version 4 (migration `0042_programme_search_space_v4`) supersedes the
884-opportunity accounting because `PROGRAM-2026-12-14-01` contained three
prior cells (`CELL-01`, `CELL-02`, `CELL-03`) rather than one or zero. The
recorded envelope is now 887 opportunities: 150 primary + 147 remaining-wave
registered claims + 14 trend registered claims + 129 prior campaign cells
(3 + 10 + 90 + 26) + 447 legacy validation records; alpha is
`0.05/887 = 0.000056369785794813985`. The complete per-experiment ledger is
`experiment-ledger-v2.json` with 279 rows; the prior ledger remains frozen as
history. All 150 premise dispositions are unchanged and no claim was accepted.
