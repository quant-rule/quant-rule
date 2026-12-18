//! Extended OHLCV readings by family.
//!
//! The aggregate covers VWAP, volume profile, participation, volume flow,
//! volatility/structure, Fibonacci, horizontal bands, and candle anatomy/path.
//! These readings are computed from closed candles only. They are pure: no I/O,
//! no clock, no randomness. A missing denominator publishes `None`, never zero.
//!
//! The v4 readings remain the base contract surface; this module is the
//! indicator-completeness batch beyond them.

use quantrule_data::Candle;

use crate::scope::ComputeScope;

use super::{PivotKind, PivotScale, ReadingSeries, Readings, atr, ema, momentum, risk, volatility};
use crate::levels::ConfirmedLevelRegistry;

/// Configuration for the extended readings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtendedConfig {
    /// Rolling VWAP window in bars.
    pub vwap_window: usize,
    /// VWAP band width in mean absolute deviations.
    pub vwap_band_mad: f64,
    /// Volume-profile window in bars.
    pub profile_window: usize,
    /// Number of price bins in the profile.
    pub profile_bins: usize,
    /// Fraction of volume included in the value area.
    pub profile_value_area: f64,
    /// Fast relative-volume window.
    pub rvol_fast: usize,
    /// Slow relative-volume window.
    pub rvol_slow: usize,
    /// Volume-oscillator long window.
    pub volume_oscillator: usize,
    /// Climax volume multiple.
    pub climax_volume: f64,
    /// Climax range multiple.
    pub climax_range_atr: f64,
    /// Absorption volume multiple.
    pub absorption_volume: f64,
    /// Absorption range maximum.
    pub absorption_range_atr: f64,
    /// Absorption level tolerance.
    pub absorption_level_atr: f64,
    /// Flow window for OBV/CMF/AD means.
    pub flow_window: usize,
    /// MFI window.
    pub mfi_window: usize,
    /// CMF threshold.
    pub cmf_threshold: f64,
    /// Slow ATR window for the term structure.
    pub atr_slow_window: usize,
    /// ATR-ratio slope lookback.
    pub atr_slope_window: usize,
    /// Range-expansion mean window.
    pub range_window: usize,
    /// Fast mean-absolute-return window.
    pub mar_fast: usize,
    /// Slow mean-absolute-return window.
    pub mar_slow: usize,
    /// Keltner EMA window.
    pub keltner_window: usize,
    /// Keltner ATR multiple.
    pub keltner_atr: f64,
    /// Donchian window.
    pub donchian_window: usize,
    /// Confirmed-level lookback in bars.
    pub level_lookback: usize,
    /// Level touch tolerance in ATR.
    pub level_atr: f64,
    /// Aroon window.
    pub aroon_window: usize,
    /// Path window for efficiency, direction changes, extremes, drawdown, position.
    pub path_window: usize,
    /// Momentum-body ratio.
    pub candle_body: f64,
    /// Rejection-wick ratio.
    pub candle_wick: f64,
    /// Close-at-extreme ratio.
    pub candle_close: f64,
    /// Gap threshold in ATR.
    pub gap_atr: f64,
    /// Fibonacci level test tolerance in ATR.
    pub fib_test_atr: f64,
    /// Horizontal band cluster tolerance in ATR.
    pub band_atr: f64,
    /// Whether the additive wave-one trend/volatility indicators are active.
    ///
    /// The legacy `price-core` bundle path disables this gate so its published
    /// readings and events stay on the frozen 2026-12-13 surface. The same
    /// domain-only gate controls the later candidate-model additions.
    pub premise_wave1: bool,
    /// Trailing window for the historical extreme range ratio.
    pub extreme_range_window: usize,
    /// Stochastic lookback window.
    pub stochastic_window: usize,
    /// Stochastic %D smoothing.
    pub stochastic_smooth: usize,
    /// CCI lookback window.
    pub cci_window: usize,
    /// TSI long EMA window.
    pub tsi_long: usize,
    /// TSI short EMA window.
    pub tsi_short: usize,
    /// Force-index EMA window.
    pub force_window: usize,
    /// Choppiness/index path window.
    pub choppiness_window: usize,
    /// Observation-to-resolution response window in bars.
    pub high_activity_response_bars: usize,
    /// Equal-high/low cluster tolerance in ATR.
    pub equal_highs_tolerance_atr: f64,
    /// Measured-move target test tolerance in ATR.
    pub measured_move_test_atr: f64,
    /// Opening-range extension threshold in ATR.
    pub session_extension_atr: f64,
    /// Same-time-of-day baseline window.
    pub time_of_day_window: usize,
    /// Minimum same-slot observations.
    pub time_of_day_min: usize,
    /// Calendar-seasonality baseline window.
    pub seasonality_window: usize,
    /// Minimum same-bucket observations.
    pub seasonality_min: usize,
    /// Panel relative-strength slope window.
    pub panel_slope_window: usize,
}

