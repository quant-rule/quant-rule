use super::{
    EMA20_REFERENCE_CODE, EMA20_SOURCE_CODE, EMA50_REFERENCE_CODE, LevelEventConfig,
    LevelEventSeries, LevelSubtype, MAJOR_PIVOT_SOURCE_CODE, MINOR_PIVOT_SOURCE_CODE,
    PROXIMITY_ATR_FRACTION,
};
use crate::input::LevelEventSettings;
use crate::readings::{PivotSeries, ReadingSeries, Readings};
use quantrule_data::Candle;
use std::num::NonZeroU64;

fn candle(series_index: u64, timestamp: i64, high: f64, low: f64, close: f64) -> Candle {
    Candle::new(series_index, timestamp, close, high, low, close, Some(10.0))
        .expect("the test candle is valid")
}

fn candles_from(rows: &[(f64, f64, f64)]) -> Vec<Candle> {
    rows.iter()
        .enumerate()
        .map(|(index, (high, low, close))| candle(index as u64, index as i64, *high, *low, *close))
        .collect()
}

fn monotonic_candles() -> Vec<Candle> {
    candles_from(&[
        (100.5, 99.5, 100.0),
        (101.5, 100.5, 101.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
    ])
}

fn series_from(len: usize, value: impl Fn(usize) -> Option<f64>) -> ReadingSeries {
    ReadingSeries::new((0..len).map(value).collect())
}

fn readings_with(
    candles: &[Candle],
    ema20: impl Fn(usize) -> Option<f64>,
    ema50: impl Fn(usize) -> Option<f64>,
    ema200: impl Fn(usize) -> Option<f64>,
    atr14: impl Fn(usize) -> Option<f64>,
) -> Readings {
    let len = candles.len();
    Readings {
        ema20: series_from(len, ema20),
        ema50: series_from(len, ema50),
        ema200: series_from(len, ema200),
        rsi14: series_from(len, |_| None),
        atr14: series_from(len, atr14),
        rvol20: series_from(len, |_| None),
        pivots: PivotSeries::compute(candles),
    }
}

fn flat_readings(candles: &[Candle], ema20: Option<f64>, atr: Option<f64>) -> Readings {
    readings_with(candles, |_| ema20, |_| None, |_| None, |_| atr)
}

fn config() -> LevelEventConfig {
    LevelEventConfig::new(NonZeroU64::new(300).expect("a non-zero timeframe"))
}

fn event_for(
    series: &LevelEventSeries,
    bar: usize,
    reference_code: u32,
) -> Option<&crate::events::EventRecord> {
    series.events().iter().find(|event| {
        event.available_bar_index == bar && event.reference_code == Some(reference_code)
    })
}

#[test]
fn a_test_emits_when_the_range_touches_the_zone_without_a_cross() {
    let candles = monotonic_candles();
    let mut readings = flat_readings(&candles, Some(100.0), Some(10.0));
    readings.ema20 = series_from(candles.len(), |bar| (bar >= 1).then_some(100.0));
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    let event = event_for(&events, 1, EMA20_REFERENCE_CODE).expect("a test event");
    assert_eq!(event.event_type.code(), 1);
    assert_eq!(event.event_subtype_code, LevelSubtype::Test.code());
    assert_eq!(event.source_code, EMA20_SOURCE_CODE);
    assert_eq!(event.direction_code, 1);
    assert_eq!(event.timeframe_secs, 300);
    assert_eq!(event.occurred_bar_index, 1);
    assert_eq!(event.available_bar_index, 1);
    assert_eq!(event.reference_value, Some(100.0));
    assert_eq!(event.primary_value, Some(101.0));
}

#[test]
fn a_cross_emits_when_the_close_finishes_inside_the_proximity_band() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (99.5, 98.5, 99.0),
        (101.5, 100.5, 101.0),
    ]);
    let readings = readings_with(
        &candles,
        |bar| (bar == 2).then_some(100.0),
        |_| None,
        |_| None,
        |_| Some(10.0),
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    let event = event_for(&events, 2, EMA20_REFERENCE_CODE).expect("a cross event");
    assert_eq!(event.event_subtype_code, LevelSubtype::Cross.code());
    assert_eq!(event.direction_code, 1);
}

