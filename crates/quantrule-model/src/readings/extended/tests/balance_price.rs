//! Focused formula and availability tests for the rolling profile balance price.

use super::super::{ExtendedConfig, ExtendedReadings};
use super::{candle, candle_with_optional_volume, readings};

#[test]
fn balance_price_is_the_volume_weighted_median_bin_center() {
    let candles = [
        candle(0, 1.0, 1.0, 1.0, 1.0, 5.0),
        candle(1, 3.0, 3.0, 3.0, 3.0, 1.0),
        candle(2, 5.0, 5.0, 5.0, 5.0, 1.0),
        candle(3, 7.0, 7.0, 7.0, 7.0, 5.0),
    ];
    let config = ExtendedConfig {
        profile_window: 4,
        profile_bins: 4,
        ..ExtendedConfig::DEFAULT
    };
    let extended = ExtendedReadings::compute(&candles, &readings(&candles), &config);
    assert_eq!(extended.poc.get(3), Some(1.75));
    assert_eq!(extended.balance_price.get(3), Some(3.25));
}

#[test]
fn balance_price_requires_complete_volume_and_a_positive_range() {
    let missing = [
        candle_with_optional_volume(0, Some(1.0)),
        candle_with_optional_volume(1, None),
        candle_with_optional_volume(2, Some(3.0)),
        candle_with_optional_volume(3, Some(4.0)),
    ];
    let config = ExtendedConfig {
        profile_window: 2,
        profile_bins: 2,
        ..ExtendedConfig::DEFAULT
    };
    let extended = ExtendedReadings::compute(&missing, &readings(&missing), &config);
    assert_eq!(extended.balance_price.get(1), None);
    assert_eq!(extended.balance_price.get(2), None);
    assert!(extended.balance_price.get(3).is_some());

    let flat = [
        candle(0, 1.0, 1.0, 1.0, 1.0, 1.0),
        candle(1, 1.0, 1.0, 1.0, 1.0, 1.0),
    ];
    let extended = ExtendedReadings::compute(&flat, &readings(&flat), &config);
    assert_eq!(extended.balance_price.get(1), None);

    let zero = [
        candle(0, 1.0, 2.0, 0.5, 1.5, 0.0),
        candle(1, 2.0, 3.0, 1.5, 2.5, 0.0),
    ];
    let extended = ExtendedReadings::compute(&zero, &readings(&zero), &config);
    assert_eq!(extended.balance_price.get(1), None);
}
