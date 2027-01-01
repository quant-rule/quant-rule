//! Additional oscillator readings: stochastic, TSI, CCI, force index, and
//! Chaikin oscillator. All are causal, pure OHLCV functions with null on a
//! missing or zero denominator.

use super::Candle;
use super::flow::accumulation_distribution;
use super::shared::volume;

/// Recursive EMA with an SMA seed, matching the model's EMA convention.
///
/// Leading nulls are warm-up, not missing data: the seed is the mean of the
/// first `period` consecutive available values. A null after the seed still
/// ends the series for that call, so no value is invented across a missing
/// region.
fn ema_series(values: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let len = values.len();
    let mut out = vec![None; len];
    if period == 0 || len < period {
        return out;
    }
    let alpha = 2.0 / (period as f64 + 1.0);
    let mut previous: Option<f64> = None;
    let mut seed_sum = 0.0;
    let mut seed_count = 0_usize;
    for (index, value) in values.iter().enumerate() {
        match previous {
            None => {
                if let Some(value) = value {
                    seed_sum += value;
                    seed_count += 1;
                    if seed_count == period {
                        let seed = seed_sum / period as f64;
                        out[index] = Some(seed);
                        previous = Some(seed);
                    }
                } else {
                    seed_sum = 0.0;
                    seed_count = 0;
                }
            }
            Some(previous_value) => {
                let Some(value) = value else {
                    return out;
                };
                let next = previous_value + alpha * (value - previous_value);
                out[index] = Some(next);
                previous = Some(next);
            }
        }
    }
    out
}

/// Stochastic %K/%D.
pub(super) fn stochastic(
    candles: &[Candle],
    period: usize,
    smooth: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let len = candles.len();
    let mut k = vec![None; len];
    if period == 0 {
        return (k, vec![None; len]);
    }
    for bar in 0..len {
        if bar + 1 < period {
            continue;
        }
        let start = bar + 1 - period;
        let mut high = f64::NEG_INFINITY;
        let mut low = f64::INFINITY;
        for candle in &candles[start..=bar] {
            high = high.max(candle.high());
            low = low.min(candle.low());
        }
        let span = high - low;
        if span > 0.0 {
            k[bar] = Some(100.0 * (candles[bar].close() - low) / span);
        }
    }
    let d = ema_series(&k, smooth);
    (k, d)
}

/// Commodity Channel Index.
pub(super) fn cci(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let len = candles.len();
    let mut out = vec![None; len];
    if period == 0 {
        return out;
    }
    let typical: Vec<f64> = candles
        .iter()
        .map(|candle| (candle.high() + candle.low() + candle.close()) / 3.0)
        .collect();
    for bar in 0..len {
        if bar + 1 < period {
            continue;
        }
        let start = bar + 1 - period;
        let mean = typical[start..=bar].iter().sum::<f64>() / period as f64;
        let deviation: f64 = typical[start..=bar]
            .iter()
            .map(|value| (value - mean).abs())
            .sum::<f64>()
            / period as f64;
        if deviation > 0.0 {
            out[bar] = Some((typical[bar] - mean) / (0.015 * deviation));
        }
    }
    out
}

/// True Strength Index.
pub(super) fn tsi(candles: &[Candle], long: usize, short: usize) -> Vec<Option<f64>> {
    let len = candles.len();
    let mut change = vec![None; len];
    let mut absolute = vec![None; len];
    for bar in 1..len {
        let delta = candles[bar].close() - candles[bar - 1].close();
        change[bar] = Some(delta);
        absolute[bar] = Some(delta.abs());
    }
    let change_long = ema_series(&change, long);
    let change_short = ema_series(&change_long, short);
    let absolute_long = ema_series(&absolute, long);
    let absolute_short = ema_series(&absolute_long, short);
    let mut out = vec![None; len];
    for bar in 0..len {
        if let (Some(numerator), Some(denominator)) = (change_short[bar], absolute_short[bar])
            && denominator > 0.0
        {
            out[bar] = Some(100.0 * numerator / denominator);
        }
    }
    out
}

/// Force index EMA.
pub(super) fn force_index(candles: &[Candle], period: usize) -> Vec<Option<f64>> {
    let len = candles.len();
    let mut raw = vec![None; len];
    for bar in 1..len {
        if let Some(volume) = volume(&candles[bar]) {
            raw[bar] = Some((candles[bar].close() - candles[bar - 1].close()) * volume);
        }
    }
    ema_series(&raw, period)
}

/// Chaikin oscillator: EMA(AD, 3) - EMA(AD, 10).
///
/// AD comes from the shared accumulation/distribution helper, so a zero-range
/// or missing-volume bar makes AD—and therefore the oscillator—unavailable at
/// and after that bar. The EMA helper never seeds from or bridges that gap.
pub(super) fn chaikin_oscillator(candles: &[Candle]) -> Vec<Option<f64>> {
    let ad = accumulation_distribution(candles);
    let fast = ema_series(&ad, 3);
    let slow = ema_series(&ad, 10);
    let mut out = vec![None; candles.len()];
    for bar in 0..candles.len() {
        if let (Some(fast), Some(slow)) = (fast[bar], slow[bar]) {
            out[bar] = Some(fast - slow);
        }
    }
    out
}

