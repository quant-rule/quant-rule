//! Independent volume-per-range and OBV-slope contract tests.

use super::super::{ExtendedConfig, ExtendedReadings};

use super::{candle, candle_with_optional_volume, readings};

use quantrule_data::Candle;

#[test]
fn volume_per_range_uses_each_bars_volume_and_range() {
    let candles = [
        candle(0, 10.0, 12.0, 10.0, 11.0, 100.0),
        candle(1, 10.0, 10.0, 10.0, 10.0, 5.0),
    ];
    let base_readings = readings(&candles);
    let extended = ExtendedReadings::compute(&candles, &base_readings, &ExtendedConfig::DEFAULT);
    assert_eq!(extended.volume_per_range.get(0), Some(50.0));
    assert_eq!(extended.volume_per_range.get(1), None);

    let missing = [
        candle_with_optional_volume(0, None),
        candle_with_optional_volume(1, Some(10.0)),
    ];
    let missing_readings = readings(&missing);
    let extended = ExtendedReadings::compute(&missing, &missing_readings, &ExtendedConfig::DEFAULT);
    assert_eq!(extended.volume_per_range.get(0), None);
    assert_eq!(extended.volume_per_range.get(1), Some(10.0));
}

#[test]
fn volume_per_range_is_causal_on_a_prefix() {
    let candles: Vec<Candle> = (0..10)
        .map(|index| {
            let close = 10.0 + index as f64;
            candle(
                index,
                close,
                close + 1.0,
                close - 1.0,
                close,
                10.0 + index as f64,
            )
        })
        .collect();
    let base_readings = readings(&candles);
    let full = ExtendedReadings::compute(&candles, &base_readings, &ExtendedConfig::DEFAULT);
    let prefix_candles = &candles[..4];
    let prefix_readings = readings(prefix_candles);
    let prefix =
        ExtendedReadings::compute(prefix_candles, &prefix_readings, &ExtendedConfig::DEFAULT);
    for bar in 0..prefix_candles.len() {
        assert_eq!(
            full.volume_per_range.get(bar),
            prefix.volume_per_range.get(bar),
            "bar {bar}"
        );
    }
}

#[test]
fn obv_slope_starts_at_the_flow_window_and_subtracts_the_prior_obv() {
    let candles: Vec<Candle> = (0..22)
        .map(|index| {
            let close = 10.0 + (index / 2) as f64;
            candle(
                index,
                close - 0.5,
                close + 0.5,
                close - 0.5,
                close,
                10.0 + index as f64,
            )
        })
        .collect();
    let config = ExtendedConfig {
        flow_window: 20,
        ..ExtendedConfig::DEFAULT
    };
    let base_readings = readings(&candles);
    let full = ExtendedReadings::compute(&candles, &base_readings, &config);
    assert_eq!(full.obv_slope.get(19), None);
    let obv20 = full.obv.get(20).expect("obv at 20");
    let obv0 = full.obv.get(0).expect("obv at 0");
    assert_eq!(full.obv_slope.get(20), Some(obv20 - obv0));
    let obv21 = full.obv.get(21).expect("obv at 21");
    let obv1 = full.obv.get(1).expect("obv at 1");
    assert_eq!(full.obv_slope.get(21), Some(obv21 - obv1));

    for cutoff in [20_usize, 21, 22] {
        let prefix_candles = &candles[..cutoff];
        let prefix_readings = readings(prefix_candles);
        let prefix = ExtendedReadings::compute(prefix_candles, &prefix_readings, &config);
        for bar in 0..cutoff {
            assert_eq!(
                prefix.obv_slope.get(bar),
                full.obv_slope.get(bar),
                "cutoff {cutoff} bar {bar}"
            );
        }
    }
}
