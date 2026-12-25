//! Statistical, drawdown, and exposure helpers for the derived analysis.

use super::{BOOTSTRAP_RESAMPLES, CONFIDENCE, EquityPoint, MONTE_CARLO_PATHS, SEED, Trade};
use crate::rng::Pcg32;

pub(super) fn streaks(trades: &[Trade]) -> (u64, u64) {
    let mut best_wins = 0;
    let mut best_losses = 0;
    let mut current_wins = 0;
    let mut current_losses = 0;
    for trade in trades {
        if trade.net_pnl > 0.0 {
            current_wins += 1;
            current_losses = 0;
            best_wins = best_wins.max(current_wins);
        } else if trade.net_pnl < 0.0 {
            current_losses += 1;
            current_wins = 0;
            best_losses = best_losses.max(current_losses);
        } else {
            current_wins = 0;
            current_losses = 0;
        }
    }
    (best_wins, best_losses)
}

pub(super) fn bootstrap(returns: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>) {
    if returns.len() < 2 {
        return (None, None, None);
    }
    let mut generator = Pcg32::new(SEED);
    let mut means = Vec::with_capacity(BOOTSTRAP_RESAMPLES as usize);
    for _ in 0..BOOTSTRAP_RESAMPLES {
        let mut sum = 0.0;
        for _ in 0..returns.len() {
            sum += returns[generator.below(returns.len())];
        }
        means.push(sum / returns.len() as f64);
    }
    let p_value = (means.iter().filter(|value| **value <= 0.0).count() as f64 + 1.0)
        / (f64::from(BOOTSTRAP_RESAMPLES) + 1.0);
    means.sort_by(f64::total_cmp);
    let tail = ((1.0 - CONFIDENCE) / 2.0 * f64::from(BOOTSTRAP_RESAMPLES)) as usize;
    let low = means[tail.min(means.len() - 1)];
    let high = means[means.len() - 1 - tail];
    (Some(low), Some(high), Some(p_value))
}

pub fn monte_carlo(returns: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    if returns.is_empty() {
        return (None, None, None, None);
    }
    let mut generator = Pcg32::new(SEED);
    let mut finals = Vec::with_capacity(MONTE_CARLO_PATHS as usize);
    let mut drawdowns = Vec::with_capacity(MONTE_CARLO_PATHS as usize);
    for _ in 0..MONTE_CARLO_PATHS {
        // A resampled trade return is compounded as equity; drawdown is the
        // fractional peak-to-trough decline of that compounded equity.
        let mut equity = 1.0_f64;
        let mut peak = 1.0_f64;
        let mut worst = 0.0_f64;
        for _ in 0..returns.len() {
            let trade_return = returns[generator.below(returns.len())];
            equity *= 1.0 + trade_return;
            peak = peak.max(equity);
            if peak > 0.0 {
                worst = worst.max((peak - equity) / peak);
            }
        }
        finals.push(equity - 1.0);
        drawdowns.push(worst);
    }
    finals.sort_by(f64::total_cmp);
    drawdowns.sort_by(f64::total_cmp);
    (
        Some(percentile(&finals, 0.05)),
        Some(percentile(&finals, 0.50)),
        Some(percentile(&finals, 0.95)),
        Some(percentile(&drawdowns, 0.95)),
    )
}

pub(super) fn outlier_sensitivity(trades: &[Trade]) -> (Option<f64>, Option<f64>) {
    if trades.len() < 2 {
        return (None, None);
    }
    // The contract removes the one trade with the largest absolute published
    // return fraction, not both P&L extremes.
    let mut indexed: Vec<(usize, f64)> = trades
        .iter()
        .enumerate()
        .filter_map(|(index, trade)| trade.return_fraction.map(|value| (index, value.abs())))
        .collect();
    if indexed.len() != trades.len() {
        return (None, None);
    }
    indexed.sort_by(|left, right| right.1.total_cmp(&left.1).then(left.0.cmp(&right.0)));
    let Some((removed, _)) = indexed.first().copied() else {
        return (None, None);
    };
    let without: Vec<Trade> = trades
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != removed)
        .map(|(_, trade)| *trade)
        .collect();
    (
        mean(
            &without
                .iter()
                .map(|trade| trade.net_pnl)
                .collect::<Vec<_>>(),
        ),
        profit_factor(&without),
    )
}

pub(super) fn profit_factor(trades: &[Trade]) -> Option<f64> {
    let wins: f64 = trades
        .iter()
        .map(|trade| trade.net_pnl)
        .filter(|value| *value > 0.0)
        .sum();
    let losses: f64 = trades
        .iter()
        .map(|trade| trade.net_pnl)
        .filter(|value| *value < 0.0)
        .sum::<f64>()
        .abs();
    (losses > 0.0).then_some(wins / losses)
}

