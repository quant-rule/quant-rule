# Multi-Model Domain Contracts

- Date: 2026-12-17 (UTC)
- Status: Current for Phase 0/1 contracts and the 15 executable domain-model artifacts (14 single-series plus the panel cross-asset line; ELPM unified into `liquidity`)
- Model portfolio contract: [`docs/architecture/model-portfolio.md`](../../architecture/model-portfolio.md)
- Registry: [`docs/registry/indicators.json`](../../registry/indicators.json), version `2027-01-05.1`
- Current legacy model: `model:price-core@2027-01-05` (frozen; no baseline is accepted for this edition; `MODEL-2026-12-25-01` remains historical for the 2026-12-25 edition)
- Claim type: Behaviour Claim / architecture contract

## 1. Contract boundaries

Four contracts are distinct, sharing only identity and provenance metadata:

| Contract | Owns | Does not own |
|---|---|---|
| Indicator | Formula, inputs, parameters, units, warm-up, numerical behaviour, dependencies, causal availability, reconstruction methodology | Hypothesis, minimum effect, correction, grade, acceptance |
| Event | Trigger condition, occurrence anchor, confirmation requirement, lifecycle, `available_at` | Research/evidence fields, future outcome data |
| Claim | Owner model, type, target, horizon, expected effect, evaluation population, hypothesis, minimum meaningful effect, source binding, primitive family, composition policy, preregistration reference | Model runtime values, grades, measured results, acceptance |
| Evidence | Claim reference, sample/cohort counts, measured results, uncertainty, controls, correction family/method, corrected thresholds, grade, validator record, partition keys, append-only history | Formula or parameter authority, runtime model output |

Validator decisions and human baseline acceptance are separate immutable
governance records. Changing acceptance never edits an evidence record.

A model runtime artifact publishes readings, states, events, levels, and
provenance only. It never embeds evidence, grades, or acceptance status.

## 2. Canonical OHLCV input contract

Permitted numerical inputs are OHLCV observations only. Permitted deterministic
metadata: instrument identity, price and volume denomination, exact bar interval
(`bar_start`, `bar_end`), timestamp convention, explicit `available_at`,
adjustment policy (raw/split/back/continuous), source version, and session
calendar/timezone. News, fundamentals, order books, individual trades, macro
releases, sentiment, and unregistered external data are forbidden predictive
inputs.

A completed candle is not usable before its explicit `available_at`; that value
is never inferred from an undocumented timestamp convention. Multi-timeframe
consumers use the row's declared `timeframe_secs` for `bar_end` and
`available_at`; provenance records the canonical convention rather than a
single global bar interval. The model receives the same declaration through
`MarketStateConfig::timestamp_convention`; session clocks use `bar_start` and
spec as-of selection compares declared `bar_end`, so open and close copies of
the same logical bars select the same sessions and as-of bars. Panel consumers use the same canonical bar identity
and no forward fill, with exact common closed-timestamp alignment and
`max_staleness_secs = 0`; a differing source calendar is rejected at Data
Lifecycle admission rather than silently aligned. Cross-asset alignment pins
timestamp convention, availability, exchange calendars, missing observations,
staleness, universe membership, and corporate-action/futures-roll treatment.
Panel runs require exactly the declared `panel_instruments` set; `SpecRun::compute`
rebuilds the panel in declared leader-first order and rejects missing or extra
instruments, so caller order cannot change cross-asset readings or events.

The executable path reads existing canonical candle data and preserves its
timestamp/availability fields; it adds no data source and no ingestion change.

## 3. Causal availability and construct semantics

- Every event/reading carries `occurred_bar_index`/`event_time` and
  `available_bar_index`/`available_at` separately; future bars never alter an
  earlier value.
- Confirmed pivots, swing structure, BOS/CHOCH, trendlines, equal highs/lows,
  supply/demand zones, Fibonacci levels, chart patterns, and rejection/sweep
  events become available only at confirmation.
- Ichimoku spans (Senkou forward, Chikou backward) use calculation availability,
  never displayed chart coordinates.
- Intrabar target/invalidation ambiguity returns unknown/ambiguous unless a
  pre-registered conservative rule resolves it. The flat report and v1 spec
  event projections consume `all_events()`, including promoted session events,
  so their counts and conditions match `events.csv` and the strategy snapshot.
- Historical/extreme risk indicators are named as historical constructs; they
  are never forward tail forecasts.
