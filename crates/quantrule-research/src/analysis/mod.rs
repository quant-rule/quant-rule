//! Derived evaluation of one completed run.
//!
//! The module is pure: it takes the published trades, equity points, execution
//! candles, and cost totals, and returns a deterministic metric document. It
//! never reads a clock, a file, or an unordered map. Every metric that the
//! inputs cannot support is returned as unavailable with a stable reason.
//!
//! Statistics is confined to evaluation. Nothing in this module is reachable
//! from the model, strategy, execution, or portfolio signal path.

mod benchmark;
mod calendar;
mod metrics_cost_statistics;
mod metrics_risk;
mod metrics_trade_return;
mod statistics;

use calendar::{daily_returns, monthly_returns, yearly_returns};
use metrics_cost_statistics::{
    Statistics, add_cost_metrics, add_exposure_metrics, add_regime_metrics, add_statistics,
};
use metrics_risk::{add_benchmark_metrics, add_risk_adjusted_metrics, add_risk_metrics};
use metrics_trade_return::{add_return_metrics, add_trade_metrics};
use statistics::monte_carlo;

/// The risk-free rate used by the risk-adjusted measures.
pub const RISK_FREE_RATE: f64 = 0.0;
/// The confidence level of the bootstrap interval.
pub const CONFIDENCE: f64 = 0.95;
/// The number of bootstrap resamples.
pub const BOOTSTRAP_RESAMPLES: u32 = 5_000;
/// The number of Monte Carlo trade-order paths.
pub const MONTE_CARLO_PATHS: u32 = 5_000;
/// The explicit seed behind every resample.
pub const SEED: u64 = 0;
/// The trailing window used by the regime classifier.
pub const REGIME_WINDOW: usize = 20;
/// The trend threshold used by the regime classifier.
pub const REGIME_TREND: f64 = 0.02;

/// One published trade.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trade {
    /// Closed-trade net P&L.
    pub net_pnl: f64,
    /// `net_pnl / entry_equity`, when published.
    pub return_fraction: Option<f64>,
    /// Entry time as UTC Unix seconds.
    pub entry_time: i64,
    /// Exit time as UTC Unix seconds.
    pub exit_time: i64,
    /// Strategy bars held.
    pub hold_bars: u64,
}

/// One published daily equity point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EquityPoint {
    /// UTC date as Unix seconds at midnight.
    pub date: i64,
    /// Equity at the last mark of the date.
    pub equity: f64,
    /// Peak equity at the mark.
    pub peak_equity: f64,
    /// Published drawdown fraction.
    pub drawdown: f64,
    /// Signed position value at the mark.
    pub position_value: f64,
}

/// One execution-timeframe candle close.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candle {
    /// Bar open time as UTC Unix seconds.
    pub time: i64,
    /// Close price.
    pub close: f64,
}

/// The cost and sizing totals published by execution and portfolio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Costs {
    /// The starting cash.
    pub initial_cash: f64,
    /// Execution fees paid on every fill.
    pub execution_fees: f64,
    /// Commission paid on every fill.
    pub commission: f64,
    /// Funding paid.
    pub funding_paid: f64,
    /// Funding received.
    pub funding_received: f64,
    /// Gross P&L before costs.
    pub gross_pnl: f64,
    /// Net P&L after costs.
    pub net_pnl: f64,
    /// The configured per-trade risk fraction.
    pub per_trade_risk: Option<f64>,
    /// The configured maximum exposure.
    pub max_exposure: Option<f64>,
    /// The configured leverage.
    pub leverage: Option<f64>,
    /// Sum of per-unit slippage times quantity, or `None` when the execution
    /// summary is absent.
    pub slippage_cost: Option<f64>,
    /// Sum of fill notional, or `None` when the fills artifact is absent.
    pub turnover_notional: Option<f64>,
    /// Published maximum drawdown duration in strategy bars.
    pub max_drawdown_duration_bars: Option<u64>,
    /// Filled orders, or `None` when the fills artifact is absent.
    pub fill_count: Option<u64>,
    /// Rejected orders, or `None` when the rejections artifact is absent.
    pub rejection_count: Option<u64>,
}

/// The inputs of one analysis.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnalysisInput {
    /// The published closed trades, in portfolio order.
    pub trades: Vec<Trade>,
    /// The published equity points, oldest first.
    pub equity: Vec<EquityPoint>,
    /// The execution-timeframe candles, oldest first.
    pub candles: Vec<Candle>,
    /// The cost totals.
    pub costs: Costs,
}