#[test]
fn a_break_takes_precedence_over_cross_and_test() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (99.5, 98.5, 99.0),
        (103.5, 101.5, 103.0),
    ]);
    let readings = readings_with(
        &candles,
        |bar| (bar == 2).then_some(100.0),
        |_| None,
        |_| None,
        |_| Some(10.0),
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    let event = event_for(&events, 2, EMA20_REFERENCE_CODE).expect("a break event");
    assert_eq!(event.event_subtype_code, LevelSubtype::Break.code());
    assert_eq!(event.direction_code, 1);
}

#[test]
fn a_larger_break_distance_turns_a_break_into_a_cross() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (99.5, 98.5, 99.0),
        (103.5, 101.5, 103.0),
    ]);
    let readings = readings_with(
        &candles,
        |bar| (bar == 2).then_some(100.0),
        |_| None,
        |_| None,
        |_| Some(10.0),
    );
    let settings = LevelEventSettings {
        break_atr: 0.4,
        ..LevelEventSettings::DEFAULT
    };
    let config = LevelEventConfig::with_settings(
        NonZeroU64::new(300).expect("a non-zero timeframe"),
        settings,
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config);

    let event = event_for(&events, 2, EMA20_REFERENCE_CODE).expect("a cross event");
    assert_eq!(event.event_subtype_code, LevelSubtype::Cross.code());
}

#[test]
fn a_test_is_a_bar_range_intersection_not_a_close_distance() {
    // The bar trades through the level but closes five ATR-fractions away.
    // The registry formula measures the bar range: low <= level + band and
    // high >= level - band, so this is a test. A formula that measured
    // abs(close - level) would publish nothing.
    let candles = candles_from(&[(100.5, 99.5, 100.0), (106.0, 98.0, 105.0)]);
    let readings = readings_with(
        &candles,
        |_| Some(100.0),
        |_| None,
        |_| None,
        |_| Some(10.0),
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config());
    let event = event_for(&events, 1, EMA20_REFERENCE_CODE).expect("a test event");
    assert_eq!(event.event_subtype_code, LevelSubtype::Test.code());
    assert_eq!(event.direction_code, 1);
}

#[test]
fn a_cross_compares_the_previous_close_with_the_current_level() {
    // The level moves from 100 to 99 while the previous close is 100 and the
    // current close is 99.5. The implemented predicate uses the current
    // level, so there is no cross. Comparing the previous close with the
    // previous level would emit one.
    let candles = candles_from(&[(100.5, 99.5, 100.0), (99.6, 99.4, 99.5)]);
    let readings = readings_with(
        &candles,
        |bar| (bar == 0).then_some(100.0).or((bar == 1).then_some(99.0)),
        |_| None,
        |_| None,
        |_| Some(0.1),
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config());
    assert!(
        event_for(&events, 1, EMA20_REFERENCE_CODE).is_none(),
        "a cross was emitted without a previous-close crossing"
    );
}

#[test]
fn a_break_requires_the_previous_close_to_cross_the_level() {
    // Two closes are beyond the level, but the previous close was already
    // beyond it. The implemented break predicate requires a cross and then
    // the current close beyond the break distance; a two-bar-beyond formula
    // would emit a break here.
    let candles = candles_from(&[(101.5, 100.5, 101.0), (102.5, 101.5, 102.0)]);
    let readings = readings_with(&candles, |_| Some(100.0), |_| None, |_| None, |_| Some(1.0));
    let settings = LevelEventSettings {
        break_atr: 0.5,
        ..LevelEventSettings::DEFAULT
    };
    let config = LevelEventConfig::with_settings(
        NonZeroU64::new(300).expect("a non-zero timeframe"),
        settings,
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config);
    assert!(
        event_for(&events, 1, EMA20_REFERENCE_CODE).is_none(),
        "a break was emitted without a previous-close crossing"
    );
}