- Time-of-day and calendar baselines specify reference window, eligible count,
  minimum sample, rolling/expanding mode, holiday/missing-session treatment, and
  earliest availability. Deterministic calculation does not imply statistical
  independence from historical sample selection.
- `close_location_volume_pressure` measures signed close-location × volume /
  `mean(volume, 5)` (the causal five-bar relative-volume baseline), not
  order-flow imbalance. `high_activity_limited_progress` is an
  observation pattern with a separate later resolution event; “absorption” is a
  labelled hypothesis. `confirmed_pivot_rejection` is an observed pivot
  rejection; “liquidity sweep” is a hypothesis. No claim asserts order-book
  liquidity, stop-triggered orders, or actual executed absorption.
- Reconstructed VWAP/volume-profile claims name the reconstructed OHLCV measure
  and its allocation methodology, not trade-level volume distribution.

## 4. Executable model bindings

The build-generated catalog maps active registry entries to candidate lines by
taxonomy. Fourteen single-series models publish closed slices; `liquidity` owns the
OHLCV proxy readings/events and the unified ELPM fixed mass readings, sparse
distribution, derived pressure readings, and signal event. `cross-asset`
publishes its closed slice from a point-in-time `quantrule.model-spec/v2`
panel run with no forward fill.
The wave-one
`trend`/`volatility` additions are specified in
[`trend-volatility-indicators.md`](trend-volatility-indicators.md); their
formulas, fixed parameters, events, and verification evidence are registered.

