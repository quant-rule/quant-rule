//! The model's input contract.
//!
//! The configuration and the per-timeframe candle slice are consumed by both
//! the run orchestration and the assembled state. They live here so neither
//! module has to import the other, and so the input shape has one owner.

use quantrule_data::{Candle, Timeframe, TimestampConvention};

use crate::activity::{ActivityConfig, ActivityConfigError};
use crate::elpm::{ElpmConfig, ElpmError, ElpmSeriesConfig, ElpmSeriesConfigError};
use crate::grid::{PriceGrid, PriceGridError};
use crate::mass::MassScale;
use crate::price::{PriceQuantizationError, PriceQuantizer};
use crate::readings::{ExtendedConfig, PivotScale, ReadingsConfig};

/// A validated per-timeframe ELPM configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElpmSettings {
    k_min: i32,
    k_max: i32,
    anchor: f64,
    multiplier: f64,
    price_scale: u64,
    mass_scale: u64,
    lookbacks: [usize; Timeframe::ALL.len()],
}

/// Why an ELPM configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElpmSettingsError {
    /// The signed grid index range is empty or inverted.
    InvalidIndexRange,
    /// The anchor or multiplier is invalid.
    InvalidGridSpecification,
    /// A registered scale is zero or the price scale cannot represent it.
    InvalidScale,
    /// A registered per-timeframe lookback is zero.
    InvalidLookback,
    /// The price grid could not be built.
    Grid(PriceGridError),
    /// The scalar transformations could not be built.
    Pressure(ElpmError),
    /// The activity configuration could not be built.
    Activity(ActivityConfigError),
    /// The activity and pressure configurations disagree.
    Series(ElpmSeriesConfigError),
    /// A price quantization parameter is invalid.
    PriceScale(PriceQuantizationError),
}

impl std::fmt::Display for ElpmSettingsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidIndexRange => "ELPM grid k_min must be below k_max",
            Self::InvalidGridSpecification => "ELPM anchor must be positive and multiplier above 1",
            Self::InvalidScale => "ELPM price_scale and mass_scale must be positive",
            Self::InvalidLookback => "ELPM lookback must be positive for every timeframe",
            Self::Grid(error) => return error.fmt(formatter),
            Self::Pressure(error) => return error.fmt(formatter),
            Self::Activity(error) => return error.fmt(formatter),
            Self::Series(error) => return error.fmt(formatter),
            Self::PriceScale(error) => return error.fmt(formatter),
        })
    }
}

impl std::error::Error for ElpmSettingsError {}

impl ElpmSettings {
    /// Creates and validates the global ELPM grid, scales, and lookbacks.
    ///
    /// # Errors
    ///
    /// Returns [`ElpmSettingsError`] when a parameter is invalid, the grid is
    /// not strictly increasing, a representative leaves its bin, or a
    /// scenario destination cannot be built.
    pub fn new(
        k_min: i32,
        k_max: i32,
        anchor: f64,
        multiplier: f64,
        price_scale: u64,
        mass_scale: u64,
        lookbacks: [usize; Timeframe::ALL.len()],
    ) -> Result<Self, ElpmSettingsError> {
        if k_max <= k_min {
            return Err(ElpmSettingsError::InvalidIndexRange);
        }
        if !anchor.is_finite() || anchor <= 0.0 || !multiplier.is_finite() || multiplier <= 1.0 {
            return Err(ElpmSettingsError::InvalidGridSpecification);
        }
        if price_scale == 0 || mass_scale == 0 {
            return Err(ElpmSettingsError::InvalidScale);
        }
        if lookbacks.contains(&0) {
            return Err(ElpmSettingsError::InvalidLookback);
        }
        let settings = Self {
            k_min,
            k_max,
            anchor,
            multiplier,
            price_scale,
            mass_scale,
            lookbacks,
        };
        let grid = settings.grid().map_err(ElpmSettingsError::Grid)?;
        let quantizer = PriceQuantizer::new(price_scale).map_err(ElpmSettingsError::PriceScale)?;
        let pressure = ElpmConfig::build(grid.clone(), |price| {
            quantizer
                .quantize(price)
                .map_err(|_| ElpmError::InvalidDestinationPrice)
        })
        .map_err(ElpmSettingsError::Pressure)?;
        for lookback in lookbacks {
            let activity = ActivityConfig::new(
                lookback,
                grid.clone(),
                MassScale::new(mass_scale).map_err(|_| ElpmSettingsError::InvalidScale)?,
            )
            .map_err(ElpmSettingsError::Activity)?;
            ElpmSeriesConfig::new(activity, pressure.clone()).map_err(ElpmSettingsError::Series)?;
        }
        Ok(settings)
    }

