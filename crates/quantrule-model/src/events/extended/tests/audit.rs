//! Audit regression tests for ATR-free publication and configured thresholds.

use super::*;
use crate::events::extended::{
    flow_events, participation_events, profile_events, signals, vwap_events,
};

#[test]
fn a_doji_body_event_does_not_require_atr_history() {
    let candles = vec![candle(0, 100.0, 101.0, 99.0, 100.0, 10.0)];
    let events = compute(&candles);
    assert!(
        events
            .events()
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_CANDLE_DOJI
                && event.available_bar_index == 0),
        "a doji at the first closed bar must publish without ATR history"
    );
}

#[test]
fn a_deep_drawdown_crossing_emits_both_thresholds() {
    let candles = vec![
        candle(0, 100.0, 101.0, 99.0, 100.0, 10.0),
        candle(1, 100.0, 101.0, 90.0, 90.0, 10.0),
    ];
    let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
    let mut extended = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    extended.drawdown_atr = ReadingSeries::new(vec![Some(-0.5), Some(-2.5)]);
    let config = ExtendedEventConfig::from_secs(3600).expect("timeframe");
    let mut events = Vec::new();
    signals::compute(&candles, &readings, &extended, &config, &mut events);
    let references: Vec<f64> = events
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_DRAWDOWN_THRESHOLD)
        .filter_map(|event| event.reference_value)
        .collect();
    assert_eq!(references, vec![-1.0, -2.0]);
}

#[test]
fn vwap_cross_and_reclaim_publish_without_atr() {
    let config = ExtendedEventConfig::from_secs(3600).expect("timeframe");
    let candles = flat_candles();
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.vwap = series_at(candles.len(), &[(28, 101.0), (29, 99.0)]);
    let mut events = Vec::new();
    vwap_events(
        &candles,
        &extended,
        &config,
        29,
        candles[29],
        None,
        &mut events,
    );
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::LEVEL_VWAP_CROSS),
        "a VWAP cross must publish without ATR"
    );

    let mut candles = flat_candles();
    candles[29] = candle(29, 100.0, 101.0, 97.5, 98.0, 10.0);
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.vwap = ReadingSeries::new(vec![Some(99.0); candles.len()]);
    let mut events = Vec::new();
    vwap_events(
        &candles,
        &extended,
        &config,
        29,
        candles[29],
        None,
        &mut events,
    );
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_VWAP_RECLAIM),
        "a VWAP reclaim must publish without ATR"
    );

    let mut candles = flat_candles();
    candles[28] = candle(28, 98.0, 99.0, 97.5, 98.0, 10.0);
    candles[29] = candle(29, 100.0, 100.5, 98.0, 98.5, 10.0);
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.vwap = series_at(candles.len(), &[(28, 99.0), (29, 99.0)]);
    let mut events = Vec::new();
    vwap_events(
        &candles,
        &extended,
        &config,
        29,
        candles[29],
        None,
        &mut events,
    );
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_VWAP_REJECTION),
        "a VWAP rejection must publish without ATR"
    );
}

#[test]
fn profile_value_area_break_publishes_without_atr() {
    let mut candles = flat_candles();
    candles[29] = candle(29, 100.0, 102.0, 99.0, 101.0, 10.0);
    let mut readings = Readings::compute(&candles);
    readings.atr14 = ReadingSeries::new(vec![None; candles.len()]);
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.vah = series_at(candles.len(), &[(28, 101.0), (29, 100.0)]);
    extended.val = series_at(candles.len(), &[(28, 90.0), (29, 90.0)]);
    extended.poc = series_at(candles.len(), &[(29, 95.0)]);
    let mut events = Vec::new();
    profile_events(
        &candles,
        &readings,
        &extended,
        &event_config(),
        29,
        &mut events,
    );
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::LEVEL_PROFILE_VA_BREAK),
        "a profile value-area break must publish without ATR"
    );
}