impl ExtendedConfig {
    /// The default configuration: VWAP 24, bands 2 MAD, profile 96 bars / 24
    /// bins / 70% value area.
    pub const DEFAULT: Self = Self {
        vwap_window: 24,
        vwap_band_mad: 2.0,
        profile_window: 96,
        profile_bins: 24,
        profile_value_area: 0.7,
        rvol_fast: 5,
        rvol_slow: 50,
        volume_oscillator: 20,
        climax_volume: 3.0,
        climax_range_atr: 1.5,
        absorption_volume: 2.0,
        absorption_range_atr: 0.6,
        absorption_level_atr: 0.25,
        flow_window: 20,
        mfi_window: 14,
        cmf_threshold: 0.2,
        atr_slow_window: 100,
        atr_slope_window: 10,
        range_window: 20,
        mar_fast: 5,
        mar_slow: 20,
        keltner_window: 20,
        keltner_atr: 2.0,
        donchian_window: 20,
        level_lookback: 500,
        level_atr: 0.25,
        aroon_window: 25,
        path_window: 20,
        candle_body: 0.7,
        candle_wick: 0.6,
        candle_close: 0.8,
        gap_atr: 0.5,
        fib_test_atr: 0.2,
        band_atr: 0.25,
        premise_wave1: true,
        extreme_range_window: 100,
        stochastic_window: 14,
        stochastic_smooth: 3,
        cci_window: 20,
        tsi_long: 25,
        tsi_short: 13,
        force_window: 13,
        choppiness_window: 14,
        high_activity_response_bars: 3,
        equal_highs_tolerance_atr: 0.25,
        measured_move_test_atr: 0.25,
        session_extension_atr: 1.0,
        time_of_day_window: 20,
        time_of_day_min: 10,
        seasonality_window: 20,
        seasonality_min: 10,
        panel_slope_window: 5,
    };
}

