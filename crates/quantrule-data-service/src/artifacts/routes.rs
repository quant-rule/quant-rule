//! The computed-artifact routes.
//!
//! The strategy service registers an artifact whose bytes it wrote itself; this
//! surface owns the metadata-only registration, the compatibility body upload,
//! references and retention. The internal `/internal/v1/artifacts` routes stay
//! service-to-service. The public `/signals` aliases expose only the fixed
//! signal kind to the clients: metadata for a list and a show, and verified
//! bytes for a download.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use futures_util::stream;
use quantrule_api::{
    ArtifactKind, ArtifactRecord, ArtifactReference, ArtifactReferenceCount,
    ArtifactReferenceRequest, CollectArtifactsResponse, Digest, ErrorCode,
    ReleaseArtifactReferenceRequest,
};
use quantrule_runtime::client::MAX_SIGNAL_ARTIFACT_BYTES;
use quantrule_runtime::clock;
use quantrule_runtime::temp::private_directory;
use quantrule_service_api::{ArtifactRegistration, ArtifactRegistrationRequest, data_artifact_key};
use serde::Deserialize;
use tokio::io::AsyncReadExt;

use crate::artifacts::ArtifactCatalog;
use crate::artifacts::store::{ArtifactError, NewArtifact};
use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::DataState;
use quantrule_runtime::adapters::put_if_absent;

/// The largest computed artifact the data service accepts.
///
/// A signal artifact is one row per bar; a multi-year series fits well under
/// this ceiling. The cap is a request limit, not a model or strategy rule.
const MAX_ARTIFACT_BYTES: usize = 64 * 1024 * 1024;

fn signal_too_large() -> ApiFailure {
    failure(
        ErrorCode::UploadTooLarge,
        format!(
            "the signal artifact exceeds {} MiB",
            MAX_SIGNAL_ARTIFACT_BYTES / (1024 * 1024)
        ),
    )
}

/// A verified artifact staged in a private temporary directory.
struct StagedArtifact {
    directory: PathBuf,
}

impl StagedArtifact {
    fn path(&self) -> PathBuf {
        self.directory.join("artifact")
    }
}

