//! Cost, statistical, exposure, regime, and benchmark metric rows.

use std::collections::BTreeMap;

use super::benchmark::{aligned_benchmark, aligned_strategy_returns};
use super::calendar::daily_returns;
use super::statistics::{
    bootstrap, excess_kurtosis, lag1_autocorrelation, max, mean, mean_option, median, monte_carlo,
    outlier_sensitivity, percentile, profit_factor, skewness, stdev,
};
use super::{AnalysisInput, Builder, REGIME_TREND, REGIME_WINDOW, RegimeRow, period};

pub(super) fn add_cost_metrics(builder: &mut Builder, input: &AnalysisInput) {
    let costs = input.costs;
    let average_equity = mean_option(
        &input
            .equity
            .iter()
            .map(|point| point.equity)
            .collect::<Vec<_>>(),
    );
    let net_costs =
        costs.execution_fees + costs.commission + costs.funding_paid - costs.funding_received;
    let gross_return = (costs.initial_cash > 0.0).then(|| costs.gross_pnl / costs.initial_cash);
    let net_return = (costs.initial_cash > 0.0).then(|| costs.net_pnl / costs.initial_cash);
    let turnover = average_equity
        .zip(costs.turnover_notional)
        .and_then(|(equity, notional)| (equity > 0.0).then_some(notional / equity));
    let turnover_annual = turnover
        .zip(Some(period(input).days))
        .and_then(|(turnover, days)| (days > 0).then_some(turnover * 365.0 / days as f64));
    let order_count = costs
        .fill_count
        .zip(costs.rejection_count)
        .map(|(fills, rejections)| fills + rejections);
    let fill_rate = costs
        .fill_count
        .zip(costs.rejection_count)
        .and_then(|(fills, rejections)| {
            let orders = fills + rejections;
            (orders > 0).then(|| fills as f64 / orders as f64)
        });
    let cost_drag =
        average_equity.and_then(|equity| (equity > 0.0).then_some(net_costs / equity * 10_000.0));
    let gross_profit: f64 = input
        .trades
        .iter()
        .map(|trade| trade.net_pnl)
        .filter(|value| *value > 0.0)
        .sum();
    let cost_share = (gross_profit > 0.0).then(|| net_costs / gross_profit);
    let slippage_bps = costs
        .slippage_cost
        .zip(costs.turnover_notional)
        .and_then(|(slippage, notional)| (notional > 0.0).then(|| slippage / notional * 10_000.0));
    let slippage_reason = if costs.slippage_cost.is_none() || costs.turnover_notional.is_none() {
        Some("no_execution_summary")
    } else {
        slippage_bps.is_none().then_some("no_fills")
    };
    let turnover_reason = if costs.turnover_notional.is_none() {
        Some("no_execution_summary")
    } else {
        turnover.is_none().then_some("no_equity_points")
    };
    let turnover_annual_reason = if costs.turnover_notional.is_none() {
        Some("no_execution_summary")
    } else {
        turnover_annual.is_none().then_some("no_period")
    };
    let fill_rate_reason = if costs.fill_count.is_none() || costs.rejection_count.is_none() {
        Some("no_execution_summary")
    } else {
        fill_rate.is_none().then_some("no_orders")
    };

    builder.add(
        "commission",
        "costs",
        Some(costs.commission),
        "currency",
        "lower",
        "published",
        None,
        None,
    );
    builder.add(
        "execution_fees",
        "costs",
        Some(costs.execution_fees),
        "currency",
        "lower",
        "published",
        None,
        None,
    );
    builder.add(
        "funding_paid",
        "costs",
        Some(costs.funding_paid),
        "currency",
        "lower",
        "published",
        None,
        None,
    );
    builder.add(
        "funding_received",
        "costs",
        Some(costs.funding_received),
        "currency",
        "higher",
        "published",
        None,
        None,
    );
    builder.add(
        "net_costs",
        "costs",
        Some(net_costs),
        "currency",
        "lower",
        "derived",
        None,
        None,
    );
    builder.add(
        "slippage_cost",
        "costs",
        costs.slippage_cost,
        "currency",
        "lower",
        "published",
        costs
            .slippage_cost
            .is_none()
            .then_some("no_execution_summary"),
        costs.fill_count,
    );
    builder.add(
        "slippage_bps",
        "costs",
        slippage_bps,
        "bps",
        "lower",
        "derived",
        slippage_reason,
        costs.fill_count,
    );
    builder.add(
        "turnover_total",
        "costs",
        turnover,
        "ratio",
        "lower",
        "derived",
        turnover_reason,
        costs.fill_count,
    );
    builder.add(
        "turnover_annualized",
        "costs",
        turnover_annual,
        "ratio",
        "lower",
        "derived",
        turnover_annual_reason,
        costs.fill_count,
    );
    builder.add(
        "gross_return",
        "costs",
        gross_return,
        "fraction",
        "higher",
        "derived",
        (gross_return.is_none()).then_some("no_initial_cash"),
        None,
    );
    builder.add(
        "net_return",
        "costs",
        net_return,
        "fraction",
        "higher",
        "derived",
        (net_return.is_none()).then_some("no_initial_cash"),
        None,
    );
    builder.add(
        "fill_rate",
        "costs",
        fill_rate,
        "fraction",
        "higher",
        "derived",
        fill_rate_reason,
        order_count,
    );
    builder.add(
        "order_count",
        "costs",
        order_count.map(|count| count as f64),
        "count",
        "neutral",
        "derived",
        order_count.is_none().then_some("no_execution_summary"),
        order_count,
    );
    builder.add(
        "fill_count",
        "costs",
        costs.fill_count.map(|count| count as f64),
        "count",
        "neutral",
        "published",
        costs.fill_count.is_none().then_some("no_execution_summary"),
        costs.fill_count,
    );
    builder.add(
        "rejection_count",
        "costs",
        costs.rejection_count.map(|count| count as f64),
        "count",
        "lower",
        "published",
        costs
            .rejection_count
            .is_none()
            .then_some("no_execution_summary"),
        costs.rejection_count,
    );
    builder.add(
        "cost_drag_bps",
        "costs",
        cost_drag,
        "bps",
        "lower",
        "derived",
        (cost_drag.is_none()).then_some("no_equity_points"),
        None,
    );
    builder.add(
        "cost_share_of_gross_profit",
        "costs",
        cost_share,
        "ratio",
        "lower",
        "derived",
        (cost_share.is_none()).then_some("no_gross_profit"),
        None,
    );
    builder.unavailable(
        "spread_cost",
        "costs",
        "currency",
        "lower",
        "spread_not_published",
    );
    builder.unavailable(
        "market_impact_cost",
        "costs",
        "currency",
        "lower",
        "impact_model_not_published",
    );
    builder.unavailable(
        "borrowing_cost",
        "costs",
        "currency",
        "lower",
        "borrow_model_not_published",
    );
    builder.not_applicable(
        "partial_fill_rate",
        "costs",
        "fraction",
        "partial_fills_not_modeled",
    );
}

