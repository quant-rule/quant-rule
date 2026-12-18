//! Rule-pure Bollinger-style envelope using mean absolute deviation.
//!
//! The classical standard deviation requires a square root outside the signal
//! path arithmetic set; the approved ADR defines the middle line as SMA and
//! the band half-width as the trailing mean absolute deviation.

use quantrule_data::Candle;

const WINDOW: usize = 20;
const DEVIATIONS: f64 = 2.0;

pub(super) struct BollingerSeries {
    pub(super) middle: Vec<Option<f64>>,
    pub(super) upper: Vec<Option<f64>>,
    pub(super) lower: Vec<Option<f64>>,
    pub(super) bandwidth: Vec<Option<f64>>,
}

impl BollingerSeries {
    pub(super) fn empty(len: usize) -> Self {
        Self {
            middle: vec![None; len],
            upper: vec![None; len],
            lower: vec![None; len],
            bandwidth: vec![None; len],
        }
    }
}

pub(super) fn bollinger(candles: &[Candle]) -> BollingerSeries {
    let len = candles.len();
    let mut middle = vec![None; len];
    let mut upper = vec![None; len];
    let mut lower = vec![None; len];
    let mut bandwidth = vec![None; len];

    for bar in 0..len {
        if bar + 1 < WINDOW {
            continue;
        }
        let start = bar + 1 - WINDOW;
        let mut sum = 0.0;
        for candle in &candles[start..=bar] {
            sum += candle.close();
        }
        let center = sum / WINDOW as f64;
        if !center.is_finite() {
            continue;
        }
        let mut deviation = 0.0;
        for candle in &candles[start..=bar] {
            deviation += (candle.close() - center).abs();
        }
        let mad = deviation / WINDOW as f64;
        let high = center + DEVIATIONS * mad;
        let low = center - DEVIATIONS * mad;
        middle[bar] = Some(center);
        upper[bar] = high.is_finite().then_some(high);
        lower[bar] = low.is_finite().then_some(low);
        bandwidth[bar] = (center != 0.0).then(|| (high - low) / center);
    }

    BollingerSeries {
        middle,
        upper,
        lower,
        bandwidth,
    }
}

#[cfg(test)]
mod tests {
    use super::bollinger;
    use quantrule_data::Candle;

    fn candles(closes: &[f64]) -> Vec<Candle> {
        closes
            .iter()
            .enumerate()
            .map(|(index, close)| {
                Candle::new(
                    index as u64,
                    index as i64 * 3_600,
                    *close,
                    close + 0.5,
                    close - 0.5,
                    *close,
                    Some(1.0),
                )
                .expect("the test candle is valid")
            })
            .collect()
    }

    #[test]
    fn bollinger_bands_use_sma_and_mean_absolute_deviation() {
        let closes: Vec<f64> = (0..20).map(|index| 10.0 + index as f64).collect();
        let values = candles(&closes);
        let series = bollinger(&values);
        assert!(series.middle[18].is_none());
        assert_eq!(series.middle[19], Some(19.5));
        // Trailing 20 closes are 10..=29; deviations from 19.5 are 9.5..=0.5 each
        // side, mean absolute deviation is 5.0.
        assert_eq!(series.upper[19], Some(29.5));
        assert_eq!(series.lower[19], Some(9.5));
        assert_eq!(series.bandwidth[19], Some(20.0 / 19.5));
    }

    #[test]
    fn bollinger_flat_series_has_zero_bandwidth() {
        let values = candles(&[10.0; 20]);
        let series = bollinger(&values);
        assert_eq!(series.middle[19], Some(10.0));
        assert_eq!(series.upper[19], Some(10.0));
        assert_eq!(series.lower[19], Some(10.0));
        assert_eq!(series.bandwidth[19], Some(0.0));
    }

    #[test]
    fn bollinger_is_causal_deterministic_and_safe_on_edges() {
        let closes: Vec<f64> = (0..80)
            .map(|index| 50.0 + (index as f64 * 0.25).sin() * 4.0)
            .collect();
        let values = candles(&closes);
        let full = bollinger(&values);
        for cutoff in [0usize, 1, 19, 20, 50, 80] {
            let prefix = bollinger(&values[..cutoff]);
            assert_eq!(prefix.middle, full.middle[..cutoff]);
            assert_eq!(prefix.upper, full.upper[..cutoff]);
            assert_eq!(prefix.lower, full.lower[..cutoff]);
            assert_eq!(prefix.bandwidth, full.bandwidth[..cutoff]);
        }
        let again = bollinger(&values);
        assert_eq!(again.middle, full.middle);
        let empty = bollinger(&[]);
        assert!(empty.middle.is_empty());
        let short = bollinger(&values[..10]);
        assert!(short.middle.iter().all(Option::is_none));
    }
}
