//! Deterministic run chart export.
//!
//! The charts are presentation over the published run artifacts. The manifest
//! names only chart ids and availability; the SVG route renders one canonical
//! dark chart, and the ZIP route packages the same bytes with a fixed order and
//! fixed timestamps.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;
use quantrule_api::{ErrorCode, RunChartManifest, RunChartRef, RunState};
use quantrule_research::chart;
use serde_json::Value;

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::artifact_read::{parse_candles_file, timeframe_seconds, timestamp_convention};
use super::chart_series::{
    Data, aligned_benchmark_points, daily_returns, month_of_rfc3339, monthly_returns,
    periods_per_year, regime_returns, yearly_returns,
};
use super::chart_zip;
use super::{artifact, equity, parse_run_id, trades};

const TRADES: &str = "portfolio/trades.csv";
const EQUITY: &str = "portfolio/equity.csv";
const PORTFOLIO_PROVENANCE: &str = "portfolio/provenance.json";
const MODEL_PROVENANCE: &str = "model/provenance.json";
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
    let bytes = chart_zip::zip(&files).map_err(|message| failure(ErrorCode::Internal, message))?;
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
    let model_provenance = artifact::read(state, record, MODEL_PROVENANCE).await?;
    let convention = timestamp_convention(model_provenance.as_deref());
    let candles = match timeframe {
        Some(seconds) => match artifact::stage(state, record, READINGS).await? {
            Some(staged) => {
                let path = staged.path();
                let convention = convention.clone();
                tokio::task::spawn_blocking(move || {
                    let _staged = staged;
                    parse_candles_file(&path, seconds, &convention)
                })
                .await
                .map_err(|error| {
                    failure(
                        ErrorCode::Internal,
                        format!("the readings task did not finish: {error}"),
                    )
                })?
                .map_err(|message| failure(ErrorCode::Internal, message))?
            }
            None => Vec::new(),
        },
        None => Vec::new(),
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

fn window_variance(window: &[f64]) -> f64 {
    let mean = window.iter().sum::<f64>() / window.len() as f64;
    window
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / (window.len() - 1) as f64
}

fn manifest(data: &Data) -> Vec<RunChartRef> {
    let monthly_available = monthly_returns(&data.equity)
        .iter()
        .any(|(_, _, value)| value.is_some());
    let yearly_available = yearly_returns(&data.equity)
        .iter()
        .any(|(_, value)| value.is_some());
    let aligned = aligned_benchmark_points(&data.equity, &data.candles);
    let benchmark_available = aligned.len() >= 2 && aligned[0].3 > 0.0;
    let regime_available = !regime_returns(data).is_empty();
    let trade_return_available = data
        .trades
        .iter()
        .any(|trade| trade.return_fraction.is_some());
    let monte_carlo_available = data
        .metrics
        .as_ref()
        .is_some_and(|metrics| metrics.initial_cash > 0.0)
        && trade_return_available;
    let exposure_available = data.equity.iter().any(|point| point.equity > 0.0);
    let returns = daily_returns(&data.equity);
    let rolling_available = returns.len() >= 30;
    let rolling_sharpe_available = rolling_available
        && returns
            .windows(30)
            .any(|window| window_variance(window) > 0.0);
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
                "equity" | "drawdown" => !data.equity.is_empty(),
                "exposure" => exposure_available,
                "monthly_returns" => monthly_available,
                "yearly_returns" => yearly_available,
                "trade_pnl" | "cumulative_trade_pnl" | "trade_frequency" => !data.trades.is_empty(),
                "trade_return" => trade_return_available,
                "rolling_sharpe" => rolling_sharpe_available,
                "rolling_volatility" => rolling_available,
                "benchmark" => benchmark_available,
                "cost_breakdown" => data.metrics.is_some(),
                "regime_performance" => regime_available,
                "monte_carlo" => monte_carlo_available,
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
                        | "trade_frequency"
                        | "monte_carlo" => "no_trades",
                        "benchmark" | "regime_performance" => "benchmark_not_published",
                        "cost_breakdown" => "metrics_not_published",
                        "monthly_returns" => "no_monthly_returns",
                        "yearly_returns" => "no_yearly_returns",
                        _ => "insufficient_observations",
                    }
                    .to_owned()
                }),
            }
        })
        .collect()
}

