//! Dataset upload, catalog, bytes, archive, erase, and internal reads.
//!
//! The handlers keep the route table's contract: the profile header is trusted
//! as injected, a dataset is identified by its digest, and an erase requires the
//! typed confirmation. The object guard stays in the shared helper so the
//! upload and erase paths serialize the same way.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Json, Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use quantrule_api::{
    DatasetRecord, DatasetRecordView, DatasetSummary, DatasetSummaryView, Digest,
    EraseDatasetResponse, ErrorCode, ProfileId, QualityReport,
};
use quantrule_data::Timeframe;
use quantrule_runtime::clock;
use quantrule_service_api::DatasetObject;
use serde::Deserialize;

use super::{
    ApiFailure, catalog_failure, csv_with_etag, erase_object, failure, load_dataset_object,
    parse_dataset_version, request_profile,
};
use crate::actions::dataset_actions;
use crate::catalog::DatasetCatalog;
use crate::ingest::{Ingested, ingest_file};
use crate::ladder_cache;
use crate::state::DataState;
use crate::tolerant::TolerantIngested;
use crate::upload::{Spool, SpoolError, spool};
use quantrule_runtime::adapters::StoreError;

/// Store the canonical dataset bytes under their content key.
///
/// A key is content-addressed, so an existing object is normally already the
/// right bytes. If it is not (a partial write, a corrupt mirror, or a legacy
/// row), the catalog would otherwise trust and serve bytes whose digest does
/// not match the identity it records. Rewriting the object is safe: every row
/// that names this key cites the same digest, and the replacement is the bytes
/// that digest names.
async fn put_dataset_object(
    objects: &dyn quantrule_runtime::adapters::ObjectStore,
    key: &str,
    expected: &Digest,
    content: Vec<u8>,
) -> Result<(), StoreError> {
    if objects.exists(key).await? {
        let existing = objects.get(key).await?;
        if Digest::sha256(&existing) == *expected {
            return Ok(());
        }
        tracing::warn!(
            object_key = key,
            "the stored dataset object does not match its content identity; rewriting"
        );
    }
    objects.put(key, content).await
}

/// The name an upload carries.
#[derive(Debug, Deserialize)]
pub(super) struct DatasetUpload {
    name: Option<String>,
}

pub(super) async fn create_dataset(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<DatasetUpload>, QueryRejection>,
    request: Request,
) -> Result<(StatusCode, Json<DatasetRecordView>), ApiFailure> {
    let (profile, name) = upload_parts(&headers, query)?;
    let body = spool_upload(&state, request.into_body()).await?;
    let path = body.path().to_path_buf();
    let _ingest = ingest_permit(&state).await?;
    let ingested = tokio::task::spawn_blocking(move || ingest_file(&name, &path))
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
        .map_err(ingest_failure)?;
    store_dataset(&state, profile, ingested, None).await
}

pub(super) async fn create_dataset_tolerant(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<DatasetUpload>, QueryRejection>,
    request: Request,
) -> Result<(StatusCode, Json<DatasetRecordView>), ApiFailure> {
    let (profile, name) = upload_parts(&headers, query)?;
    let body = spool_upload(&state, request.into_body()).await?;
    let path = body.path().to_path_buf();
    let _ingest = ingest_permit(&state).await?;
    let ingested = tokio::task::spawn_blocking(move || ingest_tolerant_file(&name, &path))
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
        .map_err(ingest_failure)?;
    store_dataset(&state, profile, ingested.dataset, Some(ingested.quality)).await
}

/// A malformed source is a client error; a spool read is an operational fault.
fn ingest_failure(error: crate::ingest::IngestError) -> ApiFailure {
    match error {
        crate::ingest::IngestError::Io(message) => failure(ErrorCode::Internal, message),
        other => failure(ErrorCode::DatasetInvalid, other.to_string()),
    }
}

fn upload_parts(
    headers: &HeaderMap,
    query: Result<Query<DatasetUpload>, QueryRejection>,
) -> Result<(ProfileId, String), ApiFailure> {
    let profile = request_profile(headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::DatasetInvalid,
            "the query is not a dataset upload",
        )
    })?;
    Ok((profile, query.name.unwrap_or_default()))
}

async fn spool_upload(state: &DataState, body: Body) -> Result<Spool, ApiFailure> {
    spool(body, state.max_upload, &std::env::temp_dir())
        .await
        .map_err(|error| {
            let message = error.to_string();
            match error {
                SpoolError::TooLarge => {
                    failure(ErrorCode::UploadTooLarge, "the upload exceeds the limit")
                }
                SpoolError::Read(_) | SpoolError::Write(_) => failure(ErrorCode::Internal, message),
            }
        })
}

