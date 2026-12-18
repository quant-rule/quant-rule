//! ATR-banded Supertrend reading.
//!
//! The trend line ratchets with the fixed ATR multiplier and flips only when a
//! close crosses the opposite final band. The module is pure and causal: it
//! reads only the candles and the published ATR series up to the current bar.

use quantrule_data::Candle;

use crate::readings::Readings;

const MULTIPLIER: f64 = 3.0;

pub(super) struct SupertrendSeries {
    pub(super) line: Vec<Option<f64>>,
    pub(super) direction: Vec<Option<f64>>,
}

impl SupertrendSeries {
    pub(super) fn empty(len: usize) -> Self {
        Self {
            line: vec![None; len],
            direction: vec![None; len],
        }
    }
}

pub(super) fn supertrend(candles: &[Candle], readings: &Readings) -> SupertrendSeries {
    let len = candles.len();
    let mut line = vec![None; len];
    let mut direction = vec![None; len];
    let mut previous_direction: Option<i8> = None;
    let mut final_upper: Option<f64> = None;
    let mut final_lower: Option<f64> = None;

    for bar in 0..len {
        let Some(atr) = readings.atr14.get(bar).filter(|value| value.is_finite()) else {
            continue;
        };
        let candle = candles[bar];
        let hl2 = (candle.high() + candle.low()) / 2.0;
        let basic_upper = hl2 + MULTIPLIER * atr;
        let basic_lower = hl2 - MULTIPLIER * atr;
        let previous_close = bar
            .checked_sub(1)
            .and_then(|prior| candles.get(prior))
            .map(Candle::close);

        let upper = match final_upper {
            None => basic_upper,
            Some(previous) => {
                if basic_upper < previous || previous_close.is_some_and(|close| close > previous) {
                    basic_upper
                } else {
                    previous
                }
            }
        };
        let lower = match final_lower {
            None => basic_lower,
            Some(previous) => {
                if basic_lower > previous || previous_close.is_some_and(|close| close < previous) {
                    basic_lower
                } else {
                    previous
                }
            }
        };
        let next_direction = match previous_direction {
            None => {
                if candle.close() >= hl2 {
                    1
                } else {
                    -1
                }
            }
            Some(1) => {
                if candle.close() < lower {
                    -1
                } else {
                    1
                }
            }
            Some(-1) => {
                if candle.close() > upper {
                    1
                } else {
                    -1
                }
            }
            Some(_) => 0,
        };
        let current_line = if next_direction >= 0 { lower } else { upper };
        if next_direction != 0 && current_line.is_finite() {
            line[bar] = Some(current_line);
            direction[bar] = Some(f64::from(next_direction));
            previous_direction = Some(next_direction);
        }
        final_upper = Some(upper);
        final_lower = Some(lower);
    }

    SupertrendSeries { line, direction }
}

#[cfg(test)]
mod tests {
    use super::supertrend;
    use crate::readings::{Readings, ReadingsConfig};
    use quantrule_data::Candle;

    fn candle(index: usize, open: f64, high: f64, low: f64, close: f64) -> Candle {
        Candle::new(
            index as u64,
            index as i64 * 3_600,
            open,
            high,
            low,
            close,
            Some(10.0),
        )
        .expect("the test candle is valid")
    }

    fn series(closes: &[f64]) -> Vec<Candle> {
        closes
            .iter()
            .enumerate()
            .map(|(index, close)| candle(index, *close, close + 1.0, close - 1.0, *close))
            .collect()
    }

    #[test]
    fn supertrend_uses_atr_and_ratchets_bands() {
        let candles = series(&[10.0; 20]);
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let value = supertrend(&candles, &readings);
        assert_eq!(value.line[13], None);
        assert_eq!(readings.atr14.get(14), Some(2.0));
        assert_eq!(value.line[14], Some(4.0));
        assert_eq!(value.direction[14], Some(1.0));
        assert_eq!(value.line[19], Some(4.0));
    }

    #[test]
    fn supertrend_causality_prefix_equals_full_prefix() {
        let closes: Vec<f64> = (0..80)
            .map(|index| 100.0 + (index as f64 * 0.3).sin() * 5.0)
            .collect();
        let candles = series(&closes);
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let full = supertrend(&candles, &readings);
        for cutoff in [0usize, 1, 14, 15, 40, 80] {
            let prefix_candles = &candles[..cutoff];
            let prefix_readings =
                Readings::compute_with_config(prefix_candles, &ReadingsConfig::DEFAULT);
            let prefix = supertrend(prefix_candles, &prefix_readings);
            assert_eq!(prefix.line, full.line[..cutoff]);
            assert_eq!(prefix.direction, full.direction[..cutoff]);
        }
    }

    #[test]
    fn supertrend_is_deterministic_and_safe_on_edges() {
        let candles = series(&[10.0; 30]);
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        assert_eq!(
            supertrend(&candles, &readings).direction,
            supertrend(&candles, &readings).direction
        );
        let empty = supertrend(&[], &Readings::compute(&[]));
        assert!(empty.line.is_empty() && empty.direction.is_empty());
        let single = series(&[10.0]);
        let single_readings = Readings::compute_with_config(&single, &ReadingsConfig::DEFAULT);
        let value = supertrend(&single, &single_readings);
        assert_eq!(value.line, vec![None]);
    }

    #[test]
    fn supertrend_is_null_without_atr() {
        let candles = series(&[10.0; 20]);
        let config = ReadingsConfig {
            atr_active: false,
            ..ReadingsConfig::DEFAULT
        };
        let readings = Readings::compute_with_config(&candles, &config);
        let value = supertrend(&candles, &readings);
        assert!(value.line.iter().all(Option::is_none));
        assert!(value.direction.iter().all(Option::is_none));
    }
}
