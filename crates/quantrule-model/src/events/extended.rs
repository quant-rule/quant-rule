//! Extended event detection by reading family.
//!
//! The batch covers VWAP, profile, participation, flow, Keltner/Donchian and
//! level strength, pivot sequence, Fibonacci, horizontal bands, ATR/range/MAR,
//! Aroon, candle anatomy, patterns, gaps, path, extremes, drawdown, and range
//! position. The detector reads only closed candles and the published readings.
//! It emits Level, Divergence, and Signal records with the contract's numeric
//! codes, and it is pure: no I/O, clock, randomness, or statistics.

pub use crate::events::source_codes::{
    ABSORPTION_SOURCE_CODE, AD_SOURCE_CODE, AROON_SOURCE_CODE,
    ATR_TERM_SOURCE_CODE as ATR_SOURCE_CODE, BOS_CHOCH_SOURCE_CODE, CANDLE_SOURCE_CODE,
    CLIMAX_SOURCE_CODE, CMF_SOURCE_CODE, DIRECTION_SOURCE_CODE, DONCHIAN_SOURCE_CODE,
    DOWNSIDE_RISK_SOURCE_CODE, DRAWDOWN_SOURCE_CODE, EXTREME_SOURCE_CODE, GAP_SOURCE_CODE,
    KELTNER_SOURCE_CODE, MAR_SOURCE_CODE, MFI_SOURCE_CODE, MOMENTUM_SOURCE_CODE, OBV_SOURCE_CODE,
    PATH_SOURCE_CODE, PATTERN_SOURCE_CODE, PROFILE_SOURCE_CODE, RANGE_POSITION_SOURCE_CODE,
    RANGE_SOURCE_CODE, RVOL_SOURCE_CODE, STRENGTH_SOURCE_CODE, SWING_SOURCE_CODE,
    VOLATILITY_ASYMMETRY_SOURCE_CODE, VOLUME_OSCILLATOR_SOURCE_CODE, VWAP_SOURCE_CODE,
};
use std::collections::BTreeSet;
use std::num::NonZeroU64;

use quantrule_data::Candle;

use crate::events::{EventRecord, EventType, codes};
use crate::readings::{ExtendedReadings, PivotKind, PivotScale, ReadingSeries, Readings};
use crate::scope::ComputeScope;

/// The configuration of the extended event run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtendedEventConfig {
    timeframe_secs: NonZeroU64,
    reclaim_bars: usize,
    level_atr: f64,
    path_window: usize,
    fib_test_atr: f64,
    band_atr: f64,
    candle_body: f64,
    candle_wick: f64,
    candle_close: f64,
    cmf_threshold: f64,
    gap_atr: f64,
    structure_scale: PivotScale,
    high_activity_response_bars: usize,
    measured_move_test_atr: f64,
    absorption_level_atr: f64,
    balance_price_test_atr: f64,
    profile_test_atr: f64,
    profile_acceptance_bars: usize,
    fib_reaction_bars: usize,
    fib_reaction_atr: f64,
    fib_break_atr: f64,
    fib_confluence_atr: f64,
}

impl ExtendedEventConfig {
    /// Builds a configuration from a non-zero timeframe.
    #[must_use]
    pub const fn new(timeframe_secs: NonZeroU64) -> Self {
        Self {
            timeframe_secs,
            reclaim_bars: 6,
            level_atr: 0.2,
            path_window: 20,
            fib_test_atr: 0.2,
            band_atr: 0.25,
            candle_body: 0.7,
            candle_wick: 0.6,
            candle_close: 0.8,
            cmf_threshold: 0.2,
            gap_atr: 0.5,
            structure_scale: PivotScale::Major,
            high_activity_response_bars: 3,
            measured_move_test_atr: 0.25,
            absorption_level_atr: 0.25,
            balance_price_test_atr: 0.25,
            profile_test_atr: 0.2,
            profile_acceptance_bars: 2,
            fib_reaction_bars: 3,
            fib_reaction_atr: 0.1,
            fib_break_atr: 0.1,
            fib_confluence_atr: 0.25,
        }
    }

