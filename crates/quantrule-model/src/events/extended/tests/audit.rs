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

#[test]
fn cmf_cross_direction_follows_the_cross_not_the_candle_body() {
    let config = ExtendedEventConfig::from_secs(3600).expect("timeframe");
    let cases = [
        (
            vec![Some(-0.1), Some(0.1)],
            candle(1, 102.0, 103.0, 99.0, 100.0, 10.0),
            1,
            "cross-up on a red candle",
        ),
        (
            vec![Some(0.1), Some(-0.1)],
            candle(1, 100.0, 103.0, 99.0, 101.0, 10.0),
            -1,
            "cross-down on a green candle",
        ),
        (
            vec![Some(-0.1), Some(0.1)],
            candle(1, 100.0, 103.0, 99.0, 100.0, 10.0),
            1,
            "cross-up on a doji candle",
        ),
    ];
    for (cmf, current, expected, label) in cases {
        let candles = vec![candle(0, 100.0, 101.0, 99.0, 100.0, 10.0), current];
        let mut extended = ExtendedReadings::empty(candles.len());
        extended.cmf = ReadingSeries::new(cmf);
        let mut events = Vec::new();
        flow_events(&candles, &extended, &config, 1, &mut events);
        let event = events
            .iter()
            .find(|event| event.event_code == codes::SIGNAL_CMF_CROSS)
            .expect("the CMF cross event");
        assert_eq!(event.direction_code, expected, "{label}: {event:?}");
    }
}

#[test]
fn measured_move_target_identity_is_the_numeric_target_price() {
    let mut candles: Vec<Candle> = (0..61)
        .map(|index| candle(index, 98.0, 100.0, 95.0, 98.0, 10.0))
        .collect();
    candles[5] = candle(5, 98.0, 100.0, 90.0, 98.0, 10.0);
    candles[15] = candle(15, 98.0, 110.0, 95.0, 105.0, 10.0);
    candles[21] = candle(21, 100.0, 132.0, 95.0, 100.0, 10.0);
    candles[23] = candle(23, 98.0, 132.0, 95.0, 100.0, 10.0);
    for (index, item) in candles.iter_mut().enumerate().take(45).skip(24) {
        *item = candle(index as u64, 103.0, 104.0, 101.0, 103.0, 10.0);
    }
    candles[30] = candle(30, 103.0, 104.0, 100.0, 103.0, 10.0);
    candles[45] = candle(45, 103.0, 115.0, 101.0, 113.0, 10.0);
    for (index, item) in candles.iter_mut().enumerate().take(61).skip(46) {
        *item = candle(index as u64, 103.0, 104.0, 101.0, 103.0, 10.0);
    }
    candles[55] = candle(55, 103.0, 132.0, 101.0, 103.0, 10.0);

    let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
    let extended = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    assert_eq!(extended.measured_move_target.get(20), Some(130.0));
    assert_eq!(extended.measured_move_target.get(21), Some(130.0));
    assert_eq!(extended.measured_move_target_state.get(21), Some(1.0));
    assert_eq!(extended.measured_move_target.get(35), Some(90.0));
    assert_eq!(extended.measured_move_target.get(50), Some(130.0));
    assert_eq!(
        extended.measured_move_target_state.get(50),
        Some(1.0),
        "the numeric target keeps its sticky hit state across pair changes"
    );

    let events = compute(&candles).events().to_vec();
    let hits: Vec<_> = events
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_MEASURED_MOVE_TARGET_HIT)
        .collect();
    assert_eq!(hits.len(), 1, "one numeric target emits one hit: {hits:?}");
    assert_eq!(hits[0].occurred_bar_index, 21);
    let tests: Vec<_> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_MEASURED_MOVE_TARGET_TEST)
        .collect();
    assert_eq!(
        tests.len(),
        1,
        "one numeric target emits one test: {tests:?}"
    );
    assert_eq!(tests[0].occurred_bar_index, 21);
}

