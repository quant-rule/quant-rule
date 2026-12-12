//! The chart data shape and its return-series helpers.
//!
//! The helpers are presentation over the published run artifacts. The monthly
//! and yearly tables keep the chart's first-period behavior; they are not the
//! research analysis tables.

use std::collections::BTreeMap;

use super::artifact_read::days_from_civil;

pub(super) struct Data {
    pub(super) equity: Vec<quantrule_api::RunEquityPoint>,
    pub(super) trades: Vec<quantrule_api::RunTrade>,
    pub(super) candles: Vec<quantrule_research::analysis::Candle>,
    pub(super) metrics: Option<quantrule_api::RunMetrics>,
}

pub(super) fn monthly_returns(
    equity: &[quantrule_api::RunEquityPoint],
) -> Vec<(i32, u8, Option<f64>)> {
    let mut result: BTreeMap<(i32, u8), f64> = BTreeMap::new();
    for point in equity {
        if let Some((year, month)) = month_of_rfc3339(&point.date) {
            result.insert((year, month), point.equity);
        }
    }
    let mut previous: Option<f64> = None;
    result
        .into_iter()
        .map(|((year, month), value)| {
            let return_fraction =
                previous.and_then(|prior| (prior > 0.0).then_some(value / prior - 1.0));
            previous = Some(value);
            (year, month, return_fraction)
        })
        .collect()
}

pub(super) fn yearly_returns(equity: &[quantrule_api::RunEquityPoint]) -> Vec<(i32, Option<f64>)> {
    let mut result: BTreeMap<i32, f64> = BTreeMap::new();
    for point in equity {
        if let Some((year, _)) = month_of_rfc3339(&point.date) {
            result.insert(year, point.equity);
        }
    }
    let mut previous: Option<f64> = None;
    result
        .into_iter()
        .map(|(year, value)| {
            let return_fraction =
                previous.and_then(|prior| (prior > 0.0).then_some(value / prior - 1.0));
            previous = Some(value);
            (year, return_fraction)
        })
        .collect()
}

pub(super) fn daily_returns(equity: &[quantrule_api::RunEquityPoint]) -> Vec<f64> {
    equity
        .windows(2)
        .filter_map(|window| {
            (window[0].equity > 0.0).then_some(window[1].equity / window[0].equity - 1.0)
        })
        .collect()
}

pub(super) fn periods_per_year(equity: &[quantrule_api::RunEquityPoint]) -> Option<f64> {
    let first = equity.first()?;
    let last = equity.last()?;
    let start = parse_time(&first.date);
    let end = parse_time(&last.date);
    let days = ((end - start) / 86_400 + 1).max(1) as f64;
    Some((equity.len().saturating_sub(1)) as f64 / days * 365.0)
}

pub(super) fn regime_returns(data: &Data) -> Vec<(&'static str, f64)> {
    let strategy = data
        .equity
        .iter()
        .map(|point| (parse_time(&point.date), point.equity))
        .collect::<Vec<_>>();
    let closes = data
        .candles
        .iter()
        .map(|candle| (candle.time.div_euclid(86_400) * 86_400, candle.close))
        .collect::<BTreeMap<_, _>>();
    let aligned = strategy
        .iter()
        .filter_map(|(date, equity)| {
            closes
                .range(..=date)
                .next_back()
                .map(|(_, close)| (*date, *equity, *close))
        })
        .collect::<Vec<_>>();
    if aligned.len() < 21 {
        return Vec::new();
    }
    let mut benchmark_returns = Vec::new();
    for window in aligned.windows(2) {
        if window[0].2 > 0.0 {
            benchmark_returns.push(window[1].2 / window[0].2 - 1.0);
        }
    }
    if benchmark_returns.len() < 20 {
        return Vec::new();
    }
    let mut groups: BTreeMap<&'static str, f64> = BTreeMap::new();
    for index in 20..benchmark_returns.len() {
        let trailing = benchmark_returns[index - 20..index]
            .iter()
            .fold(1.0, |acc, value| acc * (1.0 + value))
            - 1.0;
        let regime = if trailing > 0.02 {
            "bull"
        } else if trailing < -0.02 {
            "bear"
        } else {
            "sideways"
        };
        let strategy_return =
            aligned
                .get(index + 1)
                .zip(aligned.get(index))
                .map_or(0.0, |(next, prior)| {
                    if prior.1 > 0.0 {
                        next.1 / prior.1 - 1.0
                    } else {
                        0.0
                    }
                });
        *groups.entry(regime).or_insert(0.0) += strategy_return;
    }
    groups.into_iter().collect()
}

pub(super) fn month_of_rfc3339(value: &str) -> Option<(i32, u8)> {
    let year: i32 = value.get(0..4)?.parse().ok()?;
    let month: u8 = value.get(5..7)?.parse().ok()?;
    (1..=12).contains(&month).then_some((year, month))
}

fn parse_time(value: &str) -> i64 {
    let bytes = value.as_bytes();
    if bytes.len() != 20 {
        return 0;
    }
    let year: i64 = value[0..4].parse().unwrap_or(1970);
    let month: i64 = value[5..7].parse().unwrap_or(1);
    let day: i64 = value[8..10].parse().unwrap_or(1);
    let hour: i64 = value[11..13].parse().unwrap_or(0);
    let minute: i64 = value[14..16].parse().unwrap_or(0);
    let second: i64 = value[17..19].parse().unwrap_or(0);
    days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second
}