    /// Frozen observation-to-resolution response window.
    #[must_use]
    pub const fn high_activity_response_bars(self) -> usize {
        self.high_activity_response_bars
    }

    /// Uses the configured response window.
    #[must_use]
    pub const fn with_high_activity_response_bars(mut self, bars: usize) -> Self {
        self.high_activity_response_bars = bars;
        self
    }

    /// Frozen measured-move test tolerance.
    #[must_use]
    pub const fn measured_move_test_atr(self) -> f64 {
        self.measured_move_test_atr
    }

    /// Uses the configured measured-move test tolerance.
    #[must_use]
    pub const fn with_measured_move_test_atr(mut self, atr: f64) -> Self {
        self.measured_move_test_atr = atr;
        self
    }

    /// Frozen absorption/observation level tolerance.
    #[must_use]
    pub const fn absorption_level_atr(self) -> f64 {
        self.absorption_level_atr
    }

    /// Uses the configured absorption/observation level tolerance.
    #[must_use]
    pub const fn with_absorption_level_atr(mut self, atr: f64) -> Self {
        self.absorption_level_atr = atr;
        self
    }

    /// Frozen balance-price test tolerance in ATR units.
    #[must_use]
    pub const fn balance_price_test_atr(self) -> f64 {
        self.balance_price_test_atr
    }

    /// Uses the configured balance-price test tolerance.
    #[must_use]
    pub const fn with_balance_price_test_atr(mut self, atr: f64) -> Self {
        self.balance_price_test_atr = atr;
        self
    }

    /// The level tolerance in ATR.
    #[must_use]
    pub const fn level_atr(self) -> f64 {
        self.level_atr
    }

    /// The Fibonacci level-test tolerance in ATR.
    #[must_use]
    pub const fn fib_test_atr(self) -> f64 {
        self.fib_test_atr
    }

    /// Profile level-test tolerance in ATR units.
    #[must_use]
    pub const fn profile_test_atr(self) -> f64 {
        self.profile_test_atr
    }

    /// Consecutive closes required for value-area acceptance.
    #[must_use]
    pub const fn profile_acceptance_bars(self) -> usize {
        self.profile_acceptance_bars
    }

    /// Bars allowed for a confirmed Fibonacci reaction.
    #[must_use]
    pub const fn fib_reaction_bars(self) -> usize {
        self.fib_reaction_bars
    }

    /// Close distance beyond a Fibonacci level required for a reaction.
    #[must_use]
    pub const fn fib_reaction_atr(self) -> f64 {
        self.fib_reaction_atr
    }

    /// Close distance beyond a Fibonacci level required for a break.
    #[must_use]
    pub const fn fib_break_atr(self) -> f64 {
        self.fib_break_atr
    }

    /// Fibonacci confluence cluster tolerance in ATR units.
    #[must_use]
    pub const fn fib_confluence_atr(self) -> f64 {
        self.fib_confluence_atr
    }

    /// Uses the configured structure pivot scale for the sequence events.
    #[must_use]
    pub const fn with_structure_scale(mut self, structure_scale: PivotScale) -> Self {
        self.structure_scale = structure_scale;
        self
    }

    /// The candle-body threshold.
    #[must_use]
    pub const fn candle_body(self) -> f64 {
        self.candle_body
    }

    /// The rejection-wick threshold.
    #[must_use]
    pub const fn candle_wick(self) -> f64 {
        self.candle_wick
    }

    /// The close-at-extreme threshold.
    #[must_use]
    pub const fn candle_close(self) -> f64 {
        self.candle_close
    }

    /// The CMF threshold.
    #[must_use]
    pub const fn cmf_threshold(self) -> f64 {
        self.cmf_threshold
    }

    /// The gap threshold in ATR.
    #[must_use]
    pub const fn gap_atr(self) -> f64 {
        self.gap_atr
    }

