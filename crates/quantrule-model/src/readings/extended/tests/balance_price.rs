//! Focused formula and availability tests for the rolling profile balance price.

use super::super::{ExtendedConfig, ExtendedReadings};
use super::{candle, candle_with_optional_volume, readings};
use crate::readings::ReadingSeries;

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

#[test]
fn balance_price_derived_readings_use_the_frozen_formulas() {
    let candles = [
        candle(0, 100.0, 102.0, 98.0, 100.0, 10.0),
        candle(1, 100.0, 104.0, 100.0, 103.0, 10.0),
        candle(2, 100.0, 105.0, 99.0, 100.0, 10.0),
        candle(3, 104.0, 108.0, 104.0, 107.0, 10.0),
        candle(4, 106.0, 108.0, 104.0, 106.5, 10.0),
    ];
    let config = ExtendedConfig {
        profile_window: 1,
        profile_bins: 1,
        balance_price_migration_bars: 1,
        ..ExtendedConfig::DEFAULT
    };
    let mut readings = readings(&candles);
    readings.atr14 = ReadingSeries::new(vec![None, Some(2.0), Some(2.0), Some(2.0), Some(2.0)]);
    let extended = ExtendedReadings::compute(&candles, &readings, &config);
    assert_eq!(extended.balance_price.get(0), Some(100.0));
    assert_eq!(extended.balance_price.get(1), Some(102.0));
    assert_eq!(extended.balance_price.get(2), Some(102.0));
    assert_eq!(extended.balance_price.get(3), Some(106.0));
    assert_eq!(extended.balance_price.get(4), Some(106.0));
    assert_eq!(extended.balance_price_displacement_atr.get(0), None);
    assert_eq!(extended.balance_price_displacement_atr.get(1), Some(0.5));
    assert_eq!(extended.balance_price_displacement_atr.get(2), Some(-1.0));
    assert_eq!(extended.balance_price_displacement_atr.get(3), Some(0.5));
    assert_eq!(
        extended.abs_balance_price_displacement_atr.get(2),
        Some(1.0)
    );
    assert_eq!(extended.balance_price_upper_stretch_atr.get(1), Some(0.5));
    assert_eq!(extended.balance_price_upper_stretch_atr.get(2), Some(0.0));
    assert_eq!(extended.balance_price_reclaim_signal.get(0), None);
    assert_eq!(extended.balance_price_reclaim_signal.get(1), Some(1.0));
    assert_eq!(extended.balance_price_reclaim_signal.get(2), Some(-1.0));
    assert_eq!(extended.balance_price_reclaim_signal.get(3), Some(1.0));
    assert_eq!(extended.balance_price_reclaim_signal.get(4), None);
    assert_eq!(extended.balance_price_migration_atr.get(1), Some(1.0));
    assert_eq!(extended.balance_price_migration_atr.get(2), Some(0.0));
    assert_eq!(extended.balance_price_migration_atr.get(3), Some(2.0));
    assert_eq!(extended.balance_price_compression_atr.get(1), Some(-1.0));
    assert_eq!(extended.balance_price_compression_atr.get(2), Some(-0.0));
    assert_eq!(extended.balance_price_compression_atr.get(3), Some(-2.0));
}

#[test]
fn balance_price_derived_readings_null_missing_atr_and_publish_poc_relation() {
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
    assert_eq!(extended.balance_price.get(3), Some(3.25));
    assert_eq!(extended.poc.get(3), Some(1.75));
    assert_eq!(extended.balance_price_poc_relation.get(3), Some(-1.0));
    assert_eq!(extended.balance_price_displacement_atr.get(3), None);
    assert_eq!(extended.balance_price_migration_atr.get(3), None);
    assert_eq!(extended.balance_price_compression_atr.get(3), None);
    assert_eq!(extended.balance_price_reclaim_signal.get(3), None);

    let mut with_atr = readings(&candles);
    with_atr.atr14 = ReadingSeries::new(vec![Some(0.0), Some(2.0), Some(2.0), Some(2.0)]);
    let extended = ExtendedReadings::compute(&candles, &with_atr, &config);
    assert_eq!(extended.balance_price_displacement_atr.get(3), Some(1.875));
    assert_eq!(extended.balance_price_migration_atr.get(3), None);

    let rising = [
        candle(0, 1.0, 1.0, 1.0, 1.0, 2.0),
        candle(1, 3.0, 3.0, 3.0, 3.0, 2.0),
        candle(2, 5.0, 5.0, 5.0, 5.0, 3.0),
        candle(3, 7.0, 7.0, 7.0, 7.0, 1.0),
    ];
    let mut rising_readings = readings(&rising);
    rising_readings.atr14 = ReadingSeries::new(vec![Some(2.0); 4]);
    let extended = ExtendedReadings::compute(&rising, &rising_readings, &config);
    assert_eq!(extended.balance_price.get(3), Some(3.25));
    assert_eq!(extended.poc.get(3), Some(4.75));
    assert_eq!(extended.balance_price_poc_relation.get(3), Some(1.0));

    let equal = [
        candle(0, 1.0, 1.0, 1.0, 1.0, 1.0),
        candle(1, 3.0, 3.0, 3.0, 3.0, 5.0),
        candle(2, 5.0, 5.0, 5.0, 5.0, 1.0),
        candle(3, 7.0, 7.0, 7.0, 7.0, 5.0),
    ];
    let extended = ExtendedReadings::compute(&equal, &readings(&equal), &config);
    assert_eq!(extended.balance_price_poc_relation.get(3), Some(0.0));
}

#[test]
fn balance_price_derived_readings_are_causal() {
    let candles: Vec<_> = (0..10)
        .map(|index| {
            let base = 10.0 + (index % 4) as f64 + index as f64 * 0.3;
            candle(
                index,
                base,
                base + 1.0,
                base - 1.0,
                base + 0.4,
                1.0 + index as f64,
            )
        })
        .collect();
    let config = ExtendedConfig {
        vwap_window: 3,
        profile_window: 4,
        profile_bins: 4,
        balance_price_migration_bars: 2,
        ..ExtendedConfig::DEFAULT
    };
    let mut readings = readings(&candles);
    readings.atr14 = ReadingSeries::new(vec![Some(2.0); candles.len()]);
    let full = ExtendedReadings::compute(&candles, &readings, &config);
    let prefix = ExtendedReadings::compute(&candles[..7], &readings, &config);
    for bar in 0..7 {
        assert_eq!(full.balance_price.get(bar), prefix.balance_price.get(bar));
        assert_eq!(
            full.balance_price_displacement_atr.get(bar),
            prefix.balance_price_displacement_atr.get(bar)
        );
        assert_eq!(
            full.balance_price_reclaim_signal.get(bar),
            prefix.balance_price_reclaim_signal.get(bar)
        );
        assert_eq!(
            full.balance_price_migration_atr.get(bar),
            prefix.balance_price_migration_atr.get(bar)
        );
        assert_eq!(
            full.balance_price_compression_atr.get(bar),
            prefix.balance_price_compression_atr.get(bar)
        );
        assert_eq!(
            full.abs_balance_price_displacement_atr.get(bar),
            prefix.abs_balance_price_displacement_atr.get(bar)
        );
        assert_eq!(
            full.balance_price_upper_stretch_atr.get(bar),
            prefix.balance_price_upper_stretch_atr.get(bar)
        );
        assert_eq!(
            full.balance_price_poc_relation.get(bar),
            prefix.balance_price_poc_relation.get(bar)
        );
    }
}