impl Default for Costs {
    fn default() -> Self {
        Self {
            initial_cash: 0.0,
            execution_fees: 0.0,
            commission: 0.0,
            funding_paid: 0.0,
            funding_received: 0.0,
            gross_pnl: 0.0,
            net_pnl: 0.0,
            per_trade_risk: None,
            max_exposure: None,
            leverage: None,
            slippage_cost: None,
            turnover_notional: None,
            max_drawdown_duration_bars: None,
            fill_count: None,
            rejection_count: None,
        }
    }
}

/// One metric row.
#[derive(Debug, Clone, PartialEq)]
pub struct Metric {
    /// Stable metric id.
    pub id: &'static str,
    /// Section code.
    pub section: &'static str,
    /// Numeric value.
    pub value: Option<f64>,
    /// Unit code.
    pub unit: &'static str,
    /// Direction code.
    pub direction: &'static str,
    /// Source code.
    pub source: &'static str,
    /// Status code.
    pub status: &'static str,
    /// Reason code.
    pub reason: Option<&'static str>,
    /// Observation count.
    pub observations: Option<u64>,
}

/// One robustness check.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    /// Stable check id.
    pub id: &'static str,
    /// Status code.
    pub status: &'static str,
    /// Reason or detail code.
    pub reason: Option<&'static str>,
}

/// One monthly return.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonthlyReturn {
    /// UTC year.
    pub year: i32,
    /// UTC month, `1..=12`.
    pub month: u8,
    /// Return fraction, or `None`.
    pub return_fraction: Option<f64>,
}

/// One yearly return.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YearReturn {
    /// UTC year.
    pub year: i32,
    /// Return fraction, or `None`.
    pub return_fraction: Option<f64>,
}

/// One regime row.
#[derive(Debug, Clone, PartialEq)]
pub struct RegimeRow {
    /// Regime code.
    pub regime: &'static str,
    /// Observed days.
    pub days: u64,
    /// Strategy return over those days.
    pub return_fraction: Option<f64>,
    /// Trades entered on those days.
    pub trades: u64,
    /// Win rate on those trades.
    pub win_rate: Option<f64>,
}

/// The actual period.
#[derive(Debug, Clone, PartialEq)]
pub struct Period {
    /// First equity date.
    pub from: Option<i64>,
    /// Last equity date.
    pub to: Option<i64>,
    /// Calendar days.
    pub days: u64,
    /// Equity points.
    pub observations: u64,
}

/// The analysis result.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    /// Metric rows.
    pub metrics: Vec<Metric>,
    /// Robustness checks.
    pub checks: Vec<Check>,
    /// Monthly returns.
    pub monthly_returns: Vec<MonthlyReturn>,
    /// Yearly returns.
    pub yearly_returns: Vec<YearReturn>,
    /// Regime rows.
    pub regimes: Vec<RegimeRow>,
    /// Actual period.
    pub period: Period,
    /// Observed annualization.
    pub periods_per_year: Option<f64>,
}

struct Builder {
    metrics: Vec<Metric>,
}

impl Builder {
    fn new() -> Self {
        Self {
            metrics: Vec::new(),
        }
    }

    // The builder is a flat record constructor: each argument is one field of
    // the metric row, and a second argument object would add a parallel type.
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        id: &'static str,
        section: &'static str,
        value: Option<f64>,
        unit: &'static str,
        direction: &'static str,
        source: &'static str,
        reason: Option<&'static str>,
        observations: Option<u64>,
    ) {
        let (status, value, reason) = match reason {
            Some(reason) => ("unavailable", None, Some(reason)),
            None => match value {
                Some(value) if value.is_finite() => {
                    ("available", Some(normalize_zero(value)), None)
                }
                Some(_) => ("unavailable", None, Some("non_finite")),
                None => ("unavailable", None, Some("missing_measurement")),
            },
        };
        self.metrics.push(Metric {
            id,
            section,
            value,
            unit,
            direction,
            source,
            status,
            reason,
            observations,
        });
    }

    fn unavailable(
        &mut self,
        id: &'static str,
        section: &'static str,
        unit: &'static str,
        direction: &'static str,
        reason: &'static str,
    ) {
        self.add(
            id,
            section,
            None,
            unit,
            direction,
            "derived",
            Some(reason),
            None,
        );
    }

    fn not_applicable(
        &mut self,
        id: &'static str,
        section: &'static str,
        unit: &'static str,
        reason: &'static str,
    ) {
        self.metrics.push(Metric {
            id,
            section,
            value: None,
            unit,
            direction: "neutral",
            source: "derived",
            status: "not_applicable",
            reason: Some(reason),
            observations: None,
        });
    }

    fn finish(self) -> Vec<Metric> {
        self.metrics
    }
}