    /// The confirmed pivot scale the sequence events read.
    #[must_use]
    pub const fn structure_scale(self) -> PivotScale {
        self.structure_scale
    }

    /// Uses the same path window as the extended readings.
    #[must_use]
    pub const fn with_path_window(mut self, path_window: usize) -> Self {
        self.path_window = path_window;
        self
    }

    /// Uses the configured Fibonacci test tolerance.
    #[must_use]
    pub const fn with_fib_test_atr(mut self, fib_test_atr: f64) -> Self {
        self.fib_test_atr = fib_test_atr;
        self
    }

    /// Uses the configured profile level-test tolerance in ATR units.
    #[must_use]
    pub const fn with_profile_test_atr(mut self, profile_test_atr: f64) -> Self {
        self.profile_test_atr = profile_test_atr;
        self
    }

    /// Uses the configured number of closes required for value-area acceptance.
    #[must_use]
    pub const fn with_profile_acceptance_bars(mut self, profile_acceptance_bars: usize) -> Self {
        self.profile_acceptance_bars = profile_acceptance_bars;
        self
    }

    /// Uses the configured number of bars allowed for a Fibonacci reaction.
    #[must_use]
    pub const fn with_fib_reaction_bars(mut self, fib_reaction_bars: usize) -> Self {
        self.fib_reaction_bars = fib_reaction_bars;
        self
    }

    /// Uses the configured Fibonacci reaction distance in ATR units.
    #[must_use]
    pub const fn with_fib_reaction_atr(mut self, fib_reaction_atr: f64) -> Self {
        self.fib_reaction_atr = fib_reaction_atr;
        self
    }

    /// Uses the configured Fibonacci break distance in ATR units.
    #[must_use]
    pub const fn with_fib_break_atr(mut self, fib_break_atr: f64) -> Self {
        self.fib_break_atr = fib_break_atr;
        self
    }

    /// Uses the configured Fibonacci confluence cluster tolerance in ATR units.
    #[must_use]
    pub const fn with_fib_confluence_atr(mut self, fib_confluence_atr: f64) -> Self {
        self.fib_confluence_atr = fib_confluence_atr;
        self
    }

    /// Uses the configured horizontal-band tolerance.
    #[must_use]
    pub const fn with_band_atr(mut self, band_atr: f64) -> Self {
        self.band_atr = band_atr;
        self
    }

    /// Uses the configured candle-body threshold.
    #[must_use]
    pub const fn with_candle_body(mut self, candle_body: f64) -> Self {
        self.candle_body = candle_body;
        self
    }

    /// Uses the configured rejection-wick threshold.
    #[must_use]
    pub const fn with_candle_wick(mut self, candle_wick: f64) -> Self {
        self.candle_wick = candle_wick;
        self
    }

    /// Uses the configured close-at-extreme threshold.
    #[must_use]
    pub const fn with_candle_close(mut self, candle_close: f64) -> Self {
        self.candle_close = candle_close;
        self
    }

    /// Uses the configured CMF threshold.
    #[must_use]
    pub const fn with_cmf_threshold(mut self, cmf_threshold: f64) -> Self {
        self.cmf_threshold = cmf_threshold;
        self
    }

    /// Uses the configured gap threshold in ATR.
    #[must_use]
    pub const fn with_gap_atr(mut self, gap_atr: f64) -> Self {
        self.gap_atr = gap_atr;
        self
    }

    /// Builds a configuration from a timeframe in seconds.
    #[must_use]
    pub fn from_secs(timeframe_secs: u64) -> Option<Self> {
        NonZeroU64::new(timeframe_secs).map(Self::new)
    }

    /// The configured timeframe in seconds.
    #[must_use]
    pub const fn timeframe_secs(self) -> u64 {
        self.timeframe_secs.get()
    }

    /// The path window used by the extreme-stale event.
    #[must_use]
    pub const fn path_window(self) -> usize {
        self.path_window
    }
}

