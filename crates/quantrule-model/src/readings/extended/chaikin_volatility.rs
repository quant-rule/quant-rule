//! Chaikin volatility from the high-low range EMA.
//!
//! The EMA uses an SMA seed and the published value is the percentage rate of
//! change over the fixed ROC window. The module is pure and reads only candle
//! highs and lows.

use quantrule_data::Candle;

const EMA_PERIOD: usize = 10;
const ROC_PERIOD: usize = 10;

pub(super) fn chaikin_volatility(candles: &[Candle]) -> Vec<Option<f64>> {
    let len = candles.len();
    let mut ema_values = vec![None; len];
    let mut result = vec![None; len];
    if len < EMA_PERIOD || EMA_PERIOD == 0 {
        return result;
    }
    let mut seed = 0.0;
    for candle in &candles[..EMA_PERIOD] {
        seed += candle.high() - candle.low();
    }
    seed /= EMA_PERIOD as f64;
    if !seed.is_finite() {
        return result;
    }
    ema_values[EMA_PERIOD - 1] = Some(seed);
    let alpha = 2.0 / (EMA_PERIOD as f64 + 1.0);
    let mut previous = seed;
    for index in EMA_PERIOD..len {
        let range = candles[index].high() - candles[index].low();
        previous = alpha * range + (1.0 - alpha) * previous;
        ema_values[index] = previous.is_finite().then_some(previous);
    }
    for bar in (EMA_PERIOD - 1 + ROC_PERIOD)..len {
        let Some(prior) = ema_values[bar - ROC_PERIOD] else {
            continue;
        };
        let Some(current) = ema_values[bar] else {
            continue;
        };
        if prior != 0.0 {
            let value = 100.0 * (current - prior) / prior;
            result[bar] = value.is_finite().then_some(value);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::chaikin_volatility;
    use quantrule_data::Candle;

    fn candle(index: usize, high: f64, low: f64) -> Candle {
        Candle::new(
            index as u64,
            index as i64 * 3_600,
            low,
            high,
            low,
            (high + low) / 2.0,
            Some(1.0),
        )
        .expect("the test candle is valid")
    }

    #[test]
    fn chaikin_volatility_is_zero_for_constant_range() {
        let values: Vec<Candle> = (0..25).map(|index| candle(index, 11.0, 9.0)).collect();
        let series = chaikin_volatility(&values);
        assert!(series[18].is_none());
        assert_eq!(series[19], Some(0.0));
        assert_eq!(series[24], Some(0.0));
    }

    #[test]
    fn chaikin_volatility_tracks_range_change() {
        let values: Vec<Candle> = (0..25)
            .map(|index| candle(index, 11.0 + index as f64 * 0.1, 9.0))
            .collect();
        let series = chaikin_volatility(&values);
        let value = series[24].expect("value at bar 24");
        assert!(value > 0.0, "{value}");
    }

    #[test]
    fn chaikin_volatility_is_causal_deterministic_and_safe() {
        let values: Vec<Candle> = (0..80)
            .map(|index| {
                let width = 1.0 + (index as f64 * 0.2).sin().abs();
                candle(index, 20.0 + width, 20.0)
            })
            .collect();
        let full = chaikin_volatility(&values);
        for cutoff in [0usize, 1, 10, 19, 20, 60, 80] {
            let prefix = chaikin_volatility(&values[..cutoff]);
            assert_eq!(prefix, full[..cutoff]);
        }
        assert_eq!(chaikin_volatility(&values), full);
        assert!(chaikin_volatility(&[]).is_empty());
        let zero_range: Vec<Candle> = (0..25).map(|index| candle(index, 10.0, 10.0)).collect();
        let flat = chaikin_volatility(&zero_range);
        assert_eq!(flat[19], None);
    }
}