#[test]
fn disabling_ema_references_suppresses_ema_events() {
    let candles = monotonic_candles();
    let mut readings = flat_readings(&candles, Some(100.0), Some(10.0));
    readings.ema20 = series_from(candles.len(), |bar| (bar >= 1).then_some(100.0));
    let settings = LevelEventSettings {
        ema: false,
        ..LevelEventSettings::DEFAULT
    };
    let config = LevelEventConfig::with_settings(
        NonZeroU64::new(300).expect("a non-zero timeframe"),
        settings,
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config);
    assert!(event_for(&events, 1, EMA20_REFERENCE_CODE).is_none());
}

#[test]
fn a_cross_takes_precedence_over_a_test() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (99.5, 98.5, 99.0),
        (101.5, 100.5, 101.0),
    ]);
    let readings = readings_with(
        &candles,
        |bar| (bar == 2).then_some(100.0),
        |_| None,
        |_| None,
        |_| Some(10.0),
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    let event = event_for(&events, 2, EMA20_REFERENCE_CODE).expect("a cross event");
    assert_eq!(event.event_subtype_code, LevelSubtype::Cross.code());
}

#[test]
fn direction_records_the_side_of_the_close() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (100.5, 99.5, 100.0),
        (100.5, 99.5, 100.0),
        (100.5, 99.5, 100.0),
    ]);
    let mut readings = flat_readings(&candles, Some(100.0), Some(10.0));
    readings.ema20 = series_from(candles.len(), |bar| (bar >= 1).then_some(100.0));
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    assert_eq!(
        event_for(&events, 1, EMA20_REFERENCE_CODE).map(|event| event.direction_code),
        Some(0)
    );
}

#[test]
fn a_missing_atr_produces_no_level_event() {
    let candles = monotonic_candles();
    let mut readings = flat_readings(&candles, Some(100.0), None);
    readings.ema20 = series_from(candles.len(), |bar| (bar >= 1).then_some(100.0));
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    assert!(events.is_empty());
}

#[test]
fn a_zero_atr_is_a_measured_value_and_a_test_at_the_level_is_emitted() {
    let candles = candles_from(&[(101.0, 100.0, 101.0), (100.0, 100.0, 100.0)]);
    let mut readings = flat_readings(&candles, Some(100.0), Some(0.0));
    readings.ema20 = series_from(candles.len(), |bar| (bar >= 1).then_some(100.0));
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    let event = event_for(&events, 1, EMA20_REFERENCE_CODE).expect("a test event");
    assert_eq!(event.event_subtype_code, LevelSubtype::Test.code());
    assert_eq!(event.direction_code, 0);
    assert_eq!(event.reference_value, Some(100.0));
}

#[test]
fn at_most_one_event_per_reference_per_bar() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (101.5, 100.5, 101.0),
        (101.5, 100.5, 101.0),
    ]);
    let mut readings = flat_readings(&candles, Some(100.0), Some(10.0));
    readings.ema20 = series_from(candles.len(), |bar| (bar >= 1).then_some(100.0));
    readings.ema50 = series_from(candles.len(), |bar| (bar >= 1).then_some(100.0));
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    let mut keys: Vec<(usize, u32)> = events
        .events()
        .iter()
        .map(|event| {
            (
                event.available_bar_index,
                event.reference_code.expect("a reference"),
            )
        })
        .collect();
    keys.sort_unstable();
    for pair in keys.windows(2) {
        assert_ne!(pair[0], pair[1], "a reference emitted twice on one bar");
    }
    assert_eq!(events.events_at(1).count(), 2);
    assert_eq!(events.events_at(2).count(), 2);
}

#[test]
fn an_empty_series_has_no_events() {
    let candles = Vec::new();
    let readings = readings_with(&candles, |_| None, |_| None, |_| None, |_| None);
    let events = LevelEventSeries::compute(&candles, &readings, &config());
    assert!(events.is_empty());
    assert_eq!(events.len(), 0);
    assert_eq!(events.latest(), None);
}

#[test]
fn a_single_candle_has_no_events() {
    let candles = candles_from(&[(100.5, 99.5, 100.0)]);
    let readings = Readings::compute(&candles);
    let events = LevelEventSeries::compute(&candles, &readings, &config());
    assert!(events.is_empty());
}

