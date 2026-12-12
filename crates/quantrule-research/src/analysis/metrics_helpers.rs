//! Shared arithmetic, calendar, benchmark, and drawdown helpers.

use super::*;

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

pub(super) fn monthly_returns(equity: &[EquityPoint]) -> Vec<MonthlyReturn> {
    let Some(first) = equity.first() else {
        return Vec::new();
    };
    let Some(last) = equity.last() else {
        return Vec::new();
    };
    let (mut year, mut month) = month_of(first.date);
    let (last_year, last_month) = month_of(last.date);
    let mut previous = None;
    let mut index = 0;
    let mut returns = Vec::new();
    loop {
        let mut month_last = None;
        while let Some(point) = equity.get(index) {
            if month_of(point.date) != (year, month) {
                break;
            }
            month_last = Some(point);
            index += 1;
        }
        let return_fraction = match (month_last, previous) {
            (Some(point), Some(prior)) if prior > 0.0 => Some(point.equity / prior - 1.0),
            (Some(point), None) => Some(point.equity / point.peak_equity.max(point.equity) - 1.0),
            _ => None,
        };
        returns.push(MonthlyReturn {
            year,
            month,
            return_fraction,
        });
        if let Some(point) = month_last {
            previous = Some(point.equity);
        }
        if (year, month) == (last_year, last_month) {
            break;
        }
        (year, month) = next_month(year, month);
    }
    returns
}

pub(super) fn yearly_returns(equity: &[EquityPoint]) -> Vec<YearReturn> {
    let Some(first) = equity.first() else {
        return Vec::new();
    };
    let Some(last) = equity.last() else {
        return Vec::new();
    };
    let (first_year, _) = month_of(first.date);
    let (last_year, _) = month_of(last.date);
    let mut previous = None;
    let mut index = 0;
    let mut returns = Vec::new();
    for year in first_year..=last_year {
        let mut year_last = None;
        while let Some(point) = equity.get(index) {
            if month_of(point.date).0 != year {
                break;
            }
            year_last = Some(point);
            index += 1;
        }
        let return_fraction = match (year_last, previous) {
            (Some(point), Some(prior)) if prior > 0.0 => Some(point.equity / prior - 1.0),
            (Some(point), None) => Some(point.equity / point.peak_equity.max(point.equity) - 1.0),
            _ => None,
        };
        returns.push(YearReturn {
            year,
            return_fraction,
        });
        if let Some(point) = year_last {
            previous = Some(point.equity);
        }
    }
    returns
}

pub(super) fn daily_returns(equity: &[EquityPoint]) -> Vec<f64> {
    equity
        .windows(2)
        .filter_map(|window| {
            let prior = window[0].equity;
            (prior > 0.0).then_some(window[1].equity / prior - 1.0)
        })
        .collect()
}

pub(super) fn aligned_strategy_returns(input: &AnalysisInput) -> Vec<f64> {
    let Some((benchmark_dates, _)) = aligned_benchmark_dates(input) else {
        return Vec::new();
    };
    let mut map: BTreeMap<i64, f64> = BTreeMap::new();
    for point in &input.equity {
        map.insert(point.date, point.equity);
    }
    let mut returns = Vec::new();
    let mut previous = None;
    for date in benchmark_dates {
        if let Some(equity) = map.get(&date).copied().or_else(|| {
            input
                .equity
                .iter()
                .rev()
                .find(|point| point.date <= date)
                .map(|point| point.equity)
        }) {
            if let Some(prior) = previous
                && prior > 0.0
            {
                returns.push(equity / prior - 1.0);
            }
            previous = Some(equity);
        }
    }
    returns
}

pub(super) fn aligned_benchmark(input: &AnalysisInput) -> Option<(Vec<f64>, f64)> {
    let (dates, closes) = aligned_benchmark_dates(input)?;
    if closes.len() < 2 || closes[0] <= 0.0 {
        return None;
    }
    let mut returns = Vec::new();
    for pair in closes.windows(2) {
        if pair[0] > 0.0 {
            returns.push(pair[1] / pair[0] - 1.0);
        }
    }
    (dates.len() >= 2).then_some((returns, closes[closes.len() - 1] / closes[0] - 1.0))
}

