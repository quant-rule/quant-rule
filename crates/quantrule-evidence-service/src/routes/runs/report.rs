//! The run report read model.
//!
//! The report reads the run's recorded `portfolio/metrics.json` artifact. It
//! verifies the recorded size and hash, then returns the published numbers. It
//! never recomputes a metric, and a non-succeeded or metrics-less run returns
//! `available: false` with a note instead of zeroes.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use quantrule_api::{ErrorCode, RunMetrics, RunReport, RunState};

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::artifact;
use super::parse_run_id;

/// The one artifact this read model presents.
const METRICS_ARTIFACT: &str = "portfolio/metrics.json";

/// Read one run's published portfolio metrics.
pub(crate) async fn get_run_report(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<RunReport>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    Ok(Json(load_report(&state, &profile, &id).await?))
}

/// Build the report read model for one run and profile.
///
/// The JSON route and the PDF document route share this loader, so both
/// present the same published record and availability note.
pub(crate) async fn load_report(
    state: &EvidenceState,
    profile: &quantrule_api::ProfileId,
    id: &str,
) -> Result<RunReport, ApiFailure> {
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
    let base = RunReport {
        run_id: record.run_id.clone(),
        status: record.status,
        data_version: record.data_version.clone(),
        config_hash: record
            .config_hash_available
            .then(|| record.config_hash.clone()),
        model_artifact_id: record.model_artifact_id.clone(),
        digest: record.digest.clone(),
        available: false,
        note: None,
        metrics: None,
    };
    if record.status != RunState::Succeeded {
        return Ok(RunReport {
            note: Some(format!("the run is {}", record.status.as_str())),
            ..base
        });
    }
    let Some(bytes) = artifact::read(state, &record, METRICS_ARTIFACT).await? else {
        return Ok(RunReport {
            note: Some(String::from("the run publishes no portfolio metrics")),
            ..base
        });
    };
    let metrics = parse_metrics(&bytes).map_err(|message| {
        failure(
            ErrorCode::Internal,
            format!("the published portfolio metrics are invalid: {message}"),
        )
    })?;
    Ok(RunReport {
        available: true,
        metrics: Some(metrics),
        ..base
    })
}

/// Parse the published portfolio metrics artifact.
pub(crate) fn parse_metrics(bytes: &[u8]) -> Result<RunMetrics, String> {
    serde_json::from_slice(bytes).map_err(|error| error.to_string())
}
