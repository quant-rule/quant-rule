//! The run equity read model over `portfolio/equity.csv`.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use quantrule_api::{ErrorCode, RunEquity, RunEquityPoint, RunState};

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::artifact;
use super::parse_run_id;

const EQUITY_ARTIFACT: &str = "portfolio/equity.csv";
/// The largest published equity series the route will parse.
const MAX_EQUITY_POINTS: usize = 500_000;

/// Read one run's published equity and drawdown series.
pub(crate) async fn get_run_equity(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<RunEquity>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    Ok(Json(load_equity(&state, &profile, &id).await?))
}

/// Build the equity read model for one run and profile.
///
/// The JSON route and the PDF document route share this loader.
pub(crate) async fn load_equity(
    state: &EvidenceState,
    profile: &quantrule_api::ProfileId,
    id: &str,
) -> Result<RunEquity, ApiFailure> {
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let record = match runs.get(profile.clone(), id.to_owned()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::RunNotFound,
                format!("run {id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    let base = RunEquity {
        run_id: record.run_id.clone(),
        status: record.status,
        available: false,
        note: None,
        points: Vec::new(),
    };
    if record.status != RunState::Succeeded {
        return Ok(RunEquity {
            note: Some(format!("the run is {}", record.status.as_str())),
            ..base
        });
    }
    let Some(bytes) = artifact::read(state, &record, EQUITY_ARTIFACT).await? else {
        return Ok(RunEquity {
            note: Some(String::from("the run publishes no equity points")),
            ..base
        });
    };
    let points = parse_equity(&bytes).map_err(|message| {
        failure(
            ErrorCode::Internal,
            format!("the published equity is invalid: {message}"),
        )
    })?;
    Ok(RunEquity {
        available: true,
        points,
        ..base
    })
}

pub(super) fn parse_equity(bytes: &[u8]) -> Result<Vec<RunEquityPoint>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut lines = text.lines().filter(|line| !line.is_empty());
    let header = lines
        .next()
        .ok_or_else(|| String::from("the artifact has no header"))?;
    if header != "date,cash,position_value,equity,peak_equity,drawdown" {
        return Err(format!("unexpected header: {header}"));
    }
    let mut points = Vec::new();
    for (index, line) in lines.enumerate() {
        if index >= MAX_EQUITY_POINTS {
            return Err(format!(
                "the equity series has more than {MAX_EQUITY_POINTS} rows"
            ));
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 6 {
            return Err(format!("row {} has {} fields", index + 2, fields.len()));
        }
        points.push(RunEquityPoint {
            date: time(fields[0], index + 2)?,
            cash: number(fields[1], index + 2)?,
            position_value: number(fields[2], index + 2)?,
            equity: number(fields[3], index + 2)?,
            peak_equity: number(fields[4], index + 2)?,
            drawdown: number(fields[5], index + 2)?,
        });
    }
    Ok(points)
}

fn number<T: std::str::FromStr>(value: &str, row: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("row {row} has invalid number {value}"))
}

fn time(value: &str, row: usize) -> Result<String, String> {
    let seconds: i64 = number(value, row)?;
    let seconds = u64::try_from(seconds).map_err(|_| format!("row {row} has a negative time"))?;
    Ok(quantrule_runtime::clock::rfc3339(seconds))
}
