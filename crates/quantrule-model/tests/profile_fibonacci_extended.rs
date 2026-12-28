//! Focused formula, availability, and scoping tests for the range-aware volume
//! profile and multi-leg Fibonacci readings.

use quantrule_data::Candle;
use quantrule_model::events::codes;
use quantrule_model::events::extended::{ExtendedEventConfig, ExtendedEventSeries};
use quantrule_model::readings::{ExtendedConfig, ExtendedReadings, Readings, ReadingsConfig};

fn candle(index: u64, timestamp: i64, low: f64, high: f64, close: f64, volume: f64) -> Candle {
    Candle::new(index, timestamp, close, high, low, close, Some(volume)).expect("valid candle")
}

fn compute(candles: &[Candle], config: ExtendedConfig) -> ExtendedReadings {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    ExtendedReadings::compute(candles, &readings, &config)
}

#[test]
fn volume_profile_spreads_volume_across_the_bar_range() {
    let candles = vec![
        candle(0, 0, 100.0, 102.0, 101.0, 10.0),
        candle(1, 3_600, 100.0, 101.0, 100.5, 6.0),
    ];
    let config = ExtendedConfig {
        profile_window: 2,
        profile_bins: 2,
        profile_value_area: 0.7,
        ..ExtendedConfig::DEFAULT
    };
    let extended = compute(&candles, config);
    assert_eq!(extended.poc.get(1), Some(100.5));
    assert_eq!(extended.val.get(1), Some(100.0));
    assert_eq!(extended.vah.get(1), Some(102.0));
    assert_eq!(extended.profile_concentration.get(1), Some(11.0 / 16.0));
    assert_eq!(extended.profile_skew.get(1), Some((5.0 - 0.0) / 16.0));
}

#[test]
fn session_composite_and_naked_poc_readings_develop_and_bound() {
    let mut candles = Vec::new();
    let mut index = 0_u64;
    for day in 0..3_i64 {
        for hour in 0..8_i64 {
            let timestamp = day * 86_400 + (8 + hour) * 3_600;
            candles.push(candle(index, timestamp, 100.0, 102.0, 101.0, 10.0));
            index += 1;
        }
    }
    let config = ExtendedConfig {
        profile_window: 4,
        profile_bins: 4,
        profile_composite_sessions: 3,
        ..ExtendedConfig::DEFAULT
    };
    let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
    let extended = ExtendedReadings::compute(&candles, &readings, &config);
    assert_eq!(extended.session_profile_ready.get(0), Some(1.0));
    assert_eq!(extended.session_profile_poc.get(0), Some(100.25));
    assert!(extended.composite_poc.get(8).is_none());
    assert_eq!(extended.composite_poc.get(16), Some(100.25));
    // The first completed session is pending after bar 7, but its touch cannot
    // be evaluated until ATR is available.
    assert_eq!(extended.naked_poc_count.get(8), Some(1.0));
    let first_atr = (8..candles.len())
        .find(|bar| readings.atr14.get(*bar).is_some())
        .expect("ATR becomes available");
    assert_eq!(extended.naked_poc_count.get(first_atr), Some(0.0));
    let event_config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
    let events = ExtendedEventSeries::compute(&candles, &readings, &extended, &event_config);
    assert!(events.events().iter().any(|event| event.event_code
        == codes::LEVEL_PROFILE_NAKED_POC_TEST
        && event.available_bar_index == first_atr));
    assert!(!events.events().iter().any(|event| event.event_code
        == codes::LEVEL_PROFILE_NAKED_POC_TEST
        && event.available_bar_index == 8));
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
                index as i64 * 3_600,
                mid - 0.5,
                mid + 0.5,
                mid,
                10.0,
            )
        })
        .collect()
}

#[test]
fn fibonacci_publishes_extensions_secondary_leg_and_confluence() {
    let candles = zigzag_candles();
    let extended = compute(&candles, ExtendedConfig::DEFAULT);
    let mut active = 0_usize;
    let mut secondary = 0_usize;
    let mut confluence = 0_usize;
    for bar in 0..candles.len() {
        if extended.fib_leg_state.get(bar) == Some(1.0) {
            active += 1;
            let low = extended.fib_low.get(bar).expect("low");
            let high = extended.fib_high.get(bar).expect("high");
            let span = high - low;
            let direction = extended.fib_direction.get(bar).expect("direction");
            let expected_1272 = if direction > 0.0 {
                low + 1.272 * span
            } else {
                high - 1.272 * span
            };
            let actual = extended.fib_1272.get(bar).expect("extension");
            assert!((actual - expected_1272).abs() < 1e-9);
            assert!(extended.fib_leg_age_bars.get(bar).is_some());
            assert!(extended.fib_origin.get(bar).is_some());
            let ratio = extended
                .fib_nearest_extension_ratio
                .get(bar)
                .expect("nearest extension ratio");
            assert!([1.272, 1.618, 2.618].contains(&ratio));
        }
        if extended.fib_secondary_direction.get(bar).is_some() {
            secondary += 1;
        }
        if let Some(count) = extended.fib_confluence_count.get(bar) {
            assert!(count >= 2.0);
            confluence += 1;
            assert!(extended.fib_confluence_price.get(bar).is_some());
        }
    }
    assert!(active > 0, "the fixture has an active primary leg");
    assert!(secondary > 0, "the fixture has an active secondary leg");
    assert!(confluence > 0, "the fixture has a confluence cluster");
}

#[test]
fn fibonacci_invalidation_nulls_levels_and_sets_state() {
    let candles = zigzag_candles();
    let extended = compute(&candles, ExtendedConfig::DEFAULT);
    let invalidated = (0..candles.len()).find(|bar| extended.fib_leg_state.get(*bar) == Some(2.0));
    let bar = invalidated.expect("the fixture invalidates the confirmed up leg");
    assert!(extended.fib_direction.get(bar).is_none());
    assert!(extended.fib_low.get(bar).is_none());
    assert!(extended.fib_high.get(bar).is_none());
    assert!(extended.fib_236.get(bar).is_none());
    assert!(extended.fib_1272.get(bar).is_none());
    assert!(extended.fib_origin.get(bar).is_none());
    assert!(extended.fib_confluence_price.get(bar).is_none());
    assert_eq!(extended.fib_leg_state.get(bar), Some(2.0));
}
