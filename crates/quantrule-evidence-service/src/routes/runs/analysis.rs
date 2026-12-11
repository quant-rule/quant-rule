//! The derived run analysis read model.
//!
//! The route reads the immutable run artifacts, verifies their recorded hashes,
//! and calls the pure `quantrule-research` analysis module. It never writes a
//! run artifact and never changes the canonical digest.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use quantrule_api::{
    ANALYSIS_SCHEMA, AnalysisAssumptions, AnalysisCheck, AnalysisMetric, AnalysisPeriod,
    AnalysisRegime, AnalysisSource, AnalysisYearReturn, ErrorCode, MonthlyReturn, RunAnalysis,
    RunMetrics, RunState,
};
use quantrule_research::analysis::{
    AnalysisInput, BOOTSTRAP_RESAMPLES, CONFIDENCE, Candle, Costs, EquityPoint, MONTE_CARLO_PATHS,
    RISK_FREE_RATE, SEED, Trade, evaluate,
};
use serde_json::Value;

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::artifact;
use super::{equity, parse_run_id, report, trades};

const METRICS: &str = "portfolio/metrics.json";
const TRADES: &str = "portfolio/trades.csv";
const EQUITY: &str = "portfolio/equity.csv";
const PORTFOLIO_PROVENANCE: &str = "portfolio/provenance.json";
const EXECUTION_SUMMARY: &str = "execution/summary.txt";
const FILLS: &str = "execution/fills.csv";
const REJECTIONS: &str = "execution/rejections.csv";
const READINGS: &str = "model/readings.csv";