/// The extended events detected over one timeframe.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtendedEventSeries {
    events: Vec<EventRecord>,
}

/// Removes duplicate occurrences while preserving distinct measured values.
///
/// The event code already identifies the type, subtype, and source. The key
/// adds the bar, availability, direction, source, reference, reference value,
/// and primary value. Distinct threshold crossings and distinct measured
/// values must survive.
fn deduplicate_occurrences(events: &mut Vec<EventRecord>) {
    events.sort_by_key(|event| (event.available_bar_index, event.occurred_bar_index));
    let mut seen = BTreeSet::new();
    events.retain(|event| {
        seen.insert((
            event.timeframe_secs,
            event.event_code,
            event.occurred_bar_index,
            event.available_bar_index,
            event.direction_code,
            event.source_code,
            event.event_type.code(),
            event.event_subtype_code,
            event.reference_code,
            event.reference_value.map(f64::to_bits),
            event.primary_value.map(f64::to_bits),
        ))
    });
}

impl ExtendedEventSeries {
    /// An empty extended event batch.
    #[must_use]
    pub const fn empty() -> Self {
        Self { events: Vec::new() }
    }

    /// Computes every extended event over the candles and readings.
    #[must_use]
    pub fn compute(
        candles: &[Candle],
        readings: &Readings,
        extended: &ExtendedReadings,
        config: &ExtendedEventConfig,
    ) -> Self {
        Self::compute_with_scope(candles, readings, extended, config, &ComputeScope::all())
    }

