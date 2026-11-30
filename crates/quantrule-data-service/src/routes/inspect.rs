//! Dataset inspection, ladder construction, and canonical CSV reads.
//!
//! Inspection resolves the stored dataset object, verifies its digest, and
//! derives the per-timeframe coverage. The ladder and the canonical candle read
//! share the same CSV response and ETag helpers as the rest of the surface.

use std::sync::Arc;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Json, Path, Query, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use quantrule_api::{DatasetRecord, DatasetSummary, ErrorCode, TimeframeBars, TimeframeInspection};
use quantrule_data::Timeframe;
use serde::Deserialize;

use super::{ApiFailure, csv_response, failure, load_dataset_object};
use crate::inspect::{Inspection, inspect, ladder};
use crate::state::DataState;

/// The dataset an inspection names.
#[derive(Debug, Deserialize)]
pub(super) struct InspectQuery {
    data_version: String,
}

/// Build or reuse one timeframe's canonical CSV.
pub(super) async fn get_ladder(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path((version, code)): Path<(String, String)>,
) -> Result<impl IntoResponse, ApiFailure> {
    let timeframe = Timeframe::from_code(&code).ok_or_else(|| {
        failure(
            ErrorCode::DatasetInvalid,
            format!("unknown timeframe {code}"),
        )
    })?;
    let (record, source) = load_dataset_object(&state, &headers, &version).await?;
    if timeframe == Timeframe::M1 {
        return Ok(csv_response(&headers, source));
    }
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let key = format!(
        "ladder/{}/full/{}",
        record.summary.data_version.as_hex(),
        timeframe.code()
    );
    if objects
        .exists(&key)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    {
        let cached = objects
            .get(&key)
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
        return Ok(csv_response(&headers, cached));
    }
    let object = ladder(&source, timeframe)
        .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;
    objects
        .put(&key, object.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(csv_response(&headers, object))
}

/// Resolve a dataset and re-read its bytes into a ladder inspection.
async fn load_inspection(
    state: &DataState,
    headers: &HeaderMap,
    query: Result<Query<InspectQuery>, QueryRejection>,
) -> Result<(DatasetRecord, Inspection), ApiFailure> {
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::DatasetInvalid, "the query names no data_version"))?;
    let (record, bytes) = load_dataset_object(state, headers, &query.data_version).await?;
    let inspection =
        inspect(&bytes).map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;
    Ok((record, inspection))
}

pub(super) async fn inspect_candles(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<InspectQuery>, QueryRejection>,
) -> Result<Json<DatasetSummary>, ApiFailure> {
    let (record, inspection) = load_inspection(&state, &headers, query).await?;
    let summary = &record.summary;
    if summary.candles != inspection.candles
        || summary.first_bar != inspection.first_bar
        || summary.last_bar != inspection.last_bar
    {
        return Err(failure(
            ErrorCode::DatasetInvalid,
            format!(
                "the catalog counts (candles {}, first {}, last {}) disagree with the stored bytes (candles {}, first {}, last {})",
                summary.candles,
                summary.first_bar,
                summary.last_bar,
                inspection.candles,
                inspection.first_bar,
                inspection.last_bar
            ),
        ));
    }
    Ok(Json(DatasetSummary {
        data_version: summary.data_version.clone(),
        name: summary.name.clone(),
        candles: inspection.candles,
        first_bar: inspection.first_bar,
        last_bar: inspection.last_bar,
        bytes: summary.bytes,
        archived_at: summary.archived_at.clone(),
    }))
}

pub(super) async fn inspect_timeframes(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<InspectQuery>, QueryRejection>,
) -> Result<Json<TimeframeInspection>, ApiFailure> {
    let (record, inspection) = load_inspection(&state, &headers, query).await?;
    let timeframes = inspection
        .timeframes
        .into_iter()
        .map(|coverage| TimeframeBars {
            timeframe: coverage.timeframe.code().to_owned(),
            bars: coverage.bars,
            partial_buckets: coverage.partial_buckets,
            gaps: coverage.gaps,
            missing: coverage.missing,
            first_bar: coverage
                .first_bar
                .and_then(|value| u64::try_from(value).ok()),
            last_bar: coverage
                .last_bar
                .and_then(|value| u64::try_from(value).ok()),
        })
        .collect();
    Ok(Json(TimeframeInspection {
        data_version: record.summary.data_version,
        timeframes,
    }))
}
