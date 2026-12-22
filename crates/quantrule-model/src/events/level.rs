//! Level events.
//!
//! A Level event records price interacting with one of seven bounded references
//! per timeframe: EMA 20, EMA 50, EMA 200, and the latest confirmed swing high
//! and swing low at the minor and major scales. The detector evaluates break,
//! cross, and test/retest in that precedence, and emits at most one event per
//! reference per bar.
//!
//! ATR 14 is required at the evaluation bar. The break and test predicates use
//! it, so without it the subtype precedence cannot be resolved; the bar produces
//! no Level event. A missing ATR is not replaced by zero, and an ATR of exactly
//! zero remains a measured value.
//!
//! The module is pure: it reads only the candles, readings, and configuration it
//! is given. It performs no I/O, reads no clock, and uses no randomness.

pub use crate::events::source_codes::{
    EMA20_SOURCE_CODE, EMA50_SOURCE_CODE, EMA200_SOURCE_CODE, MAJOR_PIVOT_SOURCE_CODE,
    MINOR_PIVOT_SOURCE_CODE,
};
use std::num::NonZeroU64;

use quantrule_data::Candle;

use crate::events::{EventRecord, EventType};
use crate::input::LevelEventSettings;
use crate::levels::{ConfirmedLevel, ConfirmedLevelRegistry};
use crate::readings::{PivotKind, PivotScale, Readings};

/// The fraction of ATR 14 that scales the Level-event proximity zone.
pub const PROXIMITY_ATR_FRACTION: f64 = 0.2;

/// The contract's reference code for EMA 20.
pub const EMA20_REFERENCE_CODE: u32 = 1;
/// The contract's reference code for EMA 50.
pub const EMA50_REFERENCE_CODE: u32 = 2;
/// The contract's reference code for EMA 200.
pub const EMA200_REFERENCE_CODE: u32 = 3;

/// The Level event's compact subtype codes.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelSubtype {
    /// Code 1: the candle range intersected the level's proximity zone.
    Test = 1,
    /// Code 2: consecutive closes crossed the level.
    Cross = 2,
    /// Code 3: the close crossed the level and finished at least 0.2 ATR beyond it.
    Break = 3,
}

impl LevelSubtype {
    /// Every subtype, in contract code order.
    pub const ALL: [Self; 3] = [Self::Test, Self::Cross, Self::Break];

    /// The contract's numeric code.
    #[must_use]
    pub const fn code(self) -> u8 {
        self as u8
    }

    /// The subtype for a contract code, or `None` when the code is unknown.
    #[must_use]
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Test),
            2 => Some(Self::Cross),
            3 => Some(Self::Break),
            _ => None,
        }
    }
}

/// The configuration of a Level-event run.
///
/// The timeframe is required because every event record carries its source
/// timeframe. It must be a positive number of seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelEventConfig {
    timeframe_secs: NonZeroU64,
    settings: LevelEventSettings,
}

impl LevelEventConfig {
    /// Builds a configuration from a non-zero timeframe.
    #[must_use]
    pub const fn new(timeframe_secs: NonZeroU64) -> Self {
        Self {
            timeframe_secs,
            settings: LevelEventSettings::DEFAULT,
        }
    }

    /// Builds a configuration with explicit level settings.
    #[must_use]
    pub const fn with_settings(timeframe_secs: NonZeroU64, settings: LevelEventSettings) -> Self {
        Self {
            timeframe_secs,
            settings,
        }
    }

    /// Builds a configuration from a timeframe in seconds.
    ///
    /// Returns `None` when the timeframe is zero, because the contract requires
    /// a positive integer in every event record.
    #[must_use]
    pub fn from_secs(timeframe_secs: u64) -> Option<Self> {
        NonZeroU64::new(timeframe_secs).map(Self::new)
    }

    /// The configured timeframe in seconds.
    #[must_use]
    pub const fn timeframe_secs(self) -> u64 {
        self.timeframe_secs.get()
    }

