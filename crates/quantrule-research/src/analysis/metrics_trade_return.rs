//! Trade and return metric rows for the derived analysis.

use super::calendar::{weekly_returns, yearly_returns};
use super::statistics::{mean, mean_option, median, stdev, streaks};
use super::{AnalysisInput, Builder, MonthlyReturn, period};

pub(super) fn add_trade_metrics(builder: &mut Builder, input: &AnalysisInput, days: u64) {
    let trades = &input.trades;
    let total = trades.len() as u64;
    let wins: Vec<f64> = trades
        .iter()
        .map(|trade| trade.net_pnl)
        .filter(|value| *value > 0.0)
        .collect();
    let losses: Vec<f64> = trades
        .iter()
        .map(|trade| trade.net_pnl)
        .filter(|value| *value < 0.0)
        .collect();
    let win_rate = (total > 0).then(|| wins.len() as f64 / total as f64);
    let loss_rate = (total > 0).then(|| losses.len() as f64 / total as f64);
    let average_win = mean(&wins);
    let average_loss = mean(&losses);
    let risk_reward = match (average_win, average_loss) {
        (Some(win), Some(loss)) if loss < 0.0 => Some(win / -loss),
        _ => None,
    };
    let gross_profit = wins.iter().sum::<f64>();
    let gross_loss = losses.iter().sum::<f64>().abs();
    let profit_factor = (gross_loss > 0.0).then_some(gross_profit / gross_loss);
    let expectancy =
        (total > 0).then(|| trades.iter().map(|trade| trade.net_pnl).sum::<f64>() / total as f64);
    let returns: Vec<f64> = trades
        .iter()
        .filter_map(|trade| trade.return_fraction)
        .collect();
    let expectancy_return = mean(&returns);
    let median_return = median(&returns);
    let (max_wins, max_losses) = streaks(trades);
    let average_bars = mean_option(
        &trades
            .iter()
            .map(|trade| trade.hold_bars as f64)
            .collect::<Vec<_>>(),
    );
    let average_days = mean_option(
        &trades
            .iter()
            .map(|trade| (trade.exit_time - trade.entry_time).max(0) as f64 / 86_400.0)
            .collect::<Vec<_>>(),
    );
    let largest_win = wins.iter().copied().reduce(f64::max);
    let largest_loss = losses.iter().copied().reduce(f64::min);
    let frequency = (days > 0).then(|| total as f64 / days as f64);

    builder.add(
        "win_rate",
        "trades",
        win_rate,
        "fraction",
        "higher",
        "published",
        (total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "loss_rate",
        "trades",
        loss_rate,
        "fraction",
        "lower",
        "derived",
        (total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "win_count",
        "trades",
        Some(wins.len() as f64),
        "count",
        "neutral",
        "published",
        None,
        Some(total),
    );
    builder.add(
        "loss_count",
        "trades",
        Some(losses.len() as f64),
        "count",
        "neutral",
        "published",
        None,
        Some(total),
    );
    builder.add(
        "average_win",
        "trades",
        average_win,
        "currency",
        "higher",
        "derived",
        None,
        Some(wins.len() as u64),
    );
    builder.add(
        "average_loss",
        "trades",
        average_loss,
        "currency",
        "lower",
        "derived",
        None,
        Some(losses.len() as u64),
    );
    builder.add(
        "average_risk_reward",
        "trades",
        risk_reward,
        "ratio",
        "higher",
        "derived",
        (risk_reward.is_none()).then_some("no_losses"),
        Some(total),
    );
    builder.add(
        "expectancy",
        "trades",
        expectancy,
        "currency",
        "higher",
        "derived",
        (total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "expectancy_return",
        "trades",
        expectancy_return,
        "fraction",
        "higher",
        "derived",
        (returns.is_empty()).then_some("no_trades"),
        Some(returns.len() as u64),
    );
    builder.add(
        "profit_factor",
        "trades",
        profit_factor,
        "ratio",
        "higher",
        "published",
        (profit_factor.is_none()).then_some("no_losses"),
        Some(total),
    );
    builder.add(
        "total_trades",
        "trades",
        Some(total as f64),
        "count",
        "neutral",
        "published",
        None,
        Some(total),
    );
    builder.add(
        "max_consecutive_wins",
        "trades",
        Some(max_wins as f64),
        "count",
        "higher",
        "derived",
        (total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "max_consecutive_losses",
        "trades",
        Some(max_losses as f64),
        "count",
        "lower",
        "derived",
        (total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "average_holding_bars",
        "trades",
        average_bars,
        "bars",
        "neutral",
        "published",
        (total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "average_holding_days",
        "trades",
        average_days,
        "days",
        "neutral",
        "derived",
        (total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "largest_win",
        "trades",
        largest_win,
        "currency",
        "higher",
        "derived",
        (wins.is_empty()).then_some("no_wins"),
        Some(wins.len() as u64),
    );
    builder.add(
        "largest_loss",
        "trades",
        largest_loss,
        "currency",
        "lower",
        "derived",
        (losses.is_empty()).then_some("no_losses"),
        Some(losses.len() as u64),
    );
    builder.add(
        "median_trade_return",
        "trades",
        median_return,
        "fraction",
        "higher",
        "derived",
        (returns.is_empty()).then_some("no_trades"),
        Some(returns.len() as u64),
    );
    builder.add(
        "trade_frequency_per_day",
        "trades",
        frequency,
        "ratio",
        "neutral",
        "derived",
        (days == 0 || total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "trade_frequency_per_week",
        "trades",
        frequency.map(|value| value * 7.0),
        "ratio",
        "neutral",
        "derived",
        (days == 0 || total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "trade_frequency_per_month",
        "trades",
        frequency.map(|value| value * 30.0),
        "ratio",
        "neutral",
        "derived",
        (days == 0 || total == 0).then_some("no_trades"),
        Some(total),
    );
    builder.add(
        "gross_profit",
        "trades",
        Some(gross_profit),
        "currency",
        "higher",
        "derived",
        None,
        Some(wins.len() as u64),
    );
    builder.add(
        "gross_loss",
        "trades",
        Some(gross_loss),
        "currency",
        "lower",
        "derived",
        None,
        Some(losses.len() as u64),
    );
    builder.unavailable(
        "expectancy_r",
        "trades",
        "r",
        "higher",
        "initial_risk_not_published",
    );
}

pub(super) fn add_return_metrics(
    builder: &mut Builder,
    input: &AnalysisInput,
    daily: &[f64],
    monthly: &[MonthlyReturn],
) {
    let first = input.equity.first().map(|point| point.equity);
    let last = input.equity.last().map(|point| point.equity);
    let total = match (first, last, input.costs.initial_cash) {
        (Some(_), Some(last), cash) if cash > 0.0 => Some(last / cash - 1.0),
        _ => None,
    };
    let days = period(input).days;
    let cagr = match (total, days) {
        (Some(total), days) if days > 0 && total > -1.0 => {
            Some((1.0 + total).powf(365.0 / days as f64) - 1.0)
        }
        _ => None,
    };
    let simple = match (total, days) {
        (Some(total), days) if days > 0 => Some(total * 365.0 / days as f64),
        _ => None,
    };
    let week_values = weekly_returns(&input.equity);
    let month_values: Vec<f64> = monthly
        .iter()
        .filter_map(|month| month.return_fraction)
        .collect();
    let year_values: Vec<f64> = yearly_returns(&input.equity, input.costs.initial_cash)
        .iter()
        .filter_map(|year| year.return_fraction)
        .collect();
    let best_month = month_values.iter().copied().reduce(f64::max);
    let worst_month = month_values.iter().copied().reduce(f64::min);
    let best_year = year_values.iter().copied().reduce(f64::max);
    let worst_year = year_values.iter().copied().reduce(f64::min);
    let positive_months = (!month_values.is_empty()).then(|| {
        month_values.iter().filter(|value| **value > 0.0).count() as f64 / month_values.len() as f64
    });
    let positive_years = (!year_values.is_empty()).then(|| {
        year_values.iter().filter(|value| **value > 0.0).count() as f64 / year_values.len() as f64
    });

    builder.add(
        "total_return",
        "returns",
        total,
        "fraction",
        "higher",
        "published",
        (input.equity.is_empty()).then_some("no_equity_points"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "annualized_return",
        "returns",
        simple,
        "fraction",
        "higher",
        "derived",
        (days == 0).then_some("no_period"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "cagr",
        "returns",
        cagr,
        "fraction",
        "higher",
        "derived",
        (days == 0).then_some("no_period"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "daily_return_mean",
        "returns",
        mean(daily),
        "fraction",
        "higher",
        "derived",
        (daily.is_empty()).then_some("no_equity_points"),
        Some(daily.len() as u64),
    );
    builder.add(
        "daily_return_stdev",
        "returns",
        stdev(daily),
        "fraction",
        "lower",
        "derived",
        (daily.len() < 2).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "weekly_return_mean",
        "returns",
        mean(&week_values),
        "fraction",
        "higher",
        "derived",
        (week_values.is_empty()).then_some("no_weekly_returns"),
        Some(week_values.len() as u64),
    );
    builder.add(
        "weekly_return_stdev",
        "returns",
        stdev(&week_values),
        "fraction",
        "lower",
        "derived",
        (week_values.len() < 2).then_some("insufficient_observations"),
        Some(week_values.len() as u64),
    );
    builder.add(
        "monthly_return_mean",
        "returns",
        mean(&month_values),
        "fraction",
        "higher",
        "derived",
        (month_values.is_empty()).then_some("no_monthly_returns"),
        Some(month_values.len() as u64),
    );
    builder.add(
        "monthly_return_stdev",
        "returns",
        stdev(&month_values),
        "fraction",
        "lower",
        "derived",
        (month_values.len() < 2).then_some("insufficient_observations"),
        Some(month_values.len() as u64),
    );
    builder.add(
        "best_month",
        "returns",
        best_month,
        "fraction",
        "higher",
        "derived",
        (month_values.is_empty()).then_some("no_monthly_returns"),
        Some(month_values.len() as u64),
    );
    builder.add(
        "worst_month",
        "returns",
        worst_month,
        "fraction",
        "lower",
        "derived",
        (month_values.is_empty()).then_some("no_monthly_returns"),
        Some(month_values.len() as u64),
    );
    builder.add(
        "best_year",
        "returns",
        best_year,
        "fraction",
        "higher",
        "derived",
        (year_values.is_empty()).then_some("no_yearly_returns"),
        Some(year_values.len() as u64),
    );
    builder.add(
        "worst_year",
        "returns",
        worst_year,
        "fraction",
        "lower",
        "derived",
        (year_values.is_empty()).then_some("no_yearly_returns"),
        Some(year_values.len() as u64),
    );
    builder.add(
        "positive_month_share",
        "returns",
        positive_months,
        "fraction",
        "higher",
        "derived",
        (month_values.is_empty()).then_some("no_monthly_returns"),
        Some(month_values.len() as u64),
    );
    builder.add(
        "positive_year_share",
        "returns",
        positive_years,
        "fraction",
        "higher",
        "derived",
        (year_values.is_empty()).then_some("no_yearly_returns"),
        Some(year_values.len() as u64),
    );
    builder.add(
        "return_consistency",
        "returns",
        stdev(&month_values),
        "fraction",
        "lower",
        "derived",
        (month_values.len() < 2).then_some("insufficient_observations"),
        Some(month_values.len() as u64),
    );
}
