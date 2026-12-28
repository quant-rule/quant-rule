//! Focused contract tests for the range-aware volume profile and multi-leg
//! Fibonacci measurements.
//!
//! These tests exercise the approved formulas, event timing, lifecycle,
//! causality, determinism, and edge cases independently of the regression
//! fixtures.

use quantrule_data::Candle;
use quantrule_model::events::extended::{ExtendedEventConfig, ExtendedEventSeries};
use quantrule_model::events::{EventRecord, codes};
use quantrule_model::readings::{
    ExtendedConfig, ExtendedReadings, ReadingSeries, Readings, ReadingsConfig,
};

const HOUR: i64 = 3_600;

fn candle(index: u64, timestamp: i64, low: f64, high: f64, close: f64, volume: f64) -> Candle {
    Candle::new(index, timestamp, close, high, low, close, Some(volume)).expect("valid candle")
}

fn session_series(session_count: usize, bars: usize) -> Vec<Candle> {
    let mut candles = Vec::new();
    for session in 0..session_count {
        let base = 100.0 + session as f64 * 10.0;
        for offset in 0..bars {
            let index = candles.len() as u64;
            let timestamp = session as i64 * 86_400 + (8 + offset as i64) * HOUR;
            candles.push(candle(index, timestamp, base, base + 2.0, base + 1.0, 10.0));
        }
    }
    candles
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
    for index in 0..=12 {
        mids.push(91.0 + (index as f64 * 0.25));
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

fn compute(candles: &[Candle], config: ExtendedConfig) -> (Readings, ExtendedReadings) {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    let extended = ExtendedReadings::compute(candles, &readings, &config);
    (readings, extended)
}

fn compute_events(candles: &[Candle], extended: &ExtendedReadings) -> Vec<EventRecord> {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    let config = ExtendedEventConfig::from_secs(HOUR as u64).expect("timeframe");
    ExtendedEventSeries::compute(candles, &readings, extended, &config)
        .events()
        .to_vec()
}

fn assert_series_prefix_eq(left: &ReadingSeries, right: &ReadingSeries, bars: usize, label: &str) {
    for bar in 0..bars {
        assert_eq!(
            left.get(bar).map(f64::to_bits),
            right.get(bar).map(f64::to_bits),
            "{label} changed at bar {bar}"
        );
    }
}

fn assert_series_eq(left: &ReadingSeries, right: &ReadingSeries, label: &str) {
    assert_eq!(left.len(), right.len(), "{label} length");
    for bar in 0..left.len() {
        assert_eq!(
            left.get(bar).map(f64::to_bits),
            right.get(bar).map(f64::to_bits),
            "{label} changed at bar {bar}"
        );
    }
}

fn profile_series(extended: &ExtendedReadings) -> Vec<(&'static str, &ReadingSeries)> {
    vec![
        ("poc", &extended.poc),
        ("vah", &extended.vah),
        ("val", &extended.val),
        ("poc_distance_atr", &extended.poc_distance_atr),
        ("va_position", &extended.va_position),
        ("profile_skew", &extended.profile_skew),
        ("profile_concentration", &extended.profile_concentration),
        ("poc_migration", &extended.poc_migration),
        ("profile_hvn_nearest", &extended.profile_hvn_nearest),
        ("profile_lvn_nearest", &extended.profile_lvn_nearest),
        ("profile_hvn_count", &extended.profile_hvn_count),
        ("profile_lvn_count", &extended.profile_lvn_count),
        ("session_profile_poc", &extended.session_profile_poc),
        ("session_profile_vah", &extended.session_profile_vah),
        ("session_profile_val", &extended.session_profile_val),
        (
            "session_profile_va_position",
            &extended.session_profile_va_position,
        ),
        (
            "session_profile_poc_distance_atr",
            &extended.session_profile_poc_distance_atr,
        ),
        (
            "session_profile_poc_migration",
            &extended.session_profile_poc_migration,
        ),
        ("session_profile_ready", &extended.session_profile_ready),
        ("composite_poc", &extended.composite_poc),
        ("composite_vah", &extended.composite_vah),
        ("composite_val", &extended.composite_val),
        ("composite_va_position", &extended.composite_va_position),
        (
            "composite_poc_distance_atr",
            &extended.composite_poc_distance_atr,
        ),
        ("naked_poc_above", &extended.naked_poc_above),
        ("naked_poc_below", &extended.naked_poc_below),
        (
            "naked_poc_above_distance_atr",
            &extended.naked_poc_above_distance_atr,
        ),
        (
            "naked_poc_below_distance_atr",
            &extended.naked_poc_below_distance_atr,
        ),
        ("naked_poc_count", &extended.naked_poc_count),
    ]
}

fn fibonacci_series(extended: &ExtendedReadings) -> Vec<(&'static str, &ReadingSeries)> {
    vec![
        ("fib_direction", &extended.fib_direction),
        ("fib_low", &extended.fib_low),
        ("fib_high", &extended.fib_high),
        ("fib_236", &extended.fib_236),
        ("fib_382", &extended.fib_382),
        ("fib_500", &extended.fib_500),
        ("fib_618", &extended.fib_618),
        ("fib_786", &extended.fib_786),
        ("fib_position", &extended.fib_position),
        ("fib_nearest_ratio", &extended.fib_nearest_ratio),
        ("fib_nearest_atr", &extended.fib_nearest_atr),
        ("fib_leg_state", &extended.fib_leg_state),
        ("fib_leg_age_bars", &extended.fib_leg_age_bars),
        ("fib_origin", &extended.fib_origin),
        ("fib_1272", &extended.fib_1272),
        ("fib_1618", &extended.fib_1618),
        ("fib_2618", &extended.fib_2618),
        (
            "fib_nearest_extension_ratio",
            &extended.fib_nearest_extension_ratio,
        ),
        (
            "fib_nearest_extension_atr",
            &extended.fib_nearest_extension_atr,
        ),
        ("fib_secondary_direction", &extended.fib_secondary_direction),
        ("fib_secondary_low", &extended.fib_secondary_low),
        ("fib_secondary_high", &extended.fib_secondary_high),
        ("fib_secondary_236", &extended.fib_secondary_236),
        ("fib_secondary_382", &extended.fib_secondary_382),
        ("fib_secondary_500", &extended.fib_secondary_500),
        ("fib_secondary_618", &extended.fib_secondary_618),
        ("fib_secondary_786", &extended.fib_secondary_786),
        ("fib_secondary_position", &extended.fib_secondary_position),
        (
            "fib_secondary_nearest_ratio",
            &extended.fib_secondary_nearest_ratio,
        ),
        ("fib_confluence_price", &extended.fib_confluence_price),
        ("fib_confluence_count", &extended.fib_confluence_count),
        (
            "fib_confluence_distance_atr",
            &extended.fib_confluence_distance_atr,
        ),
    ]
}

#[test]
fn volume_profile_hvn_lvn_include_a_qualifying_poc() {
    let candles = vec![
        Candle::new(0, 0, 10.5, 11.0, 10.0, 10.5, Some(9.0)).expect("valid candle"),
        Candle::new(1, HOUR, 11.5, 12.0, 11.0, 11.5, Some(2.0)).expect("valid candle"),
    ];
    let config = ExtendedConfig {
        profile_window: 2,
        profile_bins: 2,
        ..ExtendedConfig::DEFAULT
    };
    let (_, extended) = compute(&candles, config);
    assert_eq!(extended.poc.get(1), Some(10.5));
    assert_eq!(extended.profile_hvn_count.get(1), Some(1.0));
    assert_eq!(extended.profile_hvn_nearest.get(1), Some(10.5));
    assert_eq!(extended.profile_lvn_count.get(1), Some(1.0));
    assert_eq!(extended.profile_lvn_nearest.get(1), Some(11.5));
}

#[test]
fn volume_profile_edge_cases_are_null_or_deterministic() {
    let zero_range = vec![candle(0, 0, 100.0, 100.0, 100.0, 10.0)];
    let (_, extended) = compute(&zero_range, ExtendedConfig::DEFAULT);
    assert!(extended.poc.get(0).is_none());

    let zero_volume = vec![candle(0, 0, 99.0, 101.0, 100.0, 0.0)];
    let (_, extended) = compute(&zero_volume, ExtendedConfig::DEFAULT);
    assert!(extended.poc.get(0).is_none());

    let missing_volume =
        vec![Candle::new(0, 0, 100.0, 101.0, 99.0, 100.0, None).expect("valid candle")];
    let (_, extended) = compute(&missing_volume, ExtendedConfig::DEFAULT);
    assert!(extended.poc.get(0).is_none());

    let equal_bins = vec![candle(0, 0, 100.0, 102.0, 101.0, 10.0)];
    let config = ExtendedConfig {
        profile_window: 1,
        profile_bins: 2,
        ..ExtendedConfig::DEFAULT
    };
    let (_, extended) = compute(&equal_bins, config);
    assert_eq!(extended.poc.get(0), Some(100.5));
    assert_eq!(extended.vah.get(0), Some(102.0));
    assert_eq!(extended.val.get(0), Some(100.0));
}

#[test]
fn session_and_composite_profiles_develop_and_bound_naked_pocs() {
    let candles = session_series(12, 8);
    let config = ExtendedConfig {
        profile_bins: 4,
        profile_composite_sessions: 3,
        profile_naked_poc_retention: 10,
        ..ExtendedConfig::DEFAULT
    };
    let (_, extended) = compute(&candles, config);
    assert_eq!(extended.session_profile_ready.get(0), Some(1.0));
    assert_eq!(extended.session_profile_poc.get(0), Some(100.25));
    assert_eq!(extended.session_profile_poc.get(8), Some(110.25));
    assert!(extended.composite_poc.get(15).is_none());
    assert!(extended.composite_poc.get(16).is_some());
    assert!(extended.composite_vah.get(16).is_some());
    assert!(extended.composite_val.get(16).is_some());
    assert_eq!(extended.naked_poc_count.get(8), Some(1.0));
    assert_eq!(extended.naked_poc_below.get(8), Some(100.25));
    assert_eq!(extended.naked_poc_count.get(11 * 8), Some(10.0));
    assert_eq!(extended.session_profile_poc.get(11 * 8), Some(210.25));
}

#[test]
fn naked_poc_touch_is_emitted_once_and_removed_from_pending() {
    let mut candles = session_series(2, 8);
    for offset in 0..8 {
        let index = candles.len() as u64;
        let timestamp = 2 * 86_400 + (8 + offset) * HOUR;
        candles.push(candle(index, timestamp, 95.0, 103.0, 99.0, 10.0));
    }
    let config = ExtendedConfig {
        profile_bins: 4,
        ..ExtendedConfig::DEFAULT
    };
    let (readings, extended) = compute(&candles, config);
    assert_eq!(extended.naked_poc_count.get(16), Some(1.0));
    let event_config = ExtendedEventConfig::from_secs(HOUR as u64).expect("timeframe");
    let events = ExtendedEventSeries::compute(&candles, &readings, &extended, &event_config);
    let tests: Vec<_> = events
        .events()
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_PROFILE_NAKED_POC_TEST)
        .collect();
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0].available_bar_index, 16);
    assert_eq!(tests[0].reference_value, Some(100.25));

    let no_atr_readings = {
        let mut readings = readings;
        readings.atr14 = ReadingSeries::new(vec![None; candles.len()]);
        readings
    };
    let no_atr = ExtendedReadings::compute(&candles, &no_atr_readings, &config);
    assert_eq!(no_atr.naked_poc_count.get(16), Some(2.0));
    let events = ExtendedEventSeries::compute(&candles, &no_atr_readings, &no_atr, &event_config);
    assert!(
        !events
            .events()
            .iter()
            .any(|event| event.event_code == codes::LEVEL_PROFILE_NAKED_POC_TEST)
    );
}

