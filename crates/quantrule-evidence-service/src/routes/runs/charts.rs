//! Deterministic run chart export.
//!
//! The charts are presentation over the published run artifacts. The manifest
//! names only chart ids and availability; the SVG route renders one canonical
//! paper chart, and the ZIP route packages the same bytes with a fixed order and
//! fixed timestamps.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;
use quantrule_api::{ErrorCode, RunChartManifest, RunChartRef, RunState};
use quantrule_research::analysis::svg;
use serde_json::Value;

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::{artifact, equity, parse_run_id, trades};

const TRADES: &str = "portfolio/trades.csv";
const EQUITY: &str = "portfolio/equity.csv";
const PORTFOLIO_PROVENANCE: &str = "portfolio/provenance.json";
const READINGS: &str = "model/readings.csv";

const CHART_IDS: [&str; 15] = [
    "equity",
    "drawdown",
    "monthly_returns",
    "yearly_returns",
    "trade_pnl",
    "trade_return",
    "cumulative_trade_pnl",
    "exposure",
    "rolling_sharpe",
    "rolling_volatility",
    "benchmark",
    "trade_frequency",
    "cost_breakdown",
    "regime_performance",
    "monte_carlo",
];

struct Data {
    equity: Vec<quantrule_api::RunEquityPoint>,
    trades: Vec<quantrule_api::RunTrade>,
    candles: Vec<quantrule_research::analysis::Candle>,
    metrics: Option<quantrule_api::RunMetrics>,
}

/// Read the chart manifest for one run.
pub(crate) async fn get_run_charts(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<RunChartManifest>, ApiFailure> {
    let (record, _) = load_record(&state, &headers, &id).await?;
    if record.status != RunState::Succeeded {
        return Ok(Json(RunChartManifest {
            run_id: record.run_id.clone(),
            available: false,
            note: Some(format!("the run is {}", record.status.as_str())),
            charts: Vec::new(),
        }));
    }
    let data = load_data(&state, &record).await?;
    let charts = manifest(&data);
    let available = charts.iter().any(|chart| chart.available);
    Ok(Json(RunChartManifest {
        run_id: record.run_id,
        available,
        note: if available {
            None
        } else {
            Some(String::from("the run publishes no chartable data"))
        },
        charts,
    }))
}

/// Read one canonical SVG.
pub(crate) async fn get_run_chart(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path((id, chart)): Path<(String, String)>,
) -> Result<Response, ApiFailure> {
    let (record, _) = load_record(&state, &headers, &id).await?;
    if record.status != RunState::Succeeded {
        return Err(failure(
            ErrorCode::RunInvalid,
            format!("the run is {}", record.status.as_str()),
        ));
    }
    let chart = chart.strip_suffix(".svg").unwrap_or(&chart);
    if !CHART_IDS.contains(&chart) {
        return Err(failure(
            ErrorCode::ChartNotFound,
            format!("chart {chart} is unknown"),
        ));
    }
    let data = load_data(&state, &record).await?;
    let svg = render(&data, chart).ok_or_else(|| {
        failure(
            ErrorCode::RunInvalid,
            format!("chart {chart} has no published data"),
        )
    })?;
    let mut response = Response::new(Body::from(svg.text));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("image/svg+xml; charset=utf-8"),
    );
    Ok(response)
}

/// Package every available chart, the manifest, and a README into a ZIP.
pub(crate) async fn get_run_chart_zip(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, ApiFailure> {
    let (record, _) = load_record(&state, &headers, &id).await?;
    if record.status != RunState::Succeeded {
        return Err(failure(
            ErrorCode::RunInvalid,
            format!("the run is {}", record.status.as_str()),
        ));
    }
    let data = load_data(&state, &record).await?;
    let manifest = RunChartManifest {
        run_id: record.run_id.clone(),
        available: true,
        note: None,
        charts: manifest(&data),
    };
    let mut files: Vec<(String, Vec<u8>)> = manifest
        .charts
        .iter()
        .filter(|chart| chart.available)
        .filter_map(|chart| {
            render(&data, &chart.id).map(|svg| (format!("{}.svg", chart.id), svg.text.into_bytes()))
        })
        .collect();
    let manifest_json = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    files.push(("manifest.json".to_owned(), manifest_json));
    let chart_lines = manifest
        .charts
        .iter()
        .filter(|chart| chart.available)
        .map(|chart| format!("- {} ({})\n", chart.id, chart.section))
        .collect::<String>();
    let readme = format!(
        "QuantRule chart export\nrun: {}\ncharts: {}\nsource: published run artifacts\n\n{}",
        record.run_id,
        files.len().saturating_sub(1),
        chart_lines
    );
    files.push(("README.txt".to_owned(), readme.into_bytes()));
    let bytes = zip(&files).map_err(|message| failure(ErrorCode::Internal, message))?;
    let mut response = Response::new(Body::from(bytes));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/zip"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"quantrule-charts.zip\""),
    );
    Ok(response)
}

