//! The run comparison read model over two published `portfolio/metrics.json` artifacts.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use quantrule_api::{ErrorCode, RunComparison, RunComparisonRow, RunMetrics, RunState};
use serde::Deserialize;

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::artifact;
use super::parse_run_id;
use super::report::parse_metrics;

const METRICS_ARTIFACT: &str = "portfolio/metrics.json";

#[derive(Debug, Deserialize)]
pub(crate) struct CompareQuery {
    baseline: Option<String>,
}

/// Compare two runs' published portfolio metrics.
pub(crate) async fn get_run_compare(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    query: Result<Query<CompareQuery>, QueryRejection>,
) -> Result<Json<RunComparison>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::RunInvalid, "the query is not a compare filter"))?;
    let candidate_id = parse_run_id(&id)?;
    let baseline_id = query
        .baseline
        .ok_or_else(|| failure(ErrorCode::RunInvalid, "baseline is required"))?;
    let baseline_id = parse_run_id(&baseline_id)?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let candidate = match runs.get(profile.clone(), candidate_id.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::RunNotFound,
                format!("run {candidate_id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    let baseline = match runs.get(profile, baseline_id.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::RunNotFound,
                format!("run {baseline_id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    let base = RunComparison {
        candidate_run_id: candidate.run_id.clone(),
        baseline_run_id: baseline.run_id.clone(),
        candidate_status: candidate.status,
        baseline_status: baseline.status,
        available: false,
        note: None,
        rows: Vec::new(),
    };
    if candidate.status != RunState::Succeeded {
        return Ok(Json(RunComparison {
            note: Some(format!(
                "the candidate run is {}",
                candidate.status.as_str()
            )),
            ..base
        }));
    }
    if baseline.status != RunState::Succeeded {
        return Ok(Json(RunComparison {
            note: Some(format!("the baseline run is {}", baseline.status.as_str())),
            ..base
        }));
    }
    let Some(candidate_bytes) = artifact::read(&state, &candidate, METRICS_ARTIFACT).await? else {
        return Ok(Json(RunComparison {
            note: Some(String::from("the candidate publishes no portfolio metrics")),
            ..base
        }));
    };
    let Some(baseline_bytes) = artifact::read(&state, &baseline, METRICS_ARTIFACT).await? else {
        return Ok(Json(RunComparison {
            note: Some(String::from("the baseline publishes no portfolio metrics")),
            ..base
        }));
    };
    let candidate_metrics = parse_metrics(&candidate_bytes).map_err(|message| {
        failure(
            ErrorCode::Internal,
            format!("the candidate portfolio metrics are invalid: {message}"),
        )
    })?;
    let baseline_metrics = parse_metrics(&baseline_bytes).map_err(|message| {
        failure(
            ErrorCode::Internal,
            format!("the baseline portfolio metrics are invalid: {message}"),
        )
    })?;
    Ok(Json(RunComparison {
        available: true,
        rows: rows(&candidate_metrics, &baseline_metrics),
        ..base
    }))
}

fn rows(candidate: &RunMetrics, baseline: &RunMetrics) -> Vec<RunComparisonRow> {
    let mut rows = Vec::new();
    add(
        &mut rows,
        "final_equity",
        "higher",
        candidate.final_equity,
        baseline.final_equity,
    );
    add(
        &mut rows,
        "total_return",
        "higher",
        candidate.total_return,
        baseline.total_return,
    );
    add(
        &mut rows,
        "net_pnl",
        "higher",
        candidate.net_pnl,
        baseline.net_pnl,
    );
    add(
        &mut rows,
        "gross_pnl",
        "higher",
        candidate.gross_pnl,
        baseline.gross_pnl,
    );
    add(
        &mut rows,
        "realized_pnl",
        "higher",
        candidate.realized_pnl,
        baseline.realized_pnl,
    );
    add(
        &mut rows,
        "unrealized_pnl",
        "neutral",
        candidate.unrealized_pnl,
        baseline.unrealized_pnl,
    );
    add(
        &mut rows,
        "execution_fees",
        "lower",
        candidate.execution_fees,
        baseline.execution_fees,
    );
    add(
        &mut rows,
        "commission",
        "lower",
        candidate.commission,
        baseline.commission,
    );
    add(
        &mut rows,
        "funding_paid",
        "lower",
        candidate.funding_paid,
        baseline.funding_paid,
    );
    add(
        &mut rows,
        "funding_received",
        "higher",
        candidate.funding_received,
        baseline.funding_received,
    );
    add(
        &mut rows,
        "max_drawdown",
        "lower",
        candidate.max_drawdown,
        baseline.max_drawdown,
    );
    add(
        &mut rows,
        "max_drawdown_duration_bars",
        "lower",
        candidate.max_drawdown_duration_bars as f64,
        baseline.max_drawdown_duration_bars as f64,
    );
    add(
        &mut rows,
        "trades",
        "neutral",
        candidate.trades as f64,
        baseline.trades as f64,
    );
    add_optional(
        &mut rows,
        "win_rate",
        "higher",
        candidate.win_rate,
        baseline.win_rate,
    );
    add_optional(
        &mut rows,
        "profit_factor",
        "higher",
        candidate.profit_factor,
        baseline.profit_factor,
    );
    add_optional(
        &mut rows,
        "average_trade",
        "higher",
        candidate.average_trade,
        baseline.average_trade,
    );
    add_optional(
        &mut rows,
        "average_hold_bars",
        "neutral",
        candidate.average_hold_bars,
        baseline.average_hold_bars,
    );
    add_optional(
        &mut rows,
        "exposure",
        "neutral",
        candidate.exposure,
        baseline.exposure,
    );
    rows
}

fn add(
    rows: &mut Vec<RunComparisonRow>,
    metric: &str,
    direction: &str,
    candidate: f64,
    baseline: f64,
) {
    rows.push(RunComparisonRow {
        metric: metric.to_owned(),
        candidate: Some(candidate),
        baseline: Some(baseline),
        delta: Some(candidate - baseline),
        direction: direction.to_owned(),
    });
}

fn add_optional(
    rows: &mut Vec<RunComparisonRow>,
    metric: &str,
    direction: &str,
    candidate: Option<f64>,
    baseline: Option<f64>,
) {
    rows.push(RunComparisonRow {
        metric: metric.to_owned(),
        candidate,
        baseline,
        delta: match (candidate, baseline) {
            (Some(candidate), Some(baseline)) => Some(candidate - baseline),
            _ => None,
        },
        direction: direction.to_owned(),
    });
}