#[test]
fn a_swing_level_is_not_used_before_it_becomes_available() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (101.5, 100.5, 101.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
        (104.5, 103.5, 104.0),
        (105.5, 104.5, 105.0),
        (104.5, 103.5, 104.0),
        (103.5, 102.5, 103.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
        (104.5, 103.5, 104.0),
    ]);
    let readings = readings_with(&candles, |_| None, |_| None, |_| None, |_| Some(20.0));
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    let swing_events: Vec<_> = events
        .events()
        .iter()
        .filter(|event| event.reference_code.is_some_and(|code| code >= 1001))
        .collect();
    assert!(
        !swing_events.is_empty(),
        "the fixture should produce a swing event"
    );
    for event in &swing_events {
        assert!(
            event.available_bar_index >= 7,
            "a swing level was used before its availability bar"
        );
    }
    let first = swing_events
        .iter()
        .find(|event| event.available_bar_index == 7)
        .expect("the minor high becomes available at bar 7");
    assert_eq!(first.source_code, MINOR_PIVOT_SOURCE_CODE);
    assert_eq!(first.reference_code, Some(1001));
}

#[test]
fn a_major_swing_level_uses_the_major_source_code() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (101.5, 100.5, 101.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
        (104.5, 103.5, 104.0),
        (105.5, 104.5, 105.0),
        (104.5, 103.5, 104.0),
        (103.5, 102.5, 103.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
        (104.5, 103.5, 104.0),
    ]);
    let readings = readings_with(&candles, |_| None, |_| None, |_| None, |_| Some(20.0));
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    assert!(events.events().iter().any(|event| {
        event.available_bar_index == 10
            && event.source_code == MAJOR_PIVOT_SOURCE_CODE
            && event.reference_code == Some(1003)
    }));
}

#[test]
fn the_reference_set_is_bounded_to_seven_per_bar() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (101.5, 100.5, 101.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
        (104.5, 103.5, 104.0),
        (105.5, 104.5, 105.0),
        (104.5, 103.5, 104.0),
        (103.5, 102.5, 103.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
        (104.5, 103.5, 104.0),
    ]);
    let readings = readings_with(
        &candles,
        |_| Some(100.0),
        |_| Some(100.0),
        |_| Some(100.0),
        |_| Some(20.0),
    );
    let events = LevelEventSeries::compute(&candles, &readings, &config());

    for bar in 0..candles.len() {
        assert!(events.events_at(bar).count() <= 7);
    }
}

#[test]
fn later_candles_do_not_change_earlier_events() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (101.5, 100.5, 101.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
        (104.5, 103.5, 104.0),
        (105.5, 104.5, 105.0),
        (104.5, 103.5, 104.0),
        (103.5, 102.5, 103.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
        (104.5, 103.5, 104.0),
    ]);
    let readings = readings_with(
        &candles,
        |_| Some(100.0),
        |_| Some(100.0),
        |_| Some(100.0),
        |_| Some(20.0),
    );
    let full = LevelEventSeries::compute(&candles, &readings, &config());

    for length in 0..candles.len() {
        let prefix = &candles[..length];
        let prefix_readings = readings_with(
            prefix,
            |_| Some(100.0),
            |_| Some(100.0),
            |_| Some(100.0),
            |_| Some(20.0),
        );
        let partial = LevelEventSeries::compute(prefix, &prefix_readings, &config());
        let expected: Vec<_> = full
            .events()
            .iter()
            .filter(|event| event.available_bar_index < length)
            .copied()
            .collect();
        assert_eq!(partial.events(), expected.as_slice());
    }
}

#[test]
fn the_detector_is_deterministic() {
    let candles = candles_from(&[
        (100.5, 99.5, 100.0),
        (101.5, 100.5, 101.0),
        (102.5, 101.5, 102.0),
        (103.5, 102.5, 103.0),
    ]);
    let readings = readings_with(
        &candles,
        |_| Some(100.0),
        |_| Some(100.0),
        |_| Some(100.0),
        |_| Some(20.0),
    );
    let first = LevelEventSeries::compute(&candles, &readings, &config());
    let second = LevelEventSeries::compute(&candles, &readings, &config());
    assert_eq!(first, second);
}

#[test]
fn the_proximity_fraction_is_the_contract_value() {
    assert_eq!(PROXIMITY_ATR_FRACTION, 0.2);
    assert_eq!(EMA50_REFERENCE_CODE, 2);
}