async fn load_record(
    state: &EvidenceState,
    headers: &HeaderMap,
    id: &str,
) -> Result<(crate::runs::RunRecord, String), ApiFailure> {
    let profile = request_profile(headers)?;
    let id = parse_run_id(id)?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let record = match runs.get(profile.clone(), id.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::RunNotFound,
                format!("run {id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    Ok((record, profile.to_string()))
}

async fn load_data(
    state: &EvidenceState,
    record: &crate::runs::RunRecord,
) -> Result<Data, ApiFailure> {
    let trades = artifact::read(state, record, TRADES)
        .await?
        .as_deref()
        .map(trades::parse_trades)
        .transpose()
        .map_err(|message| failure(ErrorCode::Internal, message))?
        .map(|(rows, _)| rows)
        .unwrap_or_default();
    let equity = artifact::read(state, record, EQUITY)
        .await?
        .as_deref()
        .map(equity::parse_equity)
        .transpose()
        .map_err(|message| failure(ErrorCode::Internal, message))?
        .unwrap_or_default();
    let provenance: Value = artifact::read(state, record, PORTFOLIO_PROVENANCE)
        .await?
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Value::Null);
    let timeframe = provenance
        .get("portfolio")
        .and_then(|value| value.get("execution_timeframe"))
        .and_then(Value::as_str)
        .and_then(timeframe_seconds);
    let candles = match (artifact::read(state, record, READINGS).await?, timeframe) {
        (Some(bytes), Some(seconds)) => parse_candles(&bytes, seconds)
            .map_err(|message| failure(ErrorCode::Internal, message))?,
        _ => Vec::new(),
    };
    let metrics = match artifact::read(state, record, "portfolio/metrics.json").await? {
        Some(bytes) => super::report::parse_metrics(&bytes).ok(),
        None => None,
    };
    Ok(Data {
        equity,
        trades,
        candles,
        metrics,
    })
}

fn manifest(data: &Data) -> Vec<RunChartRef> {
    CHART_IDS
        .iter()
        .map(|id| {
            let section = match *id {
                "equity" | "monthly_returns" | "yearly_returns" => "returns",
                "drawdown" | "rolling_volatility" => "risk",
                "trade_pnl" | "trade_return" | "cumulative_trade_pnl" | "trade_frequency" => {
                    "trades"
                }
                "exposure" => "exposure",
                "rolling_sharpe" | "monte_carlo" => "statistics",
                "benchmark" => "benchmark",
                "cost_breakdown" => "costs",
                "regime_performance" => "regime",
                _ => "returns",
            };
            let available = match *id {
                "equity" | "drawdown" | "exposure" => !data.equity.is_empty(),
                "monthly_returns" | "yearly_returns" => !data.equity.is_empty(),
                "trade_pnl" | "trade_return" | "cumulative_trade_pnl" | "trade_frequency" => {
                    !data.trades.is_empty()
                }
                "rolling_sharpe" | "rolling_volatility" => data.equity.len() >= 31,
                "benchmark" => data.candles.len() >= 2,
                "cost_breakdown" => data.metrics.is_some(),
                "regime_performance" => data.candles.len() >= 21 && !data.equity.is_empty(),
                "monte_carlo" => data.metrics.is_some() && data.trades.len() >= 2,
                _ => false,
            };
            RunChartRef {
                id: (*id).to_owned(),
                section: section.to_owned(),
                available,
                reason: (!available).then(|| {
                    match *id {
                        "trade_pnl"
                        | "trade_return"
                        | "cumulative_trade_pnl"
                        | "trade_frequency" => "no_trades",
                        "benchmark" | "regime_performance" => "benchmark_not_published",
                        "cost_breakdown" => "metrics_not_published",
                        "monte_carlo" => "no_trades",
                        _ => "insufficient_observations",
                    }
                    .to_owned()
                }),
            }
        })
        .collect()
}

fn render(data: &Data, chart: &str) -> Option<svg::Svg> {
    let source = "QuantRule · published run artifacts · derived evaluation, not evidence";
    let equity_points = data
        .equity
        .iter()
        .enumerate()
        .map(|(index, point)| (index as f64, point.equity))
        .collect::<Vec<_>>();
    let drawdown_points = data
        .equity
        .iter()
        .enumerate()
        .map(|(index, point)| (index as f64, point.drawdown))
        .collect::<Vec<_>>();
    match chart {
        "equity" => {
            let peak_points = data
                .equity
                .iter()
                .enumerate()
                .map(|(index, point)| (index as f64, point.peak_equity))
                .collect::<Vec<_>>();
            let benchmark_points = data
                .equity
                .first()
                .zip(data.candles.first())
                .filter(|(_, candle)| candle.close != 0.0)
                .map(|(equity, candle)| {
                    let factor = equity.equity / candle.close;
                    data.candles
                        .iter()
                        .enumerate()
                        .map(|(index, candle)| (index as f64, candle.close * factor))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let mut series = vec![
                ("Equity", equity_points.as_slice(), svg::color("info")),
                ("Peak", peak_points.as_slice(), svg::color("neutral")),
            ];
            if !benchmark_points.is_empty() {
                series.push((
                    "Benchmark",
                    benchmark_points.as_slice(),
                    svg::color("evaluation"),
                ));
            }
            Some(svg::multi_line(
                "Equity",
                "Published equity, running peak, and the benchmark normalized to the first equity point.",
                &series,
                source,
            ))
        }
        "drawdown" => Some(svg::line(
            "Drawdown",
            "Published drawdown from the running equity peak.",
            &drawdown_points,
            svg::color("negative"),
            source,
        )),
        "monthly_returns" => {
            let monthly = monthly_returns(&data.equity);
            let labels = monthly
                .iter()
                .map(|(year, month, _)| format!("{year}-{month:02}"))
                .collect::<Vec<_>>();
            let values = monthly
                .iter()
                .filter_map(|(_, _, value)| *value)
                .collect::<Vec<_>>();
            (!values.is_empty()).then(|| {
                svg::bars(
                    "Monthly returns",
                    "Return per UTC calendar month.",
                    &labels,
                    &values,
                    svg::color("positive"),
                    source,
                )
            })
        }
        "yearly_returns" => {
            let yearly = yearly_returns(&data.equity);
            let labels = yearly
                .iter()
                .map(|(year, _)| format!("{year}"))
                .collect::<Vec<_>>();
            let values = yearly
                .iter()
                .filter_map(|(_, value)| *value)
                .collect::<Vec<_>>();
            (!values.is_empty()).then(|| {
                svg::bars(
                    "Yearly returns",
                    "Return per UTC calendar year.",
                    &labels,
                    &values,
                    svg::color("positive"),
                    source,
                )
            })
        }
        "trade_pnl" => {
            let values = data
                .trades
                .iter()
                .map(|trade| trade.net_pnl)
                .collect::<Vec<_>>();
            (!values.is_empty()).then(|| {
                svg::histogram(
                    "Trade net P&L",
                    "Distribution of net P&L per closed trade.",
                    &values,
                    12,
                    svg::color("positive"),
                    source,
                )
            })
        }
        "trade_return" => {
            let values = data
                .trades
                .iter()
                .filter_map(|trade| trade.return_fraction)
                .collect::<Vec<_>>();
            (!values.is_empty()).then(|| {
                svg::histogram(
                    "Trade return",
                    "Distribution of return fraction per closed trade.",
                    &values,
                    12,
                    svg::color("evaluation"),
                    source,
                )
            })
        }
        "cumulative_trade_pnl" => {
            let mut cumulative = 0.0;
            let points = data
                .trades
                .iter()
                .enumerate()
                .map(|(index, trade)| {
                    cumulative += trade.net_pnl;
                    (index as f64, cumulative)
                })
                .collect::<Vec<_>>();
            (!points.is_empty()).then(|| {
                svg::line(
                    "Cumulative trade P&L",
                    "Closed-trade net P&L accumulated in portfolio order.",
                    &points,
                    svg::color("positive"),
                    source,
                )
            })
        }
        "exposure" => {
            let points = data
                .equity
                .iter()
                .enumerate()
                .filter(|(_, point)| point.equity > 0.0)
                .map(|(index, point)| (index as f64, point.position_value / point.equity))
                .collect::<Vec<_>>();
            (!points.is_empty()).then(|| {
                svg::line(
                    "Exposure",
                    "Signed position value divided by equity.",
                    &points,
                    svg::color("evaluation"),
                    source,
                )
            })
        }
        "rolling_sharpe" | "rolling_volatility" => {
            let returns = daily_returns(&data.equity);
            if returns.len() < 30 {
                return None;
            }
            let periods = periods_per_year(&data.equity).unwrap_or(365.0);
            let points = returns
                .windows(30)
                .enumerate()
                .filter_map(|(index, window)| {
                    let mean = window.iter().sum::<f64>() / window.len() as f64;
                    let variance = window
                        .iter()
                        .map(|value| (value - mean).powi(2))
                        .sum::<f64>()
                        / (window.len() - 1) as f64;
                    let sd = variance.sqrt();
                    if chart == "rolling_sharpe" {
                        (sd > 0.0).then_some((index as f64, mean / sd * periods.sqrt()))
                    } else {
                        Some((index as f64, sd * periods.sqrt()))
                    }
                })
                .collect::<Vec<_>>();
            (!points.is_empty()).then(|| {
                svg::line(
                    if chart == "rolling_sharpe" {
                        "Rolling Sharpe"
                    } else {
                        "Rolling volatility"
                    },
                    "Thirty-observation rolling window, annualized from the observed frequency.",
                    &points,
                    svg::color(if chart == "rolling_sharpe" {
                        "evaluation"
                    } else {
                        "negative"
                    }),
                    source,
                )
            })
        }
        "benchmark" => {
            if data.candles.is_empty() || data.equity.is_empty() {
                return None;
            }
            let first_equity = data.equity[0].equity;
            let first_close = data.candles[0].close;
            if first_close == 0.0 {
                return None;
            }
            let strategy = data
                .equity
                .iter()
                .enumerate()
                .map(|(index, point)| (index as f64, point.equity))
                .collect::<Vec<_>>();
            let factor = first_equity / first_close;
            let benchmark = data
                .candles
                .iter()
                .enumerate()
                .map(|(index, candle)| (index as f64, candle.close * factor))
                .collect::<Vec<_>>();
            Some(svg::multi_line(
                "Benchmark",
                "Strategy equity against the execution-timeframe close, both normalized to the first equity point.",
                &[
                    ("Strategy", strategy.as_slice(), svg::color("info")),
                    ("Buy and hold", benchmark.as_slice(), svg::color("neutral")),
                ],
                source,
            ))
        }
        "trade_frequency" => {
            let mut counts: BTreeMap<(i32, u8), f64> = BTreeMap::new();
            for trade in &data.trades {
                if let Some((year, month)) = month_of_rfc3339(&trade.entry_time) {
                    *counts.entry((year, month)).or_insert(0.0) += 1.0;
                }
            }
            let labels = counts
                .keys()
                .map(|(year, month)| format!("{year}-{month:02}"))
                .collect::<Vec<_>>();
            let values = counts.values().copied().collect::<Vec<_>>();
            (!values.is_empty()).then(|| {
                svg::bars(
                    "Trade frequency",
                    "Closed trades by entry month.",
                    &labels,
                    &values,
                    svg::color("info"),
                    source,
                )
            })
        }
        "cost_breakdown" => {
            let metrics = data.metrics.as_ref()?;
            let labels = vec![
                "commission".to_owned(),
                "execution fees".to_owned(),
                "funding paid".to_owned(),
                "funding received".to_owned(),
            ];
            let values = vec![
                metrics.commission,
                metrics.execution_fees,
                metrics.funding_paid,
                metrics.funding_received,
            ];
            Some(svg::bars(
                "Cost breakdown",
                "Published execution and funding costs.",
                &labels,
                &values,
                svg::color("cost"),
                source,
            ))
        }
        "monte_carlo" => {
            let metrics = data.metrics.as_ref()?;
            if metrics.initial_cash <= 0.0 {
                return None;
            }
            let returns = data
                .trades
                .iter()
                .map(|trade| trade.net_pnl / metrics.initial_cash)
                .collect::<Vec<_>>();
            let (p05, p50, p95, _) = quantrule_research::analysis::monte_carlo_quantiles(&returns)?;
            Some(svg::bars(
                "Monte Carlo final return",
                "Seeded trade-order reshuffle, 5000 paths: p05, p50, p95.",
                &["p05".to_owned(), "p50".to_owned(), "p95".to_owned()],
                &[p05, p50, p95],
                svg::color("evaluation"),
                source,
            ))
        }
        "regime_performance" => {
            let regimes = regime_returns(data);
            let labels = regimes
                .iter()
                .map(|(label, _)| (*label).to_owned())
                .collect::<Vec<_>>();
            let values = regimes.iter().map(|(_, value)| *value).collect::<Vec<_>>();
            (!values.is_empty()).then(|| {
                svg::bars(
                    "Regime performance",
                    "Strategy return by trailing regime class.",
                    &labels,
                    &values,
                    svg::color("positive"),
                    source,
                )
            })
        }
        _ => None,
    }
}

fn monthly_returns(equity: &[quantrule_api::RunEquityPoint]) -> Vec<(i32, u8, Option<f64>)> {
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

fn yearly_returns(equity: &[quantrule_api::RunEquityPoint]) -> Vec<(i32, Option<f64>)> {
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

fn daily_returns(equity: &[quantrule_api::RunEquityPoint]) -> Vec<f64> {
    equity
        .windows(2)
        .filter_map(|window| {
            (window[0].equity > 0.0).then_some(window[1].equity / window[0].equity - 1.0)
        })
        .collect()
}

fn periods_per_year(equity: &[quantrule_api::RunEquityPoint]) -> Option<f64> {
    let first = equity.first()?;
    let last = equity.last()?;
    let start = parse_time(&first.date);
    let end = parse_time(&last.date);
    let days = ((end - start) / 86_400 + 1).max(1) as f64;
    Some((equity.len().saturating_sub(1)) as f64 / days * 365.0)
}

fn regime_returns(data: &Data) -> Vec<(&'static str, f64)> {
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

fn month_of_rfc3339(value: &str) -> Option<(i32, u8)> {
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

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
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

fn parse_candles(
    bytes: &[u8],
    timeframe_secs: u64,
) -> Result<Vec<quantrule_research::analysis::Candle>, String> {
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
        candles.push(quantrule_research::analysis::Candle { time, close });
    }
    candles.sort_by_key(|candle| candle.time);
    Ok(candles)
}

fn zip(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    const LOCAL: u32 = 0x0403_4b50;
    const CENTRAL: u32 = 0x0201_4b50;
    const END: u32 = 0x0605_4b50;
    let mut body = Vec::new();
    let mut central = Vec::new();
    for (name, bytes) in files {
        let name_bytes = name.as_bytes();
        let crc = crc32(bytes);
        let offset = body.len() as u32;
        body.extend_from_slice(&LOCAL.to_le_bytes());
        body.extend_from_slice(&20u16.to_le_bytes());
        body.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(&0x0021u16.to_le_bytes());
        body.extend_from_slice(&crc.to_le_bytes());
        body.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        body.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        body.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        body.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(name_bytes);
        body.extend_from_slice(bytes);

        central.extend_from_slice(&CENTRAL.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0x0021u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        central.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }
    let central_offset = body.len() as u32;
    body.extend_from_slice(&central);
    body.extend_from_slice(&END.to_le_bytes());
    body.extend_from_slice(&0u16.to_le_bytes());
    body.extend_from_slice(&0u16.to_le_bytes());
    body.extend_from_slice(&(files.len() as u16).to_le_bytes());
    body.extend_from_slice(&(files.len() as u16).to_le_bytes());
    body.extend_from_slice(&(central.len() as u32).to_le_bytes());
    body.extend_from_slice(&central_offset.to_le_bytes());
    body.extend_from_slice(&0u16.to_le_bytes());
    Ok(body)
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}
