//! Causal Ichimoku readings.
//!
//! The current conversion and base lines are published with the cloud computed
//! from the raw spans of `displacement` bars ago. A displaced span becomes
//! available only on the bar it applies to, never before.

use quantrule_data::Candle;

const CONVERSION: usize = 9;
const BASE: usize = 26;
const SPAN_B: usize = 52;
const DISPLACEMENT: usize = 26;

pub(super) struct IchimokuSeries {
    pub(super) tenkan: Vec<Option<f64>>,
    pub(super) kijun: Vec<Option<f64>>,
    pub(super) cloud_upper: Vec<Option<f64>>,
    pub(super) cloud_lower: Vec<Option<f64>>,
}

fn midpoint(candles: &[Candle], bar: usize, window: usize) -> Option<f64> {
    if window == 0 || bar + 1 < window {
        return None;
    }
    let start = bar + 1 - window;
    let mut high = f64::NEG_INFINITY;
    let mut low = f64::INFINITY;
    for candle in &candles[start..=bar] {
        high = high.max(candle.high());
        low = low.min(candle.low());
    }
    (high.is_finite() && low.is_finite()).then_some((high + low) / 2.0)
}

impl IchimokuSeries {
    pub(super) fn empty(len: usize) -> Self {
        Self {
            tenkan: vec![None; len],
            kijun: vec![None; len],
            cloud_upper: vec![None; len],
            cloud_lower: vec![None; len],
        }
    }
}

pub(super) fn ichimoku(candles: &[Candle]) -> IchimokuSeries {
    let len = candles.len();
    let mut tenkan = vec![None; len];
    let mut kijun = vec![None; len];
    let mut span_a_raw = vec![None; len];
    let mut span_b_raw = vec![None; len];
    let mut cloud_upper = vec![None; len];
    let mut cloud_lower = vec![None; len];

    for bar in 0..len {
        tenkan[bar] = midpoint(candles, bar, CONVERSION);
        kijun[bar] = midpoint(candles, bar, BASE);
        span_a_raw[bar] = tenkan[bar]
            .zip(kijun[bar])
            .map(|(fast, slow)| (fast + slow) / 2.0);
        span_b_raw[bar] = midpoint(candles, bar, SPAN_B);
        if bar >= DISPLACEMENT {
            let calculated = bar - DISPLACEMENT;
            cloud_upper[bar] = span_a_raw[calculated]
                .zip(span_b_raw[calculated])
                .map(|(a, b)| a.max(b));
            cloud_lower[bar] = span_a_raw[calculated]
                .zip(span_b_raw[calculated])
                .map(|(a, b)| a.min(b));
        }
    }

    IchimokuSeries {
        tenkan,
        kijun,
        cloud_upper,
        cloud_lower,
    }
}

#[cfg(test)]
mod tests {
    use super::ichimoku;
    use quantrule_data::Candle;

    fn candles(len: usize) -> Vec<Candle> {
        (0..len)
            .map(|index| {
                let base = 100.0 + index as f64;
                Candle::new(
                    index as u64,
                    index as i64 * 3_600,
                    base,
                    base + 2.0,
                    base - 2.0,
                    base,
                    Some(10.0),
                )
                .expect("the test candle is valid")
            })
            .collect()
    }

    #[test]
    fn ichimoku_publishes_spans_with_causal_displacement() {
        let values = candles(90);
        let series = ichimoku(&values);
        assert!(series.tenkan[7].is_none());
        assert!(series.tenkan[8].is_some());
        assert!(series.kijun[24].is_none());
        assert!(series.kijun[25].is_some());
        assert!(series.cloud_upper[76].is_none());
        assert!(series.cloud_upper[77].is_some());
        assert!(series.cloud_lower[77].is_some());
        assert!(series.cloud_upper[77] >= series.cloud_lower[77]);
    }

    #[test]
    fn ichimoku_is_causal_and_deterministic() {
        let values = candles(100);
        let full = ichimoku(&values);
        for cutoff in [0usize, 1, 9, 26, 52, 78, 100] {
            let prefix = ichimoku(&values[..cutoff]);
            assert_eq!(prefix.tenkan, full.tenkan[..cutoff]);
            assert_eq!(prefix.kijun, full.kijun[..cutoff]);
            assert_eq!(prefix.cloud_upper, full.cloud_upper[..cutoff]);
            assert_eq!(prefix.cloud_lower, full.cloud_lower[..cutoff]);
        }
        let again = ichimoku(&values);
        assert_eq!(again.tenkan, full.tenkan);
        assert_eq!(again.cloud_lower, full.cloud_lower);
    }

    #[test]
    fn ichimoku_handles_empty_short_and_equal_extremes() {
        assert!(ichimoku(&[]).tenkan.is_empty());
        let flat =
            vec![Candle::new(0, 0, 10.0, 10.0, 10.0, 10.0, Some(1.0)).expect("valid flat candle")];
        let short = ichimoku(&flat);
        assert_eq!(short.tenkan, vec![None]);
        let many: Vec<Candle> = (0..60)
            .map(|index| {
                Candle::new(
                    index as u64,
                    index as i64 * 3_600,
                    10.0,
                    10.0,
                    10.0,
                    10.0,
                    Some(1.0),
                )
                .expect("valid flat candle")
            })
            .collect();
        let flat_series = ichimoku(&many);
        assert_eq!(flat_series.tenkan[8], Some(10.0));
        assert_eq!(flat_series.kijun[25], Some(10.0));
    }
}
