//! Remediation regression tests for volume-profile and Fibonacci edges.
//!
//! These tests directly exercise tie rules, session boundaries, naked-POC
//! boundaries and retention, and event causality beyond the original
//! contract suite.

use quantrule_data::Candle;
use quantrule_model::events::codes;
use quantrule_model::events::extended::{ExtendedEventConfig, ExtendedEventSeries};
use quantrule_model::readings::{
    ExtendedConfig, ExtendedReadings, ReadingSeries, Readings, ReadingsConfig,
};

const HOUR: i64 = 3_600;

fn candle(index: u64, timestamp: i64, low: f64, high: f64, close: f64, volume: f64) -> Candle {
    Candle::new(index, timestamp, close, high, low, close, Some(volume)).expect("valid candle")
}

fn session_timestamp(day: i64, offset: i64) -> i64 {
    day * 86_400 + (8 + offset) * HOUR
}

fn compute(candles: &[Candle], config: ExtendedConfig) -> (Readings, ExtendedReadings) {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    let extended = ExtendedReadings::compute(candles, &readings, &config);
    (readings, extended)
}

fn compute_with_atr(
    candles: &[Candle],
    config: ExtendedConfig,
    atr: f64,
) -> (Readings, ExtendedReadings) {
    let mut readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    readings.atr14 = ReadingSeries::new(vec![Some(atr); candles.len()]);
    let extended = ExtendedReadings::compute(candles, &readings, &config);
    (readings, extended)
}

fn events_for(
    candles: &[Candle],
    readings: &Readings,
    extended: &ExtendedReadings,
) -> Vec<quantrule_model::events::EventRecord> {
    ExtendedEventSeries::compute(
        candles,
        readings,
        extended,
        &ExtendedEventConfig::from_secs(HOUR as u64).expect("timeframe"),
    )
    .events()
    .to_vec()
}

#[test]
fn profile_poc_equal_bin_tie_chooses_lowest_bin() {
    let candles = vec![
        candle(0, 0, 100.0, 102.0, 101.0, 10.0),
        candle(1, HOUR, 100.0, 100.0, 100.0, 0.0),
    ];
    let config = ExtendedConfig {
        profile_window: 2,
        profile_bins: 2,
        ..ExtendedConfig::DEFAULT
    };
    let (_, extended) = compute(&candles, config);
    assert_eq!(extended.poc.get(1), Some(100.5));
}

#[test]
fn value_area_tie_expands_lower_side() {
    // Window [100, 103] with 3 bins: the wide bar adds 1 volume per bin and
    // the low-range bar adds 1 to bin 1, giving [1, 2, 1]. The POC is bin 1;
    // 70% of 4 is 2.8 and both adjacent bins tie at 1, so the lower side wins
    // and VAH stops at the top of bin 1 (102), not 103.
    let candles = vec![
        Candle::new(0, 0, 101.0, 103.0, 100.0, 102.0, Some(3.0)).expect("valid candle"),
        candle(1, HOUR, 101.0, 102.0, 101.5, 1.0),
    ];
    let config = ExtendedConfig {
        profile_window: 2,
        profile_bins: 3,
        profile_value_area: 0.7,
        ..ExtendedConfig::DEFAULT
    };
    let (_, extended) = compute(&candles, config);
    assert_eq!(extended.poc.get(1), Some(101.5));
    assert_eq!(extended.val.get(1), Some(100.0));
    assert_eq!(extended.vah.get(1), Some(102.0));
}

fn naked_poc_case(
    day1_low: f64,
    day1_high: f64,
) -> (Vec<Candle>, Vec<quantrule_model::events::EventRecord>) {
    let candles = vec![
        candle(0, session_timestamp(0, 0), 100.0, 102.0, 101.0, 10.0),
        candle(1, session_timestamp(1, 0), day1_low, day1_high, 101.5, 10.0),
    ];
    let config = ExtendedConfig {
        profile_bins: 1,
        ..ExtendedConfig::DEFAULT
    };
    let (readings, extended) = compute_with_atr(&candles, config, 1.0);
    let events = events_for(&candles, &readings, &extended);
    let naked: Vec<_> = events
        .into_iter()
        .filter(|event| event.event_code == codes::LEVEL_PROFILE_NAKED_POC_TEST)
        .collect();
    (candles, naked)
}

#[test]
fn naked_poc_exact_tolerance_boundary_touches_once() {
    let (_, events) = naked_poc_case(101.2, 103.0);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].available_bar_index, 1);
    assert_eq!(events[0].reference_value, Some(101.0));
    let (_, outside) = naked_poc_case(101.2001, 103.0);
    assert!(outside.is_empty());
}

