//! Equal-highs/lows tolerance test.

use super::{candle, readings};
use crate::readings::{ExtendedConfig, ExtendedReadings, ReadingSeries};
use quantrule_data::Candle;

#[test]
fn equal_highs_lows_uses_the_registered_band_atr() {
    let candles: Vec<Candle> = (0..21)
        .map(|index| {
            let high = match index {
                5 => 100.0,
                15 => 100.2,
                _ => 99.8,
            };
            candle(index as u64, 99.5, high, 98.0, 99.5, 10.0)
        })
        .collect();
    let mut readings = readings(&candles);
    readings.atr14 = ReadingSeries::new(vec![Some(1.0); candles.len()]);

    let default = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    assert_eq!(default.equal_highs_lows_flag.get(20), Some(1.0));
    let level = default
        .equal_highs_lows_level
        .get(20)
        .expect("the equal-highs cluster level");
    assert!((level - 100.1).abs() < 1e-12, "level = {level}");

    let narrow = ExtendedConfig {
        band_atr: 0.1,
        ..ExtendedConfig::DEFAULT
    };
    let narrow = ExtendedReadings::compute(&candles, &readings, &narrow);
    assert_eq!(narrow.equal_highs_lows_flag.get(20), None);
    assert_eq!(narrow.equal_highs_lows_level.get(20), None);
}
