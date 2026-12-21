//! Benchmark alignment and regression helpers for the derived analysis.

use std::collections::BTreeMap;

use super::AnalysisInput;
use super::statistics::mean;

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

pub(super) fn aligned_benchmark(input: &AnalysisInput) -> Option<(Vec<i64>, Vec<f64>, f64)> {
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
    (dates.len() >= 2).then_some((dates, returns, closes[closes.len() - 1] / closes[0] - 1.0))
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