    /// Computes only extended-event families owned by a bound model scope.
    #[must_use]
    pub fn compute_with_scope(
        candles: &[Candle],
        readings: &Readings,
        extended: &ExtendedReadings,
        config: &ExtendedEventConfig,
        scope: &ComputeScope,
    ) -> Self {
        let vwap = scope.owns_indicator("vwap");
        let profile = scope.owns_any_indicator(&["volume_profile", "balance_price"]);
        let participation =
            scope.owns_any_indicator(&["rvol", "volume_climax", "absorption", "volume_oscillator"]);
        let flow = scope.owns_any_indicator(&["obv", "cmf", "mfi", "ad_line"]);
        let levels = scope.owns_any_indicator(&[
            "keltner",
            "donchian",
            "bos_choch",
            "gap",
            "candle_anatomy",
            "level_strength",
            "swing_structure",
        ]);
        let sequence = scope.owns_indicator("pivot_sequence");
        let fibonacci = scope.owns_indicator("fibonacci");
        let band = scope.owns_indicator("horizontal_band");
        let families =
            scope.owns_any_indicator(&["momentum", "volatility_asymmetry", "downside_risk"]);
        let divergence = scope.owns_any_indicator(&["vwap", "volume_profile", "atr_term"]);
        let atr_divergence = scope.owns_indicator("atr_term");
        let signals = scope.owns_any_indicator(&[
            "atr_term",
            "range_expansion",
            "mar",
            "keltner",
            "donchian",
            "swing_structure",
            "level_strength",
            "aroon",
            "candle_anatomy",
            "candle_pattern",
            "gap",
            "path_efficiency",
            "direction_changes",
            "bars_since_extreme",
            "drawdown_atr",
            "range_position",
            "pivot_sequence",
            "bos_choch",
        ]);
        let trend_volatility =
            scope.owns_any_indicator(&["supertrend", "ichimoku", "bollinger_bands"]);
        let domain_events = scope.owns_any_indicator(&[
            "anchored_vwap",
            "rvol_time_of_day",
            "stochastic",
            "cci",
            "tsi",
            "force_index",
            "equal_highs_lows",
            "measured_move_targets",
            "chart_pattern",
            "confirmed_pivot_rejection",
            "high_activity_limited_progress",
            "opening_range_extension",
            "leadership_rotation",
        ]);
        let mut events = Vec::new();
        for bar in 0..candles.len() {
            let candle = candles[bar];
            // A zero ATR is a measured value: a level touched exactly still
            // emits a test, and only a missing ATR suppresses the event.
            let atr = readings.atr14.get(bar);
            if vwap {
                vwap_events(candles, extended, config, bar, candle, atr, &mut events);
            }
            if profile {
                profile_events(candles, readings, extended, config, bar, &mut events);
            }
            if participation {
                participation_events(candles, readings, extended, config, bar, &mut events);
            }
            if flow {
                flow_events(candles, extended, config, bar, &mut events);
            }
            if levels {
                level_extended_events(candles, readings, extended, config, bar, &mut events);
            }
            if sequence {
                structure_sequence_events(readings, extended, config, bar, &mut events);
            }
            if band {
                band_events(candles, readings, extended, config, bar, &mut events);
            }
            if families {
                families::events(extended, config, bar, &mut events);
            }
        }
        if fibonacci {
            fibonacci_events(candles, readings, extended, config, &mut events);
        }
        if divergence {
            divergence_events(readings, extended, config, &mut events);
        }
        if participation {
            participation_divergences(readings, extended, config, &mut events);
        }
        if flow {
            flow_divergences(readings, extended, config, &mut events);
        }
        if atr_divergence {
            atr_divergences(readings, extended, config, &mut events);
        }
        if signals {
            signals::compute(candles, readings, extended, config, &mut events);
        }
        if trend_volatility {
            trend_volatility::compute(candles, extended, config, &mut events);
        }
        if domain_events {
            domain_events::compute(candles, readings, extended, config, &mut events);
        }
        // A bound model scope may only publish its owned event codes. The
        // family-level gates above avoid unrelated computation, and this filter
        // guarantees a shared detector battery cannot leak another model's
        // events into a domain artifact.
        events.retain(|event| scope.needs_event(event.event_code));
        deduplicate_occurrences(&mut events);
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

    /// Every detected event.
    #[must_use]
    pub fn events(&self) -> &[EventRecord] {
        &self.events
    }
}

mod band;
mod divergence;
mod domain_events;
mod families;
mod fibonacci;
mod flow;
mod levels;
mod participation;
mod profile;
mod shared;
mod signals;
mod structure;
mod trend_volatility;
mod vwap;

#[cfg(test)]
mod row_signal_tests;
#[cfg(test)]
mod row_tests;
#[cfg(test)]
mod tests;

use self::band::band_events;
use self::divergence::{atr_divergences, divergence_events};
use self::fibonacci::fibonacci_events;
use self::flow::{flow_divergences, flow_events};
use self::levels::level_extended_events;
use self::participation::{participation_divergences, participation_events};
use self::profile::profile_events;
use self::structure::structure_sequence_events;
use self::vwap::vwap_events;

pub(crate) use divergence::divergence_subtype;
pub(crate) use shared::{
    cross_down_value, cross_up_value, push, push_confirmed, push_with_reference,
};

#[cfg(test)]
mod dedup_tests {
    use super::deduplicate_occurrences;
    use crate::events::{EventRecord, EventType};

    fn record(primary: f64, available: usize) -> EventRecord {
        EventRecord {
            event_code: 8,
            event_type: EventType::Signal,
            event_subtype_code: 1,
            source_code: 4,
            timeframe_secs: 300,
            occurred_bar_index: 5,
            available_bar_index: available,
            direction_code: 1,
            reference_code: None,
            primary_value: Some(primary),
            reference_value: Some(30.0),
        }
    }

    #[test]
    fn distinct_primary_values_and_availability_survive_deduplication() {
        let mut events = vec![
            record(10.0, 5),
            record(11.0, 5),
            record(10.0, 6),
            record(10.0, 5),
        ];
        deduplicate_occurrences(&mut events);
        assert_eq!(events.len(), 3);
        assert!(events.iter().any(|event| event.primary_value == Some(11.0)));
        assert!(events.iter().any(|event| event.available_bar_index == 6));
    }
}
