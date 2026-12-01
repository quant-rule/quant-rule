//! The run report read model over the published portfolio metrics.
//!
//! The report is a presentation of the `portfolio/metrics.json` artifact. It
//! carries the numbers the ledger published and never recomputes a return, a
//! drawdown, a trade statistic, or a monthly return.

use serde::{Deserialize, Serialize};

use crate::{Digest, RunId, RunState};

/// One monthly return published by the portfolio ledger.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonthlyReturn {
    /// The UTC year.
    pub year: i32,
    /// The UTC month, `1..=12`.
    pub month: u8,
    /// The month's return, or `None` when it is undefined.
    pub return_fraction: Option<f64>,
}

/// The portfolio metrics one finished run published.
///
/// The fields are the `quantrule.portfolio-metrics/v1` fields the report
/// presents. Unknown artifact fields, such as `schema` and `open_position`, are
/// ignored; they remain in the artifact and are not rewritten.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunMetrics {
    /// The starting cash.
    pub initial_cash: f64,
    /// The equity at the last mark, fill, or the initial cash.
    pub final_equity: f64,
    /// `final_equity / initial_cash - 1`.
    pub total_return: f64,
    /// Closed-trade net P&L.
    pub realized_pnl: f64,
    /// Open-position net P&L, or zero when flat.
    pub unrealized_pnl: f64,
    /// Closed gross P&L plus the open position's gross P&L.
    pub gross_pnl: f64,
    /// `realized_pnl + unrealized_pnl`.
    pub net_pnl: f64,
    /// Execution fees paid on every fill.
    pub execution_fees: f64,
    /// Commission paid on every fill.
    pub commission: f64,
    /// Funding paid at aligned boundaries.
    pub funding_paid: f64,
    /// Funding received at aligned boundaries.
    pub funding_received: f64,
    /// The maximum drawdown observed at any equity refresh.
    pub max_drawdown: f64,
    /// The longest run of marked bars with a positive drawdown.
    pub max_drawdown_duration_bars: usize,
    /// The number of closed trades.
    pub trades: usize,
    /// Closed trades with a positive net P&L.
    pub wins: usize,
    /// Closed trades with a negative net P&L.
    pub losses: usize,
    /// `wins / trades`, or `None` with no trades.
    pub win_rate: Option<f64>,
    /// Winning net P&L divided by the absolute losing net P&L.
    pub profit_factor: Option<f64>,
    /// Mean closed-trade net P&L, or `None` with no trades.
    pub average_trade: Option<f64>,
    /// Mean closed-trade hold in strategy bars, or `None` with no trades.
    pub average_hold_bars: Option<f64>,
    /// `sum(position_value) / sum(equity)` over marks.
    pub exposure: Option<f64>,
    /// Whether the drawdown halt has latched.
    pub halted: bool,
    /// One entry per month in the actual period.
    pub monthly_returns: Vec<MonthlyReturn>,
}