impl Drop for StagedArtifact {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// Stream one verified temporary file as a response body.
async fn artifact_body(staged: StagedArtifact) -> Body {
    type Chunk = (Bytes, (Option<tokio::fs::File>, StagedArtifact));
    let stream = stream::try_unfold(
        (None::<tokio::fs::File>, staged),
        |(file, staged)| async move {
            let mut file = match file {
                Some(file) => file,
                None => tokio::fs::File::open(staged.path()).await?,
            };
            let mut buffer = vec![0_u8; 64 * 1024];
            let read = file.read(&mut buffer).await?;
            if read == 0 {
                return Ok::<Option<Chunk>, std::io::Error>(None);
            }
            buffer.truncate(read);
            Ok(Some((Bytes::from(buffer), (Some(file), staged))))
        },
    );
    Body::from_stream(stream)
}

/// The artifact routes before state is attached.
pub fn routes() -> Router<Arc<DataState>> {
    Router::new()
        .route("/signals", get(list_signals))
        .route("/signals/{id}", get(get_signal))
        .route("/signals/{id}/bytes", get(get_signal_bytes))
        .route("/internal/v1/artifacts", get(list_artifacts))
        .route(
            "/internal/v1/artifacts/{kind}",
            put(register_artifact).layer(DefaultBodyLimit::max(MAX_ARTIFACT_BYTES)),
        )
        .route("/internal/v1/artifacts/collect", post(collect_artifacts))
        .route(
            "/internal/v1/artifacts/{kind}/{id}",
            get(get_artifact).post(register_artifact_metadata),
        )
        .route(
            "/internal/v1/artifacts/{kind}/{id}/bytes",
            get(get_artifact_bytes),
        )
        .route(
            "/internal/v1/artifacts/{kind}/{id}/references",
            get(list_references).post(add_reference),
        )
        .route(
            "/internal/v1/artifacts/{kind}/{id}/references/release",
            post(release_reference),
        )
}

fn catalog(state: &DataState) -> Result<&Arc<dyn ArtifactCatalog>, ApiFailure> {
    state
        .artifacts
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no artifact catalog is configured"))
}

fn parse_kind(raw: &str) -> Result<ArtifactKind, ApiFailure> {
    ArtifactKind::from_code(raw).ok_or_else(|| {
        failure(
            ErrorCode::ArtifactInvalid,
            format!("{raw} is not a computed artifact kind"),
        )
    })
}

fn parse_id(raw: &str) -> Result<String, ApiFailure> {
    Digest::parse(raw)
        .map(|digest| digest.to_string())
        .map_err(|error| failure(ErrorCode::ArtifactInvalid, error.to_string()))
}

fn store_failure(error: ArtifactError) -> ApiFailure {
    match error {
        ArtifactError::NotFound => failure(ErrorCode::ArtifactNotFound, "the artifact is unknown"),
        ArtifactError::Referenced(count) => failure(
            ErrorCode::ArtifactConflict,
            format!("the artifact still has {count} reference(s)"),
        ),
        ArtifactError::Store(message) => failure(ErrorCode::Internal, message),
    }
}

/// One list filter.
#[derive(Debug, Deserialize)]
struct ArtifactListQuery {
    kind: Option<String>,
}

/// Register one computed artifact body by content id.
async fn register_artifact(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(kind): Path<String>,
    request: Request,
) -> Result<(StatusCode, Json<ArtifactRecord>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = parse_kind(&kind)?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let catalog = catalog(&state)?;
    let body = axum::body::to_bytes(request.into_body(), MAX_ARTIFACT_BYTES)
        .await
        .map_err(|_| failure(ErrorCode::UploadTooLarge, "the artifact exceeds 64 MiB"))?;
    let artifact_id = Digest::sha256(&body);
    let object_key = data_artifact_key(&artifact_id);
    let artifact = NewArtifact {
        artifact_id,
        kind,
        object_key,
        bytes: body.len() as u64,
        created_at: clock::now_utc()
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    };

    let _gate = state.artifact_gate.lock().await;
    let _object_gate = state
        .artifact_object_gate
        .lock()
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    // The object is written first. The unique artifact key makes a duplicate
    // registration idempotent after the write; a metadata failure leaves an
    // orphan object, which is safe, never a row without bytes.
    put_if_absent(objects.as_ref(), &artifact.object_key, body.to_vec())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let outcome = catalog
        .register(profile, artifact)
        .await
        .map_err(store_failure)?;
    let status = if outcome.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(outcome.record)))
}