    /// The level settings.
    #[must_use]
    pub const fn settings(self) -> LevelEventSettings {
        self.settings
    }
}

/// The Level events detected over one candle series.
///
/// The events are stored in bar order. Inside one bar they follow the reference
/// set's fixed order: EMA 20, EMA 50, EMA 200, minor high, minor low, major high,
/// major low. An event is appended once and is never upgraded in place.
///
/// The series holds every event computed over the input; it is a batch result,
/// not a live snapshot. A live consumer keeps the contract's bounded history of
/// the most recent records.
///
/// # Examples
///
/// ```
/// use std::num::NonZeroU64;
///
/// use quantrule_data::Candle;
/// use quantrule_model::events::level::{LevelEventConfig, LevelEventSeries};
/// use quantrule_model::readings::Readings;
///
/// let candle = Candle::new(0, 0, 1.0, 1.0, 1.0, 1.0, Some(10.0))
///     .expect("the example candle is valid");
/// let readings = Readings::compute(&[candle]);
/// let config = LevelEventConfig::new(NonZeroU64::new(300).expect("a non-zero timeframe"));
/// let events = LevelEventSeries::compute(&[candle], &readings, &config);
///
/// assert!(events.is_empty());
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct LevelEventSeries {
    events: Vec<EventRecord>,
}

impl LevelEventSeries {
    /// An empty event batch.
    #[must_use]
    pub const fn empty() -> Self {
        Self { events: Vec::new() }
    }

    /// Computes every Level event over the closed candles.
    ///
    /// The input is not modified. The series covers the shorter of the candle
    /// and readings slices; the model's own readings always have equal length.
    #[must_use]
    pub fn compute(candles: &[Candle], readings: &Readings, config: &LevelEventConfig) -> Self {
        let len = candles.len().min(readings.len());
        let registry = ConfirmedLevelRegistry::from_pivots(&readings.pivots);
        let mut latest = LatestLevels::default();
        let mut next_level = 0;
        let mut events = Vec::new();

        for bar in 0..len {
            // Advance the confirmed-level pointer even when ATR is unavailable:
            // a level that becomes knowable now must be available on later bars.
            while let Some(level) = registry.get(next_level) {
                if level.available_at > bar {
                    break;
                }
                latest.apply(level);
                next_level += 1;
            }

            let Some(atr) = readings.atr14.get(bar) else {
                continue;
            };

            let mut references: [Option<Reference>; 7] = [None; 7];
            if config.settings().ema {
                references[0] = ema_reference(
                    readings.ema20.get(bar),
                    EMA20_SOURCE_CODE,
                    EMA20_REFERENCE_CODE,
                );
                references[1] = ema_reference(
                    readings.ema50.get(bar),
                    EMA50_SOURCE_CODE,
                    EMA50_REFERENCE_CODE,
                );
                references[2] = ema_reference(
                    readings.ema200.get(bar),
                    EMA200_SOURCE_CODE,
                    EMA200_REFERENCE_CODE,
                );
            }
            if config.settings().pivots {
                references[3..7].copy_from_slice(&latest.references());
            }

            let previous_close = if bar == 0 {
                None
            } else {
                Some(candles[bar - 1].close())
            };
            let candle = candles[bar];

            for reference in references.into_iter().flatten() {
                if let Some(event) = evaluate(reference, candle, previous_close, atr, config, bar) {
                    events.push(event);
                }
            }
        }

        Self { events }
    }

    /// The number of detected events.
    #[must_use]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether no event was detected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Every detected event, in bar and reference order.
    #[must_use]
    pub fn events(&self) -> &[EventRecord] {
        &self.events
    }

    /// The latest detected event, or `None` when there is none.
    #[must_use]
    pub fn latest(&self) -> Option<&EventRecord> {
        self.events.last()
    }

    /// The events that became knowable on `bar`.
    pub fn events_at(&self, bar: usize) -> impl Iterator<Item = &EventRecord> + '_ {
        self.events
            .iter()
            .filter(move |event| event.available_bar_index == bar)
    }
}