/// Fixed rational log10 for the choppiness exception; no platform libm.
pub(super) fn log10_fixed(value: f64) -> Option<f64> {
    if !(value.is_finite() && value > 0.0) {
        return None;
    }
    let mut exponent = 0_i32;
    let mut scaled = value;
    while scaled >= 10.0 {
        scaled /= 10.0;
        exponent += 1;
    }
    while scaled < 1.0 {
        scaled *= 10.0;
        exponent -= 1;
    }
    // atanh series for ln(scaled), scaled in [1, 10).
    let u = (scaled - 1.0) / (scaled + 1.0);
    let u2 = u * u;
    let mut term = u;
    let mut sum = term;
    for denominator in [3.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0] {
        term *= u2;
        sum += term / denominator;
    }
    let ln = 2.0 * sum;
    if ln.is_finite() {
        Some((ln / std::f64::consts::LN_10) + exponent as f64)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{chaikin_oscillator, ema_series, force_index, stochastic, tsi};
    use quantrule_data::Candle;

    fn wave(count: usize) -> Vec<Candle> {
        (0..count)
            .map(|index| {
                let base = 100.0 + (index as f64 * 0.4).sin() * 3.0 + index as f64 * 0.05;
                Candle::new(
                    index as u64,
                    index as i64 * 3_600,
                    base,
                    base + 1.0,
                    base - 1.0,
                    base + (index as f64 * 0.7).sin() * 0.3,
                    Some(10.0 + (index % 7) as f64),
                )
                .expect("wave candle")
            })
            .collect()
    }

    #[test]
    fn ema_series_skips_leading_warmup_nulls_and_stops_at_a_later_gap() {
        let values = [None, None, Some(1.0), Some(3.0), Some(5.0), None, Some(9.0)];
        let ema = ema_series(&values, 2);
        assert_eq!(ema[0], None);
        assert_eq!(ema[1], None);
        assert_eq!(ema[2], None);
        let seeded = ema[3].expect("seeded EMA");
        assert!((seeded - 2.0).abs() < 1e-12);
        let next = ema[4].expect("propagated EMA");
        assert!((next - (2.0 + (2.0 / 3.0) * (5.0 - 2.0))).abs() < 1e-12);
        assert_eq!(ema[5], None);
        assert_eq!(ema[6], None);
        assert!(ema_series(&[None, None], 2).iter().all(Option::is_none));
    }

    #[test]
    fn stochastic_d_tsi_and_force_index_seed_after_warmup() {
        let candles = wave(160);
        let (_, d) = stochastic(&candles, 14, 3);
        let tsi = tsi(&candles, 25, 13);
        let force = force_index(&candles, 13);
        assert!(
            d[15..].iter().all(Option::is_some),
            "stochastic %D has a gap"
        );
        assert_eq!(d[14], None);
        assert!(tsi[50..].iter().all(Option::is_some), "TSI stayed null");
        assert!(
            force[14..].iter().all(Option::is_some),
            "force index stayed null"
        );
    }

    fn ranged(index: u64, volume: Option<f64>) -> Candle {
        let base = 100.0 + index as f64 * 0.1;
        Candle::new(
            index,
            index as i64 * 60,
            base,
            base + 1.0,
            base - 1.0,
            base,
            volume,
        )
        .expect("ranged candle")
    }

    fn flat(index: u64, volume: Option<f64>) -> Candle {
        let base = 100.0 + index as f64 * 0.1;
        Candle::new(index, index as i64 * 60, base, base, base, base, volume).expect("flat candle")
    }

    #[test]
    fn chaikin_oscillator_is_null_at_and_after_a_zero_range_bar() {
        let mut candles: Vec<Candle> = (0..12).map(|i| ranged(i, Some(10.0))).collect();
        candles.push(flat(12, Some(10.0)));
        candles.extend((13..20).map(|i| ranged(i, Some(10.0))));
        let values = chaikin_oscillator(&candles);
        assert!(values[11].is_some(), "the pre-gap value must be available");
        assert!(
            values[12..].iter().all(Option::is_none),
            "a zero-range bar must not carry or reseed AD: {values:?}"
        );
        assert!(values.iter().flatten().all(|value| value.is_finite()));
    }

    #[test]
    fn chaikin_oscillator_is_never_seeded_from_a_zero_range_first_bar() {
        let mut candles = vec![flat(0, Some(10.0))];
        candles.extend((1..20).map(|i| ranged(i, Some(10.0))));
        assert!(
            chaikin_oscillator(&candles).iter().all(Option::is_none),
            "a zero-range first bar leaves the cumulative line unavailable"
        );
    }

    #[test]
    fn chaikin_oscillator_uses_shared_missing_volume_null_semantics() {
        let mut candles: Vec<Candle> = (0..12).map(|i| ranged(i, Some(10.0))).collect();
        candles.push(ranged(12, None));
        candles.extend((13..20).map(|i| ranged(i, Some(10.0))));
        let values = chaikin_oscillator(&candles);
        assert!(values[11].is_some());
        assert!(values[12..].iter().all(Option::is_none));
    }

    #[test]
    fn warmup_seeded_series_is_causal_and_deterministic() {
        let full = wave(160);
        let prefix = &full[..120];
        let (_, full_d) = stochastic(&full, 14, 3);
        let (_, prefix_d) = stochastic(prefix, 14, 3);
        assert_eq!(&full_d[..prefix.len()], &prefix_d[..]);
        let full_tsi = tsi(&full, 25, 13);
        let prefix_tsi = tsi(prefix, 25, 13);
        assert_eq!(&full_tsi[..prefix.len()], &prefix_tsi[..]);
        let full_force = force_index(&full, 13);
        let prefix_force = force_index(prefix, 13);
        assert_eq!(&full_force[..prefix.len()], &prefix_force[..]);
        assert_eq!(tsi(&full, 25, 13), full_tsi);
    }
}