/// One run's report.
///
/// A non-succeeded run and a succeeded run without the metrics artifact carry
/// `available: false` and a note, not zeroes. A missing run is a separate
/// `run.not_found` error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunReport {
    /// The run id.
    pub run_id: RunId,
    /// The run state at read time.
    pub status: RunState,
    /// The dataset the run consumed.
    pub data_version: Digest,
    /// The configuration hash, when the run recorded one.
    pub config_hash: Option<Digest>,
    /// The frozen model artifact, when this was a promoted run.
    pub model_artifact_id: Option<Digest>,
    /// The canonical digest, when the run recorded one.
    pub digest: Option<Digest>,
    /// Whether the report carries published metrics.
    pub available: bool,
    /// Why metrics are unavailable, or `None` when they are present.
    pub note: Option<String>,
    /// The published portfolio metrics, or `None` when unavailable.
    pub metrics: Option<RunMetrics>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(byte: u8) -> Digest {
        Digest::sha256(&[byte])
    }

    fn metrics() -> RunMetrics {
        RunMetrics {
            initial_cash: 10_000.0,
            final_equity: 10_200.0,
            total_return: 0.02,
            realized_pnl: 200.0,
            unrealized_pnl: 0.0,
            gross_pnl: 210.0,
            net_pnl: 200.0,
            execution_fees: 5.0,
            commission: 5.0,
            funding_paid: 0.0,
            funding_received: 0.0,
            max_drawdown: 0.01,
            max_drawdown_duration_bars: 3,
            trades: 2,
            wins: 1,
            losses: 1,
            win_rate: Some(0.5),
            profit_factor: Some(2.0),
            average_trade: Some(100.0),
            average_hold_bars: Some(4.0),
            exposure: None,
            halted: false,
            monthly_returns: vec![MonthlyReturn {
                year: 2026,
                month: 12,
                return_fraction: Some(0.02),
            }],
        }
    }

    fn report() -> RunReport {
        RunReport {
            run_id: RunId(digest(1)),
            status: RunState::Succeeded,
            data_version: digest(2),
            config_hash: Some(digest(3)),
            model_artifact_id: None,
            digest: Some(digest(4)),
            available: true,
            note: None,
            metrics: Some(metrics()),
        }
    }

    #[test]
    fn a_report_round_trips_with_optional_fields() {
        let value = report();
        let text = serde_json::to_string(&value).expect("encode");
        let back: RunReport = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, value);
    }

    #[test]
    fn an_unavailable_report_carries_no_metrics() {
        let value = RunReport {
            available: false,
            note: Some("the run is running".to_owned()),
            metrics: None,
            ..report()
        };
        let text = serde_json::to_string(&value).expect("encode");
        assert!(text.contains("\"available\":false"));
        assert!(text.contains("\"metrics\":null"));
    }

    #[test]
    fn a_published_artifact_ignores_the_open_position_and_schema() {
        let value = serde_json::json!({
            "schema": "quantrule.portfolio-metrics/v1",
            "initial_cash": 10000.0,
            "final_equity": 10020.0,
            "total_return": 0.002,
            "realized_pnl": 20.0,
            "unrealized_pnl": 0.0,
            "gross_pnl": 21.0,
            "net_pnl": 20.0,
            "execution_fees": 1.0,
            "commission": 0.0,
            "funding_paid": 0.0,
            "funding_received": 0.0,
            "max_drawdown": 0.01,
            "max_drawdown_duration_bars": 1,
            "trades": 1,
            "wins": 1,
            "losses": 0,
            "win_rate": 1.0,
            "profit_factor": null,
            "average_trade": 20.0,
            "average_hold_bars": 2.0,
            "exposure": null,
            "halted": false,
            "open_position": {"side": "long"},
            "monthly_returns": [{"year": 2026, "month": 12, "return_fraction": 0.002}]
        });
        let parsed: RunMetrics =
            serde_json::from_value(value).expect("a published artifact parses");
        assert_eq!(parsed.trades, 1);
        assert_eq!(parsed.monthly_returns.len(), 1);
    }

    #[test]
    fn a_missing_monthly_return_is_null_not_zero() {
        let value = serde_json::json!({
            "initial_cash": 10000.0,
            "final_equity": 10000.0,
            "total_return": 0.0,
            "realized_pnl": 0.0,
            "unrealized_pnl": 0.0,
            "gross_pnl": 0.0,
            "net_pnl": 0.0,
            "execution_fees": 0.0,
            "commission": 0.0,
            "funding_paid": 0.0,
            "funding_received": 0.0,
            "max_drawdown": 0.0,
            "max_drawdown_duration_bars": 0,
            "trades": 0,
            "wins": 0,
            "losses": 0,
            "win_rate": null,
            "profit_factor": null,
            "average_trade": null,
            "average_hold_bars": null,
            "exposure": null,
            "halted": false,
            "monthly_returns": [{"year": 2026, "month": 12, "return_fraction": null}]
        });
        let parsed: RunMetrics =
            serde_json::from_value(value).expect("a published artifact parses");
        assert_eq!(parsed.monthly_returns[0].return_fraction, None);
    }
}

/// One published closed trade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunTrade {
    /// The one-based trade identifier.
    pub trade_id: u64,
    /// `long` or `short`.
    pub side: String,
    /// The traded quantity.
    pub quantity: f64,
    /// The zero-based entry bar.
    pub entry_bar: usize,
    /// The entry fill time, RFC 3339 UTC.
    pub entry_time: String,
    /// The entry fill price.
    pub entry_price: f64,
    /// The zero-based exit bar.
    pub exit_bar: usize,
    /// The exit fill time, RFC 3339 UTC.
    pub exit_time: String,
    /// The exit fill price.
    pub exit_price: f64,
    /// Gross P&L before costs.
    pub gross_pnl: f64,
    /// Execution fees on both fills.
    pub execution_fees: f64,
    /// Commission on both fills.
    pub commission: f64,
    /// Funding paid minus funding received.
    pub funding: f64,
    /// Gross P&L minus fees, commission, and funding.
    pub net_pnl: f64,
    /// Net P&L divided by entry equity, or `None` when undefined.
    pub return_fraction: Option<f64>,
    /// Strategy bars held.
    pub hold_bars: usize,
    /// `strategy`, `stop`, or `target`.
    pub exit_reason: String,
}

/// One run's published trades, capped by the requested limit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunTrades {
    /// The run id.
    pub run_id: RunId,
    /// The run state at read time.
    pub status: RunState,
    /// Whether the report carries published trades.
    pub available: bool,
    /// Why trades are unavailable, or `None` when present.
    pub note: Option<String>,
    /// The total number of published trades before the limit.
    pub total: usize,
    /// The requested row limit.
    pub limit: usize,
    /// The trade rows, in artifact order.
    pub trades: Vec<RunTrade>,
}