/// Read one run's derived analysis.
pub(crate) async fn get_run_analysis(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<RunAnalysis>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let record = match runs.get(profile, id.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::RunNotFound,
                format!("run {id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    let base = RunAnalysis {
        schema: ANALYSIS_SCHEMA.to_owned(),
        run_id: record.run_id.clone(),
        status: record.status,
        available: false,
        note: None,
        source_digest: record.digest.clone(),
        sources: Vec::new(),
        period: AnalysisPeriod {
            from: None,
            to: None,
            days: 0,
            observations: 0,
        },
        assumptions: assumptions(None),
        metrics: Vec::new(),
        checks: Vec::new(),
        monthly_returns: Vec::new(),
        yearly_returns: Vec::new(),
        regimes: Vec::new(),
    };
    if record.status != RunState::Succeeded {
        return Ok(Json(RunAnalysis {
            note: Some(format!("the run is {}", record.status.as_str())),
            ..base
        }));
    }
    let Some(metrics_bytes) = artifact::read(&state, &record, METRICS).await? else {
        return Ok(Json(RunAnalysis {
            note: Some(String::from("the run publishes no portfolio metrics")),
            ..base
        }));
    };
    let metrics = report::parse_metrics(&metrics_bytes).map_err(|message| {
        failure(
            ErrorCode::Internal,
            format!("the published portfolio metrics are invalid: {message}"),
        )
    })?;
    let trades_bytes = artifact::read(&state, &record, TRADES).await?;
    let equity_bytes = artifact::read(&state, &record, EQUITY).await?;
    let provenance_bytes = artifact::read(&state, &record, PORTFOLIO_PROVENANCE).await?;
    let summary_bytes = artifact::read(&state, &record, EXECUTION_SUMMARY).await?;
    let fills_bytes = artifact::read(&state, &record, FILLS).await?;
    let rejections_bytes = artifact::read(&state, &record, REJECTIONS).await?;
    let readings_bytes = artifact::read(&state, &record, READINGS).await?;

    let trades = trades_bytes
        .as_deref()
        .map(trades::parse_trades)
        .transpose()
        .map_err(|message| {
            failure(
                ErrorCode::Internal,
                format!("the published trades are invalid: {message}"),
            )
        })?
        .map(|(rows, _)| rows)
        .unwrap_or_default();
    let equity_points = equity_bytes
        .as_deref()
        .map(equity::parse_equity)
        .transpose()
        .map_err(|message| {
            failure(
                ErrorCode::Internal,
                format!("the published equity is invalid: {message}"),
            )
        })?
        .unwrap_or_default();
    let provenance: Value = provenance_bytes
        .as_deref()
        .and_then(|bytes| serde_json::from_slice(bytes).ok())
        .unwrap_or(Value::Null);
    let timeframe = provenance
        .get("portfolio")
        .and_then(|value| value.get("execution_timeframe"))
        .and_then(Value::as_str)
        .and_then(timeframe_seconds);
    let fills = fills_bytes
        .as_deref()
        .map(parse_fills)
        .transpose()
        .map_err(|message| failure(ErrorCode::Internal, message))?;
    let rejections = rejections_bytes
        .as_deref()
        .map(|bytes| count_rows(bytes, "order_id,bar,time,reason"))
        .transpose()
        .map_err(|message| failure(ErrorCode::Internal, message))?
        .unwrap_or(0);
    let summary = summary_bytes
        .as_deref()
        .map(parse_summary)
        .unwrap_or_default();

    let mut input = AnalysisInput {
        trades: trades
            .iter()
            .map(|trade| Trade {
                net_pnl: trade.net_pnl,
                return_fraction: trade.return_fraction,
                entry_time: parse_time(&trade.entry_time),
                exit_time: parse_time(&trade.exit_time),
                hold_bars: trade.hold_bars as u64,
            })
            .collect(),
        equity: equity_points
            .iter()
            .map(|point| EquityPoint {
                date: parse_time(&point.date) / 86_400 * 86_400,
                equity: point.equity,
                peak_equity: point.peak_equity,
                drawdown: point.drawdown,
                position_value: point.position_value,
            })
            .collect(),
        candles: readings_bytes
            .as_deref()
            .zip(timeframe)
            .map(|(bytes, seconds)| parse_candles(bytes, seconds))
            .transpose()
            .map_err(|message| failure(ErrorCode::Internal, message))?
            .unwrap_or_default(),
        costs: costs(&metrics, &provenance, &summary, fills.as_ref()),
    };
    input.costs.rejection_count = rejections;
    let analysis = evaluate(&input);
    let from = analysis.period.from.and_then(rfc3339);
    let to = analysis.period.to.and_then(rfc3339);
    let sources = source_refs(
        &record,
        &[
            METRICS,
            TRADES,
            EQUITY,
            PORTFOLIO_PROVENANCE,
            EXECUTION_SUMMARY,
            FILLS,
            REJECTIONS,
            READINGS,
        ],
    );
    Ok(Json(RunAnalysis {
        available: true,
        sources,
        period: AnalysisPeriod {
            from,
            to,
            days: analysis.period.days,
            observations: analysis.period.observations,
        },
        assumptions: assumptions(analysis.periods_per_year),
        metrics: analysis
            .metrics
            .into_iter()
            .map(|metric| AnalysisMetric {
                id: metric.id.to_owned(),
                section: metric.section.to_owned(),
                value: metric.value,
                unit: metric.unit.to_owned(),
                direction: metric.direction.to_owned(),
                source: metric.source.to_owned(),
                status: metric.status.to_owned(),
                reason: metric.reason.map(str::to_owned),
                observations: metric.observations,
            })
            .collect(),
        checks: analysis
            .checks
            .into_iter()
            .map(|check| AnalysisCheck {
                id: check.id.to_owned(),
                status: check.status.to_owned(),
                reason: check.reason.map(str::to_owned),
            })
            .collect(),
        monthly_returns: analysis
            .monthly_returns
            .into_iter()
            .map(|month| MonthlyReturn {
                year: month.year,
                month: month.month,
                return_fraction: month.return_fraction,
            })
            .collect(),
        yearly_returns: analysis
            .yearly_returns
            .into_iter()
            .map(|year| AnalysisYearReturn {
                year: year.year,
                return_fraction: year.return_fraction,
            })
            .collect(),
        regimes: analysis
            .regimes
            .into_iter()
            .map(|regime| AnalysisRegime {
                regime: regime.regime.to_owned(),
                days: regime.days,
                return_fraction: regime.return_fraction,
                trades: regime.trades,
                win_rate: regime.win_rate,
            })
            .collect(),
        ..base
    }))
}

fn assumptions(periods_per_year: Option<f64>) -> AnalysisAssumptions {
    AnalysisAssumptions {
        risk_free_rate: RISK_FREE_RATE,
        confidence: CONFIDENCE,
        bootstrap_resamples: u64::from(BOOTSTRAP_RESAMPLES),
        monte_carlo_paths: u64::from(MONTE_CARLO_PATHS),
        seed: SEED,
        periods_per_year,
        benchmark_basis: "price_return_no_costs".to_owned(),
        regime_rule: "trailing_20d_2pct_median_vol".to_owned(),
    }
}

fn source_refs(record: &crate::runs::RunRecord, names: &[&str]) -> Vec<AnalysisSource> {
    record
        .artifacts
        .iter()
        .filter(|artifact| names.contains(&artifact.name.as_str()))
        .map(|artifact| AnalysisSource {
            name: artifact.name.clone(),
            sha256: artifact.sha256.clone(),
        })
        .collect()
}

fn parse_time(value: &str) -> i64 {
    parse_utc(value).unwrap_or(0)
}

/// Parse the contract's `YYYY-MM-DDTHH:MM:SSZ` form into Unix seconds.
fn parse_utc(value: &str) -> Option<i64> {
    let bytes = value.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return None;
    }
    let year: i64 = value[0..4].parse().ok()?;
    let month: i64 = value[5..7].parse().ok()?;
    let day: i64 = value[8..10].parse().ok()?;
    let hour: i64 = value[11..13].parse().ok()?;
    let minute: i64 = value[14..16].parse().ok()?;
    let second: i64 = value[17..19].parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn rfc3339(seconds: i64) -> Option<String> {
    u64::try_from(seconds)
        .ok()
        .map(quantrule_runtime::clock::rfc3339)
}

fn timeframe_seconds(code: &str) -> Option<u64> {
    Some(match code {
        "1m" => 60,
        "5m" => 300,
        "15m" => 900,
        "30m" => 1_800,
        "1h" => 3_600,
        "2h" => 7_200,
        "4h" => 14_400,
        "6h" => 21_600,
        "12h" => 43_200,
        "1d" => 86_400,
        "1w" => 604_800,
        _ => return None,
    })
}

struct FillTotals {
    count: u64,
    notional: f64,
    slippage: f64,
}

fn parse_fills(bytes: &[u8]) -> Result<FillTotals, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header = lines
        .next()
        .ok_or_else(|| String::from("fills.csv has no header"))?;
    if header != "fill_id,side,quantity,reference_price,price,slippage,fee,bar,time,reason" {
        return Err(format!("fills.csv has an unexpected header: {header}"));
    }
    let mut totals = FillTotals {
        count: 0,
        notional: 0.0,
        slippage: 0.0,
    };
    for (index, line) in lines.enumerate() {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 10 {
            return Err(format!(
                "fills.csv row {} has {} fields",
                index + 2,
                fields.len()
            ));
        }
        let quantity: f64 = fields[2]
            .parse()
            .map_err(|_| format!("fills.csv row {} has invalid quantity", index + 2))?;
        let price: f64 = fields[4]
            .parse()
            .map_err(|_| format!("fills.csv row {} has invalid price", index + 2))?;
        let slippage: f64 = fields[5]
            .parse()
            .map_err(|_| format!("fills.csv row {} has invalid slippage", index + 2))?;
        totals.count += 1;
        totals.notional += quantity * price;
        totals.slippage += quantity * slippage;
    }
    Ok(totals)
}