#[test]
fn profile_va_reentry_requires_close_inside_the_value_area() {
    let config = event_config();
    let cases = [
        (120.0, 90.0, -1_i8),
        (120.0, 70.0, 0_i8),
        (70.0, 90.0, 1_i8),
        (70.0, 110.0, 0_i8),
    ];
    for (previous_close, close, expected) in cases {
        let mut candles = flat_candles();
        candles[0] = candle(
            0,
            previous_close,
            previous_close,
            previous_close,
            previous_close,
            10.0,
        );
        candles[1] = candle(1, close, close, close, close, 10.0);
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let mut extended = ExtendedReadings::empty(candles.len());
        extended.vah = series_at(candles.len(), &[(0, 100.0), (1, 100.0)]);
        extended.val = series_at(candles.len(), &[(0, 80.0), (1, 80.0)]);
        let mut events = Vec::new();
        profile_events(&candles, &readings, &extended, &config, 1, &mut events);
        let reentries: Vec<_> = events
            .iter()
            .filter(|event| event.event_code == codes::LEVEL_PROFILE_VA_REENTRY)
            .collect();
        if expected == 0 {
            assert!(
                reentries.is_empty(),
                "close {close} after {previous_close} must not emit a re-entry: {reentries:?}"
            );
        } else {
            assert_eq!(reentries.len(), 1, "close {close} after {previous_close}");
            assert_eq!(reentries[0].direction_code, expected);
            let expected_reference = if expected < 0 { 100.0 } else { 80.0 };
            assert_eq!(reentries[0].primary_value, Some(close));
            assert_eq!(reentries[0].reference_value, Some(expected_reference));
        }
    }
}

#[test]
fn ichimoku_cloud_break_publishes_boundary_as_primary_and_close_as_reference() {
    let mut candles = flat_candles();
    candles[4] = candle(4, 100.0, 100.5, 99.5, 100.0, 1.0);
    candles[5] = candle(5, 100.0, 103.0, 99.5, 102.0, 1.0);
    let mut extended = ExtendedReadings::empty(6);
    extended.ichimoku_cloud_upper = series_at(6, &[(4, 101.0), (5, 101.0)]);
    extended.ichimoku_cloud_lower = series_at(6, &[(4, 99.0), (5, 99.0)]);
    let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
    let mut events = Vec::new();
    super::super::trend_volatility::compute(&candles, &extended, &config, &mut events);
    let event = events
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_ICHIMOKU_CLOUD_BREAK)
        .expect("the upper cloud break");
    assert_eq!(event.direction_code, 1);
    assert_eq!(event.primary_value, Some(101.0));
    assert_eq!(event.reference_value, Some(102.0));

    let mut down = flat_candles();
    down[4] = candle(4, 100.0, 100.5, 99.5, 100.0, 1.0);
    down[5] = candle(5, 100.0, 100.5, 97.0, 98.0, 1.0);
    let mut events = Vec::new();
    super::super::trend_volatility::compute(&down, &extended, &config, &mut events);
    let event = events
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_ICHIMOKU_CLOUD_BREAK)
        .expect("the lower cloud break");
    assert_eq!(event.direction_code, -1);
    assert_eq!(event.primary_value, Some(99.0));
    assert_eq!(event.reference_value, Some(98.0));
}

fn rejection_series(rows: &[(f64, f64, f64)]) -> Vec<Candle> {
    rows.iter()
        .enumerate()
        .map(|(index, (high, low, close))| candle(index as u64, *close, *high, *low, *close, 10.0))
        .collect()
}

fn high_then_low_rejection_candles() -> Vec<Candle> {
    let mut rows = vec![(10.0, 9.0, 9.5); 5];
    rows.push((20.0, 9.5, 15.0));
    rows.extend([(12.0, 9.0, 10.0); 6]);
    rows.push((10.0, 5.0, 8.0));
    rows.extend([(9.0, 8.0, 8.5); 5]);
    rows.push((21.0, 15.0, 19.5));
    rows.extend([(9.0, 8.0, 8.5); 2]);
    rejection_series(&rows)
}

fn low_then_high_rejection_candles() -> Vec<Candle> {
    let mut rows = vec![(82.0, 80.0, 81.0); 5];
    rows.push((80.5, 70.0, 75.0));
    rows.extend([(82.0, 78.0, 80.0); 6]);
    rows.push((90.0, 79.0, 85.0));
    rows.extend([(85.0, 78.0, 80.0); 5]);
    rows.push((76.0, 68.0, 70.5));
    rows.extend([(85.0, 78.0, 80.0); 2]);
    rejection_series(&rows)
}

