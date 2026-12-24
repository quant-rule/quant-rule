//! Config upload, catalogue, and internal bundle reads.
//!
//! A v5 config is usable only when every data-owned reference resolves and every
//! cited pack is frozen. The check runs before the idempotent lookup, so a
//! config uploaded before a pack was retired cannot be returned as valid.

use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, Path, State};
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{ConfigDetail, ConfigSummary, ErrorCode, ProfileId, UploadConfigRequest};
use quantrule_runtime::clock;
use quantrule_service_api::ConfigBundle;

use super::{ApiFailure, failure, failure_with_status, request_profile};
use crate::configs::references::config_references;
use crate::configs::{ConfigRecord, build, scan};
use crate::state::DataState;

/// Upload a run-config bundle, validate it, and catalogue it.
pub(super) async fn upload_config(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    payload: Result<Json<UploadConfigRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ConfigSummary>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload.map_err(|rejection| {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            failure(ErrorCode::UploadTooLarge, "a config bundle exceeds 4 MiB")
        } else {
            failure(ErrorCode::ConfigInvalid, "the body is not a config bundle")
        }
    })?;
    let store = state
        .configs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no config catalog is configured"))?;
    let now = clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let staging = std::env::temp_dir();
    let record =
        tokio::task::spawn_blocking(move || build(&request.name, &request.files, &now, &staging))
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
            .map_err(|error| failure(ErrorCode::ConfigInvalid, error.0))?;

    // A v5 config is usable only when every data-owned reference resolves now
    // and every pack is frozen. The check runs before the idempotent lookup so
    // a config uploaded before a pack was retired cannot be returned as valid.
    if record.valid {
        let references = config_references(&state, &profile, &record.body).await?;
        for reference in &references {
            let Some(pack) = &reference.pack else {
                continue;
            };
            if !pack.state.allows_new_runs() {
                return Err(failure(
                    ErrorCode::PackInvalid,
                    format!(
                        "pack {} is {}; a new run requires a frozen pack",
                        reference.id, pack.state
                    ),
                ));
            }
        }
    }

    if let Some(existing) = store
        .get(profile.clone(), record.config_id.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    {
        return Ok((StatusCode::OK, Json(existing.summary())));
    }
    store
        .upsert(profile, record.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok((StatusCode::CREATED, Json(record.summary())))
}

/// Scan the read-only mount into a profile's config rows once per process.
///
/// The mount does not change under a running service, so the first read for a
/// profile scans and upserts every record, and later reads use the catalog.
/// Holding the scan gate across the scan keeps two first requests from doing
/// the same work. A failed scan does not mark the profile warm.
async fn sync_configs(state: &DataState, profile: &ProfileId) -> Result<(), ApiFailure> {
    let store = state
        .configs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no config catalog is configured"))?;
    let mut scans = state.config_scans.lock().await;
    if scans.is_warm(profile) {
        return Ok(());
    }
    let root = state.config_root.clone();
    let now = clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let records = tokio::task::spawn_blocking(move || scan(&root, &now))
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    for mut record in records {
        if record.valid
            && scan::is_v5(&record.body)
            && let Err((_, Json(envelope))) = config_references(state, profile, &record.body).await
        {
            record.valid = false;
            record.message = Some(envelope.error.message);
        }
        store
            .upsert(profile.clone(), record)
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    }
    scans.mark_warm(profile);
    Ok(())
}

pub(super) async fn list_configs(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<ConfigSummary>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    sync_configs(&state, &profile).await?;
    let store = state
        .configs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no config catalog is configured"))?;
    let records = store
        .list(profile)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(records.iter().map(ConfigRecord::summary).collect()))
}

/// One config as another service consumes it.
pub(super) async fn internal_config(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(config_id): Path<String>,
) -> Result<Json<ConfigBundle>, ApiFailure> {
    let profile = request_profile(&headers)?;
    quantrule_runtime::client::validate_reference_id(&config_id)
        .map_err(|reason| failure(ErrorCode::ConfigInvalid, format!("the config id {reason}")))?;
    sync_configs(&state, &profile).await?;
    let store = state
        .configs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no config catalog is configured"))?;
    let record = store
        .get(profile.clone(), config_id.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let record = record.ok_or_else(|| {
        failure_with_status(
            StatusCode::NOT_FOUND,
            ErrorCode::ConfigInvalid,
            format!("config {config_id} is unknown"),
        )
    })?;
    let references = match config_references(&state, &profile, &record.body).await {
        Ok(references) => references,
        Err((_, Json(envelope))) if envelope.error.code == ErrorCode::ConfigInvalid => Vec::new(),
        Err(error) => return Err(error),
    };
    Ok(Json(ConfigBundle {
        config_id: record.config_id,
        references,
        files: record.files,
        valid: record.valid,
        message: record.message,
        config_hash: record.config_hash,
    }))
}

/// Read one configuration with its normalized, path-redacted sections.
pub(super) async fn inspect_config(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path(config_id): Path<String>,
) -> Result<Json<ConfigDetail>, ApiFailure> {
    let profile = request_profile(&headers)?;
    quantrule_runtime::client::validate_reference_id(&config_id)
        .map_err(|reason| failure(ErrorCode::ConfigInvalid, format!("the config id {reason}")))?;
    sync_configs(&state, &profile).await?;
    let store = state
        .configs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no config catalog is configured"))?;
    let record = store
        .get(profile.clone(), config_id.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
        .ok_or_else(|| {
            failure_with_status(
                StatusCode::NOT_FOUND,
                ErrorCode::ConfigInvalid,
                format!("config {config_id} is unknown"),
            )
        })?;
    let references = match config_references(&state, &profile, &record.body).await {
        Ok(references) => references,
        Err((_, Json(envelope))) if envelope.error.code == ErrorCode::ConfigInvalid => Vec::new(),
        Err(error) => return Err(error),
    };
    let run = parse_section(&record.files, "run.json");
    let data = section(&record.files, run.as_ref(), "data");
    let model = section(&record.files, run.as_ref(), "model");
    let execution = section(&record.files, run.as_ref(), "execution");
    let portfolio = section(&record.files, run.as_ref(), "portfolio");
    let strategy = section(&record.files, run.as_ref(), "strategy");
    Ok(Json(ConfigDetail {
        summary: record.summary(),
        created_at: record.created_at,
        run,
        data,
        model,
        execution,
        portfolio,
        strategy,
        references,
    }))
}

fn parse_section(
    files: &std::collections::BTreeMap<String, String>,
    name: &str,
) -> Option<serde_json::Value> {
    let text = files.get(name)?;
    let mut value: serde_json::Value = serde_json::from_str(text).ok()?;
    redact(&mut value);
    Some(value)
}

fn section(
    files: &std::collections::BTreeMap<String, String>,
    run: Option<&serde_json::Value>,
    key: &str,
) -> Option<serde_json::Value> {
    let path = run?.get(key)?.as_str()?;
    let text = files.get(path)?;
    let mut value: serde_json::Value = serde_json::from_str(text).ok()?;
    redact(&mut value);
    Some(value)
}

fn redact(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(object) => {
            object.remove("output_root");
            object.remove("path");
            for child in object.values_mut() {
                redact(child);
            }
        }
        serde_json::Value::Array(values) => {
            for child in values {
                redact(child);
            }
        }
        _ => {}
    }
}
