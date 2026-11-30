//! Dataset reference registration and release.
//!
//! A reference is how another service holds a dataset open. The count is
//! returned after every change, and the catalogue enforces the history guard
//! when a referenced dataset is erased.

use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, Path, State};
use axum::http::HeaderMap;
use quantrule_api::{
    DatasetReference, DatasetReferenceCount, DatasetReferenceRequest, ErrorCode,
    ReleaseDatasetReferenceRequest,
};
use quantrule_runtime::clock;

use super::{ApiFailure, catalog_failure, failure, parse_dataset_version, request_profile};
use crate::state::DataState;

pub(super) async fn register_dataset_reference(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(version): Path<String>,
    payload: Result<Json<DatasetReferenceRequest>, JsonRejection>,
) -> Result<Json<DatasetReferenceCount>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let version = parse_dataset_version(&version)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::DatasetInvalid,
            "the body is not a dataset reference",
        )
    })?;
    let reference_id = request.reference_id.trim().to_owned();
    if reference_id.is_empty() || reference_id.len() > 256 {
        return Err(failure(
            ErrorCode::DatasetInvalid,
            "a reference id must be between 1 and 256 characters",
        ));
    }
    let created_at =
        clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let references = catalog
        .add_reference(
            profile,
            version,
            DatasetReference {
                reference_id,
                kind: request.kind,
                created_at,
            },
        )
        .await
        .map_err(catalog_failure)?;
    Ok(Json(DatasetReferenceCount { references }))
}

pub(super) async fn release_dataset_reference(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(version): Path<String>,
    payload: Result<Json<ReleaseDatasetReferenceRequest>, JsonRejection>,
) -> Result<Json<DatasetReferenceCount>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let version = parse_dataset_version(&version)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::DatasetInvalid,
            "the body is not a reference release",
        )
    })?;
    let references = catalog
        .release_reference(profile, version, request.reference_id)
        .await
        .map_err(catalog_failure)?;
    Ok(Json(DatasetReferenceCount { references }))
}

pub(super) async fn list_dataset_references(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(version): Path<String>,
) -> Result<Json<Vec<DatasetReference>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let version = parse_dataset_version(&version)?;
    catalog
        .references(profile, version)
        .await
        .map(Json)
        .map_err(catalog_failure)
}