#[test]
fn a_donchian_signal_breakout_publishes_without_atr() {
    let mut candles = flat_candles();
    candles[29] = candle(29, 100.0, 102.5, 99.0, 102.0, 10.0);
    let mut readings = Readings::compute(&candles);
    readings.atr14 = ReadingSeries::new(vec![None; candles.len()]);
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.donchian_upper = series_at(candles.len(), &[(28, 101.0), (29, 101.0)]);
    extended.donchian_lower = series_at(candles.len(), &[(28, 99.0), (29, 99.0)]);
    let mut events = Vec::new();
    signals::compute(&candles, &readings, &extended, &event_config(), &mut events);
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_DONCHIAN_BREAKOUT),
        "the Donchian signal breakout must publish without ATR"
    );
}

#[test]
fn a_zero_atr_flat_series_emits_a_level_test() {
    let candles: Vec<Candle> = (0..30)
        .map(|index| candle(index, 100.0, 100.0, 100.0, 100.0, 10.0))
        .collect();
    let events = compute(&candles);
    assert!(
        events.events().iter().any(|event| {
            event.event_code == codes::LEVEL_VWAP_TEST && event.occurred_bar_index == 29
        }),
        "a zero ATR is a measured value and the exact VWAP test must emit"
    );
}

#[test]
fn absorption_names_the_nearer_of_vwap_and_poc() {
    let candles = flat_candles();
    let readings = Readings::compute(&candles);
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.vwap = series_at(candles.len(), &[(29, 110.0)]);
    extended.poc = series_at(candles.len(), &[(29, 100.0)]);
    extended.absorption_flag = series_at(candles.len(), &[(29, 1.0)]);
    extended.absorption_direction = series_at(candles.len(), &[(29, 1.0)]);
    extended.absorption_strength = series_at(candles.len(), &[(29, 2.0)]);
    let mut events = Vec::new();
    participation_events(
        &candles,
        &readings,
        &extended,
        &event_config(),
        29,
        &mut events,
    );
    let event = events
        .iter()
        .find(|event| event.event_code == codes::LEVEL_ABSORPTION_TEST)
        .expect("the absorption test");
    assert_eq!(event.reference_value, Some(100.0));
}

#[test]
fn a_configured_cmf_threshold_changes_the_event() {
    let candles = flat_candles();
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.cmf = ReadingSeries::new(vec![Some(0.1), Some(0.25)]);
    let default = event_config();
    let mut events = Vec::new();
    flow_events(&candles[..2], &extended, &default, 1, &mut events);
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_CMF_THRESHOLD)
    );

    let raised = default.with_cmf_threshold(0.3);
    let mut events = Vec::new();
    flow_events(&candles[..2], &extended, &raised, 1, &mut events);
    assert!(
        events
            .iter()
            .all(|event| event.event_code != codes::SIGNAL_CMF_THRESHOLD),
        "a CMF below the configured threshold is not a threshold event"
    );
}

#[test]
fn a_configured_gap_threshold_changes_the_event() {
    let mut candles = flat_candles();
    candles[29] = candle(29, 100.0, 104.0, 100.0, 103.0, 10.0);
    let readings = Readings::compute(&candles);
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.gap_atr = series_at(candles.len(), &[(29, 0.6)]);
    let default = event_config();
    let mut events = Vec::new();
    signals::compute(&candles, &readings, &extended, &default, &mut events);
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_GAP_CONTINUATION)
    );

    let raised = default.with_gap_atr(0.7);
    let mut events = Vec::new();
    signals::compute(&candles, &readings, &extended, &raised, &mut events);
    assert!(
        events
            .iter()
            .all(|event| event.event_code != codes::SIGNAL_GAP_CONTINUATION),
        "a gap below the configured threshold is not a gap event"
    );
}

#[test]
fn vwap_cross_equality_is_not_a_cross() {
    let config = ExtendedEventConfig::from_secs(3600).expect("timeframe");
    for previous in [99.0, 101.0] {
        let candles = vec![
            candle(0, previous, previous, previous, previous, 10.0),
            candle(1, 100.0, 100.0, 100.0, 100.0, 10.0),
        ];
        let mut extended = ExtendedReadings::empty(2);
        extended.vwap = series_at(2, &[(0, 100.0), (1, 100.0)]);
        let mut events = Vec::new();
        vwap_events(
            &candles,
            &extended,
            &config,
            1,
            candles[1],
            Some(1.0),
            &mut events,
        );
        assert!(
            events
                .iter()
                .all(|event| event.event_code != codes::LEVEL_VWAP_CROSS),
            "a close equal to VWAP is not a cross: {events:?}"
        );
    }
}