#[test]
fn fibonacci_levels_confluence_and_invalidation_follow_the_contract() {
    let candles = zigzag_candles();
    let config = ExtendedConfig::DEFAULT;
    let (readings, extended) = compute(&candles, config);
    let mut active = 0_usize;
    let mut invalidated = 0_usize;
    let mut secondary = 0_usize;
    let mut confluence = 0_usize;
    for (bar, candle) in candles.iter().enumerate() {
        match extended.fib_leg_state.get(bar) {
            Some(1.0) => {
                active += 1;
                let low = extended.fib_low.get(bar).expect("low");
                let high = extended.fib_high.get(bar).expect("high");
                let direction = extended.fib_direction.get(bar).expect("direction");
                let span = high - low;
                let expected_origin = if direction > 0.0 { low } else { high };
                assert_eq!(extended.fib_origin.get(bar), Some(expected_origin));
                let retracements = [0.236, 0.382, 0.5, 0.618, 0.786];
                let actual_retracements = [
                    extended.fib_236.get(bar).expect("236"),
                    extended.fib_382.get(bar).expect("382"),
                    extended.fib_500.get(bar).expect("500"),
                    extended.fib_618.get(bar).expect("618"),
                    extended.fib_786.get(bar).expect("786"),
                ];
                for (ratio, actual) in retracements.into_iter().zip(actual_retracements) {
                    let expected = if direction > 0.0 {
                        high - ratio * span
                    } else {
                        low + ratio * span
                    };
                    assert!((actual - expected).abs() <= 1e-9);
                }
                let extensions = [1.272, 1.618, 2.618];
                let actual_extensions = [
                    extended.fib_1272.get(bar).expect("1272"),
                    extended.fib_1618.get(bar).expect("1618"),
                    extended.fib_2618.get(bar).expect("2618"),
                ];
                for (ratio, actual) in extensions.into_iter().zip(actual_extensions) {
                    let expected = if direction > 0.0 {
                        low + ratio * span
                    } else {
                        high - ratio * span
                    };
                    assert!((actual - expected).abs() <= 1e-9);
                }
                if direction > 0.0 {
                    assert!(actual_retracements[0] > actual_retracements[4]);
                    assert!(actual_retracements[4] > low);
                    assert!(actual_retracements[0] < high);
                    assert!(actual_extensions[0] > high);
                    assert!(actual_extensions[0] < actual_extensions[1]);
                    assert!(actual_extensions[1] < actual_extensions[2]);
                } else {
                    assert!(actual_retracements[0] < actual_retracements[4]);
                    assert!(actual_retracements[0] > low);
                    assert!(actual_retracements[4] < high);
                    assert!(actual_extensions[0] < low);
                    assert!(actual_extensions[0] > actual_extensions[1]);
                    assert!(actual_extensions[1] > actual_extensions[2]);
                }

                let mut levels: Vec<f64> = Vec::new();
                levels.extend(actual_retracements);
                levels.extend(actual_extensions);
                if extended.fib_secondary_direction.get(bar).is_some() {
                    secondary += 1;
                    for value in [
                        extended.fib_secondary_236.get(bar),
                        extended.fib_secondary_382.get(bar),
                        extended.fib_secondary_500.get(bar),
                        extended.fib_secondary_618.get(bar),
                        extended.fib_secondary_786.get(bar),
                    ] {
                        levels.push(value.expect("secondary retracement"));
                    }
                }
                levels.sort_by(f64::total_cmp);
                let mut clusters = Vec::new();
                let mut index = 0;
                while index < levels.len() {
                    let mut total = levels[index];
                    let mut count = 1_usize;
                    index += 1;
                    while index < levels.len()
                        && levels[index] - levels[index - 1]
                            <= config.fib_confluence_atr * readings.atr14.get(bar).unwrap_or(0.0)
                    {
                        total += levels[index];
                        count += 1;
                        index += 1;
                    }
                    if count >= 2 {
                        clusters.push((total / count as f64, count));
                    }
                }
                let close = candle.close();
                let expected_cluster = clusters.into_iter().min_by(|(left, _), (right, _)| {
                    let left_distance = (left - close).abs();
                    let right_distance = (right - close).abs();
                    left_distance
                        .total_cmp(&right_distance)
                        .then_with(|| left.total_cmp(right))
                });
                match (
                    readings.atr14.get(bar).filter(|atr| *atr > 0.0),
                    expected_cluster,
                ) {
                    (Some(atr), Some((price, count))) => {
                        confluence += 1;
                        assert_eq!(extended.fib_confluence_price.get(bar), Some(price));
                        assert_eq!(extended.fib_confluence_count.get(bar), Some(count as f64));
                        assert_eq!(
                            extended.fib_confluence_distance_atr.get(bar),
                            Some((close - price).abs() / atr)
                        );
                    }
                    _ => {
                        assert!(extended.fib_confluence_price.get(bar).is_none());
                        assert!(extended.fib_confluence_count.get(bar).is_none());
                    }
                }
            }
            Some(2.0) => {
                invalidated += 1;
                for series in [
                    &extended.fib_direction,
                    &extended.fib_low,
                    &extended.fib_high,
                    &extended.fib_origin,
                    &extended.fib_236,
                    &extended.fib_382,
                    &extended.fib_500,
                    &extended.fib_618,
                    &extended.fib_786,
                    &extended.fib_1272,
                    &extended.fib_1618,
                    &extended.fib_2618,
                    &extended.fib_nearest_ratio,
                    &extended.fib_nearest_atr,
                    &extended.fib_nearest_extension_ratio,
                    &extended.fib_nearest_extension_atr,
                    &extended.fib_confluence_price,
                    &extended.fib_confluence_count,
                    &extended.fib_confluence_distance_atr,
                ] {
                    assert!(
                        series.get(bar).is_none(),
                        "invalidated level published at {bar}"
                    );
                }
            }
            _ => {}
        }
    }
    assert!(active > 0, "fixture has an active primary leg");
    assert!(invalidated > 0, "fixture invalidates a primary leg");
    assert!(secondary > 0, "fixture has an active secondary leg");
    assert!(confluence > 0, "fixture has a confluence cluster");
}