fn render(data: &Data, chart: &str) -> Option<chart::Svg> {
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
            let aligned = aligned_benchmark_points(&data.equity, &data.candles);
            let benchmark_available = aligned.len() >= 2 && aligned[0].3 > 0.0;
            let (equity_points, peak_points, benchmark_points) = if benchmark_available {
                let strategy = aligned
                    .iter()
                    .enumerate()
                    .map(|(index, (_, equity, _, _))| (index as f64, *equity))
                    .collect::<Vec<_>>();
                let peak = aligned
                    .iter()
                    .enumerate()
                    .map(|(index, (_, _, peak, _))| (index as f64, *peak))
                    .collect::<Vec<_>>();
                let factor = aligned[0].1 / aligned[0].3;
                let benchmark = aligned
                    .iter()
                    .enumerate()
                    .map(|(index, (_, _, _, close))| (index as f64, *close * factor))
                    .collect::<Vec<_>>();
                (strategy, peak, benchmark)
            } else {
                let peak = data
                    .equity
                    .iter()
                    .enumerate()
                    .map(|(index, point)| (index as f64, point.peak_equity))
                    .collect::<Vec<_>>();
                (equity_points.clone(), peak, Vec::new())
            };
            let mut series = vec![
                ("Equity", equity_points.as_slice(), chart::color("info")),
                ("Peak", peak_points.as_slice(), chart::color("neutral")),
            ];
            if !benchmark_points.is_empty() {
                series.push((
                    "Benchmark",
                    benchmark_points.as_slice(),
                    chart::color("evaluation"),
                ));
            }
            Some(chart::multi_line(
                "Equity",
                "Published equity, running peak, and the benchmark normalized to the first equity point.",
                &series,
                source,
            ))
        }
        "drawdown" => Some(chart::line(
            "Drawdown",
            "Published drawdown from the running equity peak.",
            &drawdown_points,
            chart::color("negative"),
            source,
        )),
        "monthly_returns" => {
            let pairs: Vec<(String, f64)> = monthly_returns(&data.equity)
                .into_iter()
                .filter_map(|(year, month, value)| {
                    value.map(|value| (format!("{year}-{month:02}"), value))
                })
                .collect();
            let labels = pairs
                .iter()
                .map(|(label, _)| label.clone())
                .collect::<Vec<_>>();
            let values = pairs.iter().map(|(_, value)| *value).collect::<Vec<_>>();
            (!values.is_empty()).then(|| {
                chart::bars(
                    "Monthly returns",
                    "Return per UTC calendar month.",
                    &labels,
                    &values,
                    chart::color("positive"),
                    source,
                )
            })
        }
        "yearly_returns" => {
            let pairs: Vec<(String, f64)> = yearly_returns(&data.equity)
                .into_iter()
                .filter_map(|(year, value)| value.map(|value| (format!("{year}"), value)))
                .collect();
            let labels = pairs
                .iter()
                .map(|(label, _)| label.clone())
                .collect::<Vec<_>>();
            let values = pairs.iter().map(|(_, value)| *value).collect::<Vec<_>>();
            (!values.is_empty()).then(|| {
                chart::bars(
                    "Yearly returns",
                    "Return per UTC calendar year.",
                    &labels,
                    &values,
                    chart::color("positive"),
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
                chart::histogram(
                    "Trade net P&L",
                    "Distribution of net P&L per closed trade.",
                    &values,
                    12,
                    chart::color("positive"),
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
                chart::histogram(
                    "Trade return",
                    "Distribution of return fraction per closed trade.",
                    &values,
                    12,
                    chart::color("evaluation"),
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
                chart::line(
                    "Cumulative trade P&L",
                    "Closed-trade net P&L accumulated in portfolio order.",
                    &points,
                    chart::color("positive"),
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
                chart::line(
                    "Exposure",
                    "Signed position value divided by equity.",
                    &points,
                    chart::color("evaluation"),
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
                    let variance = window_variance(window);
                    let sd = variance.sqrt();
                    if chart == "rolling_sharpe" {
                        (sd > 0.0).then_some((index as f64, mean / sd * periods.sqrt()))
                    } else {
                        Some((index as f64, sd * periods.sqrt()))
                    }
                })
                .collect::<Vec<_>>();
            (!points.is_empty()).then(|| {
                chart::line(
                    if chart == "rolling_sharpe" {
                        "Rolling Sharpe"
                    } else {
                        "Rolling volatility"
                    },
                    "Thirty-observation rolling window, annualized from the observed frequency.",
                    &points,
                    chart::color(if chart == "rolling_sharpe" {
                        "evaluation"
                    } else {
                        "negative"
                    }),
                    source,
                )
            })
        }
        "benchmark" => {
            let aligned = aligned_benchmark_points(&data.equity, &data.candles);
            if aligned.len() < 2 || aligned[0].3 <= 0.0 {
                return None;
            }
            let factor = aligned[0].1 / aligned[0].3;
            let strategy = aligned
                .iter()
                .enumerate()
                .map(|(index, (_, equity, _, _))| (index as f64, *equity))
                .collect::<Vec<_>>();
            let benchmark = aligned
                .iter()
                .enumerate()
                .map(|(index, (_, _, _, close))| (index as f64, *close * factor))
                .collect::<Vec<_>>();
            Some(chart::multi_line(
                "Benchmark",
                "Strategy equity against the daily execution-timeframe close, both normalized to the first equity point.",
                &[
                    ("Strategy", strategy.as_slice(), chart::color("info")),
                    (
                        "Buy and hold",
                        benchmark.as_slice(),
                        chart::color("neutral"),
                    ),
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
                chart::bars(
                    "Trade frequency",
                    "Closed trades by entry month.",
                    &labels,
                    &values,
                    chart::color("info"),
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
            Some(chart::bars(
                "Cost breakdown",
                "Published execution and funding costs.",
                &labels,
                &values,
                chart::color("cost"),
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
                .filter_map(|trade| trade.return_fraction)
                .collect::<Vec<_>>();
            let (p05, p50, p95, _) = quantrule_research::analysis::monte_carlo_quantiles(&returns)?;
            Some(chart::bars(
                "Monte Carlo final return",
                "Seeded trade-order reshuffle, 5000 paths: p05, p50, p95.",
                &["p05".to_owned(), "p50".to_owned(), "p95".to_owned()],
                &[p05, p50, p95],
                chart::color("evaluation"),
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
                chart::bars(
                    "Regime performance",
                    "Strategy return by trailing regime class.",
                    &labels,
                    &values,
                    chart::color("positive"),
                    source,
                )
            })
        }
        _ => None,
    }
}