/// Register an artifact whose canonical bytes are already in the object store.
///
/// The writer owns the bytes; this route is metadata only. It streams the
/// object's hash and length, verifies that its SHA-256 equals the id and that
/// its length equals the declared byte count, and only then commits the row. A
/// missing, oversized, or mismatched object publishes no row.
async fn register_artifact_metadata(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path((kind, id)): Path<(String, String)>,
    payload: Result<Json<ArtifactRegistrationRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ArtifactRegistration>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = parse_kind(&kind)?;
    let id = parse_id(&id)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::ArtifactInvalid,
            "the body is not an artifact registration",
        )
    })?;
    if request.bytes > MAX_SIGNAL_ARTIFACT_BYTES as u64 {
        return Err(signal_too_large());
    }
    let expected = Digest::parse(&id)
        .map_err(|error| failure(ErrorCode::ArtifactInvalid, error.to_string()))?;
    let object_key = data_artifact_key(&expected);
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let _gate = state.artifact_gate.lock().await;
    let _object_gate = state
        .artifact_object_gate
        .lock()
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let (actual_bytes, actual_digest) = match objects.hash(&object_key).await {
        Ok(value) => value,
        Err(error) if error.is_missing() => {
            return Err(failure(
                ErrorCode::ArtifactNotFound,
                format!("the artifact object {object_key} is absent"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    if actual_bytes > MAX_SIGNAL_ARTIFACT_BYTES as u64 {
        return Err(signal_too_large());
    }
    if actual_digest != expected || actual_bytes != request.bytes {
        return Err(failure(
            ErrorCode::ArtifactInvalid,
            "the stored artifact object does not match its id and byte count",
        ));
    }

    let artifact = NewArtifact {
        artifact_id: expected,
        kind,
        object_key,
        bytes: request.bytes,
        created_at: clock::now_utc()
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    };
    let outcome = catalog(&state)?
        .register(profile, artifact)
        .await
        .map_err(store_failure)?;
    let status = if outcome.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((
        status,
        Json(ArtifactRegistration {
            record: outcome.record,
            created: outcome.created,
        }),
    ))
}

async fn list_artifacts(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<ArtifactListQuery>, QueryRejection>,
) -> Result<Json<Vec<ArtifactRecord>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::ArtifactInvalid, "the artifact filter is invalid"))?;
    let kind = query
        .kind
        .as_deref()
        .map(parse_kind)
        .transpose()?
        .ok_or_else(|| {
            failure(
                ErrorCode::ArtifactInvalid,
                "an artifact list requires an explicit --kind",
            )
        })?;
    let rows = catalog(&state)?
        .list(profile, kind)
        .await
        .map_err(store_failure)?;
    Ok(Json(rows))
}

/// One optional signal list cap.
#[derive(Debug, Deserialize)]
struct SignalListQuery {
    limit: Option<usize>,
}

/// List the profile's signal artifacts.
///
/// The public route fixes the kind, so a client cannot use it to browse another
/// computed-artifact family. An optional limit caps the id-ordered list.
async fn list_signals(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<SignalListQuery>, QueryRejection>,
) -> Result<Json<Vec<ArtifactRecord>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::ArtifactInvalid, "the signal filter is invalid"))?;
    if let Some(limit) = query.limit
        && !(1..=200).contains(&limit)
    {
        return Err(failure(
            ErrorCode::ArtifactInvalid,
            "the signal limit must be between 1 and 200",
        ));
    }
    let mut rows = catalog(&state)?
        .list(profile, ArtifactKind::Signal)
        .await
        .map_err(store_failure)?;
    if let Some(limit) = query.limit {
        rows.truncate(limit);
    }
    Ok(Json(rows))
}

/// Read one signal's metadata.
async fn get_signal(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ArtifactRecord>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_id(&id)?;
    let record = find_artifact(&state, profile, ArtifactKind::Signal, &id).await?;
    Ok(Json(record))
}

/// Read one signal's bytes after verifying the stored hash.
async fn get_signal_bytes(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_id(&id)?;
    let record = find_artifact(&state, profile, ArtifactKind::Signal, &id).await?;
    let staged = staged_bytes(&state, &record, &id).await?;
    let etag = format!("\"{id}\"");
    if if_none_match(&headers, &etag) {
        return Ok((StatusCode::NOT_MODIFIED, [(header::ETAG, etag)]).into_response());
    }
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_owned()),
            (header::ETAG, etag),
        ],
        artifact_body(staged).await,
    )
        .into_response())
}

/// Resolve one artifact in a profile or return the public not-found envelope.
async fn find_artifact(
    state: &DataState,
    profile: quantrule_api::ProfileId,
    kind: ArtifactKind,
    id: &str,
) -> Result<ArtifactRecord, ApiFailure> {
    catalog(state)?
        .get(profile, kind, id.to_owned())
        .await
        .map_err(store_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ArtifactNotFound,
                format!("artifact {id} is unknown"),
            )
        })
}

/// Stream an artifact object into a private file and verify its size and hash.
///
/// The object is never read into a heap buffer, and an object larger than the
/// explicit signal cap is refused before it can be served.
async fn staged_bytes(
    state: &DataState,
    record: &ArtifactRecord,
    id: &str,
) -> Result<StagedArtifact, ApiFailure> {
    if record.summary.bytes > MAX_SIGNAL_ARTIFACT_BYTES as u64 {
        return Err(signal_too_large());
    }
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let expected =
        Digest::parse(id).map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    // Hash and size-check the stored object by streaming before staging it on
    // disk, so a corrupted oversized object is refused without materializing.
    let (hashed_bytes, hashed_digest) = objects
        .hash(&record.object_key)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if hashed_bytes > MAX_SIGNAL_ARTIFACT_BYTES as u64 {
        return Err(signal_too_large());
    }
    if hashed_bytes != record.summary.bytes || hashed_digest != expected {
        return Err(failure(
            ErrorCode::Internal,
            "the stored artifact bytes do not match the catalog",
        ));
    }
    let directory = private_directory(&std::env::temp_dir(), "quantrule-data-artifact")
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let staged = StagedArtifact { directory };
    let path = staged.path();
    let (actual_bytes, actual_digest) = objects
        .get_file(&record.object_key, &path)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if actual_bytes > MAX_SIGNAL_ARTIFACT_BYTES as u64 {
        return Err(signal_too_large());
    }
    if actual_bytes != hashed_bytes || actual_digest != hashed_digest {
        return Err(failure(
            ErrorCode::Internal,
            "the stored artifact bytes changed while being staged",
        ));
    }
    Ok(staged)
}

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