/// The first extended-reading batch.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtendedReadings {
    /// Rolling VWAP.
    pub vwap: ReadingSeries,
    /// `(close - VWAP) / ATR`.
    pub vwap_distance_atr: ReadingSeries,
    /// `VWAP - VWAP[n]`.
    pub vwap_slope: ReadingSeries,
    /// `VWAP + k * MAD`.
    pub vwap_band_upper: ReadingSeries,
    /// `VWAP - k * MAD`.
    pub vwap_band_lower: ReadingSeries,
    /// Point of control of the rolling profile.
    pub poc: ReadingSeries,
    /// Value-area high.
    pub vah: ReadingSeries,
    /// Value-area low.
    pub val: ReadingSeries,
    /// `(close - POC) / ATR`.
    pub poc_distance_atr: ReadingSeries,
    /// `(close - VAL) / (VAH - VAL)`.
    pub va_position: ReadingSeries,
    /// `(volume above POC - volume below POC) / total volume`.
    pub profile_skew: ReadingSeries,
    /// `max bin volume / total volume`.
    pub profile_concentration: ReadingSeries,
    /// `POC - POC[n]`.
    pub poc_migration: ReadingSeries,
    /// `V / mean(V, fast)`.
    pub rvol_fast: ReadingSeries,
    /// `V / mean(V, slow)`.
    pub rvol_slow: ReadingSeries,
    /// `rvol_fast / rvol_slow`.
    pub rvol_ratio: ReadingSeries,
    /// `(mean(V, fast) - mean(V, long)) / mean(V, long)`.
    pub volume_oscillator: ReadingSeries,
    /// One when the bar is a volume climax.
    pub climax_flag: ReadingSeries,
    /// The climax bar's direction.
    pub climax_direction: ReadingSeries,
    /// `rvol_fast * range / ATR`.
    pub climax_strength: ReadingSeries,
    /// One when the bar is absorption at VWAP or POC.
    pub absorption_flag: ReadingSeries,
    /// The absorption bar's close side relative to the level.
    pub absorption_direction: ReadingSeries,
    /// `rvol_fast / (range / ATR)`.
    pub absorption_strength: ReadingSeries,
    /// On-balance volume.
    pub obv: ReadingSeries,
    /// Mean of OBV over the flow window.
    pub obv_ma: ReadingSeries,
    /// `OBV - OBV[n]`.
    pub obv_slope: ReadingSeries,
    /// Chaikin money flow.
    pub cmf: ReadingSeries,
    /// `CMF - CMF[n]`.
    pub cmf_slope: ReadingSeries,
    /// Money flow index.
    pub mfi: ReadingSeries,
    /// Accumulation/distribution line.
    pub ad_line: ReadingSeries,
    /// Mean of the A/D line over the flow window.
    pub ad_ma: ReadingSeries,
    /// `ATR fast / ATR slow`.
    pub atr_ratio: ReadingSeries,
    /// `ATR ratio[t] - ATR ratio[t-n]`.
    pub atr_slope: ReadingSeries,
    /// 0 compressed, 1 normal, 2 expanded.
    pub vol_regime: ReadingSeries,
    /// `range / mean(range, n)`.
    pub range_expansion: ReadingSeries,
    /// Fast mean absolute return.
    pub mar_fast: ReadingSeries,
    /// Slow mean absolute return.
    pub mar_slow: ReadingSeries,
    /// `mar_fast / mar_slow`.
    pub mar_ratio: ReadingSeries,
    /// Keltner upper band.
    pub keltner_upper: ReadingSeries,
    /// Keltner lower band.
    pub keltner_lower: ReadingSeries,
    /// `(close - lower) / (upper - lower)`.
    pub keltner_position: ReadingSeries,
    /// Donchian upper band.
    pub donchian_upper: ReadingSeries,
    /// Donchian lower band.
    pub donchian_lower: ReadingSeries,
    /// `(close - lower) / (upper - lower)`.
    pub donchian_position: ReadingSeries,
    /// +1 HH/HL, -1 LH/LL, 0 mixed.
    pub structure_state: ReadingSeries,
    /// Consecutive confirmed major lower highs.
    pub lower_high_count: ReadingSeries,
    /// Consecutive confirmed major lower lows.
    pub lower_low_count: ReadingSeries,
    /// Consecutive confirmed major higher highs.
    pub higher_high_count: ReadingSeries,
    /// Consecutive confirmed major higher lows.
    pub higher_low_count: ReadingSeries,
    /// Fibonacci leg direction: +1 up, -1 down.
    pub fib_direction: ReadingSeries,
    /// Fibonacci leg low.
    pub fib_low: ReadingSeries,
    /// Fibonacci leg high.
    pub fib_high: ReadingSeries,
    /// 0.236 retracement level.
    pub fib_236: ReadingSeries,
    /// 0.382 retracement level.
    pub fib_382: ReadingSeries,
    /// 0.500 retracement level.
    pub fib_500: ReadingSeries,
    /// 0.618 retracement level.
    pub fib_618: ReadingSeries,
    /// 0.786 retracement level.
    pub fib_786: ReadingSeries,
    /// Position in the leg: 0 at the start, 1 at the end.
    pub fib_position: ReadingSeries,
    /// Nearest Fibonacci ratio.
    pub fib_nearest_ratio: ReadingSeries,
    /// Distance to the nearest Fibonacci level in ATR.
    pub fib_nearest_atr: ReadingSeries,
    /// Horizontal band upper edge.
    pub band_upper: ReadingSeries,
    /// Horizontal band lower edge.
    pub band_lower: ReadingSeries,
    /// Horizontal band center.
    pub band_center: ReadingSeries,
    /// Number of confirmed levels in the band.
    pub band_touches: ReadingSeries,
    /// Age in bars of the youngest level in the band.
    pub band_age: ReadingSeries,
    /// Band width in ATR.
    pub band_width_atr: ReadingSeries,
    /// Position inside the band.
    pub band_position: ReadingSeries,
    /// The latest confirmed major pivot high.
    pub last_pivot_high: ReadingSeries,
    /// The latest confirmed major pivot low.
    pub last_pivot_low: ReadingSeries,
    /// Confirmed-level touches in the lookback.
    pub level_touches: ReadingSeries,
    /// Age of the most recently touched level.
    pub level_age: ReadingSeries,
    /// Aroon up.
    pub aroon_up: ReadingSeries,
    /// Aroon down.
    pub aroon_down: ReadingSeries,
    /// `aroon_up - aroon_down`.
    pub aroon_osc: ReadingSeries,
    /// `body / range`.
    pub body_ratio: ReadingSeries,
    /// `upper_wick / range`.
    pub upper_wick_ratio: ReadingSeries,
    /// `lower_wick / range`.
    pub lower_wick_ratio: ReadingSeries,
    /// `(close - low) / range`.
    pub close_position: ReadingSeries,
    /// Candle-pattern ordinal code.
    pub pattern_code: ReadingSeries,
    /// Candle-pattern direction.
    pub pattern_direction: ReadingSeries,
    /// `(open - previous close) / ATR`.
    pub gap_atr: ReadingSeries,
    /// One when a qualifying gap is filled on the same bar.
    pub gap_filled: ReadingSeries,
    /// Net move over the absolute path.
    pub path_efficiency: ReadingSeries,
    /// Direction-change ratio over the path window.
    pub direction_changes: ReadingSeries,
    /// Bars since the path-window high.
    pub bars_since_high: ReadingSeries,
    /// Bars since the path-window low.
    pub bars_since_low: ReadingSeries,
    /// `(close - highest high) / ATR`.
    pub drawdown_atr: ReadingSeries,
    /// Position inside the path-window range.
    pub range_position: ReadingSeries,
    /// `close / close[n] - 1`.
    pub roc: ReadingSeries,
    /// `(close - close[n]) / atr`.
    pub momentum_atr: ReadingSeries,
    /// Change in `momentum_atr` over the slope window.
    pub momentum_atr_slope: ReadingSeries,
    /// Upward share of the absolute close-to-close movement.
    pub upside_share: ReadingSeries,
    /// `upside_share - 0.5`.
    pub volatility_asymmetry: ReadingSeries,
    /// Mean adverse close-to-close move in ATR units.
    pub downside_risk: ReadingSeries,
    /// 1 low, 2 normal, 3 high downside risk.
    pub risk_regime: ReadingSeries,
    /// ATR-banded Supertrend line.
    pub supertrend: ReadingSeries,
    /// Supertrend direction: +1 up, -1 down.
    pub supertrend_direction: ReadingSeries,
    /// Ichimoku conversion line (9-bar midpoint).
    pub ichimoku_tenkan: ReadingSeries,
    /// Ichimoku base line (26-bar midpoint).
    pub ichimoku_kijun: ReadingSeries,
    /// Causal Ichimoku cloud upper boundary from displaced spans.
    pub ichimoku_cloud_upper: ReadingSeries,
    /// Causal Ichimoku cloud lower boundary from displaced spans.
    pub ichimoku_cloud_lower: ReadingSeries,
    /// Rule-pure Bollinger middle SMA line.
    pub bollinger_middle: ReadingSeries,
    /// Rule-pure Bollinger upper MAD band.
    pub bollinger_upper: ReadingSeries,
    /// Rule-pure Bollinger lower MAD band.
    pub bollinger_lower: ReadingSeries,
    /// `(upper - lower) / middle`, or null on a zero middle.
    pub bollinger_bandwidth: ReadingSeries,
    /// Chaikin volatility: 10-bar ROC of the 10-bar high-low EMA.
    pub chaikin_volatility: ReadingSeries,
    /// Stochastic %K.
    pub stochastic_k: ReadingSeries,
    /// Stochastic %D.
    pub stochastic_d: ReadingSeries,
    /// Commodity Channel Index.
    pub cci: ReadingSeries,
    /// True Strength Index.
    pub tsi: ReadingSeries,
    /// Force index EMA.
    pub force_index: ReadingSeries,
    /// Chaikin oscillator.
    pub chaikin_oscillator: ReadingSeries,
    /// Historical extreme range ratio.
    pub historical_extreme_range_ratio: ReadingSeries,
    /// Consecutive adverse close changes.
    pub adverse_close_streak: ReadingSeries,
    /// Anchored VWAP from the latest confirmed major pivot.
    pub anchored_vwap: ReadingSeries,
    /// Relative volume against the same-time-of-day causal baseline.
    pub rvol_time_of_day: ReadingSeries,
    /// Candle directional volume pressure.
    pub close_location_volume_pressure: ReadingSeries,
    /// Relative price displacement per unit of relative volume.
    pub price_impact_proxy: ReadingSeries,
    /// Volume divided by bar range.
    pub volume_per_range: ReadingSeries,
    /// Confirmed-pivot rejection direction (+1 low, -1 high).
    pub confirmed_pivot_rejection: ReadingSeries,
    /// Equal-highs/lows cluster flag.
    pub equal_highs_lows_flag: ReadingSeries,
    /// Equal-highs/lows cluster level.
    pub equal_highs_lows_level: ReadingSeries,
    /// Measured-move target price.
    pub measured_move_target: ReadingSeries,
    /// Measured-move state (1 hit, 0 pending, -1 invalidated).
    pub measured_move_target_state: ReadingSeries,
    /// Chart-pattern ordinal code.
    pub chart_pattern_code: ReadingSeries,
    /// Chart-pattern direction.
    pub chart_pattern_direction: ReadingSeries,
    /// High-activity/limited-progress observation flag.
    pub high_activity_limited_progress_flag: ReadingSeries,
    /// High-activity/limited-progress observation direction.
    pub high_activity_limited_progress_direction: ReadingSeries,
    /// Signed consecutive close-direction run length.
    pub run_length: ReadingSeries,
    /// Pullback depth from the path-window high.
    pub pullback_depth: ReadingSeries,
    /// Bar-overlap ratio over the path window.
    pub bar_overlap_ratio: ReadingSeries,
    /// Bar range divided by mean path-window range.
    pub range_compression_ratio: ReadingSeries,
    /// Choppiness index.
    pub choppiness_index: ReadingSeries,
}