#[test]
fn naked_poc_gap_through_without_range_intersection_does_not_touch() {
    let candles = vec![
        candle(0, session_timestamp(0, 0), 100.0, 102.0, 101.0, 10.0),
        candle(1, session_timestamp(1, 0), 103.0, 105.0, 104.0, 10.0),
    ];
    let config = ExtendedConfig {
        profile_bins: 1,
        ..ExtendedConfig::DEFAULT
    };
    let (readings, extended) = compute_with_atr(&candles, config, 1.0);
    assert_eq!(extended.naked_poc_count.get(1), Some(1.0));
    let events = events_for(&candles, &readings, &extended);
    assert!(
        !events
            .iter()
            .any(|event| event.event_code == codes::LEVEL_PROFILE_NAKED_POC_TEST)
    );
}

#[test]
fn multiple_naked_pocs_touched_same_bar_emit_deterministically() {
    let candles = vec![
        candle(0, session_timestamp(0, 0), 100.0, 102.0, 101.0, 10.0),
        candle(1, session_timestamp(1, 0), 110.0, 112.0, 111.0, 10.0),
        candle(2, session_timestamp(2, 0), 100.0, 112.0, 106.0, 10.0),
    ];
    let config = ExtendedConfig {
        profile_bins: 1,
        ..ExtendedConfig::DEFAULT
    };
    let (readings, extended) = compute_with_atr(&candles, config, 1.0);
    assert_eq!(extended.naked_poc_count.get(2), Some(0.0));
    let events = events_for(&candles, &readings, &extended);
    let naked: Vec<_> = events
        .into_iter()
        .filter(|event| event.event_code == codes::LEVEL_PROFILE_NAKED_POC_TEST)
        .collect();
    assert_eq!(naked.len(), 2);
    assert_eq!(naked[0].reference_value, Some(101.0));
    assert_eq!(naked[1].reference_value, Some(111.0));
}

#[test]
fn partial_session_starts_from_first_observed_session_bar() {
    let candles = vec![
        candle(0, session_timestamp(0, 2), 100.0, 102.0, 101.0, 10.0),
        candle(1, session_timestamp(0, 3), 100.0, 102.0, 101.0, 10.0),
    ];
    let config = ExtendedConfig {
        profile_bins: 1,
        ..ExtendedConfig::DEFAULT
    };
    let (_, extended) = compute(&candles, config);
    assert_eq!(extended.session_profile_ready.get(0), Some(1.0));
    assert_eq!(extended.session_profile_poc.get(0), Some(101.0));
    assert!(extended.composite_poc.get(1).is_none());
}

#[test]
fn insufficient_composite_sessions_publish_null_until_third_session() {
    let mut candles = Vec::new();
    for session in 0..3_i64 {
        let base = 100.0 + session as f64 * 10.0;
        for offset in 0..2_i64 {
            let index = candles.len() as u64;
            candles.push(candle(
                index,
                session_timestamp(session, offset),
                base,
                base + 2.0,
                base + 1.0,
                10.0,
            ));
        }
    }
    let config = ExtendedConfig {
        profile_bins: 1,
        profile_composite_sessions: 3,
        ..ExtendedConfig::DEFAULT
    };
    let (_, extended) = compute(&candles, config);
    assert!(extended.composite_poc.get(3).is_none());
    assert!(extended.composite_poc.get(4).is_some());
}

#[test]
fn naked_poc_retention_evicts_oldest_completed_session() {
    let mut candles = Vec::new();
    for session in 0..4_i64 {
        let base = 100.0 + session as f64 * 100.0;
        let index = candles.len() as u64;
        candles.push(candle(
            index,
            session_timestamp(session, 0),
            base - 1.0,
            base + 1.0,
            base,
            10.0,
        ));
    }
    let config = ExtendedConfig {
        profile_bins: 1,
        profile_naked_poc_retention: 2,
        ..ExtendedConfig::DEFAULT
    };
    let (readings, extended) = compute_with_atr(&candles, config, 1.0);
    assert_eq!(extended.naked_poc_count.get(3), Some(2.0));
    assert_eq!(extended.naked_poc_below.get(3), Some(300.0));
    assert!(extended.naked_poc_above.get(3).is_none());
    let events = events_for(&candles, &readings, &extended);
    assert!(
        !events
            .iter()
            .any(|event| event.event_code == codes::LEVEL_PROFILE_NAKED_POC_TEST)
    );
}