    /// The lowest registered signed grid boundary index.
    #[must_use]
    pub const fn k_min(self) -> i32 {
        self.k_min
    }

    /// The highest registered signed grid boundary index.
    #[must_use]
    pub const fn k_max(self) -> i32 {
        self.k_max
    }

    /// The positive anchor at mathematical index zero.
    #[must_use]
    pub const fn anchor(self) -> f64 {
        self.anchor
    }

    /// The multiplicative step above one.
    #[must_use]
    pub const fn multiplier(self) -> f64 {
        self.multiplier
    }

    /// The registered number of price quanta per price unit.
    #[must_use]
    pub const fn price_scale(self) -> u64 {
        self.price_scale
    }

    /// The registered number of integer mass units per volume unit.
    #[must_use]
    pub const fn mass_scale(self) -> u64 {
        self.mass_scale
    }

    /// The per-timeframe lookbacks in [`Timeframe::ALL`] order.
    #[must_use]
    pub const fn lookbacks(self) -> [usize; Timeframe::ALL.len()] {
        self.lookbacks
    }

    /// The lookback registered for one timeframe in seconds, when supported.
    #[must_use]
    pub fn lookback(self, timeframe_secs: u64) -> Option<usize> {
        Timeframe::ALL
            .iter()
            .position(|timeframe| u64::from(timeframe.seconds()) == timeframe_secs)
            .map(|index| self.lookbacks[index])
    }

    /// Builds the immutable quantized price grid.
    ///
    /// # Errors
    ///
    /// Returns a [`PriceGridError`] if the grid cannot be quantized.
    pub fn grid(self) -> Result<PriceGrid, PriceGridError> {
        let quantizer = PriceQuantizer::new(self.price_scale)
            .map_err(|_| PriceGridError::InvalidSpecification)?;
        PriceGrid::build_anchored(
            self.k_min,
            self.k_max,
            self.anchor,
            self.multiplier,
            quantizer,
        )
    }

    /// Builds the activity and pressure configuration for one timeframe.
    ///
    /// # Errors
    ///
    /// Returns an [`ElpmSettingsError`] when the grid or quantizer cannot be
    /// built or the timeframe has no registered lookback.
    pub fn series_config_for(
        self,
        timeframe_secs: u64,
    ) -> Result<Option<ElpmSeriesConfig>, ElpmSettingsError> {
        let Some(lookback) = self.lookback(timeframe_secs) else {
            return Ok(None);
        };
        let grid = self.grid().map_err(ElpmSettingsError::Grid)?;
        let quantizer =
            PriceQuantizer::new(self.price_scale).map_err(ElpmSettingsError::PriceScale)?;
        let mass_scale =
            MassScale::new(self.mass_scale).map_err(|_| ElpmSettingsError::InvalidScale)?;
        let activity = ActivityConfig::new(lookback, grid.clone(), mass_scale)
            .map_err(ElpmSettingsError::Activity)?;
        let pressure = ElpmConfig::build(grid, |price| {
            quantizer
                .quantize(price)
                .map_err(|_| ElpmError::InvalidDestinationPrice)
        })
        .map_err(ElpmSettingsError::Pressure)?;
        ElpmSeriesConfig::new(activity, pressure)
            .map(Some)
            .map_err(ElpmSettingsError::Series)
    }
}

/// Level-event settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelEventSettings {
    /// Whether the EMA references are active.
    pub ema: bool,
    /// Whether the confirmed-pivot references are active.
    pub pivots: bool,
    /// The proximity zone in ATR units.
    pub test_atr: f64,
    /// The close-beyond distance in ATR units for a break.
    pub break_atr: f64,
}

impl LevelEventSettings {
    /// The contract defaults.
    pub const DEFAULT: Self = Self {
        ema: true,
        pivots: true,
        test_atr: 0.2,
        break_atr: 0.2,
    };
}