| Model | Bound indicator definitions | Reading columns (after base identity) |
|---|---|---|
| `trend` | `ema`, `macd`, `adx`, `dmi`, `supertrend`, `ichimoku` | `ema_fast`, `ema_mid`, `ema_slow`, `ema_stack`, `macd_line`, `macd_signal`, `macd_histogram`, `macd_state`, `macd_histogram_state`, `adx`, `adx_regime`, `adx_slope`, `di_plus`, `di_minus`, `di_state`, `supertrend`, `supertrend_direction`, `ichimoku_tenkan`, `ichimoku_kijun`, `ichimoku_cloud_upper`, `ichimoku_cloud_lower` |
| `momentum` | `rsi`, `momentum`, `stochastic`, `cci`, `tsi` | `rsi`, `rsi_zone`, `roc`, `momentum_atr`, `momentum_atr_slope`, `stochastic_k`, `stochastic_d`, `cci`, `tsi` |
| `volatility` | `atr`, `context`, `atr_term`, `range_expansion`, `mar`, `keltner`, `volatility_asymmetry`, `bollinger_bands`, `chaikin_volatility` | `atr`, `atr_ratio`, `rvol_ratio`, `context_code`, `extended_atr_ratio`, `atr_slope`, `vol_regime`, `range_expansion`, `mar_fast`, `mar_slow`, `mar_ratio`, `keltner_upper`, `keltner_lower`, `keltner_position`, `upside_share`, `volatility_asymmetry`, `bollinger_middle`, `bollinger_upper`, `bollinger_lower`, `bollinger_bandwidth`, `chaikin_volatility` |
| `risk` | `downside_risk`, `drawdown_atr`, `historical_extreme_range_ratio`, `adverse_close_streak` | `downside_risk`, `risk_regime`, `drawdown_atr`, `historical_extreme_range_ratio`, `adverse_close_streak` |
| `volume` | `vwap`, `volume_profile`, `balance_price`, `anchored_vwap` | `vwap`, `vwap_distance_atr`, `vwap_slope`, `vwap_band_upper`, `vwap_band_lower`, `poc`, `vah`, `val`, `poc_distance_atr`, `va_position`, `profile_skew`, `profile_concentration`, `poc_migration`, `profile_hvn_nearest`, `profile_lvn_nearest`, `profile_hvn_count`, `profile_lvn_count`, `session_profile_poc`, `session_profile_vah`, `session_profile_val`, `session_profile_va_position`, `session_profile_poc_distance_atr`, `session_profile_poc_migration`, `session_profile_ready`, `composite_poc`, `composite_vah`, `composite_val`, `composite_va_position`, `composite_poc_distance_atr`, `naked_poc_above`, `naked_poc_below`, `naked_poc_above_distance_atr`, `naked_poc_below_distance_atr`, `naked_poc_count`, `balance_price`, `balance_price_displacement_atr`, `balance_price_reclaim_signal`, `balance_price_migration_atr`, `balance_price_compression_atr`, `abs_balance_price_displacement_atr`, `balance_price_upper_stretch_atr`, `balance_price_poc_relation`, `anchored_vwap` |
| `participation` | `rvol`, `volume_climax`, `volume_oscillator`, `rvol_time_of_day`, `high_activity_limited_progress` | `rvol`, `rvol_fast`, `rvol_slow`, `extended_rvol_ratio`, `rvol_regime`, `volume_oscillator`, `climax_flag`, `climax_direction`, `climax_strength`, `rvol_time_of_day`, `high_activity_limited_progress_flag`, `high_activity_limited_progress_direction` |
| `flow` | `obv`, `cmf`, `mfi`, `ad_line`, `force_index`, `chaikin_oscillator` | `obv`, `obv_ma`, `obv_slope`, `cmf`, `cmf_slope`, `mfi`, `ad_line`, `ad_ma`, `force_index`, `chaikin_oscillator` |
| `liquidity` | `close_location_volume_pressure`, `price_impact_proxy`, `volume_per_range`, `confirmed_pivot_rejection`, `anchored_price_activity` | `close_location_volume_pressure`, `price_impact_proxy`, `volume_per_range`, `confirmed_pivot_rejection`, `liquidation_pressure_long_share`, `liquidation_pressure_short_share`, `liquidation_pressure_imbalance`, `liquidation_pressure_abs_imbalance`, 70 fixed pressure band columns and 10 out-of-range accounting columns; sparse distribution in `distribution.ndjson` |
| `price-action` | `candle_anatomy`, `candle_pattern`, `gap`, `chart_pattern` | `body_ratio`, `upper_wick_ratio`, `lower_wick_ratio`, `close_position`, `pattern_code`, `pattern_direction`, `gap_atr`, `gap_filled`, `chart_pattern_code`, `chart_pattern_direction` |
| `structure` | `pivots`, `donchian`, `swing_structure`, `level_strength`, `aroon`, `bos_choch`, `pivot_sequence`, `fibonacci`, `horizontal_band`, `equal_highs_lows` | `structure_state`, `lower_high_count`, `lower_low_count`, `higher_high_count`, `higher_low_count`, `fib_direction`, `fib_low`, `fib_high`, `fib_236`, `fib_382`, `fib_500`, `fib_618`, `fib_786`, `fib_position`, `fib_nearest_ratio`, `fib_nearest_atr`, `fib_leg_state`, `fib_leg_age_bars`, `fib_origin`, `fib_1272`, `fib_1618`, `fib_2618`, `fib_nearest_extension_ratio`, `fib_nearest_extension_atr`, `fib_secondary_direction`, `fib_secondary_low`, `fib_secondary_high`, `fib_secondary_236`, `fib_secondary_382`, `fib_secondary_500`, `fib_secondary_618`, `fib_secondary_786`, `fib_secondary_position`, `fib_secondary_nearest_ratio`, `fib_confluence_price`, `fib_confluence_count`, `fib_confluence_distance_atr`, `band_upper`, `band_lower`, `band_center`, `band_touches`, `band_age`, `band_width_atr`, `band_position`, `donchian_upper`, `donchian_lower`, `donchian_position`, `last_pivot_high`, `last_pivot_low`, `level_touches`, `level_age`, `aroon_up`, `aroon_down`, `aroon_osc`, `equal_highs_lows_flag`, `equal_highs_lows_level` |
| `progression` | `progression`, `measured_move_targets` | `progression_stage_code`, `progression_leg_direction`, `progress`, `leg_direction`, `progression_lifecycle_code`, `measured_move_target`, `measured_move_target_state` |
| `path` | `path_efficiency`, `direction_changes`, `bars_since_extreme`, `range_position`, `run_length`, `pullback_depth`, `bar_overlap_ratio`, `range_compression_ratio`, `choppiness_index` | `path_efficiency`, `direction_changes`, `bars_since_high`, `bars_since_low`, `range_position`, `run_length`, `pullback_depth`, `bar_overlap_ratio`, `range_compression_ratio`, `choppiness_index` |
| `session` | `session`, `opening_range`, `overnight_intraday`, `session_range`, `time_of_day_baseline`, `session_opening_gap`, `session_overlap`, `opening_range_extension` | `session_code`, `session_age`, `session_vwap`, `opening_range_high`, `opening_range_low`, `opening_range_atr`, `overnight_return`, `intraday_return`, `session_range_atr`, `time_of_day_baseline`, `session_opening_gap`, `session_overlap`, `opening_range_extension` |
| `cross-asset` | `relative_strength`, `lead_lag`, `breadth`, `co_movement`, `dispersion`, `relative_strength_slope`, `leadership_rotation`, `cross_asset_spread` | `relative_strength`, `leader_return`, `lead_lag`, `breadth`, `co_movement`, `dispersion`, `relative_strength_slope`, `leadership_rotation`, `cross_asset_spread` |
| `calendar` | `calendar_bucket`, `calendar_seasonality_baseline` | `calendar_bucket`, `calendar_seasonality_baseline` |

