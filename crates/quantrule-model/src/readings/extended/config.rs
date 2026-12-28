//! Extended-reading configuration and its frozen defaults.

#[derive(Debug, Clone, Copy, PartialEq)]
/// Configuration for the extended readings.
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
    /// Number of sessions included in the composite profile.
    pub profile_composite_sessions: usize,
    /// Number of completed sessions whose naked POCs are retained.
    pub profile_naked_poc_retention: usize,
    /// Naked-POC touch tolerance in ATR units.
    pub profile_naked_poc_tolerance_atr: f64,
    /// Level-test tolerance for profile events in ATR units.
    pub profile_test_atr: f64,
    /// High-volume-node threshold multiple of the mean bin volume.
    pub profile_hvn_ratio: f64,
    /// Low-volume-node threshold multiple of the mean bin volume.
    pub profile_lvn_ratio: f64,
    /// Consecutive closes required for value-area acceptance.
    pub profile_acceptance_bars: usize,
    /// Lookback in bars for the balance-price migration and compression readings.
    pub balance_price_migration_bars: usize,
    /// Test tolerance around the balance-price level in ATR units.
    pub balance_price_test_atr: f64,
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
    /// Fibonacci confluence cluster tolerance in ATR units.
    pub fib_confluence_atr: f64,
    /// Bars allowed for a confirmed reaction after a Fibonacci test.
    pub fib_reaction_bars: usize,
    /// Close distance beyond a tested level required for a reaction, in ATR.
    pub fib_reaction_atr: f64,
    /// Close distance beyond a tested level required for a break, in ATR.
    pub fib_break_atr: f64,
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
    /// Measured-move target test tolerance in ATR.
    pub measured_move_test_atr: f64,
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
        profile_composite_sessions: 3,
        profile_naked_poc_retention: 10,
        profile_naked_poc_tolerance_atr: 0.2,
        profile_test_atr: 0.2,
        profile_hvn_ratio: 1.5,
        profile_lvn_ratio: 0.5,
        profile_acceptance_bars: 2,
        balance_price_migration_bars: 20,
        balance_price_test_atr: 0.25,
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
        fib_confluence_atr: 0.25,
        fib_reaction_bars: 3,
        fib_reaction_atr: 0.1,
        fib_break_atr: 0.1,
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
        measured_move_test_atr: 0.25,
        time_of_day_window: 20,
        time_of_day_min: 10,
        seasonality_window: 20,
        seasonality_min: 10,
        panel_slope_window: 5,
    };
}