impl Default for LevelEventSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Divergence-event settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DivergenceSettings {
    /// The confirmed-pivot scale.
    pub scale: PivotScale,
    /// The RSI window on either side of the pivot.
    pub window: usize,
}

impl DivergenceSettings {
    /// The contract defaults.
    pub const DEFAULT: Self = Self {
        scale: PivotScale::Major,
        window: 2,
    };
}

impl Default for DivergenceSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Signal-event settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SignalSettings {
    /// The RSI threshold levels.
    pub rsi_levels: [f64; 3],
    /// The EMA pairs, fastest first.
    pub ema_pairs: [(usize, usize); 3],
    /// Whether the MACD line/signal crossover is active.
    pub macd_line_signal_cross: bool,
    /// Whether the MACD histogram slope flip is active.
    pub macd_histogram_slope_flip: bool,
    /// Whether the MACD zero cross is active.
    pub macd_zero_cross: bool,
    /// Whether the DI crossover is active.
    pub di_cross: bool,
    /// Whether the trend-continuation conjunction is active.
    pub trend_continuation: bool,
    /// The ADX threshold for the trend-continuation conjunction.
    pub trend_adx_threshold: f64,
    /// The ADX slope lookback for the trend-continuation conjunction.
    pub trend_adx_slope_bars: usize,
    /// Whether the compression-breakout event is active.
    pub compression_breakout: bool,
    /// The number of coiling bars in the compression window.
    pub compression_coiling_bars: usize,
    /// The close-beyond distance in ATR units for a compression breakout.
    pub compression_break_atr: f64,
    /// The minimum RVOL ratio on the breakout bar.
    pub compression_rvol_min: f64,
    /// Whether the neutral compression-range event is active.
    pub compression_range: bool,
    /// The number of coiling bars in the range window.
    pub compression_range_coiling_bars: usize,
    /// Whether the fresh-onset compression-range event is active.
    pub compression_range_onset: bool,
    /// The number of coiling bars in the onset window.
    pub compression_range_onset_coiling_bars: usize,
}

impl SignalSettings {
    /// The contract defaults.
    pub const DEFAULT: Self = Self {
        rsi_levels: [30.0, 50.0, 70.0],
        ema_pairs: [(20, 50), (50, 200), (20, 200)],
        macd_line_signal_cross: true,
        macd_histogram_slope_flip: true,
        macd_zero_cross: true,
        di_cross: true,
        trend_continuation: true,
        trend_adx_threshold: 25.0,
        trend_adx_slope_bars: 3,
        compression_breakout: false,
        compression_coiling_bars: 5,
        compression_break_atr: 0.2,
        compression_rvol_min: 1.2,
        compression_range: false,
        compression_range_coiling_bars: 5,
        compression_range_onset: false,
        compression_range_onset_coiling_bars: 5,
    };
}

impl Default for SignalSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// All event settings for one timeframe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventSettings {
    /// Level settings.
    pub level: LevelEventSettings,
    /// Divergence settings.
    pub divergence: DivergenceSettings,
    /// Signal settings.
    pub signal: SignalSettings,
}

impl EventSettings {
    /// The contract defaults.
    pub const DEFAULT: Self = Self {
        level: LevelEventSettings::DEFAULT,
        divergence: DivergenceSettings::DEFAULT,
        signal: SignalSettings::DEFAULT,
    };
}

impl Default for EventSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Progression settings for one timeframe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgressionSettings {
    /// The fallback target distance in ATR units.
    pub target_atr: f64,
    /// The stability window in bars.
    pub stability_bars: usize,
    /// The invalidation distance in ATR units.
    pub invalidation_atr: f64,
    /// The minimum target distance in ATR units.
    pub min_target_atr: f64,
}

impl ProgressionSettings {
    /// The contract defaults.
    pub const DEFAULT: Self = Self {
        target_atr: 2.0,
        stability_bars: 3,
        invalidation_atr: 0.2,
        min_target_atr: 0.2,
    };
}