async fn get_artifact(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path((kind, id)): Path<(String, String)>,
) -> Result<Json<ArtifactRecord>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = parse_kind(&kind)?;
    let id = parse_id(&id)?;
    let record = find_artifact(&state, profile, kind, &id).await?;
    Ok(Json(record))
}

async fn get_artifact_bytes(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path((kind, id)): Path<(String, String)>,
) -> Result<Response, ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = parse_kind(&kind)?;
    let id = parse_id(&id)?;
    let record = find_artifact(&state, profile, kind, &id).await?;
    let staged = staged_bytes(&state, &record, &id).await?;
    let etag = format!("\"{id}\"");
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_owned()),
            (header::ETAG, etag),
        ],
        artifact_body(staged).await,
    )
        .into_response())
}

async fn add_reference(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path((kind, id)): Path<(String, String)>,
    payload: Result<Json<ArtifactReferenceRequest>, JsonRejection>,
) -> Result<Json<ArtifactReferenceCount>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = parse_kind(&kind)?;
    let id = parse_id(&id)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::ArtifactInvalid,
            "the body is not an artifact reference",
        )
    })?;
    let reference_id = request.reference_id.trim().to_owned();
    if reference_id.is_empty() || reference_id.len() > 256 {
        return Err(failure(
            ErrorCode::ArtifactInvalid,
            "a reference id must be between 1 and 256 characters",
        ));
    }
    let created_at =
        clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let _gate = state.artifact_gate.lock().await;
    let references = catalog(&state)?
        .add_reference(
            profile,
            kind,
            id,
            ArtifactReference {
                reference_id,
                kind: request.kind,
                created_at,
            },
        )
        .await
        .map_err(store_failure)?;
    Ok(Json(ArtifactReferenceCount { references }))
}

async fn release_reference(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path((kind, id)): Path<(String, String)>,
    payload: Result<Json<ReleaseArtifactReferenceRequest>, JsonRejection>,
) -> Result<Json<ArtifactReferenceCount>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = parse_kind(&kind)?;
    let id = parse_id(&id)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::ArtifactInvalid,
            "the body is not a reference release",
        )
    })?;
    let reference_id = request.reference_id.trim().to_owned();
    if reference_id.is_empty() || reference_id.len() > 256 {
        return Err(failure(
            ErrorCode::ArtifactInvalid,
            "a reference id must be between 1 and 256 characters",
        ));
    }
    let _gate = state.artifact_gate.lock().await;
    let references = catalog(&state)?
        .release_reference(profile, kind, id, reference_id)
        .await
        .map_err(store_failure)?;
    Ok(Json(ArtifactReferenceCount { references }))
}

async fn list_references(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path((kind, id)): Path<(String, String)>,
) -> Result<Json<Vec<ArtifactReference>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = parse_kind(&kind)?;
    let id = parse_id(&id)?;
    catalog(&state)?
        .references(profile, kind, id)
        .await
        .map(Json)
        .map_err(store_failure)
}

/// Collect unreferenced artifacts older than the retention window.
async fn collect_artifacts(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
) -> Result<Json<CollectArtifactsResponse>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let _gate = state.artifact_gate.lock().await;
    let _object_gate = state
        .artifact_object_gate
        .lock()
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let response = crate::artifacts::retention::collect_profile(
        catalog(&state)?.as_ref(),
        objects.as_ref(),
        profile,
    )
    .await
    .map_err(|error| failure(ErrorCode::Internal, error))?;
    Ok(Json(response))
}