fn count_rows(bytes: &[u8], header: &str) -> Result<u64, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let actual = lines
        .next()
        .ok_or_else(|| String::from("CSV has no header"))?;
    if actual != header {
        return Err(format!("CSV has an unexpected header: {actual}"));
    }
    Ok(lines.count() as u64)
}

fn parse_summary(bytes: &[u8]) -> BTreeMap<String, f64> {
    let mut values = BTreeMap::new();
    let Ok(text) = std::str::from_utf8(bytes) else {
        return values;
    };
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("costs: ") {
            for pair in value.split_whitespace() {
                if let Some((key, value)) = pair.split_once('=')
                    && let Ok(value) = value.parse()
                {
                    values.insert(key.to_owned(), value);
                }
            }
        }
    }
    values
}

fn costs(
    metrics: &RunMetrics,
    provenance: &Value,
    summary: &BTreeMap<String, f64>,
    fills: Option<&FillTotals>,
) -> Costs {
    let execution = provenance.get("execution");
    let per_trade_risk = execution
        .and_then(|value| value.get("per_trade_risk"))
        .and_then(Value::as_f64);
    let max_exposure = execution
        .and_then(|value| value.get("max_exposure"))
        .and_then(Value::as_f64);
    let leverage = provenance
        .get("portfolio")
        .and_then(|value| value.get("leverage"))
        .and_then(Value::as_f64);
    Costs {
        initial_cash: metrics.initial_cash,
        execution_fees: metrics.execution_fees,
        commission: metrics.commission,
        funding_paid: metrics.funding_paid,
        funding_received: metrics.funding_received,
        gross_pnl: metrics.gross_pnl,
        net_pnl: metrics.net_pnl,
        per_trade_risk,
        max_exposure,
        leverage,
        slippage_cost: summary.get("slippage").copied().unwrap_or(0.0),
        turnover_notional: fills.map_or(0.0, |totals| totals.notional),
        max_drawdown_duration_bars: Some(metrics.max_drawdown_duration_bars as u64),
        fill_count: fills.map_or(0, |totals| totals.count),
        rejection_count: 0,
    }
}

