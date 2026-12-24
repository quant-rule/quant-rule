//! Risk and risk-adjusted metric rows for the derived analysis.

use super::benchmark::{aligned_benchmark, capture, paired, regression};
use super::statistics::{
    Finite, correlation, historical_cvar, historical_var, longest_underwater,
    max_drawdown_currency, max_exposure, mean, recovery_days, stdev,
};
use super::{AnalysisInput, Builder, MonthlyReturn, RISK_FREE_RATE, period, periods_per_year};

pub(super) fn add_risk_metrics(
    builder: &mut Builder,
    input: &AnalysisInput,
    daily: &[f64],
    monthly: &[MonthlyReturn],
    days: u64,
) {
    let drawdowns: Vec<f64> = input
        .equity
        .iter()
        .map(|point| point.drawdown.max(0.0))
        .collect();
    let max_drawdown = input
        .equity
        .iter()
        .map(|point| point.drawdown)
        .reduce(f64::max);
    let average_drawdown = mean(&drawdowns);
    let duration = longest_underwater(&input.equity);
    let recovery = recovery_days(&input.equity);
    let volatility = stdev(daily)
        .zip(periods_per_year(input, days))
        .map(|(value, periods)| value * periods.sqrt());
    let downside: Vec<f64> = daily.iter().map(|value| value.min(0.0).powi(2)).collect();
    let downside_deviation = if downside.is_empty() {
        None
    } else {
        Some((downside.iter().sum::<f64>() / downside.len() as f64).sqrt())
    };
    let downside_annualized = downside_deviation
        .zip(periods_per_year(input, days))
        .map(|(value, periods)| value * periods.sqrt());
    let var_95 = historical_var(daily, 0.05);
    let var_99 = historical_var(daily, 0.01);
    let cvar_95 = historical_cvar(daily, 0.05);
    let cvar_99 = historical_cvar(daily, 0.01);
    let largest_daily = daily.iter().copied().reduce(f64::min);
    let month_values: Vec<f64> = monthly
        .iter()
        .filter_map(|month| month.return_fraction)
        .collect();
    let largest_monthly = month_values.iter().copied().reduce(f64::min);
    let largest_loss_fraction = input
        .trades
        .iter()
        .map(|trade| trade.net_pnl)
        .filter(|value| *value < 0.0)
        .reduce(f64::min)
        .zip((input.costs.initial_cash > 0.0).then_some(input.costs.initial_cash))
        .map(|(loss, cash)| loss.abs() / cash);
    let max_observed = max_exposure(&input.equity);

    builder.add(
        "max_drawdown",
        "risk",
        max_drawdown,
        "fraction",
        "lower",
        "published",
        (input.equity.is_empty()).then_some("no_equity_points"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "average_drawdown",
        "risk",
        average_drawdown,
        "fraction",
        "lower",
        "derived",
        (input.equity.is_empty()).then_some("no_equity_points"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "max_drawdown_duration_bars",
        "risk",
        input
            .costs
            .max_drawdown_duration_bars
            .map(|value| value as f64),
        "bars",
        "lower",
        "published",
        (input.costs.max_drawdown_duration_bars.is_none()).then_some("not_published"),
        None,
    );
    builder.add(
        "max_drawdown_duration_days",
        "risk",
        duration,
        "days",
        "lower",
        "derived",
        (input.equity.is_empty()).then_some("no_equity_points"),
        Some(input.equity.len() as u64),
    );
    let recovery_reason = if input.equity.is_empty() {
        Some("no_equity_points")
    } else if recovery.is_none() {
        Some("not_recovered")
    } else {
        None
    };
    builder.add(
        "max_drawdown_recovery_days",
        "risk",
        recovery,
        "days",
        "lower",
        "derived",
        recovery_reason,
        Some(input.equity.len() as u64),
    );
    builder.add(
        "volatility_annualized",
        "risk",
        volatility,
        "fraction",
        "lower",
        "derived",
        (daily.len() < 2).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "downside_deviation_annualized",
        "risk",
        downside_annualized,
        "fraction",
        "lower",
        "derived",
        (daily.len() < 2).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "var_95_daily",
        "risk",
        var_95,
        "fraction",
        "lower",
        "derived",
        (daily.len() < 20).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "cvar_95_daily",
        "risk",
        cvar_95,
        "fraction",
        "lower",
        "derived",
        (daily.len() < 20).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "var_99_daily",
        "risk",
        var_99,
        "fraction",
        "lower",
        "derived",
        (daily.len() < 100).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "cvar_99_daily",
        "risk",
        cvar_99,
        "fraction",
        "lower",
        "derived",
        (daily.len() < 100).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "largest_daily_loss",
        "risk",
        largest_daily,
        "fraction",
        "lower",
        "derived",
        (daily.is_empty()).then_some("no_equity_points"),
        Some(daily.len() as u64),
    );
    builder.add(
        "largest_monthly_loss",
        "risk",
        largest_monthly,
        "fraction",
        "lower",
        "derived",
        (month_values.is_empty()).then_some("no_monthly_returns"),
        Some(month_values.len() as u64),
    );
    builder.add(
        "configured_risk_per_trade",
        "risk",
        input.costs.per_trade_risk,
        "fraction",
        "lower",
        "published",
        (input.costs.per_trade_risk.is_none()).then_some("not_published"),
        None,
    );
    builder.add(
        "largest_loss_fraction_of_initial_cash",
        "risk",
        largest_loss_fraction,
        "fraction",
        "lower",
        "derived",
        (largest_loss_fraction.is_none()).then_some("no_losses"),
        Some(input.trades.len() as u64),
    );
    builder.add(
        "max_exposure_observed",
        "risk",
        max_observed,
        "fraction",
        "lower",
        "derived",
        (max_observed.is_none()).then_some("no_marks"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "configured_max_exposure",
        "risk",
        input.costs.max_exposure,
        "fraction",
        "lower",
        "published",
        (input.costs.max_exposure.is_none()).then_some("not_published"),
        None,
    );
    builder.add(
        "configured_leverage",
        "risk",
        input.costs.leverage,
        "ratio",
        "lower",
        "published",
        (input.costs.leverage.is_none()).then_some("not_published"),
        None,
    );
    builder.add(
        "max_leverage_observed",
        "risk",
        max_observed,
        "ratio",
        "lower",
        "derived",
        (max_observed.is_none()).then_some("no_marks"),
        Some(input.equity.len() as u64),
    );
}

pub(super) fn add_risk_adjusted_metrics(
    builder: &mut Builder,
    input: &AnalysisInput,
    daily: &[f64],
    monthly: &[MonthlyReturn],
    periods: Option<f64>,
) {
    let mean_daily = mean(daily);
    let sd = stdev(daily);
    let sharpe = mean_daily
        .zip(sd)
        .zip(periods)
        .and_then(|((mean, sd), periods)| {
            (sd > 0.0).then_some((mean - RISK_FREE_RATE / periods) / sd * periods.sqrt())
        });
    let downside: Vec<f64> = daily.iter().map(|value| value.min(0.0).powi(2)).collect();
    let downside_deviation = if downside.is_empty() {
        None
    } else {
        Some((downside.iter().sum::<f64>() / downside.len() as f64).sqrt())
    };
    let sortino = mean_daily
        .zip(downside_deviation)
        .zip(periods)
        .and_then(|((mean, dd), periods)| (dd > 0.0).then_some(mean / dd * periods.sqrt()));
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
    let simple_return = match (total, days) {
        (Some(total), days) if days > 0 => Some(total * 365.0 / days as f64),
        _ => None,
    };
    let max_drawdown = input
        .equity
        .iter()
        .map(|point| point.drawdown)
        .reduce(f64::max);
    let calmar = cagr
        .zip(max_drawdown)
        .and_then(|(cagr, dd)| (dd > 0.0).then_some(cagr / dd));
    let return_to_dd = total
        .zip(max_drawdown)
        .and_then(|(ret, dd)| (dd > 0.0).then_some(ret / dd));
    let volatility = stdev(daily)
        .zip(periods)
        .map(|(value, periods)| value * periods.sqrt());
    let return_to_vol = simple_return
        .zip(volatility)
        .and_then(|(ret, vol)| (vol > 0.0).then_some(ret / vol));
    let max_dd_currency = max_drawdown_currency(&input.equity);
    let recovery_factor = input
        .costs
        .net_pnl
        .check_finite()
        .zip(max_dd_currency)
        .and_then(|(net, dd)| (dd > 0.0).then_some(net / dd));
    let ulcer = if input.equity.is_empty() {
        None
    } else {
        Some(
            (input
                .equity
                .iter()
                .map(|point| point.drawdown.max(0.0).powi(2))
                .sum::<f64>()
                / input.equity.len() as f64)
                .sqrt(),
        )
    };
    let _ = monthly;

    builder.add(
        "sharpe_ratio",
        "risk_adjusted",
        sharpe,
        "ratio",
        "higher",
        "derived",
        (sharpe.is_none()).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "sortino_ratio",
        "risk_adjusted",
        sortino,
        "ratio",
        "higher",
        "derived",
        (sortino.is_none()).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "calmar_ratio",
        "risk_adjusted",
        calmar,
        "ratio",
        "higher",
        "derived",
        (calmar.is_none()).then_some("no_drawdown"),
        Some(daily.len() as u64),
    );
    builder.add(
        "return_to_max_drawdown",
        "risk_adjusted",
        return_to_dd,
        "ratio",
        "higher",
        "derived",
        (return_to_dd.is_none()).then_some("no_drawdown"),
        Some(daily.len() as u64),
    );
    builder.add(
        "return_to_volatility",
        "risk_adjusted",
        return_to_vol,
        "ratio",
        "higher",
        "derived",
        (return_to_vol.is_none()).then_some("insufficient_observations"),
        Some(daily.len() as u64),
    );
    builder.add(
        "recovery_factor",
        "risk_adjusted",
        recovery_factor,
        "ratio",
        "higher",
        "derived",
        (recovery_factor.is_none()).then_some("no_drawdown"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "ulcer_index",
        "risk_adjusted",
        ulcer,
        "fraction",
        "lower",
        "derived",
        (ulcer.is_none()).then_some("no_equity_points"),
        Some(input.equity.len() as u64),
    );
}

pub(super) fn add_benchmark_metrics(builder: &mut Builder, input: &AnalysisInput, daily: &[f64]) {
    let aligned = aligned_benchmark(input);
    let Some((_dates, benchmark_daily, benchmark_total)) = aligned else {
        for (id, unit, direction) in [
            ("benchmark_return", "fraction", "higher"),
            ("excess_return", "fraction", "higher"),
            ("alpha_annualized", "fraction", "higher"),
            ("beta", "ratio", "neutral"),
            ("correlation", "ratio", "higher"),
            ("information_ratio", "ratio", "higher"),
            ("upside_capture", "ratio", "higher"),
            ("downside_capture", "ratio", "higher"),
        ] {
            builder.unavailable(id, "benchmark", unit, direction, "benchmark_not_published");
        }
        return;
    };
    let strategy_total = match (
        input.equity.first(),
        input.equity.last(),
        input.costs.initial_cash,
    ) {
        (Some(_), Some(last), cash) if cash > 0.0 => Some(last.equity / cash - 1.0),
        _ => None,
    };
    let excess = strategy_total.map(|value| value - benchmark_total);
    let pair = paired(daily, &benchmark_daily);
    let (beta, alpha, correlation, information) =
        pair.as_ref()
            .map_or((None, None, None, None), |(strategy, benchmark)| {
                let (beta, alpha) = regression(strategy, benchmark);
                let correlation = correlation(strategy, benchmark);
                let active: Vec<f64> = strategy.iter().zip(benchmark).map(|(s, b)| s - b).collect();
                let information = mean(&active)
                    .zip(stdev(&active))
                    .zip(periods_per_year(input, period(input).days))
                    .and_then(|((mean, sd), periods)| {
                        (sd > 0.0).then_some(mean / sd * periods.sqrt())
                    });
                (beta, alpha, correlation, information)
            });
    let (upside, downside) = pair.as_ref().map_or((None, None), |(strategy, benchmark)| {
        (
            capture(strategy, benchmark, true),
            capture(strategy, benchmark, false),
        )
    });
    let observations = pair
        .as_ref()
        .map_or(0, |(strategy, _)| strategy.len() as u64);
    let alpha_annualized = alpha
        .zip(periods_per_year(input, period(input).days))
        .map(|(alpha, periods)| alpha * periods);

    builder.add(
        "benchmark_return",
        "benchmark",
        Some(benchmark_total),
        "fraction",
        "higher",
        "derived",
        None,
        Some(input.candles.len() as u64),
    );
    builder.add(
        "excess_return",
        "benchmark",
        excess,
        "fraction",
        "higher",
        "derived",
        (excess.is_none()).then_some("no_equity_points"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "alpha_annualized",
        "benchmark",
        alpha_annualized,
        "fraction",
        "higher",
        "derived",
        (alpha_annualized.is_none()).then_some("insufficient_observations"),
        Some(observations),
    );
    builder.add(
        "beta",
        "benchmark",
        beta,
        "ratio",
        "neutral",
        "derived",
        (beta.is_none()).then_some("insufficient_observations"),
        Some(observations),
    );
    builder.add(
        "correlation",
        "benchmark",
        correlation,
        "ratio",
        "higher",
        "derived",
        (correlation.is_none()).then_some("insufficient_observations"),
        Some(observations),
    );
    builder.add(
        "information_ratio",
        "benchmark",
        information,
        "ratio",
        "higher",
        "derived",
        (information.is_none()).then_some("insufficient_observations"),
        Some(observations),
    );
    builder.add(
        "upside_capture",
        "benchmark",
        upside,
        "ratio",
        "higher",
        "derived",
        (upside.is_none()).then_some("insufficient_observations"),
        Some(observations),
    );
    builder.add(
        "downside_capture",
        "benchmark",
        downside,
        "ratio",
        "lower",
        "derived",
        (downside.is_none()).then_some("insufficient_observations"),
        Some(observations),
    );
}