/// One eligible price reference for the current bar.
#[derive(Debug, Clone, Copy)]
struct Reference {
    source_code: u16,
    reference_code: u32,
    price: f64,
}

/// The latest confirmed swing high and low at each pivot scale.
#[derive(Debug, Default, Clone, Copy)]
struct LatestLevels {
    minor_high: Option<ConfirmedLevel>,
    minor_low: Option<ConfirmedLevel>,
    major_high: Option<ConfirmedLevel>,
    major_low: Option<ConfirmedLevel>,
}

impl LatestLevels {
    /// Replaces the latest level of the confirmation's scale and kind.
    fn apply(&mut self, level: ConfirmedLevel) {
        match (level.scale, level.kind) {
            (PivotScale::Minor, PivotKind::High) => self.minor_high = Some(level),
            (PivotScale::Minor, PivotKind::Low) => self.minor_low = Some(level),
            (PivotScale::Major, PivotKind::High) => self.major_high = Some(level),
            (PivotScale::Major, PivotKind::Low) => self.major_low = Some(level),
        }
    }

    /// The four swing references in the contract's fixed order.
    fn references(&self) -> [Option<Reference>; 4] {
        [
            self.minor_high
                .map(|level| swing_reference(level, MINOR_PIVOT_SOURCE_CODE)),
            self.minor_low
                .map(|level| swing_reference(level, MINOR_PIVOT_SOURCE_CODE)),
            self.major_high
                .map(|level| swing_reference(level, MAJOR_PIVOT_SOURCE_CODE)),
            self.major_low
                .map(|level| swing_reference(level, MAJOR_PIVOT_SOURCE_CODE)),
        ]
    }
}

fn ema_reference(price: Option<f64>, source_code: u16, reference_code: u32) -> Option<Reference> {
    price.map(|price| Reference {
        source_code,
        reference_code,
        price,
    })
}

fn swing_reference(level: ConfirmedLevel, source_code: u16) -> Reference {
    Reference {
        source_code,
        reference_code: level.reference_code,
        price: level.price,
    }
}

/// Evaluates the three Level subtypes for one reference and one bar.
///
/// Precedence is break, then cross, then test/retest. The function returns at
/// most one event.
fn evaluate(
    reference: Reference,
    candle: Candle,
    previous_close: Option<f64>,
    atr: f64,
    config: &LevelEventConfig,
    bar: usize,
) -> Option<EventRecord> {
    let level = reference.price;
    let band = config.settings().test_atr * atr;
    let break_distance = config.settings().break_atr * atr;
    let close = candle.close();

    let (crossed_up, crossed_down) = previous_close.map_or((false, false), |previous| {
        (
            previous < level && close > level,
            previous > level && close < level,
        )
    });
    let broke_up = crossed_up && close >= level + break_distance;
    let broke_down = crossed_down && close <= level - break_distance;
    let tested = candle.low() <= level + band && candle.high() >= level - band;

    let subtype = if broke_up || broke_down {
        LevelSubtype::Break
    } else if crossed_up || crossed_down {
        LevelSubtype::Cross
    } else if tested {
        LevelSubtype::Test
    } else {
        return None;
    };

    let direction_code = if close > level {
        1
    } else if close < level {
        -1
    } else {
        0
    };

    let event_code = match subtype {
        LevelSubtype::Test => crate::events::codes::LEVEL_TEST,
        LevelSubtype::Cross => crate::events::codes::LEVEL_CROSS,
        LevelSubtype::Break => crate::events::codes::LEVEL_BREAK,
    };

    Some(EventRecord {
        event_code,
        event_type: EventType::Level,
        event_subtype_code: subtype.code(),
        source_code: reference.source_code,
        timeframe_secs: config.timeframe_secs(),
        occurred_bar_index: bar,
        available_bar_index: bar,
        direction_code,
        reference_code: Some(reference.reference_code),
        primary_value: Some(close),
        reference_value: Some(level),
    })
}

#[cfg(test)]
mod tests;
