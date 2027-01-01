//! The published aggregate of extended-reading series.

use super::super::ReadingSeries;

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
    /// Nearest high-volume-node price in the rolling profile.
    pub profile_hvn_nearest: ReadingSeries,
    /// Nearest low-volume-node price in the rolling profile.
    pub profile_lvn_nearest: ReadingSeries,
    /// Number of high-volume nodes in the rolling profile.
    pub profile_hvn_count: ReadingSeries,
    /// Number of low-volume nodes in the rolling profile.
    pub profile_lvn_count: ReadingSeries,
    /// Developing session-profile point of control.
    pub session_profile_poc: ReadingSeries,
    /// Developing session-profile value-area high.
    pub session_profile_vah: ReadingSeries,
    /// Developing session-profile value-area low.
    pub session_profile_val: ReadingSeries,
    /// Developing session-profile value-area position.
    pub session_profile_va_position: ReadingSeries,
    /// Distance from close to the session POC in ATR.
    pub session_profile_poc_distance_atr: ReadingSeries,
    /// Session POC change from the prior bar.
    pub session_profile_poc_migration: ReadingSeries,
    /// One when the developing session profile has volume.
    pub session_profile_ready: ReadingSeries,
    /// Composite-profile point of control.
    pub composite_poc: ReadingSeries,
    /// Composite-profile value-area high.
    pub composite_vah: ReadingSeries,
    /// Composite-profile value-area low.
    pub composite_val: ReadingSeries,
    /// Composite-profile value-area position.
    pub composite_va_position: ReadingSeries,
    /// Distance from close to the composite POC in ATR.
    pub composite_poc_distance_atr: ReadingSeries,
    /// Nearest untested prior-session POC above close.
    pub naked_poc_above: ReadingSeries,
    /// Nearest untested prior-session POC below close.
    pub naked_poc_below: ReadingSeries,
    /// Distance to the nearest naked POC above in ATR.
    pub naked_poc_above_distance_atr: ReadingSeries,
    /// Distance to the nearest naked POC below in ATR.
    pub naked_poc_below_distance_atr: ReadingSeries,
    /// Number of pending naked POCs.
    pub naked_poc_count: ReadingSeries,
    /// Volume-weighted median bin center of the rolling profile.
    pub balance_price: ReadingSeries,
    /// `(close - balance_price) / ATR`.
    pub balance_price_displacement_atr: ReadingSeries,
    /// `+1` on an upward close cross of `balance_price`, `-1` on a downward cross.
    pub balance_price_reclaim_signal: ReadingSeries,
    /// `(balance_price - balance_price[n]) / ATR` for `n = 20`.
    pub balance_price_migration_atr: ReadingSeries,
    /// `-abs(balance_price - balance_price[n]) / ATR` for `n = 20`.
    pub balance_price_compression_atr: ReadingSeries,
    /// `abs(close - balance_price) / ATR`.
    pub abs_balance_price_displacement_atr: ReadingSeries,
    /// `max(0, (close - balance_price) / ATR)`.
    pub balance_price_upper_stretch_atr: ReadingSeries,
    /// `sign(POC - balance_price)`.
    pub balance_price_poc_relation: ReadingSeries,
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
    /// Primary leg lifecycle state: 0 none, 1 active, 2 invalidated.
    pub fib_leg_state: ReadingSeries,
    /// Age of the primary leg in bars.
    pub fib_leg_age_bars: ReadingSeries,
    /// Primary leg origin price.
    pub fib_origin: ReadingSeries,
    /// 1.272 extension level.
    pub fib_1272: ReadingSeries,
    /// 1.618 extension level.
    pub fib_1618: ReadingSeries,
    /// 2.618 extension level.
    pub fib_2618: ReadingSeries,
    /// Nearest Fibonacci extension ratio.
    pub fib_nearest_extension_ratio: ReadingSeries,
    /// Distance to the nearest Fibonacci extension in ATR.
    pub fib_nearest_extension_atr: ReadingSeries,
    /// Secondary leg direction.
    pub fib_secondary_direction: ReadingSeries,
    /// Secondary leg low.
    pub fib_secondary_low: ReadingSeries,
    /// Secondary leg high.
    pub fib_secondary_high: ReadingSeries,
    /// Secondary 0.236 retracement.
    pub fib_secondary_236: ReadingSeries,
    /// Secondary 0.382 retracement.
    pub fib_secondary_382: ReadingSeries,
    /// Secondary 0.500 retracement.
    pub fib_secondary_500: ReadingSeries,
    /// Secondary 0.618 retracement.
    pub fib_secondary_618: ReadingSeries,
    /// Secondary 0.786 retracement.
    pub fib_secondary_786: ReadingSeries,
    /// Position in the secondary leg.
    pub fib_secondary_position: ReadingSeries,
    /// Nearest secondary Fibonacci ratio.
    pub fib_secondary_nearest_ratio: ReadingSeries,
    /// Confluence cluster price.
    pub fib_confluence_price: ReadingSeries,
    /// Number of levels in the confluence cluster.
    pub fib_confluence_count: ReadingSeries,
    /// Distance to the nearest confluence cluster in ATR.
    pub fib_confluence_distance_atr: ReadingSeries,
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
    /// Bar-overlap ratio between the previous and current bar.
    pub bar_overlap_ratio: ReadingSeries,
    /// Bar range divided by mean path-window range.
    pub range_compression_ratio: ReadingSeries,
    /// Choppiness index.
    pub choppiness_index: ReadingSeries,
    /// Per-bar first touches of pending naked POCs (internal event feed).
    pub(crate) naked_poc_tests: Vec<(usize, f64)>,
    /// Internal development-session identity per bar for session-scoped events.
    pub(crate) profile_session_ids: Vec<Option<u64>>,
    /// Internal primary Fibonacci leg identity per bar.
    pub(crate) fib_leg_ids: Vec<Option<u64>>,
    /// Internal primary Fibonacci leg direction per bar.
    pub(crate) fib_leg_directions: Vec<Option<i8>>,
    /// Internal primary Fibonacci leg origin per bar.
    pub(crate) fib_leg_origins: Vec<Option<f64>>,
}