fn normalize_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// The seeded Monte Carlo final-return quantiles for a trade sample.
///
/// The sample is the published per-trade return fraction. The function is
/// public so the chart exporter can draw the same distribution the analysis
/// metrics publish.
#[must_use]
pub fn monte_carlo_quantiles(returns: &[f64]) -> Option<(f64, f64, f64, f64)> {
    let (p05, p50, p95, drawdown) = monte_carlo(returns);
    Some((p05?, p50?, p95?, drawdown?))
}

/// Evaluate one run.
#[must_use]
pub fn evaluate(input: &AnalysisInput) -> Analysis {
    let period = period(input);
    let periods_per_year = periods_per_year(input, period.days);
    let daily = daily_returns(&input.equity);
    let monthly = monthly_returns(&input.equity, input.costs.initial_cash);
    let yearly = yearly_returns(&input.equity, input.costs.initial_cash);
    let mut builder = Builder::new();

    add_trade_metrics(&mut builder, input, period.days);
    add_return_metrics(&mut builder, input, &daily, &monthly);
    add_risk_metrics(&mut builder, input, &daily, &monthly, period.days);
    add_risk_adjusted_metrics(&mut builder, input, &daily, &monthly, periods_per_year);
    add_benchmark_metrics(&mut builder, input, &daily);
    add_cost_metrics(&mut builder, input);
    let statistics = add_statistics(&mut builder, input);
    add_exposure_metrics(&mut builder, input);
    let regimes = add_regime_metrics(&mut builder, input, &daily);
    let checks = checks(input, &statistics, &regimes);

    Analysis {
        metrics: builder.finish(),
        checks,
        monthly_returns: monthly,
        yearly_returns: yearly,
        regimes,
        period,
        periods_per_year,
    }
}

fn period(input: &AnalysisInput) -> Period {
    let from = input.equity.first().map(|point| point.date);
    let to = input.equity.last().map(|point| point.date);
    let days = match (from, to) {
        (Some(from), Some(to)) if to >= from => ((to - from) / 86_400 + 1) as u64,
        _ => 0,
    };
    Period {
        from,
        to,
        days,
        observations: input.equity.len() as u64,
    }
}

fn periods_per_year(input: &AnalysisInput, _days: u64) -> Option<f64> {
    if input.equity.len() < 2 {
        return None;
    }
    let first = input.equity.first()?.date;
    let last = input.equity.last()?.date;
    let span_days = (last - first) / 86_400;
    if span_days <= 0 {
        return None;
    }
    let value = (input.equity.len() - 1) as f64 / span_days as f64 * 365.0;
    (value.is_finite() && value > 0.0).then_some(value)
}

fn checks(input: &AnalysisInput, statistics: &Statistics, regimes: &[RegimeRow]) -> Vec<Check> {
    let mut checks = vec![
        Check {
            id: "in_sample",
            status: "not_recorded",
            reason: Some("no_research_link"),
        },
        Check {
            id: "out_of_sample",
            status: "not_recorded",
            reason: Some("no_research_link"),
        },
        Check {
            id: "holdout",
            status: "not_recorded",
            reason: Some("no_research_link"),
        },
        Check {
            id: "multiple_testing",
            status: "not_recorded",
            reason: Some("no_research_link"),
        },
        Check {
            id: "walk_forward",
            status: "not_recorded",
            reason: Some("requires_pre_registered_folds"),
        },
        Check {
            id: "parameter_sensitivity",
            status: "not_recorded",
            reason: Some("requires_multiple_runs"),
        },
        Check {
            id: "cost_stress",
            status: "not_recorded",
            reason: Some("requires_rerun"),
        },
        Check {
            id: "slippage_stress",
            status: "not_recorded",
            reason: Some("requires_rerun"),
        },
        Check {
            id: "cross_validation",
            status: "not_recorded",
            reason: Some("requires_pre_registered_folds"),
        },
        Check {
            id: "look_ahead_bias",
            status: "covered_by_test_suite",
            reason: Some("workspace_causality_tests"),
        },
        Check {
            id: "survivorship_bias",
            status: "not_applicable",
            reason: Some("single_recorded_instrument"),
        },
        Check {
            id: "data_snooping",
            status: "not_recorded",
            reason: Some("no_research_link"),
        },
    ];
    checks.push(Check {
        id: "monte_carlo_trade_order",
        status: if statistics.monte_carlo {
            "pass"
        } else {
            "unavailable"
        },
        reason: if statistics.monte_carlo {
            Some("seed_0_5000_paths")
        } else {
            Some("no_trades")
        },
    });
    checks.push(Check {
        id: "regime_analysis",
        status: if regimes.is_empty() {
            "unavailable"
        } else {
            "pass"
        },
        reason: if regimes.is_empty() {
            Some("benchmark_not_published")
        } else {
            Some("trailing_20d_rule")
        },
    });
    let _ = input;
    checks
}

#[cfg(test)]
mod tests;