pub(super) fn aligned_benchmark_dates(input: &AnalysisInput) -> Option<(Vec<i64>, Vec<f64>)> {
    if input.candles.is_empty() || input.equity.is_empty() {
        return None;
    }
    let mut closes: BTreeMap<i64, f64> = BTreeMap::new();
    for candle in &input.candles {
        if candle.close > 0.0 {
            closes.insert(candle.time.div_euclid(86_400) * 86_400, candle.close);
        }
    }
    let mut dates = Vec::new();
    let mut values = Vec::new();
    for point in &input.equity {
        if let Some((_, close)) = closes.range(..=point.date).next_back() {
            dates.push(point.date);
            values.push(*close);
        }
    }
    (dates.len() >= 2).then_some((dates, values))
}

pub(super) fn paired(strategy: &[f64], benchmark: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
    let len = strategy.len().min(benchmark.len());
    (len >= 2).then(|| {
        let strategy = strategy[strategy.len() - len..].to_vec();
        let benchmark = benchmark[benchmark.len() - len..].to_vec();
        (strategy, benchmark)
    })
}

pub(super) fn regression(strategy: &[f64], benchmark: &[f64]) -> (Option<f64>, Option<f64>) {
    let mean_s = mean(strategy);
    let mean_b = mean(benchmark);
    let (Some(mean_s), Some(mean_b)) = (mean_s, mean_b) else {
        return (None, None);
    };
    let mut cov = 0.0;
    let mut var = 0.0;
    for (s, b) in strategy.iter().zip(benchmark) {
        cov += (s - mean_s) * (b - mean_b);
        var += (b - mean_b).powi(2);
    }
    if var == 0.0 {
        return (None, None);
    }
    let beta = cov / var;
    let alpha = mean_s - beta * mean_b;
    (Some(beta), Some(alpha))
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

pub(super) fn capture(strategy: &[f64], benchmark: &[f64], upside: bool) -> Option<f64> {
    let mut strategy_sum = 0.0;
    let mut benchmark_sum = 0.0;
    let mut count = 0;
    for (strategy, benchmark) in strategy.iter().zip(benchmark) {
        if (upside && *benchmark > 0.0) || (!upside && *benchmark < 0.0) {
            strategy_sum += strategy;
            benchmark_sum += benchmark;
            count += 1;
        }
    }
    (count > 0 && benchmark_sum != 0.0).then_some(strategy_sum / benchmark_sum)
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
        // A resampled trade return is compounded, not added: the dictionary
        // calls this the final return of the trade-return series.
        let mut cumulative = 0.0_f64;
        let mut peak = 0.0_f64;
        let mut worst = 0.0_f64;
        for _ in 0..returns.len() {
            cumulative = (1.0 + cumulative) * (1.0 + returns[generator.below(returns.len())]) - 1.0;
            peak = peak.max(cumulative);
            worst = worst.max(peak - cumulative);
        }
        finals.push(cumulative);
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
        longest = longest.max(last.date - start);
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

pub(super) fn month_of(timestamp: i64) -> (i32, u8) {
    let (year, month, _) = civil_from_days(timestamp.div_euclid(86_400));
    (year, month as u8)
}

pub(super) fn next_month(year: i32, month: u8) -> (i32, u8) {
    if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    }
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}

pub(super) trait Finite {
    fn check_finite(self) -> Option<f64>;
}

impl Finite for f64 {
    fn check_finite(self) -> Option<f64> {
        self.is_finite().then_some(self)
    }
}

/// Weekly returns from the last published equity point of each UTC week.
pub(super) fn weekly_returns(equity: &[EquityPoint]) -> Vec<f64> {
    let mut weeks: BTreeMap<i64, f64> = BTreeMap::new();
    for point in equity {
        weeks.insert(point.date.div_euclid(604_800), point.equity);
    }
    weeks
        .values()
        .collect::<Vec<_>>()
        .windows(2)
        .filter_map(|window| (window[0] > &0.0).then_some(window[1] / window[0] - 1.0))
        .collect()
}
