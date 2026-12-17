//! Additional oscillator readings: stochastic, TSI, CCI, force index, and
//! Chaikin oscillator. All are causal, pure OHLCV functions with null on a
//! missing or zero denominator.

use super::Candle;
use super::shared::volume;

/// Recursive EMA with an SMA seed, matching the model's EMA convention.
fn ema_series(values: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let len = values.len();
    let mut out = vec![None; len];
    if period == 0 || len < period {
        return out;
    }
    let alpha = 2.0 / (period as f64 + 1.0);
    let mut seed = 0.0;
    for value in &values[..period] {
        let Some(value) = value else {
            return out;
        };
        seed += value;
    }
    let mut previous = seed / period as f64;
    out[period - 1] = Some(previous);
    for bar in period..len {
        let Some(value) = values[bar] else {
            return out;
        };
        previous += alpha * (value - previous);
        out[bar] = Some(previous);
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
pub(super) fn chaikin_oscillator(candles: &[Candle]) -> Vec<Option<f64>> {
    let len = candles.len();
    let mut ad = vec![None; len];
    let mut running = 0.0;
    let mut complete = true;
    for bar in 0..len {
        let candle = candles[bar];
        let Some(volume) = volume(&candle) else {
            complete = false;
            continue;
        };
        let span = candle.high() - candle.low();
        if !complete {
            continue;
        }
        if span > 0.0 {
            let multiplier =
                ((candle.close() - candle.low()) - (candle.high() - candle.close())) / span;
            running += multiplier * volume;
        }
        ad[bar] = Some(running);
    }
    let fast = ema_series(&ad, 3);
    let slow = ema_series(&ad, 10);
    let mut out = vec![None; len];
    for bar in 0..len {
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