async fn ingest_permit(state: &DataState) -> Result<tokio::sync::SemaphorePermit<'_>, ApiFailure> {
    state
        .ingest_gate
        .acquire()
        .await
        .map_err(|_| failure(ErrorCode::Internal, "the ingest gate is closed"))
}

fn ingest_tolerant_file(
    name: &str,
    path: &std::path::Path,
) -> Result<TolerantIngested, crate::ingest::IngestError> {
    let file = std::fs::File::open(path)
        .map_err(|error| crate::ingest::IngestError::Io(error.to_string()))?;
    crate::tolerant::ingest_tolerant_reader(name, std::io::BufReader::new(file))
}

async fn store_dataset(
    state: &DataState,
    profile: ProfileId,
    ingested: Ingested,
    quality: Option<QualityReport>,
) -> Result<(StatusCode, Json<DatasetRecordView>), ApiFailure> {
    let _gate = state.dataset_gate.lock().await;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let hex = ingested.data_version.as_hex();
    let key = format!("datasets/{hex}");
    let data_version = ingested.data_version.clone();
    let record = DatasetRecord {
        summary: DatasetSummary {
            data_version: ingested.data_version,
            name: ingested.name,
            candles: ingested.candles,
            first_bar: ingested.first_bar,
            last_bar: ingested.last_bar,
            bytes: ingested.bytes,
            archived_at: None,
        },
        object_key: key.clone(),
        sha256: data_version.clone(),
        quality,
        created_at: clock::now_utc()
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    };

    // The object is written before the row. The database guard makes the
    // put-and-insert pair serial across replicas, so an erase cannot remove the
    // bytes between them. A failed put leaves no row; a failed insert leaves an
    // orphan object, which is the safe direction and is reused by a retry.
    let guard = catalog
        .object_guard(key.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let stored = async {
        put_dataset_object(objects.as_ref(), &key, &data_version, ingested.content)
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
        catalog
            .insert_or_get(profile.clone(), record)
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))
    }
    .await;
    if let Err(error) = guard.release().await {
        tracing::warn!(%error, "the dataset object guard did not release");
    }
    let inserted = stored?;
    let status = if inserted.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    let view = record_view(catalog.as_ref(), &profile, inserted.record).await?;
    Ok((status, Json(view)))
}

/// Build the record view with the actions its state allows.
async fn record_view(
    catalog: &dyn DatasetCatalog,
    profile: &ProfileId,
    record: DatasetRecord,
) -> Result<DatasetRecordView, ApiFailure> {
    let allowed_actions = allowed_actions(catalog, profile, &record.summary).await?;
    Ok(DatasetRecordView {
        dataset: record,
        allowed_actions,
    })
}

/// Build the summary view with the actions its state allows.
async fn summary_view(
    catalog: &dyn DatasetCatalog,
    profile: &ProfileId,
    summary: DatasetSummary,
) -> Result<DatasetSummaryView, ApiFailure> {
    let allowed_actions = allowed_actions(catalog, profile, &summary).await?;
    Ok(DatasetSummaryView {
        dataset: summary,
        allowed_actions,
    })
}

/// The actions the server will actually accept for this row.
///
/// The erase route refuses an archived dataset that still has a consumer
/// reference, so the published list checks the same relation instead of
/// advertising an action the next request would reject.
async fn allowed_actions(
    catalog: &dyn DatasetCatalog,
    profile: &ProfileId,
    summary: &DatasetSummary,
) -> Result<Vec<quantrule_api::ActionId>, ApiFailure> {
    let archived = summary.archived_at.is_some();
    let referenced = if archived {
        !catalog
            .references(profile.clone(), summary.data_version.to_string())
            .await
            .map_err(catalog_failure)?
            .is_empty()
    } else {
        false
    };
    Ok(dataset_actions(archived, referenced))
}

/// One dataset as another service consumes it.
pub(super) async fn internal_dataset(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(version): Path<String>,
) -> Result<Json<DatasetObject>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let version = Digest::parse(&version)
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
    Ok(Json(DatasetObject {
        data_version: record.summary.data_version,
        object_key: record.object_key,
        sha256: record.sha256,
        candles: record.summary.candles,
        first_bar: record.summary.first_bar,
        last_bar: record.summary.last_bar,
        bytes: record.summary.bytes,
    }))
}

/// Every dataset a profile holds, as another service consumes the list.
pub(super) async fn internal_datasets(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<DatasetSummary>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let records = catalog
        .list(profile)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(
        records.into_iter().map(|record| record.summary).collect(),
    ))
}

pub(super) async fn internal_dataset_count(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
) -> Result<Json<u64>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let count = catalog
        .count(profile)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(count))
}

/// Serve the canonical bytes a run consumes.
pub(super) async fn get_candles(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(version): Path<String>,
) -> Result<Response, ApiFailure> {
    let (record, bytes) = load_dataset_object(&state, &headers, &version).await?;
    let etag = format!("\"{}\"", record.summary.data_version);
    Ok(csv_with_etag(&headers, etag, bytes))
}