A domain artifact is computed through its bound `ComputeScope`: the run
computes only the model line's owned indicators, their active-indicator input
closure, and its owned event detectors. Shared base/event dependencies needed
by a bound detector (for example EMA and pivots for base level events) are
included in the closure; event-level registry `inputs` (for example `rvol` for
the value-area breakout and `volume_profile` for the POC level test) are also
part of the closure and dependency fingerprint, and scoped event output is
filtered to owned event codes only. Unrelated readings and detectors remain
all-null or empty and are never evaluated. The legacy `absorption` indicator and its three
events remain registered as `diagnostic` aliases for frozen `price-core`
compatibility only; they are excluded from the new participation artifact and
cannot enter a strategy. `model:price-core@2027-01-05` and non-candidate
legacy lines keep the full computation and their published bytes unchanged.
Scoped output is tested against the filtered full-run output, repeated and
reordered execution, and a shortened-series causality prefix for every
single-series domain line; cross-asset keeps the v2 panel computation.

A coupled multi-model run declares one or more selected identities in
`run.json.models` (matching its v12 strategy when present). The backtest worker
requests each model bundle concurrently with a reference-only
`{data_version, config_id, model_id}` request, fans the verified artifacts into
`model/*` and `models/<index>/*`, writes `model/selection.json` plus the run
row's `model_selection`, and fan-in folds in sorted identity order. One missing
or failed required model blocks publication; completion order and worker count
cannot change the canonical digest.

Base bar identity columns are `timeframe_secs`, `bar`, `timestamp`, `open`,
`high`, `low`, `close`, `volume`. Domain-only progression and London session
columns are appended only to domain artifacts; `pivots` confirmed levels remain
event/level records rather than a reading column. A domain artifact includes
`active_events` for its owned events and provenance `model_portfolio` metadata
(line, area, indicator bindings, owned event codes, computation dependencies).
Prior `price-core` artifacts remain the full bundle with the unchanged legacy
readings header.

## 5. Evidence grading and future research

The central evidence rubric is common across model families: construct
definition/causality/availability, sample/coverage/power, practical effect size,
uncertainty/lower bound, controls/dependence, multiplicity correction,
replication/stability, reproducibility, validator record, and human acceptance.
Numerical thresholds are metric- and construct-specific and frozen before
outcomes. Grade A/B never implies statistical independence between models.

Wave-one and wave-two indicators are implemented; their validation waves were
evaluated and closed with no accepted claim. No confirmation data is opened,
and no production migration from `price-core` occurs.

## 6. Verification

- Every active indicator and event carries `implementation_revision`, included
  in the dependency fingerprint and selective cache identity; complete
  computation identity remains in provenance. Related/overlap claim
  relationships are synchronized into `contracts.json`; legacy `price-core`
  claims are historical exceptions and ineligible for strategy selection.
- `crates/quantrule-model/build.rs` generates model ownership/dependency tables
  from `docs/registry/indicators.json`.
- `crates/quantrule-model/src/portfolio.rs` tests 15 candidate lines, ownership
  completeness (88 indicators, 188 active events) as asserted by the tests, dependency propagation, and
  closed artifact slices.
- `crates/quantrule-app/src/artifact/model_bundle/domain_tests.rs` tests every
  executable domain slice's isolation, provenance separation, determinism,
  scoped-vs-full equivalence, causality prefix, and unchanged `price-core`
  full computation and bundle shape plus legacy/domain header boundaries.
- `crates/quantrule-model/src/scope.rs` defines `ComputeScope`; the model
  engine publishes scoped runs through `TimeframeModel::compute_scoped` and
  `ModelRun::compute_scoped`.
- `crates/quantrule-backtest/build.rs` emits `owner_model` with every compiled
  claim; `quantrule.strategy/v12` tests enforce selected owner/model identity.