#[test]
fn session_and_fibonacci_events_are_causal_and_deterministic() {
    let mut candles = Vec::new();
    for session in 0..5_i64 {
        let base = 100.0 + session as f64 * 10.0;
        for offset in 0..8_i64 {
            let index = candles.len() as u64;
            candles.push(candle(
                index,
                session_timestamp(session, offset),
                base,
                base + 2.0,
                base + 1.0,
                10.0,
            ));
        }
    }
    let config = ExtendedConfig {
        profile_bins: 4,
        profile_composite_sessions: 3,
        ..ExtendedConfig::DEFAULT
    };
    let (readings, extended) = compute(&candles, config);
    let repeated = ExtendedEventSeries::compute(
        &candles,
        &readings,
        &extended,
        &ExtendedEventConfig::from_secs(HOUR as u64).expect("timeframe"),
    );
    let full = events_for(&candles, &readings, &extended);
    assert_eq!(full, repeated.events());
    let cutoff = 32;
    let prefix_candles = &candles[..cutoff];
    let prefix_readings = Readings::compute_with_config(prefix_candles, &ReadingsConfig::DEFAULT);
    let prefix_extended = ExtendedReadings::compute(prefix_candles, &prefix_readings, &config);
    let prefix = events_for(prefix_candles, &prefix_readings, &prefix_extended);
    let expected: Vec<_> = full
        .iter()
        .filter(|event| event.available_bar_index < cutoff)
        .copied()
        .collect();
    assert_eq!(prefix, expected);
    let mut mutated = candles.clone();
    for (bar, value) in mutated.iter_mut().enumerate().skip(cutoff) {
        *value = candle(
            bar as u64,
            value.timestamp(),
            150.0 + bar as f64,
            151.0 + bar as f64,
            150.5 + bar as f64,
            10.0,
        );
    }
    let mutated_readings = Readings::compute_with_config(&mutated, &ReadingsConfig::DEFAULT);
    let mutated_extended = ExtendedReadings::compute(&mutated, &mutated_readings, &config);
    let mutated_events = events_for(&mutated, &mutated_readings, &mutated_extended);
    let actual: Vec<_> = mutated_events
        .into_iter()
        .filter(|event| event.available_bar_index < cutoff)
        .collect();
    assert_eq!(actual, expected);
}

fn zigzag_candles() -> Vec<Candle> {
    let mut mids = Vec::new();
    for index in 0..=10 {
        mids.push(110.0 - index as f64);
    }
    for index in 0..=19 {
        mids.push(101.0 + index as f64);
    }
    for index in 0..=28 {
        mids.push(119.0 - index as f64);
    }
    mids.into_iter()
        .enumerate()
        .map(|(index, mid)| {
            candle(
                index as u64,
                index as i64 * HOUR,
                mid - 0.5,
                mid + 0.5,
                mid,
                10.0,
            )
        })
        .collect()
}

#[test]
fn fibonacci_events_are_causal_and_deterministic() {
    let candles = zigzag_candles();
    let config = ExtendedConfig::DEFAULT;
    let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
    let extended = ExtendedReadings::compute(&candles, &readings, &config);
    let full = events_for(&candles, &readings, &extended);
    let repeated = events_for(&candles, &readings, &extended);
    assert_eq!(full, repeated);
    let cutoff = 30;
    let prefix_candles = &candles[..cutoff];
    let prefix_readings = Readings::compute_with_config(prefix_candles, &ReadingsConfig::DEFAULT);
    let prefix_extended = ExtendedReadings::compute(prefix_candles, &prefix_readings, &config);
    let prefix = events_for(prefix_candles, &prefix_readings, &prefix_extended);
    let expected: Vec<_> = full
        .iter()
        .filter(|event| event.available_bar_index < cutoff)
        .copied()
        .collect();
    assert_eq!(prefix, expected);
    let mut mutated = candles.clone();
    for (bar, value) in mutated.iter_mut().enumerate().skip(cutoff) {
        *value = candle(
            bar as u64,
            value.timestamp(),
            200.0 + bar as f64,
            201.0 + bar as f64,
            200.5 + bar as f64,
            10.0,
        );
    }
    let mutated_readings = Readings::compute_with_config(&mutated, &ReadingsConfig::DEFAULT);
    let mutated_extended = ExtendedReadings::compute(&mutated, &mutated_readings, &config);
    let mutated_events = events_for(&mutated, &mutated_readings, &mutated_extended);
    let actual: Vec<_> = mutated_events
        .into_iter()
        .filter(|event| event.available_bar_index < cutoff)
        .collect();
    assert_eq!(actual, expected);
}
