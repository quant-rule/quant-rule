//! The data service's HTTP surface.
//!
//! These are the catalog, dataset, config, and inspection routes that the
//! gateway used to serve. The service trusts the profile header the gateway
//! injects; it owns no profile store and never reads the `gateway` schema.
//!
//! The internal routes expose references only: a config bundle, a dataset
//! object, and a count. No internal response carries a candle or a reading
//! series.
//!
//! The route table and the shared dataset, CSV, and profile helpers live here;
//! one module per resource family owns the handlers: `datasets`, `configs`,
//! `inspect`, and `references`.

mod configs;
mod datasets;
mod inspect;
mod references;

use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use quantrule_api::{
    DatasetRecord, Digest, ErrorCode, ErrorEnvelope, HealthReport, PROFILE_HEADER, ProfileId,
    VersionInfo,
};
use quantrule_runtime::adapters::ObjectStore;

use self::configs::{internal_config, list_configs, upload_config};
use self::datasets::{
    archive_dataset, create_dataset, create_dataset_tolerant, erase_dataset, get_candles,
    get_dataset, internal_dataset, internal_dataset_count, list_datasets,
};
use self::inspect::{get_ladder, inspect_candles, inspect_timeframes};
use self::references::{
    list_dataset_references, register_dataset_reference, release_dataset_reference,
};
use crate::catalog::{CatalogError, DatasetCatalog};
use crate::state::DataState;

/// A failed request: a status and the shared envelope.
pub(crate) type ApiFailure = (StatusCode, Json<ErrorEnvelope>);

pub(crate) fn failure(code: ErrorCode, message: impl Into<String>) -> ApiFailure {
    let status = StatusCode::from_u16(code.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    (status, Json(ErrorEnvelope::of(code, message)))
}

pub(super) fn failure_with_status(
    status: StatusCode,
    code: ErrorCode,
    message: impl Into<String>,
) -> ApiFailure {
    (status, Json(ErrorEnvelope::of(code, message)))
}

/// The routes before state is attached.
fn routes() -> Router<Arc<DataState>> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/version", get(version))
        .route("/catalog/datasets", get(list_datasets).post(create_dataset))
        .route("/catalog/datasets/tolerant", post(create_dataset_tolerant))
        .route(
            "/catalog/datasets/{version}",
            get(get_dataset).delete(erase_dataset),
        )
        .route("/catalog/datasets/{version}/archive", post(archive_dataset))
        .route(
            "/catalog/configs",
            get(list_configs)
                .post(upload_config)
                .layer(DefaultBodyLimit::max(4 * 1024 * 1024)),
        )
        .route("/inspect/candles", get(inspect_candles))
        .route("/inspect/timeframes", get(inspect_timeframes))
        .merge(crate::packs::routes())
        .merge(crate::artifacts::routes())
        .route("/datasets/{version}/candles", get(get_candles))
        .route("/datasets/{version}/ladder/{timeframe}", get(get_ladder))
        .route("/internal/v1/configs/{config_id}", get(internal_config))
        .route("/internal/v1/datasets/{version}", get(internal_dataset))
        .route(
            "/internal/v1/datasets/{version}/references",
            get(list_dataset_references).post(register_dataset_reference),
        )
        .route(
            "/internal/v1/datasets/{version}/references/release",
            post(release_dataset_reference),
        )
        .route(
            "/internal/v1/profile/datasets/count",
            get(internal_dataset_count),
        )
}

/// Build the service router.
///
/// The gateway forwards the client path unchanged, so the same routes answer at
/// the root and under `/api/v1`. `/internal/v1` is service-to-service only.
pub fn router(state: Arc<DataState>) -> Router {
    Router::new()
        .merge(routes())
        .nest("/api/v1", routes())
        .with_state(state)
}

async fn health(State(state): State<Arc<DataState>>) -> Json<HealthReport> {
    let digest = state.version.image_digest.clone();
    Json(state.health.report(digest).await)
}

async fn ready(State(state): State<Arc<DataState>>) -> (StatusCode, Json<HealthReport>) {
    let digest = state.version.image_digest.clone();
    let (ready, report) = state.health.readiness(digest).await;
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(report))
}

async fn version(State(state): State<Arc<DataState>>) -> Json<VersionInfo> {
    Json(state.version.clone())
}

/// Read the injected profile header.
///
/// The gateway validates that the profile exists and injects the normalized
/// value. The data service trusts that value; a direct caller cannot reach it on
/// the published surface.
pub(crate) fn request_profile(headers: &HeaderMap) -> Result<ProfileId, ApiFailure> {
    let Some(value) = headers.get(PROFILE_HEADER) else {
        return Err(failure(
            ErrorCode::ProfileNotFound,
            format!("{PROFILE_HEADER} is required"),
        ));
    };
    let text = value
        .to_str()
        .map_err(|_| failure(ErrorCode::ProfileInvalid, "the profile header is not text"))?;
    ProfileId::parse(text).map_err(|error| failure(ErrorCode::ProfileInvalid, error.to_string()))
}