impl Default for ProgressionSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The configuration of a market-state run.
///
/// The readings are indexed by [`Timeframe::ALL`] order. A timeframe without an
/// explicit override uses the default reading configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarketStateConfig {
    /// The pivot scale used by Structure and Divergence.
    pub structure_scale: PivotScale,
    readings: [ReadingsConfig; Timeframe::ALL.len()],
    extended: ExtendedConfig,
    events: [EventSettings; Timeframe::ALL.len()],
    progression: [ProgressionSettings; Timeframe::ALL.len()],
    overridden: [bool; Timeframe::ALL.len()],
    macd_enabled: [bool; Timeframe::ALL.len()],
    max_timeframe_secs: u64,
    elpm: Option<ElpmSettings>,
    timestamp_convention: TimestampConvention,
}

impl MarketStateConfig {
    /// Builds the configuration with the default readings on every timeframe.
    #[must_use]
    pub const fn new(structure_scale: PivotScale) -> Self {
        Self {
            structure_scale,
            readings: [ReadingsConfig::DEFAULT; Timeframe::ALL.len()],
            extended: ExtendedConfig::DEFAULT,
            events: [EventSettings::DEFAULT; Timeframe::ALL.len()],
            progression: [ProgressionSettings::DEFAULT; Timeframe::ALL.len()],
            overridden: [false; Timeframe::ALL.len()],
            macd_enabled: [true; Timeframe::ALL.len()],
            max_timeframe_secs: 14_400,
            elpm: None,
            timestamp_convention: TimestampConvention::Open,
        }
    }

    /// The reading configuration for one timeframe.
    #[must_use]
    pub fn readings_for(&self, timeframe_secs: u64) -> ReadingsConfig {
        Timeframe::ALL
            .iter()
            .position(|timeframe| u64::from(timeframe.seconds()) == timeframe_secs)
            .map_or_else(ReadingsConfig::default, |index| self.readings[index])
    }

    /// Sets the default readings for every timeframe.
    pub fn set_readings_default(&mut self, readings: ReadingsConfig) {
        self.readings = [readings; Timeframe::ALL.len()];
        let pairs = role_pairs(readings);
        for events in &mut self.events {
            events.signal.ema_pairs = pairs;
        }
    }

    /// The extended reading configuration shared by every timeframe.
    #[must_use]
    pub const fn extended(&self) -> ExtendedConfig {
        self.extended
    }

    /// Sets the extended reading configuration shared by every timeframe.
    ///
    /// The extended readings are one configuration for the whole run because
    /// they are computed independently per timeframe and the v2 spec has one
    /// evaluation timeframe.
    pub fn set_extended(&mut self, extended: ExtendedConfig) {
        self.extended = extended;
    }

    /// Sets one timeframe's readings and marks them as an explicit override.
    ///
    /// A timeframe outside [`Timeframe::ALL`] is ignored; the config loader
    /// rejects it before this point.
    pub fn set_readings(&mut self, timeframe: Timeframe, readings: ReadingsConfig) {
        if let Some(index) = Timeframe::ALL
            .iter()
            .position(|candidate| *candidate == timeframe)
        {
            self.readings[index] = readings;
            self.events[index].signal.ema_pairs = role_pairs(readings);
            self.overridden[index] = true;
        }
    }

    /// The event settings for one timeframe.
    #[must_use]
    pub fn events_for(&self, timeframe_secs: u64) -> EventSettings {
        Timeframe::ALL
            .iter()
            .position(|timeframe| u64::from(timeframe.seconds()) == timeframe_secs)
            .map_or_else(EventSettings::default, |index| self.events[index])
    }

    /// The progression settings for one timeframe.
    #[must_use]
    pub fn progression_for(&self, timeframe_secs: u64) -> ProgressionSettings {
        Timeframe::ALL
            .iter()
            .position(|timeframe| u64::from(timeframe.seconds()) == timeframe_secs)
            .map_or_else(ProgressionSettings::default, |index| {
                self.progression[index]
            })
    }

    /// Sets the default events for every timeframe.
    pub fn set_events_default(&mut self, events: EventSettings) {
        self.events = [events; Timeframe::ALL.len()];
    }

    /// Sets one timeframe's events.
    pub fn set_events(&mut self, timeframe: Timeframe, events: EventSettings) {
        if let Some(index) = Timeframe::ALL
            .iter()
            .position(|candidate| *candidate == timeframe)
        {
            self.events[index] = events;
            self.overridden[index] = true;
        }
    }

    /// Sets the default progression settings for every timeframe.
    pub fn set_progression_default(&mut self, progression: ProgressionSettings) {
        self.progression = [progression; Timeframe::ALL.len()];
    }