#[test]
fn fibonacci_missing_atr_suppresses_atr_outputs_and_events_but_not_invalidation() {
    let candles = zigzag_candles();
    let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
    let full = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    let full_events = compute_events(&candles, &full);
    let invalidations_before = full_events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_FIB_INVALIDATION)
        .count();
    assert!(invalidations_before > 0);
    readings.atr14 = ReadingSeries::new(vec![None; candles.len()]);
    let missing = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    for bar in 0..candles.len() {
        assert_eq!(
            missing.fib_500.get(bar).map(f64::to_bits),
            full.fib_500.get(bar).map(f64::to_bits)
        );
        assert!(missing.fib_nearest_atr.get(bar).is_none());
        assert!(missing.fib_nearest_extension_atr.get(bar).is_none());
        assert!(missing.fib_confluence_price.get(bar).is_none());
    }
    let events = ExtendedEventSeries::compute(
        &candles,
        &readings,
        &missing,
        &ExtendedEventConfig::from_secs(HOUR as u64).expect("timeframe"),
    );
    for code in [
        codes::LEVEL_FIB_TEST,
        codes::LEVEL_FIB_EXTENSION_TEST,
        codes::LEVEL_FIB_CONFLUENCE_TEST,
        codes::SIGNAL_FIB_REACTION,
        codes::LEVEL_FIB_BREAK,
    ] {
        assert!(!events.events().iter().any(|event| event.event_code == code));
    }
    let invalidations_after = events
        .events()
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_FIB_INVALIDATION)
        .count();
    assert_eq!(invalidations_after, invalidations_before);
}