/// The optional history filter on a dataset list.
#[derive(Debug, Deserialize)]
pub(super) struct DatasetListQuery {
    include_archived: Option<bool>,
}

pub(super) async fn list_datasets(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<DatasetListQuery>, QueryRejection>,
) -> Result<Json<Vec<DatasetSummaryView>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::DatasetInvalid,
            "the query is not a dataset filter",
        )
    })?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let records = if query.include_archived.unwrap_or(false) {
        catalog.list_including_archived(profile.clone()).await
    } else {
        catalog.list(profile.clone()).await
    }
    .map_err(catalog_failure)?;
    let mut views = Vec::with_capacity(records.len());
    for record in records {
        views.push(summary_view(catalog.as_ref(), &profile, record.summary).await?);
    }
    Ok(Json(views))
}

pub(super) async fn get_dataset(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(version): Path<String>,
) -> Result<Json<DatasetRecordView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let version = Digest::parse(&version)
        .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?
        .to_string();
    match catalog.get(profile.clone(), version.clone()).await {
        Ok(Some(record)) => Ok(Json(record_view(catalog.as_ref(), &profile, record).await?)),
        Ok(None) => Err(failure(
            ErrorCode::DatasetNotFound,
            format!("dataset {version} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

/// The typed confirmation required by a dataset erase.
#[derive(Debug, Deserialize)]
pub(super) struct EraseDatasetQuery {
    confirm: Option<String>,
}

pub(super) async fn archive_dataset(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(version): Path<String>,
) -> Result<Json<DatasetRecordView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let version = parse_dataset_version(&version)?;
    let archived_at =
        clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let _gate = state.dataset_gate.lock().await;
    let archived = catalog
        .archive(profile.clone(), version, archived_at)
        .await
        .map_err(catalog_failure)?;
    Ok(Json(
        record_view(catalog.as_ref(), &profile, archived).await?,
    ))
}

pub(super) async fn erase_dataset(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(version): Path<String>,
    query: Result<Query<EraseDatasetQuery>, QueryRejection>,
) -> Result<Json<EraseDatasetResponse>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let version = parse_dataset_version(&version)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::DatasetInvalid,
            "the query is not a dataset erase confirmation",
        )
    })?;
    // A digest is compared by value, not by string form: the CLI accepts a bare
    // hex id, and the service must accept that same confirmation.
    let confirmed = query
        .confirm
        .as_deref()
        .and_then(|confirm| Digest::parse(confirm).ok())
        .is_some_and(|confirm| confirm.to_string() == version);
    if !confirmed {
        return Err(failure(
            ErrorCode::HistoryState,
            "erase requires --confirm with the exact dataset id",
        ));
    }
    let _gate = state.dataset_gate.lock().await;
    let outcome = catalog
        .erase(profile, version.clone())
        .await
        .map_err(catalog_failure)?;
    let bytes = if outcome.object_shared {
        0
    } else {
        let bytes = erase_object(
            catalog,
            objects.as_ref(),
            &outcome.record.object_key,
            outcome.record.summary.bytes,
        )
        .await;
        // The source is unshared, so no profile can still need its derived
        // cache. The guard is the same one a cache write holds; a concurrent
        // re-upload can insert its row after the erase transaction commits, so
        // recheck ownership under the guard before deleting or a live upload's
        // ladder cache would be removed.
        let data_version = outcome.record.summary.data_version.clone();
        match catalog
            .object_guard(ladder_cache::guard_key(&data_version))
            .await
        {
            Ok(guard) => {
                match guard
                    .object_referenced(outcome.record.object_key.clone())
                    .await
                {
                    Ok(true) => {
                        tracing::debug!(
                            data_version = %data_version,
                            "erased dataset was re-uploaded; keeping its ladder cache"
                        );
                    }
                    Ok(false) => {
                        for timeframe in Timeframe::DERIVED {
                            if let Err(error) =
                                ladder_cache::remove(objects.as_ref(), &data_version, timeframe)
                                    .await
                            {
                                tracing::warn!(
                                    %error,
                                    timeframe = timeframe.code(),
                                    "erased dataset left a derived ladder object"
                                );
                            }
                        }
                    }
                    Err(error) => {
                        tracing::warn!(
                            %error,
                            "erased dataset left its ladder cache for the sweep"
                        );
                    }
                }
                if let Err(error) = guard.release().await {
                    tracing::warn!(%error, "the ladder erase guard did not release");
                }
            }
            Err(error) => {
                tracing::warn!(%error, "erased dataset left its ladder cache for the sweep");
            }
        }
        bytes
    };
    Ok(Json(EraseDatasetResponse {
        data_version: outcome.record.summary.data_version,
        bytes,
    }))
}