impl ExtendedReadings {
    /// An all-null batch of the given length.
    #[must_use]
    pub fn empty(len: usize) -> Self {
        let null = || ReadingSeries::new(vec![None; len]);
        Self {
            vwap: null(),
            vwap_distance_atr: null(),
            vwap_slope: null(),
            vwap_band_upper: null(),
            vwap_band_lower: null(),
            poc: null(),
            vah: null(),
            val: null(),
            poc_distance_atr: null(),
            va_position: null(),
            profile_skew: null(),
            profile_concentration: null(),
            poc_migration: null(),
            rvol_fast: null(),
            rvol_slow: null(),
            rvol_ratio: null(),
            volume_oscillator: null(),
            climax_flag: null(),
            climax_direction: null(),
            climax_strength: null(),
            absorption_flag: null(),
            absorption_direction: null(),
            absorption_strength: null(),
            obv: null(),
            obv_ma: null(),
            obv_slope: null(),
            cmf: null(),
            cmf_slope: null(),
            mfi: null(),
            ad_line: null(),
            ad_ma: null(),
            atr_ratio: null(),
            atr_slope: null(),
            vol_regime: null(),
            range_expansion: null(),
            mar_fast: null(),
            mar_slow: null(),
            mar_ratio: null(),
            keltner_upper: null(),
            keltner_lower: null(),
            keltner_position: null(),
            donchian_upper: null(),
            donchian_lower: null(),
            donchian_position: null(),
            structure_state: null(),
            lower_high_count: null(),
            lower_low_count: null(),
            higher_high_count: null(),
            higher_low_count: null(),
            fib_direction: null(),
            fib_low: null(),
            fib_high: null(),
            fib_236: null(),
            fib_382: null(),
            fib_500: null(),
            fib_618: null(),
            fib_786: null(),
            fib_position: null(),
            fib_nearest_ratio: null(),
            fib_nearest_atr: null(),
            band_upper: null(),
            band_lower: null(),
            band_center: null(),
            band_touches: null(),
            band_age: null(),
            band_width_atr: null(),
            band_position: null(),
            last_pivot_high: null(),
            last_pivot_low: null(),
            level_touches: null(),
            level_age: null(),
            aroon_up: null(),
            aroon_down: null(),
            aroon_osc: null(),
            body_ratio: null(),
            upper_wick_ratio: null(),
            lower_wick_ratio: null(),
            close_position: null(),
            pattern_code: null(),
            pattern_direction: null(),
            gap_atr: null(),
            gap_filled: null(),
            path_efficiency: null(),
            direction_changes: null(),
            bars_since_high: null(),
            bars_since_low: null(),
            drawdown_atr: null(),
            range_position: null(),
            roc: null(),
            momentum_atr: null(),
            momentum_atr_slope: null(),
            upside_share: null(),
            volatility_asymmetry: null(),
            downside_risk: null(),
            risk_regime: null(),
            supertrend: null(),
            supertrend_direction: null(),
            ichimoku_tenkan: null(),
            ichimoku_kijun: null(),
            ichimoku_cloud_upper: null(),
            ichimoku_cloud_lower: null(),
            bollinger_middle: null(),
            bollinger_upper: null(),
            bollinger_lower: null(),
            bollinger_bandwidth: null(),
            chaikin_volatility: null(),
            stochastic_k: null(),
            stochastic_d: null(),
            cci: null(),
            tsi: null(),
            force_index: null(),
            chaikin_oscillator: null(),
            historical_extreme_range_ratio: null(),
            adverse_close_streak: null(),
            anchored_vwap: null(),
            rvol_time_of_day: null(),
            close_location_volume_pressure: null(),
            price_impact_proxy: null(),
            volume_per_range: null(),
            confirmed_pivot_rejection: null(),
            equal_highs_lows_flag: null(),
            equal_highs_lows_level: null(),
            measured_move_target: null(),
            measured_move_target_state: null(),
            chart_pattern_code: null(),
            chart_pattern_direction: null(),
            high_activity_limited_progress_flag: null(),
            high_activity_limited_progress_direction: null(),
            run_length: null(),
            pullback_depth: null(),
            bar_overlap_ratio: null(),
            range_compression_ratio: null(),
            choppiness_index: null(),
        }
    }

