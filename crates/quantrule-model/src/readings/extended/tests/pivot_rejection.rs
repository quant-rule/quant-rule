//! Confirmed-pivot rejection contract tests.

use super::{candle, readings};
use crate::readings::{ExtendedConfig, ExtendedReadings, ReadingSeries, Readings};
use quantrule_data::Candle;

fn rejection_series(rows: &[(f64, f64, f64)]) -> Vec<Candle> {
    rows.iter()
        .enumerate()
        .map(|(index, (high, low, close))| candle(index as u64, *close, *high, *low, *close, 10.0))
        .collect()
}

fn rejection_readings(candles: &[Candle], atr: f64) -> Readings {
    let mut readings = readings(candles);
    readings.atr14 = ReadingSeries::new(vec![Some(atr); candles.len()]);
    readings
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

#[test]
fn confirmed_pivot_rejection_evaluates_the_latest_high_after_a_later_low() {
    let candles = high_then_low_rejection_candles();
    let readings = rejection_readings(&candles, 2.0);
    let extended = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    assert_eq!(extended.confirmed_pivot_rejection.get(18), Some(-1.0));
}

#[test]
fn confirmed_pivot_rejection_evaluates_the_latest_low_after_a_later_high() {
    let candles = low_then_high_rejection_candles();
    let readings = rejection_readings(&candles, 2.0);
    let extended = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    assert_eq!(extended.confirmed_pivot_rejection.get(18), Some(1.0));
}

#[test]
fn confirmed_pivot_rejection_high_wins_same_bar_tie() {
    let mut rows = vec![(10.0, 9.0, 9.5); 5];
    rows.push((20.0, 9.5, 15.0));
    rows.extend([(12.0, 9.0, 10.0); 6]);
    rows.push((10.0, 5.0, 8.0));
    rows.extend([(9.0, 8.0, 8.5); 5]);
    rows.push((22.0, 3.0, 12.0));
    rows.extend([(9.0, 8.0, 8.5); 2]);
    let candles = rejection_series(&rows);
    let readings = rejection_readings(&candles, 20.0);
    let extended = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    assert_eq!(extended.confirmed_pivot_rejection.get(18), Some(-1.0));
}

#[test]
fn confirmed_pivot_rejection_is_causal_and_deterministic() {
    let candles = high_then_low_rejection_candles();
    let readings = rejection_readings(&candles, 2.0);
    let full = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    let again = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
    assert_eq!(
        full.confirmed_pivot_rejection,
        again.confirmed_pivot_rejection
    );
    let prefix_candles = &candles[..19];
    let prefix_readings = rejection_readings(prefix_candles, 2.0);
    let prefix =
        ExtendedReadings::compute(prefix_candles, &prefix_readings, &ExtendedConfig::DEFAULT);
    assert_eq!(
        full.confirmed_pivot_rejection.get(18),
        prefix.confirmed_pivot_rejection.get(18)
    );
    assert_eq!(
        full.confirmed_pivot_rejection.get(18),
        Some(-1.0),
        "appending bars must not change the past reading"
    );
}