pub(super) struct Statistics {
    pub(super) monte_carlo: bool,
}

pub(super) fn add_statistics(builder: &mut Builder, input: &AnalysisInput) -> Statistics {
    let returns: Vec<f64> = input
        .trades
        .iter()
        .filter_map(|trade| trade.return_fraction)
        .collect();
    if returns.is_empty() {
        builder.add(
            "observations_trades",
            "statistics",
            Some(0.0),
            "count",
            "higher",
            "derived",
            None,
            Some(0),
        );
        for (id, unit, direction) in [
            ("standard_error_trade_return", "fraction", "lower"),
            ("confidence_interval_low", "fraction", "higher"),
            ("confidence_interval_high", "fraction", "higher"),
            ("t_statistic", "ratio", "higher"),
            ("bootstrap_p_value", "fraction", "lower"),
            ("skewness", "ratio", "neutral"),
            ("excess_kurtosis", "ratio", "neutral"),
            ("autocorrelation_lag1", "ratio", "neutral"),
            ("outlier_expectancy_delta", "currency", "neutral"),
            ("outlier_profit_factor_delta", "ratio", "neutral"),
            ("monte_carlo_return_p05", "fraction", "higher"),
            ("monte_carlo_return_p50", "fraction", "higher"),
            ("monte_carlo_return_p95", "fraction", "higher"),
            ("monte_carlo_max_drawdown_p95", "fraction", "lower"),
            ("trade_return_p05", "fraction", "higher"),
            ("trade_return_p50", "fraction", "higher"),
            ("trade_return_p95", "fraction", "higher"),
        ] {
            builder.unavailable(id, "statistics", unit, direction, "no_trades");
        }
        return Statistics { monte_carlo: false };
    }
    let mean_return = mean(&returns).unwrap_or(0.0);
    let sd = stdev(&returns);
    let se = sd.map(|sd| sd / (returns.len() as f64).sqrt());
    let t = se.and_then(|se| (se > 0.0).then_some(mean_return / se));
    let (ci_low, ci_high, p_value) = bootstrap(&returns);
    let skew = skewness(&returns);
    let kurtosis = excess_kurtosis(&returns);
    let returns_daily = daily_returns(&input.equity);
    let autocorrelation = lag1_autocorrelation(&returns_daily);
    let (outlier_expectancy, outlier_pf) = outlier_sensitivity(&input.trades);
    let full_expectancy = mean(
        &input
            .trades
            .iter()
            .map(|trade| trade.net_pnl)
            .collect::<Vec<_>>(),
    );
    let full_pf = profit_factor(&input.trades);
    let expectancy_delta = full_expectancy
        .zip(outlier_expectancy)
        .map(|(full, without)| full - without);
    let pf_delta = full_pf
        .zip(outlier_pf)
        .map(|(full, without)| full - without);
    let (mc_p05, mc_p50, mc_p95, mc_dd) = monte_carlo(&returns);

    builder.add(
        "observations_trades",
        "statistics",
        Some(returns.len() as f64),
        "count",
        "higher",
        "derived",
        None,
        Some(returns.len() as u64),
    );
    if returns.len() < 2 {
        for (id, direction) in [
            ("trade_return_p05", "higher"),
            ("trade_return_p50", "higher"),
            ("trade_return_p95", "higher"),
        ] {
            builder.unavailable(
                id,
                "statistics",
                "fraction",
                direction,
                "insufficient_observations",
            );
        }
    } else {
        let mut sorted_returns = returns.clone();
        sorted_returns.sort_by(f64::total_cmp);
        builder.add(
            "trade_return_p05",
            "statistics",
            Some(percentile(&sorted_returns, 0.05)),
            "fraction",
            "higher",
            "derived",
            None,
            Some(returns.len() as u64),
        );
        builder.add(
            "trade_return_p50",
            "statistics",
            Some(percentile(&sorted_returns, 0.50)),
            "fraction",
            "higher",
            "derived",
            None,
            Some(returns.len() as u64),
        );
        builder.add(
            "trade_return_p95",
            "statistics",
            Some(percentile(&sorted_returns, 0.95)),
            "fraction",
            "higher",
            "derived",
            None,
            Some(returns.len() as u64),
        );
    }
    builder.add(
        "standard_error_trade_return",
        "statistics",
        se,
        "fraction",
        "lower",
        "derived",
        (se.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "confidence_interval_low",
        "statistics",
        ci_low,
        "fraction",
        "higher",
        "derived",
        (ci_low.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "confidence_interval_high",
        "statistics",
        ci_high,
        "fraction",
        "higher",
        "derived",
        (ci_high.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "t_statistic",
        "statistics",
        t,
        "ratio",
        "higher",
        "derived",
        (t.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "bootstrap_p_value",
        "statistics",
        p_value,
        "fraction",
        "lower",
        "derived",
        p_value.is_none().then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "skewness",
        "statistics",
        skew,
        "ratio",
        "neutral",
        "derived",
        (skew.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "excess_kurtosis",
        "statistics",
        kurtosis,
        "ratio",
        "neutral",
        "derived",
        (kurtosis.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "autocorrelation_lag1",
        "statistics",
        autocorrelation,
        "ratio",
        "neutral",
        "derived",
        (autocorrelation.is_none()).then_some("insufficient_observations"),
        Some(returns_daily.len() as u64),
    );
    builder.add(
        "outlier_expectancy_delta",
        "statistics",
        expectancy_delta,
        "currency",
        "neutral",
        "derived",
        (expectancy_delta.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "outlier_profit_factor_delta",
        "statistics",
        pf_delta,
        "ratio",
        "neutral",
        "derived",
        (pf_delta.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "monte_carlo_return_p05",
        "statistics",
        mc_p05,
        "fraction",
        "higher",
        "derived",
        (mc_p05.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "monte_carlo_return_p50",
        "statistics",
        mc_p50,
        "fraction",
        "higher",
        "derived",
        (mc_p50.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "monte_carlo_return_p95",
        "statistics",
        mc_p95,
        "fraction",
        "higher",
        "derived",
        (mc_p95.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );
    builder.add(
        "monte_carlo_max_drawdown_p95",
        "statistics",
        mc_dd,
        "fraction",
        "lower",
        "derived",
        (mc_dd.is_none()).then_some("insufficient_observations"),
        Some(returns.len() as u64),
    );

    Statistics {
        monte_carlo: mc_p50.is_some(),
    }
}

pub(super) fn add_exposure_metrics(builder: &mut Builder, input: &AnalysisInput) {
    let mut long = Vec::new();
    let mut short = Vec::new();
    let mut net = Vec::new();
    let mut gross = Vec::new();
    for point in &input.equity {
        if point.equity <= 0.0 {
            continue;
        }
        let ratio = point.position_value / point.equity;
        long.push(ratio.max(0.0));
        short.push((-ratio).max(0.0));
        net.push(ratio);
        gross.push(ratio.abs());
    }
    let time_in_market = (!input.equity.is_empty()).then(|| {
        input
            .equity
            .iter()
            .filter(|point| point.position_value != 0.0)
            .count() as f64
            / input.equity.len() as f64
    });
    let concentration = (!gross.is_empty()).then(|| {
        let total: f64 = input
            .equity
            .iter()
            .filter(|point| point.equity > 0.0)
            .map(|point| (point.position_value / point.equity).abs())
            .sum();
        total
            / input
                .equity
                .iter()
                .filter(|point| point.equity > 0.0)
                .count() as f64
    });

    builder.add(
        "long_exposure_avg",
        "exposure",
        mean(&long),
        "fraction",
        "neutral",
        "derived",
        (long.is_empty()).then_some("no_marks"),
        Some(long.len() as u64),
    );
    builder.add(
        "short_exposure_avg",
        "exposure",
        mean(&short),
        "fraction",
        "neutral",
        "derived",
        (short.is_empty()).then_some("no_marks"),
        Some(short.len() as u64),
    );
    builder.add(
        "net_exposure_avg",
        "exposure",
        mean(&net),
        "fraction",
        "neutral",
        "derived",
        (net.is_empty()).then_some("no_marks"),
        Some(net.len() as u64),
    );
    builder.add(
        "gross_exposure_avg",
        "exposure",
        mean(&gross),
        "fraction",
        "lower",
        "derived",
        (gross.is_empty()).then_some("no_marks"),
        Some(gross.len() as u64),
    );
    builder.add(
        "gross_exposure_max",
        "exposure",
        max(&gross),
        "fraction",
        "lower",
        "derived",
        (gross.is_empty()).then_some("no_marks"),
        Some(gross.len() as u64),
    );
    builder.add(
        "time_in_market",
        "exposure",
        time_in_market,
        "fraction",
        "neutral",
        "derived",
        (time_in_market.is_none()).then_some("no_marks"),
        Some(input.equity.len() as u64),
    );
    builder.add(
        "position_concentration",
        "exposure",
        concentration,
        "fraction",
        "lower",
        "derived",
        (concentration.is_none()).then_some("no_marks"),
        Some(input.equity.len() as u64),
    );
    builder.unavailable(
        "asset_correlation",
        "exposure",
        "ratio",
        "lower",
        "single_instrument",
    );
    builder.not_applicable("diversification", "exposure", "ratio", "single_instrument");
    builder.unavailable(
        "capacity",
        "exposure",
        "currency",
        "higher",
        "capacity_model_not_published",
    );
}

pub(super) fn add_regime_metrics(
    builder: &mut Builder,
    input: &AnalysisInput,
    daily: &[f64],
) -> Vec<RegimeRow> {
    builder.unavailable(
        "liquidity_regime",
        "regime",
        "fraction",
        "higher",
        "liquidity_model_not_published",
    );
    builder.unavailable(
        "timeframe_consistency",
        "regime",
        "ratio",
        "neutral",
        "requires_linked_runs",
    );
    builder.not_applicable(
        "asset_consistency",
        "regime",
        "ratio",
        "requires_multi_instrument_runs",
    );
    let aligned = aligned_benchmark(input);
    let Some((benchmark_dates, benchmark_daily, _)) = aligned else {
        for (id, direction) in [
            ("regime_bull_return", "higher"),
            ("regime_bear_return", "higher"),
            ("regime_sideways_return", "higher"),
            ("regime_high_volatility_return", "higher"),
            ("regime_low_volatility_return", "higher"),
        ] {
            builder.unavailable(
                id,
                "regime",
                "fraction",
                direction,
                "benchmark_not_published",
            );
        }
        return Vec::new();
    };
    let strategy_daily = aligned_strategy_returns(input);
    if benchmark_daily.len() < REGIME_WINDOW + 1 || strategy_daily.len() != benchmark_daily.len() {
        for (id, direction) in [
            ("regime_bull_return", "higher"),
            ("regime_bear_return", "higher"),
            ("regime_sideways_return", "higher"),
            ("regime_high_volatility_return", "higher"),
            ("regime_low_volatility_return", "higher"),
        ] {
            builder.unavailable(
                id,
                "regime",
                "fraction",
                direction,
                "insufficient_observations",
            );
        }
        return Vec::new();
    }
    let mut series = Vec::new();
    for index in REGIME_WINDOW..benchmark_daily.len() {
        let trailing = benchmark_daily[index - REGIME_WINDOW..index]
            .iter()
            .copied()
            .fold(1.0, |acc, value| acc * (1.0 + value))
            - 1.0;
        let volatility = stdev(&benchmark_daily[index - REGIME_WINDOW..index]).unwrap_or(0.0);
        series.push((trailing, volatility));
    }
    let median_vol = median(
        &series
            .iter()
            .map(|(_, volatility)| *volatility)
            .collect::<Vec<_>>(),
    )
    .unwrap_or(0.0);
    let mut groups: BTreeMap<&'static str, (u64, f64, u64, u64)> = BTreeMap::new();
    for (offset, (trailing, volatility)) in series.iter().enumerate() {
        let index = REGIME_WINDOW + offset;
        let regime = if *trailing > REGIME_TREND {
            "bull"
        } else if *trailing < -REGIME_TREND {
            "bear"
        } else {
            "sideways"
        };
        let vol_regime = if *volatility >= median_vol {
            "high_volatility"
        } else {
            "low_volatility"
        };
        let strategy = strategy_daily[index];
        for key in [regime, vol_regime] {
            let entry = groups.entry(key).or_insert((0, 0.0, 0, 0));
            entry.0 += 1;
            entry.1 += strategy;
        }
    }
    for trade in &input.trades {
        let day = trade.entry_time.div_euclid(86_400) * 86_400;
        let Some(index) = benchmark_dates.iter().position(|date| *date >= day) else {
            continue;
        };
        let Some(offset) = index.checked_sub(REGIME_WINDOW) else {
            continue;
        };
        let Some(&(trailing, volatility)) = series.get(offset) else {
            continue;
        };
        let regimes = if trailing > REGIME_TREND {
            vec!["bull"]
        } else if trailing < -REGIME_TREND {
            vec!["bear"]
        } else {
            vec!["sideways"]
        };
        for key in regimes {
            let entry = groups.entry(key).or_insert((0, 0.0, 0, 0));
            entry.2 += 1;
            entry.3 += u64::from(trade.net_pnl > 0.0);
        }
        let vol_regime = if volatility >= median_vol {
            "high_volatility"
        } else {
            "low_volatility"
        };
        let entry = groups.entry(vol_regime).or_insert((0, 0.0, 0, 0));
        entry.2 += 1;
        entry.3 += u64::from(trade.net_pnl > 0.0);
    }
    let mut rows = Vec::new();
    for (regime, (days, return_sum, trades, wins)) in groups {
        let row = RegimeRow {
            regime,
            days,
            return_fraction: (days > 0).then_some(return_sum / days as f64),
            trades,
            win_rate: (trades > 0).then_some(wins as f64 / trades as f64),
        };
        rows.push(row);
    }
    let _ = daily;
    let ids = [
        ("bull", "regime_bull_return"),
        ("bear", "regime_bear_return"),
        ("sideways", "regime_sideways_return"),
        ("high_volatility", "regime_high_volatility_return"),
        ("low_volatility", "regime_low_volatility_return"),
    ];
    for (regime, id) in ids {
        match rows.iter().find(|row| row.regime == regime) {
            Some(row) => builder.add(
                id,
                "regime",
                row.return_fraction,
                "fraction",
                "higher",
                "derived",
                None,
                Some(row.days),
            ),
            None => builder.unavailable(id, "regime", "fraction", "higher", "regime_not_observed"),
        }
    }
    rows
}