    /// Computes the extended readings over the candles with the major pivot
    /// scale.
    ///
    /// `readings.atr14` supplies the ATR for the distance outputs. A missing
    /// ATR makes the distance `None`; the VWAP and profile still publish.
    #[must_use]
    pub fn compute(candles: &[Candle], readings: &Readings, config: &ExtendedConfig) -> Self {
        Self::compute_with_scale(candles, readings, config, PivotScale::Major)
    }

    /// Computes the extended readings with an explicit structure pivot scale.
    ///
    /// The structure readings read confirmed pivots of `structure_scale`; the
    /// default [`ExtendedReadings::compute`] keeps the major scale. A candidate
    /// or a future pivot never affects an earlier bar.
    #[must_use]
    pub fn compute_with_scale(
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        structure_scale: PivotScale,
    ) -> Self {
        Self::compute_with_scope(
            candles,
            readings,
            config,
            structure_scale,
            &ComputeScope::all(),
        )
    }

    pub(crate) fn compute_with_scope(
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        structure_scale: PivotScale,
        scope: &ComputeScope,
    ) -> Self {
        let len = candles.len();
        let need_vwap =
            scope.needs_any_indicator(&["vwap", "absorption", "high_activity_limited_progress"]);
        let (vwap, mad) = if need_vwap {
            vwap_series(candles, config.vwap_window)
        } else {
            (vec![None; len], vec![None; len])
        };
        let mut distance = vec![None; len];
        let mut slope = vec![None; len];
        let mut upper = vec![None; len];
        let mut lower = vec![None; len];
        if need_vwap {
            for (bar, value) in vwap.iter().enumerate() {
                let Some(center) = value else { continue };
                // Only the ATR distance needs ATR. The bands and the slope are
                // VWAP/MAD only and must publish when ATR is disabled.
                if let Some(atr) = readings.atr14.get(bar).filter(|atr| *atr > 0.0) {
                    distance[bar] = Some((candles[bar].close() - center) / atr);
                }
                if let Some(deviation) = mad[bar] {
                    upper[bar] = Some(center + config.vwap_band_mad * deviation);
                    lower[bar] = Some(center - config.vwap_band_mad * deviation);
                }
                if bar >= config.vwap_window {
                    let prior = bar - config.vwap_window;
                    if let Some(previous) = vwap[prior] {
                        slope[bar] = Some(center - previous);
                    }
                }
            }
        }

        let profile = if scope.needs_any_indicator(&[
            "volume_profile",
            "absorption",
            "high_activity_limited_progress",
        ]) {
            ProfileSeries::compute(candles, readings, config)
        } else {
            ProfileSeries::empty(len)
        };
        let (
            rvol_fast,
            rvol_slow,
            rvol_ratio,
            volume_oscillator,
            climax_flag,
            climax_direction,
            climax_strength,
            absorption_flag,
            absorption_direction,
            absorption_strength,
        ) = if scope.needs_any_indicator(&[
            "rvol",
            "volume_climax",
            "absorption",
            "volume_oscillator",
        ]) {
            participation_series(candles, readings, config, &vwap, &profile.poc, scope)
        } else {
            (
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
            )
        };
        let flow = if scope.needs_any_indicator(&["obv", "cmf", "mfi", "ad_line"]) {
            flow_series(candles, config)
        } else {
            FlowSeries::empty(len)
        };
        let structure = if scope.needs_any_indicator(&[
            "atr_term",
            "range_expansion",
            "mar",
            "keltner",
            "donchian",
            "swing_structure",
            "bos_choch",
            "level_strength",
            "aroon",
        ]) {
            structure_series(candles, readings, config, structure_scale, scope)
        } else {
            StructureReadings::empty(len)
        };
        let fibonacci = if scope.needs_indicator("fibonacci") {
            fibonacci_series(candles, readings)
        } else {
            FibonacciReadings::empty(len)
        };
        let band = if scope.needs_indicator("horizontal_band") {
            band_series(candles, readings, config)
        } else {
            BandReadings::empty(len)
        };
        let anatomy = if scope.needs_any_indicator(&[
            "candle_anatomy",
            "candle_pattern",
            "gap",
            "path_efficiency",
            "direction_changes",
            "bars_since_extreme",
            "drawdown_atr",
            "range_position",
        ]) {
            anatomy_series(candles, readings, config, scope)
        } else {
            AnatomyReadings::empty(len)
        };
        let momentum = if scope.needs_indicator("momentum") {
            momentum::momentum(candles, readings)
        } else {
            momentum::MomentumSeries::empty(len)
        };
        let asymmetry = if scope.needs_indicator("volatility_asymmetry") {
            volatility::volatility_asymmetry(candles)
        } else {
            volatility::VolatilityAsymmetrySeries::empty(len)
        };
        let risk = if scope.needs_indicator("downside_risk") {
            risk::downside_risk(candles, readings)
        } else {
            risk::RiskSeries::empty(len)
        };
        let supertrend = if config.premise_wave1 && scope.needs_indicator("supertrend") {
            supertrend::supertrend(candles, readings)
        } else {
            supertrend::SupertrendSeries::empty(len)
        };
        let ichimoku = if config.premise_wave1 && scope.needs_indicator("ichimoku") {
            ichimoku::ichimoku(candles)
        } else {
            ichimoku::IchimokuSeries::empty(len)
        };
        let bollinger = if config.premise_wave1 && scope.needs_indicator("bollinger_bands") {
            bollinger::bollinger(candles)
        } else {
            bollinger::BollingerSeries::empty(len)
        };
        let chaikin_volatility =
            if config.premise_wave1 && scope.needs_indicator("chaikin_volatility") {
                chaikin_volatility::chaikin_volatility(candles)
            } else {
                vec![None; len]
            };
        let domain_extra = if config.premise_wave1
            && scope.needs_any_indicator(&[
                "stochastic",
                "cci",
                "tsi",
                "force_index",
                "chaikin_oscillator",
                "historical_extreme_range_ratio",
                "adverse_close_streak",
                "anchored_vwap",
                "rvol_time_of_day",
                "close_location_volume_pressure",
                "price_impact_proxy",
                "volume_per_range",
                "confirmed_pivot_rejection",
                "equal_highs_lows",
                "measured_move_targets",
                "chart_pattern",
                "high_activity_limited_progress",
                "run_length",
                "pullback_depth",
                "bar_overlap_ratio",
                "range_compression_ratio",
                "choppiness_index",
            ]) {
            DomainExtraReadings::compute(candles, readings, config, scope)
        } else {
            DomainExtraReadings::empty(len)
        };
        Self {
            vwap: ReadingSeries::new(vwap),
            vwap_distance_atr: ReadingSeries::new(distance),
            vwap_slope: ReadingSeries::new(slope),
            vwap_band_upper: ReadingSeries::new(upper),
            vwap_band_lower: ReadingSeries::new(lower),
            poc: ReadingSeries::new(profile.poc.clone()),
            vah: ReadingSeries::new(profile.vah.clone()),
            val: ReadingSeries::new(profile.val.clone()),
            poc_distance_atr: ReadingSeries::new(profile.poc_distance_atr),
            va_position: ReadingSeries::new(profile.va_position),
            profile_skew: ReadingSeries::new(profile.skew),
            profile_concentration: ReadingSeries::new(profile.concentration),
            poc_migration: ReadingSeries::new(profile.poc_migration),
            rvol_fast: ReadingSeries::new(rvol_fast),
            rvol_slow: ReadingSeries::new(rvol_slow),
            rvol_ratio: ReadingSeries::new(rvol_ratio),
            volume_oscillator: ReadingSeries::new(volume_oscillator),
            climax_flag: ReadingSeries::new(climax_flag),
            climax_direction: ReadingSeries::new(climax_direction),
            climax_strength: ReadingSeries::new(climax_strength),
            absorption_flag: ReadingSeries::new(absorption_flag),
            absorption_direction: ReadingSeries::new(absorption_direction),
            absorption_strength: ReadingSeries::new(absorption_strength),
            obv: ReadingSeries::new(flow.obv),
            obv_ma: ReadingSeries::new(flow.obv_ma),
            obv_slope: ReadingSeries::new(flow.obv_slope),
            cmf: ReadingSeries::new(flow.cmf),
            cmf_slope: ReadingSeries::new(flow.cmf_slope),
            mfi: ReadingSeries::new(flow.mfi),
            ad_line: ReadingSeries::new(flow.ad_line),
            ad_ma: ReadingSeries::new(flow.ad_ma),
            atr_ratio: ReadingSeries::new(structure.atr_ratio),
            atr_slope: ReadingSeries::new(structure.atr_slope),
            vol_regime: ReadingSeries::new(structure.vol_regime),
            range_expansion: ReadingSeries::new(structure.range_expansion),
            mar_fast: ReadingSeries::new(structure.mar_fast),
            mar_slow: ReadingSeries::new(structure.mar_slow),
            mar_ratio: ReadingSeries::new(structure.mar_ratio),
            keltner_upper: ReadingSeries::new(structure.keltner_upper),
            keltner_lower: ReadingSeries::new(structure.keltner_lower),
            keltner_position: ReadingSeries::new(structure.keltner_position),
            donchian_upper: ReadingSeries::new(structure.donchian_upper),
            donchian_lower: ReadingSeries::new(structure.donchian_lower),
            donchian_position: ReadingSeries::new(structure.donchian_position),
            structure_state: ReadingSeries::new(structure.structure_state),
            lower_high_count: ReadingSeries::new(structure.lower_high_count),
            lower_low_count: ReadingSeries::new(structure.lower_low_count),
            higher_high_count: ReadingSeries::new(structure.higher_high_count),
            higher_low_count: ReadingSeries::new(structure.higher_low_count),
            fib_direction: ReadingSeries::new(fibonacci.direction),
            fib_low: ReadingSeries::new(fibonacci.low),
            fib_high: ReadingSeries::new(fibonacci.high),
            fib_236: ReadingSeries::new(fibonacci.level_236),
            fib_382: ReadingSeries::new(fibonacci.level_382),
            fib_500: ReadingSeries::new(fibonacci.level_500),
            fib_618: ReadingSeries::new(fibonacci.level_618),
            fib_786: ReadingSeries::new(fibonacci.level_786),
            fib_position: ReadingSeries::new(fibonacci.position),
            fib_nearest_ratio: ReadingSeries::new(fibonacci.nearest_ratio),
            fib_nearest_atr: ReadingSeries::new(fibonacci.nearest_atr),
            band_upper: ReadingSeries::new(band.upper),
            band_lower: ReadingSeries::new(band.lower),
            band_center: ReadingSeries::new(band.center),
            band_touches: ReadingSeries::new(band.touches),
            band_age: ReadingSeries::new(band.age),
            band_width_atr: ReadingSeries::new(band.width_atr),
            band_position: ReadingSeries::new(band.position),
            last_pivot_high: ReadingSeries::new(structure.last_pivot_high),
            last_pivot_low: ReadingSeries::new(structure.last_pivot_low),
            level_touches: ReadingSeries::new(structure.level_touches),
            level_age: ReadingSeries::new(structure.level_age),
            aroon_up: ReadingSeries::new(structure.aroon_up),
            aroon_down: ReadingSeries::new(structure.aroon_down),
            aroon_osc: ReadingSeries::new(structure.aroon_osc),
            body_ratio: ReadingSeries::new(anatomy.body_ratio),
            upper_wick_ratio: ReadingSeries::new(anatomy.upper_wick_ratio),
            lower_wick_ratio: ReadingSeries::new(anatomy.lower_wick_ratio),
            close_position: ReadingSeries::new(anatomy.close_position),
            pattern_code: ReadingSeries::new(anatomy.pattern_code),
            pattern_direction: ReadingSeries::new(anatomy.pattern_direction),
            gap_atr: ReadingSeries::new(anatomy.gap_atr),
            gap_filled: ReadingSeries::new(anatomy.gap_filled),
            path_efficiency: ReadingSeries::new(anatomy.path_efficiency),
            direction_changes: ReadingSeries::new(anatomy.direction_changes),
            bars_since_high: ReadingSeries::new(anatomy.bars_since_high),
            bars_since_low: ReadingSeries::new(anatomy.bars_since_low),
            drawdown_atr: ReadingSeries::new(anatomy.drawdown_atr),
            range_position: ReadingSeries::new(anatomy.range_position),
            roc: momentum.roc,
            momentum_atr: momentum.momentum_atr,
            momentum_atr_slope: momentum.momentum_atr_slope,
            upside_share: asymmetry.upside_share,
            volatility_asymmetry: asymmetry.volatility_asymmetry,
            downside_risk: risk.downside_risk,
            risk_regime: risk.risk_regime,
            supertrend: ReadingSeries::new(supertrend.line),
            supertrend_direction: ReadingSeries::new(supertrend.direction),
            ichimoku_tenkan: ReadingSeries::new(ichimoku.tenkan),
            ichimoku_kijun: ReadingSeries::new(ichimoku.kijun),
            ichimoku_cloud_upper: ReadingSeries::new(ichimoku.cloud_upper),
            ichimoku_cloud_lower: ReadingSeries::new(ichimoku.cloud_lower),
            bollinger_middle: ReadingSeries::new(bollinger.middle),
            bollinger_upper: ReadingSeries::new(bollinger.upper),
            bollinger_lower: ReadingSeries::new(bollinger.lower),
            bollinger_bandwidth: ReadingSeries::new(bollinger.bandwidth),
            chaikin_volatility: ReadingSeries::new(chaikin_volatility),
            stochastic_k: ReadingSeries::new(domain_extra.stochastic_k),
            stochastic_d: ReadingSeries::new(domain_extra.stochastic_d),
            cci: ReadingSeries::new(domain_extra.cci),
            tsi: ReadingSeries::new(domain_extra.tsi),
            force_index: ReadingSeries::new(domain_extra.force_index),
            chaikin_oscillator: ReadingSeries::new(domain_extra.chaikin_oscillator),
            historical_extreme_range_ratio: ReadingSeries::new(
                domain_extra.historical_extreme_range_ratio,
            ),
            adverse_close_streak: ReadingSeries::new(domain_extra.adverse_close_streak),
            anchored_vwap: ReadingSeries::new(domain_extra.anchored_vwap),
            rvol_time_of_day: ReadingSeries::new(domain_extra.rvol_time_of_day),
            close_location_volume_pressure: ReadingSeries::new(
                domain_extra.close_location_volume_pressure,
            ),
            price_impact_proxy: ReadingSeries::new(domain_extra.price_impact_proxy),
            volume_per_range: ReadingSeries::new(domain_extra.volume_per_range),
            confirmed_pivot_rejection: ReadingSeries::new(domain_extra.confirmed_pivot_rejection),
            equal_highs_lows_flag: ReadingSeries::new(domain_extra.equal_highs_lows_flag),
            equal_highs_lows_level: ReadingSeries::new(domain_extra.equal_highs_lows_level),
            measured_move_target: ReadingSeries::new(domain_extra.measured_move_target),
            measured_move_target_state: ReadingSeries::new(domain_extra.measured_move_target_state),
            chart_pattern_code: ReadingSeries::new(domain_extra.chart_pattern_code),
            chart_pattern_direction: ReadingSeries::new(domain_extra.chart_pattern_direction),
            high_activity_limited_progress_flag: ReadingSeries::new(
                domain_extra.high_activity_limited_progress_flag,
            ),
            high_activity_limited_progress_direction: ReadingSeries::new(
                domain_extra.high_activity_limited_progress_direction,
            ),
            run_length: ReadingSeries::new(domain_extra.run_length),
            pullback_depth: ReadingSeries::new(domain_extra.pullback_depth),
            bar_overlap_ratio: ReadingSeries::new(domain_extra.bar_overlap_ratio),
            range_compression_ratio: ReadingSeries::new(domain_extra.range_compression_ratio),
            choppiness_index: ReadingSeries::new(domain_extra.choppiness_index),
        }
    }
}

mod anatomy;
mod band;
mod bollinger;
mod chaikin_volatility;
mod domain_extra;
mod fibonacci;
mod flow;
mod ichimoku;
mod oscillators;
mod participation;
mod profile;
mod shared;
mod structure;
mod supertrend;
mod vwap;

#[cfg(test)]
mod tests;

use self::anatomy::{AnatomyReadings, anatomy_series};
use self::band::{BandReadings, band_series};
use self::domain_extra::DomainExtraReadings;
use self::fibonacci::{FibonacciReadings, fibonacci_series};
use self::flow::{FlowSeries, flow_series};
use self::participation::participation_series;
use self::profile::ProfileSeries;
use self::structure::{StructureReadings, structure_series};
use self::vwap::vwap_series;