pub(super) fn skewness(values: &[f64]) -> Option<f64> {
    if values.len() < 3 {
        return None;
    }
    let mean = mean(values)?;
    let m2 = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / values.len() as f64;
    let m3 = values
        .iter()
        .map(|value| (value - mean).powi(3))
        .sum::<f64>()
        / values.len() as f64;
    (m2 > 0.0).then_some(m3 / m2.powf(1.5))
}

pub(super) fn excess_kurtosis(values: &[f64]) -> Option<f64> {
    if values.len() < 4 {
        return None;
    }
    let mean = mean(values)?;
    let m2 = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / values.len() as f64;
    let m4 = values
        .iter()
        .map(|value| (value - mean).powi(4))
        .sum::<f64>()
        / values.len() as f64;
    (m2 > 0.0).then_some(m4 / (m2 * m2) - 3.0)
}

pub(super) fn lag1_autocorrelation(values: &[f64]) -> Option<f64> {
    if values.len() < 3 {
        return None;
    }
    let left = &values[..values.len() - 1];
    let right = &values[1..];
    correlation(left, right)
}

pub(super) fn historical_var(values: &[f64], tail: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    Some(-percentile(&sorted, tail))
}

pub(super) fn historical_cvar(values: &[f64], tail: f64) -> Option<f64> {
    let var = historical_var(values, tail)?;
    let threshold = -var;
    let mut tail_values: Vec<f64> = values
        .iter()
        .copied()
        .filter(|value| *value <= threshold)
        .collect();
    if tail_values.is_empty() {
        tail_values = vec![threshold];
    }
    Some(-mean(&tail_values)?)
}

pub(super) fn longest_underwater(equity: &[EquityPoint]) -> Option<f64> {
    let first = equity.first()?;
    let last = equity.last()?;
    let mut start = None;
    let mut longest = 0i64;
    for point in equity {
        if point.drawdown > 0.0 {
            start.get_or_insert(point.date);
        } else if let Some(start) = start.take() {
            longest = longest.max(point.date - start);
        }
    }
    if let Some(start) = start {
        // Open-ended: every date in the run (including the last) is underwater,
        // so the duration is inclusive of the last date, matching the closed
        // branch where the recovery date is the exclusive end.
        longest = longest.max(last.date - start + 86_400);
    }
    (last.date >= first.date).then_some(longest as f64 / 86_400.0)
}

pub(super) fn recovery_days(equity: &[EquityPoint]) -> Option<f64> {
    let (trough_index, trough) = equity
        .iter()
        .enumerate()
        .max_by(|(_, left), (_, right)| left.drawdown.total_cmp(&right.drawdown))?;
    if trough.drawdown <= 0.0 {
        return Some(0.0);
    }
    let peak = trough.peak_equity;
    equity[trough_index + 1..]
        .iter()
        .find(|point| point.equity >= peak)
        .map(|point| (point.date - trough.date) as f64 / 86_400.0)
}

pub(super) fn max_drawdown_currency(equity: &[EquityPoint]) -> Option<f64> {
    let trough = equity
        .iter()
        .max_by(|left, right| left.drawdown.total_cmp(&right.drawdown))?;
    (trough.drawdown > 0.0).then_some(trough.peak_equity - trough.equity)
}

pub(super) fn max_exposure(equity: &[EquityPoint]) -> Option<f64> {
    equity
        .iter()
        .filter(|point| point.equity > 0.0)
        .map(|point| (point.position_value / point.equity).abs())
        .reduce(f64::max)
}

pub(super) fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

pub(super) fn mean_option(values: &[f64]) -> Option<f64> {
    mean(values)
}

pub(super) fn stdev(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let mean = mean(values)?;
    let variance = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / (values.len() - 1) as f64;
    Some(variance.sqrt())
}

pub(super) fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    Some(percentile(&sorted, 0.5))
}

pub(super) fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.len() == 1 {
        return sorted[0];
    }
    let position = (sorted.len() - 1) as f64 * fraction;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    if lower == upper {
        sorted[lower]
    } else {
        let weight = position - lower as f64;
        sorted[lower] * (1.0 - weight) + sorted[upper] * weight
    }
}

pub(super) fn max(values: &[f64]) -> Option<f64> {
    values.iter().copied().reduce(f64::max)
}

pub(super) trait Finite {
    fn check_finite(self) -> Option<f64>;
}

impl Finite for f64 {
    fn check_finite(self) -> Option<f64> {
        self.is_finite().then_some(self)
    }
}

pub(super) fn correlation(left: &[f64], right: &[f64]) -> Option<f64> {
    let mean_left = mean(left)?;
    let mean_right = mean(right)?;
    let mut cov = 0.0;
    let mut var_left = 0.0;
    let mut var_right = 0.0;
    for (left, right) in left.iter().zip(right) {
        cov += (left - mean_left) * (right - mean_right);
        var_left += (left - mean_left).powi(2);
        var_right += (right - mean_right).powi(2);
    }
    let denominator = (var_left * var_right).sqrt();
    (denominator > 0.0).then_some(cov / denominator)
}