fn rejection_events(candles: &[Candle], atr: f64) -> Vec<EventRecord> {
    let mut readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    readings.atr14 = ReadingSeries::new(vec![Some(atr); candles.len()]);
    let extended = ExtendedReadings::compute(candles, &readings, &ExtendedConfig::DEFAULT);
    let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
    ExtendedEventSeries::compute(candles, &readings, &extended, &config)
        .events()
        .iter()
        .filter(|event| {
            matches!(
                event.event_code,
                codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_HIGH
                    | codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_LOW
            )
        })
        .copied()
        .collect()
}

#[test]
fn confirmed_pivot_rejection_high_emits_after_a_later_low() {
    let events = rejection_events(&high_then_low_rejection_candles(), 2.0);
    assert_eq!(events.len(), 1, "{events:?}");
    let event = events[0];
    assert_eq!(
        event.event_code,
        codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_HIGH
    );
    assert_eq!(event.direction_code, -1);
    assert_eq!(event.occurred_bar_index, 18);
    assert_eq!(event.available_bar_index, 18);
    assert_eq!(event.primary_value, Some(19.5));
    assert_eq!(event.reference_value, Some(2.0));
}

#[test]
fn confirmed_pivot_rejection_low_emits_after_a_later_high() {
    let events = rejection_events(&low_then_high_rejection_candles(), 2.0);
    assert_eq!(events.len(), 1, "{events:?}");
    let event = events[0];
    assert_eq!(
        event.event_code,
        codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_LOW
    );
    assert_eq!(event.direction_code, 1);
    assert_eq!(event.occurred_bar_index, 18);
    assert_eq!(event.available_bar_index, 18);
    assert_eq!(event.primary_value, Some(70.5));
    assert_eq!(event.reference_value, Some(2.0));
}

#[test]
fn confirmed_pivot_rejection_high_wins_the_same_bar_tie() {
    let mut rows = vec![(10.0, 9.0, 9.5); 5];
    rows.push((20.0, 9.5, 15.0));
    rows.extend([(12.0, 9.0, 10.0); 6]);
    rows.push((10.0, 5.0, 8.0));
    rows.extend([(9.0, 8.0, 8.5); 5]);
    rows.push((22.0, 3.0, 12.0));
    rows.extend([(9.0, 8.0, 8.5); 2]);
    let events = rejection_events(&rejection_series(&rows), 20.0);
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(
        events[0].event_code,
        codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_HIGH
    );
    assert_eq!(events[0].direction_code, -1);
    assert_eq!(events[0].primary_value, Some(12.0));
    assert_eq!(events[0].reference_value, Some(20.0));
}

#[test]
fn confirmed_pivot_rejection_events_are_causal_and_deterministic() {
    let candles = high_then_low_rejection_candles();
    let full = rejection_events(&candles, 2.0);
    let again = rejection_events(&candles, 2.0);
    assert_eq!(full, again);
    let prefix = rejection_events(&candles[..19], 2.0);
    assert_eq!(full, prefix);
}

#[test]
fn bollinger_breakout_publishes_band_as_primary_and_close_as_reference() {
    let mut candles = flat_candles();
    candles[4] = candle(4, 100.0, 100.5, 99.5, 100.0, 1.0);
    candles[5] = candle(5, 100.0, 103.0, 99.5, 102.0, 1.0);
    let mut extended = ExtendedReadings::empty(6);
    extended.bollinger_upper = series_at(6, &[(4, 101.0), (5, 101.0)]);
    extended.bollinger_lower = series_at(6, &[(4, 99.0), (5, 99.0)]);
    let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
    let mut events = Vec::new();
    super::super::trend_volatility::compute(&candles, &extended, &config, &mut events);
    let event = events
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_BOLLINGER_BREAKOUT)
        .expect("the upper band breakout");
    assert_eq!(event.direction_code, 1);
    assert_eq!(event.primary_value, Some(101.0));
    assert_eq!(event.reference_value, Some(102.0));

    let mut down = flat_candles();
    down[4] = candle(4, 100.0, 100.5, 99.5, 100.0, 1.0);
    down[5] = candle(5, 100.0, 100.5, 97.0, 98.0, 1.0);
    let mut events = Vec::new();
    super::super::trend_volatility::compute(&down, &extended, &config, &mut events);
    let event = events
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_BOLLINGER_BREAKOUT)
        .expect("the lower band breakout");
    assert_eq!(event.direction_code, -1);
    assert_eq!(event.primary_value, Some(99.0));
    assert_eq!(event.reference_value, Some(98.0));
}
