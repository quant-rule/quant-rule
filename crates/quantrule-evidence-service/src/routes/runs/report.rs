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
use quantrule_api::{Digest, ErrorCode, RunReport, RunState};
use quantrule_service_api::RunManifest;

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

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
        return Ok(Json(RunReport {
            note: Some(format!("the run is {}", record.status.as_str())),
            ..base
        }));
    }
    let Some(artifact) = record
        .artifacts
        .iter()
        .find(|artifact| artifact.name == METRICS_ARTIFACT)
    else {
        return Ok(Json(RunReport {
            note: Some(String::from("the run publishes no portfolio metrics")),
            ..base
        }));
    };
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let bytes = objects
        .get(&RunManifest::blob_key(&artifact.sha256))
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if bytes.len() as u64 != artifact.bytes || Digest::sha256(&bytes) != artifact.sha256 {
        return Err(failure(
            ErrorCode::Internal,
            "the stored portfolio metrics do not match the run record",
        ));
    }
    let metrics = serde_json::from_slice(&bytes).map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the published portfolio metrics are invalid: {error}"),
        )
    })?;
    Ok(Json(RunReport {
        available: true,
        metrics: Some(metrics),
        ..base
    }))
}