fn parse_candles(bytes: &[u8], timeframe_secs: u64) -> Result<Vec<Candle>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| String::from("readings.csv has no header"))?;
    let columns: Vec<&str> = header.split(',').collect();
    let index = |name: &str| {
        columns
            .iter()
            .position(|column| *column == name)
            .ok_or_else(|| format!("readings.csv has no {name} column"))
    };
    let timeframe_index = index("timeframe_secs")?;
    let timestamp_index = index("timestamp")?;
    let close_index = index("close")?;
    let mut candles = Vec::new();
    for (row, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() <= timeframe_index.max(timestamp_index).max(close_index) {
            return Err(format!("readings.csv row {} is short", row + 2));
        }
        let row_timeframe: u64 = fields[timeframe_index]
            .parse()
            .map_err(|_| format!("readings.csv row {} has invalid timeframe", row + 2))?;
        if row_timeframe != timeframe_secs {
            continue;
        }
        let time: i64 = fields[timestamp_index]
            .parse()
            .map_err(|_| format!("readings.csv row {} has invalid timestamp", row + 2))?;
        let close: f64 = fields[close_index]
            .parse()
            .map_err(|_| format!("readings.csv row {} has invalid close", row + 2))?;
        candles.push(Candle { time, close });
    }
    candles.sort_by_key(|candle| candle.time);
    Ok(candles)
}

#[cfg(test)]
mod tests {
    use super::{parse_candles, parse_time, parse_utc, timeframe_seconds};

    #[test]
    fn the_contract_time_is_parsed_to_unix_seconds() {
        assert_eq!(parse_utc("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_utc("2024-02-29T12:34:56Z"), Some(1_709_210_096));
        assert_eq!(parse_utc("not-a-time"), None);
        assert_eq!(parse_time("2026-12-11T00:00:00Z"), 1_796_947_200);
    }

    #[test]
    fn the_timeframe_codes_are_the_ladder_codes() {
        assert_eq!(timeframe_seconds("1m"), Some(60));
        assert_eq!(timeframe_seconds("5m"), Some(300));
        assert_eq!(timeframe_seconds("1h"), Some(3_600));
        assert_eq!(timeframe_seconds("1d"), Some(86_400));
        assert_eq!(timeframe_seconds("7m"), None);
    }

    #[test]
    fn candles_are_filtered_to_the_execution_timeframe() {
        let csv = "timeframe_secs,timestamp,open,high,low,close,volume\n60,100,1,2,1,2,10\n300,100,1,2,1,3,10\n60,160,2,3,2,3,10\n";
        let candles = parse_candles(csv.as_bytes(), 60).expect("candles");
        assert_eq!(candles.len(), 2);
        assert_eq!(candles[0].close, 2.0);
        assert_eq!(candles[1].time, 160);
    }
}