#[test]
fn profile_and_fibonacci_outputs_are_causal_and_deterministic() {
    let profile_candles = session_series(4, 8);
    let config = ExtendedConfig {
        profile_bins: 4,
        profile_composite_sessions: 3,
        ..ExtendedConfig::DEFAULT
    };
    let (readings, full) = compute(&profile_candles, config);
    let (_, repeat) = compute(&profile_candles, config);
    for ((name, left), (_, right)) in profile_series(&full)
        .into_iter()
        .zip(profile_series(&repeat))
    {
        assert_series_eq(left, right, name);
    }
    let cutoff = 24;
    let (_, prefix) = compute(&profile_candles[..cutoff], config);
    for ((name, left), (_, right)) in profile_series(&full)
        .into_iter()
        .zip(profile_series(&prefix))
    {
        assert_series_prefix_eq(left, right, cutoff, name);
    }
    let mut changed = profile_candles.clone();
    let last = changed.len() - 1;
    changed[last] = candle(
        last as u64,
        changed[last].timestamp(),
        100.0,
        130.0,
        120.0,
        99.0,
    );
    let (_, mutated) = compute(&changed, config);
    for ((name, left), (_, right)) in profile_series(&full)
        .into_iter()
        .zip(profile_series(&mutated))
    {
        assert_series_prefix_eq(left, right, cutoff, name);
    }
    let full_events = {
        let event_config = ExtendedEventConfig::from_secs(HOUR as u64).expect("timeframe");
        ExtendedEventSeries::compute(&profile_candles, &readings, &full, &event_config)
            .events()
            .to_vec()
    };
    let mutated_events = {
        let event_config = ExtendedEventConfig::from_secs(HOUR as u64).expect("timeframe");
        ExtendedEventSeries::compute(&changed, &readings, &mutated, &event_config)
            .events()
            .to_vec()
    };
    let expected: Vec<_> = full_events
        .iter()
        .filter(|event| event.available_bar_index < cutoff)
        .copied()
        .collect();
    let actual: Vec<_> = mutated_events
        .into_iter()
        .filter(|event| event.available_bar_index < cutoff)
        .collect();
    assert_eq!(actual, expected);

    let fib_candles = zigzag_candles();
    let fib_readings = Readings::compute_with_config(&fib_candles, &ReadingsConfig::DEFAULT);
    let fib_full = ExtendedReadings::compute(&fib_candles, &fib_readings, &ExtendedConfig::DEFAULT);
    let fib_repeat =
        ExtendedReadings::compute(&fib_candles, &fib_readings, &ExtendedConfig::DEFAULT);
    for ((name, left), (_, right)) in fibonacci_series(&fib_full)
        .into_iter()
        .zip(fibonacci_series(&fib_repeat))
    {
        assert_series_eq(left, right, name);
    }
    let fib_cutoff = 26;
    let fib_prefix = ExtendedReadings::compute(
        &fib_candles[..fib_cutoff],
        &Readings::compute_with_config(&fib_candles[..fib_cutoff], &ReadingsConfig::DEFAULT),
        &ExtendedConfig::DEFAULT,
    );
    for ((name, left), (_, right)) in fibonacci_series(&fib_full)
        .into_iter()
        .zip(fibonacci_series(&fib_prefix))
    {
        assert_series_prefix_eq(left, right, fib_cutoff, name);
    }
    let mut fib_changed = fib_candles.clone();
    for (bar, changed) in fib_changed.iter_mut().enumerate().skip(fib_cutoff) {
        *changed = candle(
            bar as u64,
            changed.timestamp(),
            200.0 + bar as f64,
            201.0 + bar as f64,
            200.5 + bar as f64,
            10.0,
        );
    }
    let fib_mutated = ExtendedReadings::compute(
        &fib_changed,
        &Readings::compute_with_config(&fib_changed, &ReadingsConfig::DEFAULT),
        &ExtendedConfig::DEFAULT,
    );
    for ((name, left), (_, right)) in fibonacci_series(&fib_full)
        .into_iter()
        .zip(fibonacci_series(&fib_mutated))
    {
        assert_series_prefix_eq(left, right, fib_cutoff, name);
    }
}