    /// Sets one timeframe's progression settings.
    pub fn set_progression(&mut self, timeframe: Timeframe, progression: ProgressionSettings) {
        if let Some(index) = Timeframe::ALL
            .iter()
            .position(|candidate| *candidate == timeframe)
        {
            self.progression[index] = progression;
            self.overridden[index] = true;
        }
    }

    /// Enables or disables MACD on every timeframe.
    pub fn set_macd_default(&mut self, enabled: bool) {
        self.macd_enabled = [enabled; Timeframe::ALL.len()];
    }

    /// Enables or disables MACD on one timeframe.
    pub fn set_macd_enabled(&mut self, timeframe: Timeframe, enabled: bool) {
        if let Some(index) = Timeframe::ALL
            .iter()
            .position(|candidate| *candidate == timeframe)
        {
            self.macd_enabled[index] = enabled;
        }
    }

    /// Whether MACD is enabled for one timeframe.
    #[must_use]
    pub fn macd_enabled_for(&self, timeframe_secs: u64) -> bool {
        Timeframe::ALL
            .iter()
            .position(|timeframe| u64::from(timeframe.seconds()) == timeframe_secs)
            .is_some_and(|index| self.macd_enabled[index])
    }

    /// The optional validated ELPM configuration.
    #[must_use]
    pub const fn elpm(&self) -> Option<ElpmSettings> {
        self.elpm
    }

    /// Sets or clears the optional validated ELPM configuration.
    pub fn set_elpm(&mut self, elpm: Option<ElpmSettings>) {
        self.elpm = elpm;
    }

    /// The registered ELPM lookback for one timeframe, when ELPM is configured.
    #[must_use]
    pub fn elpm_lookback_for(&self, timeframe_secs: u64) -> Option<usize> {
        self.elpm
            .and_then(|settings| settings.lookback(timeframe_secs))
    }

    /// The highest timeframe the model accepts.
    #[must_use]
    pub const fn max_timeframe_secs(&self) -> u64 {
        self.max_timeframe_secs
    }

    /// Sets the highest accepted timeframe.
    pub const fn set_max_timeframe_secs(&mut self, seconds: u64) {
        self.max_timeframe_secs = seconds;
    }

    /// Whether the timeframe's readings were explicitly overridden.
    #[must_use]
    pub fn is_overridden(&self, timeframe: Timeframe) -> bool {
        Timeframe::ALL
            .iter()
            .position(|candidate| *candidate == timeframe)
            .is_some_and(|index| self.overridden[index])
    }

    /// The declared candle timestamp convention used by the run.
    ///
    /// The model defaults to the open convention. A close-convention dataset
    /// sets this explicitly so session clocks and spec as-of checks derive the
    /// same bar boundaries and availability as the data boundary.
    #[must_use]
    pub const fn timestamp_convention(&self) -> TimestampConvention {
        self.timestamp_convention
    }

    /// Sets the declared candle timestamp convention for the run.
    pub const fn set_timestamp_convention(&mut self, convention: TimestampConvention) {
        self.timestamp_convention = convention;
    }
}

/// The configured EMA role pairs: fast/mid, mid/slow, and fast/slow.
///
/// The signal detector resolves pairs by exact period, so a reading override
/// must carry the matching pairs or the pair-cross events silently disappear.
fn role_pairs(readings: ReadingsConfig) -> [(usize, usize); 3] {
    [
        (readings.ema_fast, readings.ema_mid),
        (readings.ema_mid, readings.ema_slow),
        (readings.ema_fast, readings.ema_slow),
    ]
}

impl Default for MarketStateConfig {
    fn default() -> Self {
        Self::new(PivotScale::Major)
    }
}

/// One timeframe's candles, paired with its timeframe in seconds.
#[derive(Debug, Clone, Copy)]
pub struct TimeframeInput<'a> {
    /// The source timeframe in seconds.
    pub timeframe_secs: u64,
    /// The closed candles for this timeframe.
    pub candles: &'a [Candle],
}

impl<'a> TimeframeInput<'a> {
    /// Pairs one timeframe with its closed candles.
    #[must_use]
    pub const fn new(timeframe_secs: u64, candles: &'a [Candle]) -> Self {
        Self {
            timeframe_secs,
            candles,
        }
    }
}