pub(super) fn parse_dataset_version(version: &str) -> Result<String, ApiFailure> {
    Digest::parse(version)
        .map(|digest| digest.to_string())
        .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))
}

pub(super) fn catalog_failure(error: CatalogError) -> ApiFailure {
    match error {
        CatalogError::NotFound => failure(ErrorCode::DatasetNotFound, "the dataset is unknown"),
        CatalogError::Archived => {
            failure(ErrorCode::HistoryState, "the dataset is already archived")
        }
        CatalogError::NotArchived => failure(
            ErrorCode::HistoryState,
            "archive the dataset before erasing it",
        ),
        CatalogError::Referenced(count) => failure(
            ErrorCode::HistoryProtected,
            format!("the dataset still has {count} reference(s)"),
        ),
        CatalogError::AlreadyExists => {
            failure(ErrorCode::HistoryState, "the dataset is already catalogued")
        }
        CatalogError::Store(error) => failure(ErrorCode::Internal, error),
    }
}

/// Resolve a dataset and read its stored bytes, verifying the digest.
pub(super) async fn load_dataset_object(
    state: &DataState,
    headers: &HeaderMap,
    requested: &str,
) -> Result<(DatasetRecord, Vec<u8>), ApiFailure> {
    let profile = request_profile(headers)?;
    let version = Digest::parse(requested)
        .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?
        .to_string();
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let record = match catalog.get(profile, version.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::DatasetNotFound,
                format!("dataset {version} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let bytes = objects
        .get(&record.object_key)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if Digest::sha256(&bytes) != record.summary.data_version {
        return Err(failure(
            ErrorCode::Internal,
            "the stored object does not match the catalog",
        ));
    }
    Ok((record, bytes))
}

/// A CSV body with a content ETag, or `304` when the caller already has it.
pub(super) fn csv_response(headers: &HeaderMap, bytes: Vec<u8>) -> Response {
    let etag = format!("\"{}\"", Digest::sha256(&bytes));
    csv_with_etag(headers, etag, bytes)
}

/// Build the CSV response, honoring `If-None-Match`.
pub(super) fn csv_with_etag(headers: &HeaderMap, etag: String, bytes: Vec<u8>) -> Response {
    if if_none_match(headers, &etag) {
        return (StatusCode::NOT_MODIFIED, [(header::ETAG, etag)]).into_response();
    }
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv".to_owned()),
            (header::ETAG, etag),
        ],
        bytes,
    )
        .into_response()
}

/// Whether the caller's `If-None-Match` covers this ETag.
fn if_none_match(headers: &HeaderMap, etag: &str) -> bool {
    headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value.split(',').any(|candidate| {
                let candidate = candidate.trim();
                candidate == "*" || candidate == etag
            })
        })
}

/// Delete an unshared dataset object under the database object guard.
///
/// The row and its tombstone are already committed. The guard is taken after
/// that commit, so an upload that is between its object write and its row insert
/// either finishes first (the recheck sees the row and keeps the bytes) or waits
/// (it writes the bytes after this deletion). A failed guard or delete leaves an
/// orphan object, which is safe; a missing object is never published.
pub(super) async fn erase_object(
    catalog: &Arc<dyn DatasetCatalog>,
    objects: &dyn ObjectStore,
    key: &str,
    bytes: u64,
) -> u64 {
    let guard = match catalog.object_guard(key.to_owned()).await {
        Ok(guard) => guard,
        Err(error) => {
            tracing::warn!(object_key = key, %error, "erased dataset kept an orphan object");
            return 0;
        }
    };
    let referenced = match catalog.object_referenced(key.to_owned()).await {
        Ok(referenced) => referenced,
        Err(error) => {
            tracing::warn!(object_key = key, %error, "erased dataset kept an orphan object");
            let _ = guard.release().await;
            return 0;
        }
    };
    let bytes = if referenced {
        // A concurrent upload inserted its row after the erase transaction's
        // shared-object check. The object is now referenced again.
        0
    } else {
        match objects.delete(key).await {
            Ok(()) => bytes,
            Err(error) => {
                // The row and its tombstone are already committed. An orphan
                // object is a storage leak, never a missing shared artifact, so
                // the erase stands and the cleanup failure is reported here.
                tracing::warn!(
                    object_key = key,
                    %error,
                    "erased dataset left an orphan object"
                );
                0
            }
        }
    };
    if let Err(error) = guard.release().await {
        tracing::warn!(object_key = key, %error, "the dataset object guard did not release");
    }
    bytes
}