#[test]
fn fibonacci_short_series_and_missing_pivots_publish_no_levels() {
    for length in [0_usize, 1, 3, 6] {
        let candles: Vec<Candle> = (0..length)
            .map(|index| candle(index as u64, index as i64 * HOUR, 99.0, 101.0, 100.0, 10.0))
            .collect();
        let (_, extended) = compute(&candles, ExtendedConfig::DEFAULT);
        for (name, series) in fibonacci_series(&extended) {
            if name == "fib_leg_state" {
                continue;
            }
            for bar in 0..length {
                assert!(
                    series.get(bar).is_none(),
                    "{name} published with no confirmed leg at length {length}"
                );
            }
        }
    }
}

#[test]
fn profile_handles_continuous_24h_bars_and_out_of_session_boundaries() {
    let mut candles = Vec::new();
    for bar in 0..120_usize {
        candles.push(candle(
            bar as u64,
            bar as i64 * HOUR,
            100.0,
            102.0,
            101.0,
            10.0,
        ));
    }
    let config = ExtendedConfig {
        profile_bins: 4,
        profile_composite_sessions: 3,
        ..ExtendedConfig::DEFAULT
    };
    let (_, extended) = compute(&candles, config);
    let out_of_session = 4 * 24 + 7;
    assert!(extended.poc.get(out_of_session).is_some());
    assert!(extended.session_profile_poc.get(out_of_session).is_none());
    assert!(extended.naked_poc_count.get(out_of_session).is_some());
    let session_start = 4 * 24 + 8;
    assert_eq!(extended.session_profile_ready.get(session_start), Some(1.0));
    assert!(extended.session_profile_poc.get(session_start).is_some());
    assert!(extended.composite_poc.get(session_start).is_some());
}