#[test]
fn sign_change_events_publish_neutral_direction_on_zero() {
    let config = ExtendedEventConfig::from_secs(3600).expect("timeframe");
    let candles = flat_candles();

    let mut flow = ExtendedReadings::empty(candles.len());
    flow.obv_slope = series_at(candles.len(), &[(28, 1.0), (29, 0.0)]);
    let mut events = Vec::new();
    flow_events(&candles, &flow, &config, 29, &mut events);
    let obv = events
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_OBV_SLOPE)
        .expect("the zero OBV-slope transition");
    assert_eq!(obv.direction_code, 0, "{obv:?}");

    let mut vwap = ExtendedReadings::empty(candles.len());
    vwap.vwap = ReadingSeries::new(vec![Some(100.0); candles.len()]);
    vwap.vwap_slope = series_at(candles.len(), &[(28, 1.0), (29, 0.0)]);
    let mut events = Vec::new();
    vwap_events(
        &candles,
        &vwap,
        &config,
        29,
        candles[29],
        Some(1.0),
        &mut events,
    );
    let vwap_slope = events
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_VWAP_SLOPE)
        .expect("the zero VWAP-slope transition");
    assert_eq!(vwap_slope.direction_code, 0, "{vwap_slope:?}");

    let readings = Readings::compute(&candles);
    let mut profile = ExtendedReadings::empty(candles.len());
    profile.profile_skew = series_at(candles.len(), &[(28, 0.5), (29, 0.0)]);
    let mut events = Vec::new();
    profile_events(&candles, &readings, &profile, &config, 29, &mut events);
    let skew = events
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_PROFILE_SKEW)
        .expect("the zero profile-skew transition");
    assert_eq!(skew.direction_code, 0, "{skew:?}");
}

#[test]
fn profile_events_suppress_only_the_identical_same_bar_observation() {
    let candles = flat_candles();
    let mut readings = Readings::compute(&candles);
    readings.atr14 = series_at(candles.len(), &[(29, 1.0)]);
    let mut extended = ExtendedReadings::empty(candles.len());
    // The POC and session-POC tests would emit the same close/level
    // observation on bar 29; the dedup index keeps only the first event.
    extended.poc = series_at(candles.len(), &[(29, 100.5)]);
    extended.session_profile_poc = series_at(candles.len(), &[(29, 100.5)]);
    // A different reference level on the same bar is a distinct observation.
    extended.vah = series_at(candles.len(), &[(29, 101.0)]);
    let mut events = Vec::new();
    profile_events(
        &candles,
        &readings,
        &extended,
        &event_config(),
        29,
        &mut events,
    );
    let profile: Vec<_> = events
        .iter()
        .filter(|event| event.source_code == 20)
        .collect();
    assert_eq!(profile.len(), 2, "{profile:?}");
    assert_eq!(profile[0].event_code, codes::LEVEL_PROFILE_POC_TEST);
    assert_eq!(profile[1].event_code, codes::LEVEL_PROFILE_VAH_TEST);
}

#[test]
fn a_profile_poc_cross_is_strict_and_reports_the_crossing_direction() {
    let case = |previous_close: f64, previous_poc: f64, close: f64, poc: f64| {
        let candles = [
            candle(
                0,
                previous_close,
                previous_close,
                previous_close,
                previous_close,
                10.0,
            ),
            candle(1, close, close, close, close, 10.0),
        ];
        let readings = Readings::compute(&candles);
        let mut extended = ExtendedReadings::empty(2);
        extended.poc = ReadingSeries::new(vec![Some(previous_poc), Some(poc)]);
        let mut events = Vec::new();
        profile_events(
            &candles,
            &readings,
            &extended,
            &event_config(),
            1,
            &mut events,
        );
        events
            .iter()
            .find(|event| event.event_code == codes::SIGNAL_PROFILE_POC_CROSS)
            .map(|event| event.direction_code)
    };
    assert_eq!(case(99.0, 100.0, 101.0, 100.0), Some(1));
    assert_eq!(case(101.0, 100.0, 99.0, 100.0), Some(-1));
    assert_eq!(case(99.0, 100.0, 100.0, 100.0), None);
    assert_eq!(case(101.0, 100.0, 100.0, 100.0), None);
}