/// One equity point published by the portfolio ledger.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunEquityPoint {
    /// The UTC date of the point.
    pub date: String,
    /// Cash at the point.
    pub cash: f64,
    /// Position value at the point.
    pub position_value: f64,
    /// Cash plus position value.
    pub equity: f64,
    /// The highest equity seen so far.
    pub peak_equity: f64,
    /// `1 - equity / peak_equity`.
    pub drawdown: f64,
}

/// One run's published equity and drawdown series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunEquity {
    /// The run id.
    pub run_id: RunId,
    /// The run state at read time.
    pub status: RunState,
    /// Whether the report carries published equity points.
    pub available: bool,
    /// Why equity is unavailable, or `None` when present.
    pub note: Option<String>,
    /// The equity points, in artifact order.
    pub points: Vec<RunEquityPoint>,
}

#[cfg(test)]
mod result_tests {
    use super::*;

    fn digest(byte: u8) -> Digest {
        Digest::sha256(&[byte])
    }

    #[test]
    fn trades_and_equity_round_trip() {
        let trades = RunTrades {
            run_id: RunId(digest(1)),
            status: RunState::Succeeded,
            available: true,
            note: None,
            total: 1,
            limit: 100,
            trades: vec![RunTrade {
                trade_id: 1,
                side: "long".to_owned(),
                quantity: 2.0,
                entry_bar: 10,
                entry_time: "2023-11-14T22:13:20Z".to_owned(),
                entry_price: 100.0,
                exit_bar: 20,
                exit_time: "2023-11-14T22:28:20Z".to_owned(),
                exit_price: 110.0,
                gross_pnl: 20.0,
                execution_fees: 1.0,
                commission: 2.0,
                funding: 0.5,
                net_pnl: 16.5,
                return_fraction: Some(0.00165),
                hold_bars: 10,
                exit_reason: "target".to_owned(),
            }],
        };
        let text = serde_json::to_string(&trades).expect("encode trades");
        let back: RunTrades = serde_json::from_str(&text).expect("decode trades");
        assert_eq!(back, trades);

        let equity = RunEquity {
            run_id: RunId(digest(2)),
            status: RunState::Succeeded,
            available: true,
            note: None,
            points: vec![RunEquityPoint {
                date: "2023-11-15T22:13:20Z".to_owned(),
                cash: 9_200.0,
                position_value: 1_100.0,
                equity: 10_300.0,
                peak_equity: 10_300.0,
                drawdown: 0.0,
            }],
        };
        let text = serde_json::to_string(&equity).expect("encode equity");
        let back: RunEquity = serde_json::from_str(&text).expect("decode equity");
        assert_eq!(back, equity);
    }

    #[test]
    fn an_unavailable_trade_report_carries_a_note() {
        let trades = RunTrades {
            run_id: RunId(digest(3)),
            status: RunState::Queued,
            available: false,
            note: Some("the run is queued".to_owned()),
            total: 0,
            limit: 100,
            trades: Vec::new(),
        };
        let text = serde_json::to_string(&trades).expect("encode");
        assert!(text.contains("\"available\":false"));
        assert!(text.contains("the run is queued"));
    }
}

/// One metric row in a run comparison.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunComparisonRow {
    /// The published metric name.
    pub metric: String,
    /// The candidate value, when published.
    pub candidate: Option<f64>,
    /// The baseline value, when published.
    pub baseline: Option<f64>,
    /// Candidate minus baseline, when both are published.
    pub delta: Option<f64>,
    /// `higher`, `lower`, or `neutral`.
    pub direction: String,
}

/// A comparison of two runs' published portfolio metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunComparison {
    /// The candidate run.
    pub candidate_run_id: RunId,
    /// The baseline run.
    pub baseline_run_id: RunId,
    /// The candidate state at read time.
    pub candidate_status: RunState,
    /// The baseline state at read time.
    pub baseline_status: RunState,
    /// Whether both metrics artifacts were published.
    pub available: bool,
    /// Why the comparison is unavailable, or `None` when available.
    pub note: Option<String>,
    /// The metric rows.
    pub rows: Vec<RunComparisonRow>,
}

#[cfg(test)]
mod comparison_tests {
    use super::*;

    #[test]
    fn a_comparison_round_trips_with_null_values() {
        let comparison = RunComparison {
            candidate_run_id: RunId(Digest::sha256(b"candidate")),
            baseline_run_id: RunId(Digest::sha256(b"baseline")),
            candidate_status: RunState::Succeeded,
            baseline_status: RunState::Succeeded,
            available: true,
            note: None,
            rows: vec![RunComparisonRow {
                metric: "profit_factor".to_owned(),
                candidate: Some(2.0),
                baseline: None,
                delta: None,
                direction: "higher".to_owned(),
            }],
        };
        let text = serde_json::to_string(&comparison).expect("encode");
        let back: RunComparison = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, comparison);
    }
}
