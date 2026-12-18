//! Rate-of-change and ATR-normalized momentum.
//!
//! The reading is a pure function of closed candles and the ATR series. It
//! publishes `roc = close / close[n] - 1`, `momentum_atr = (close - close[n]) /
//! atr`, and the change in `momentum_atr` over the slope window. A missing
//! denominator publishes `None`, never zero; no future candle is read.
//!
//! This module computes no event. The momentum event detectors live in
//! `events::extended::families` and read the series published here.

use quantrule_data::Candle;

use super::{ReadingSeries, Readings};

/// The default momentum lookback in bars.
pub const WINDOW: usize = 20;
/// The default ATR-normalized threshold.
pub const THRESHOLD_ATR: f64 = 1.0;
/// The default slope lookback in bars.
pub const SLOPE_BARS: usize = 3;

/// The momentum readings for one closed-bar series.
#[derive(Debug, Clone, PartialEq)]
pub struct MomentumSeries {
    /// `close / close[n] - 1`.
    pub roc: ReadingSeries,
    /// `(close - close[n]) / atr`.
    pub momentum_atr: ReadingSeries,
    /// `(momentum_atr - momentum_atr[k bars ago]) / k`.
    pub momentum_atr_slope: ReadingSeries,
}

impl MomentumSeries {
    /// An all-null momentum batch of the given length.
    #[must_use]
    pub fn empty(len: usize) -> Self {
        let series = || ReadingSeries::new(vec![None; len]);
        Self {
            roc: series(),
            momentum_atr: series(),
            momentum_atr_slope: series(),
        }
    }
}

/// Computes the momentum readings over the candles.
///
/// The output length always equals the candle count. `roc` is available after
/// `WINDOW + 1` closed bars; `momentum_atr` additionally needs an available,
/// positive ATR; the slope needs both values at the current and prior bar.
#[must_use]
pub fn momentum(candles: &[Candle], readings: &Readings) -> MomentumSeries {
    let len = candles.len();
    let mut roc = vec![None; len];
    let mut momentum_atr = vec![None; len];
    for bar in WINDOW..len {
        let prior = candles[bar - WINDOW].close();
        let close = candles[bar].close();
        if prior > 0.0 {
            roc[bar] = Some(close / prior - 1.0);
        }
        if let Some(atr) = readings.atr14.get(bar).filter(|atr| *atr > 0.0) {
            momentum_atr[bar] = Some((close - prior) / atr);
        }
    }
    let mut momentum_atr_slope = vec![None; len];
    for bar in (WINDOW + SLOPE_BARS)..len {
        if let (Some(now), Some(past)) = (momentum_atr[bar], momentum_atr[bar - SLOPE_BARS]) {
            momentum_atr_slope[bar] = Some((now - past) / SLOPE_BARS as f64);
        }
    }
    MomentumSeries {
        roc: ReadingSeries::new(roc),
        momentum_atr: ReadingSeries::new(momentum_atr),
        momentum_atr_slope: ReadingSeries::new(momentum_atr_slope),
    }
}

#[cfg(test)]
mod tests {
    use super::{SLOPE_BARS, WINDOW, momentum};
    use crate::readings::{Readings, test_support::candles_from_closes};

    #[test]
    fn momentum_reads_a_rising_and_falling_series() {
        let candles = candles_from_closes(&(1..=80).map(|value| value as f64).collect::<Vec<_>>());
        let readings = Readings::compute(&candles);
        let series = momentum(&candles, &readings);
        let bar = 40;
        assert!(series.roc.get(bar).expect("roc") > 0.0);
        assert!(series.momentum_atr.get(bar).expect("momentum") > 0.0);

        let falling =
            candles_from_closes(&(1..=80).rev().map(|value| value as f64).collect::<Vec<_>>());
        let readings = Readings::compute(&falling);
        let series = momentum(&falling, &readings);
        assert!(series.roc.get(bar).expect("roc") < 0.0);
        assert!(series.momentum_atr.get(bar).expect("momentum") < 0.0);
    }

    #[test]
    fn momentum_is_unavailable_before_its_history() {
        let candles = candles_from_closes(&(1..=80).map(|value| value as f64).collect::<Vec<_>>());
        let readings = Readings::compute(&candles);
        let series = momentum(&candles, &readings);
        for bar in 0..WINDOW {
            assert!(series.roc.get(bar).is_none(), "bar {bar}");
            assert!(series.momentum_atr.get(bar).is_none(), "bar {bar}");
        }
        assert!(series.roc.get(WINDOW).is_some());
        for bar in 0..(WINDOW + SLOPE_BARS) {
            assert!(series.momentum_atr_slope.get(bar).is_none(), "bar {bar}");
        }
        assert!(series.momentum_atr_slope.get(WINDOW + SLOPE_BARS).is_some());
    }

    #[test]
    fn a_missing_or_zero_atr_publishes_none() {
        let candles = candles_from_closes(&(1..=80).map(|value| value as f64).collect::<Vec<_>>());
        let mut readings = Readings::compute(&candles);
        readings.atr14 = crate::readings::ReadingSeries::new(vec![Some(0.0); candles.len()]);
        let series = momentum(&candles, &readings);
        assert!(series.momentum_atr.get(40).is_none());
        assert!(series.roc.get(40).is_some());
    }

    #[test]
    fn momentum_is_causal_and_deterministic() {
        let base = candles_from_closes(&(1..=80).map(|value| value as f64).collect::<Vec<_>>());
        let base_readings = Readings::compute(&base);
        let first = momentum(&base, &base_readings);
        let second = momentum(&base, &base_readings);
        assert_eq!(first, second);

        let mut extended = base.clone();
        extended.push(base[base.len() - 1]);
        let extended_readings = Readings::compute(&extended);
        let with_future = momentum(&extended, &extended_readings);
        for bar in 0..base.len() {
            assert_eq!(first.roc.get(bar), with_future.roc.get(bar), "roc {bar}");
            assert_eq!(
                first.momentum_atr.get(bar),
                with_future.momentum_atr.get(bar),
                "momentum {bar}"
            );
            assert_eq!(
                first.momentum_atr_slope.get(bar),
                with_future.momentum_atr_slope.get(bar),
                "slope {bar}"
            );
        }
    }

    #[test]
    fn momentum_edge_cases_are_safe() {
        let empty: Vec<quantrule_data::Candle> = Vec::new();
        let readings = Readings::compute(&empty);
        let series = momentum(&empty, &readings);
        assert!(series.roc.is_empty());
        assert!(series.momentum_atr.is_empty());

        let one = candles_from_closes(&[1.0]);
        let readings = Readings::compute(&one);
        let series = momentum(&one, &readings);
        assert_eq!(series.roc.len(), 1);
        assert!(series.roc.get(0).is_none());

        let short = candles_from_closes(&(1..=10).map(|value| value as f64).collect::<Vec<_>>());
        let readings = Readings::compute(&short);
        let series = momentum(&short, &readings);
        assert!(series.roc.values().iter().all(Option::is_none));
    }
}
