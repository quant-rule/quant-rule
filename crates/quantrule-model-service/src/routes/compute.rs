//! The public model-compute route.

use std::sync::Arc;

use axum::extract::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{Digest, ErrorCode, ModelComputeRequest, ModelObject};
use quantrule_app::artifact::render_report::MODEL_OBJECT_VERSION;
use quantrule_runtime::http::{ApiFailure, failure, request_profile};

use super::inputs::{ModelInputs, load_inputs, parse_timeframes};
use crate::model::series::series_with_convention;
use crate::model::{ModelError, compute_sharded};
use crate::state::ModelState;

/// Compute the model for a dataset and config, then store one JSON object.
pub(super) async fn compute_model(
    State(state): State<Arc<ModelState>>,
    headers: HeaderMap,
    payload: Result<Json<ModelComputeRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ModelObject>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload
        .map_err(|_| failure(ErrorCode::ConfigInvalid, "the body is not a model request"))?;
    let ModelComputeRequest {
        data_version,
        config_id,
        timeframes,
    } = request;
    let _permit = super::admit_compute(&state)?;

    let inputs = load_inputs(&state, profile, data_version, config_id).await?;
    let requested = parse_timeframes(timeframes)?;

    let ModelInputs {
        data_version,
        config_id,
        config_hash,
        config,
        model,
        bytes,
    } = inputs;
    let limit = model.data.max_candles;
    let convention = config
        .data
        .canonical_metadata()
        .map_err(|error| failure(ErrorCode::ConfigInvalid, error.to_string()))?
        .timestamp_convention;
    let set =
        tokio::task::spawn_blocking(move || series_with_convention(&bytes, limit, convention))
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
            .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;
    let label = data_version.to_string();
    let computed = tokio::task::spawn_blocking(move || {
        compute_sharded(&set, &model, requested.as_deref(), &label)
    })
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    .map_err(|error| match error {
        ModelError::UnsupportedTimeframe(_) | ModelError::EmptyLadder | ModelError::Config(_) => {
            failure(ErrorCode::ConfigInvalid, error.to_string())
        }
        ModelError::Output(_) => failure(ErrorCode::Internal, error.to_string()),
    })?;

    let model_version = config
        .model_id
        .clone()
        .unwrap_or_else(|| "unknown".to_owned());
    let registry_version = crate::bundle::MODEL_REGISTRY_VERSION;
    let codes: Vec<String> = computed
        .timeframes
        .iter()
        .map(|timeframe| timeframe.code().to_owned())
        .collect();
    let ladder = codes.join("-");
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    // The object bytes carry the compiled package version. The key therefore
    // includes that package identity and the image digest, so an upgrade cannot
    // resolve to bytes written by an older build. The registry version alone is
    // not enough: it changes only when a reading changes.
    let image = state
        .version
        .image_digest
        .as_ref()
        .map_or("no-image", quantrule_api::Digest::as_hex);
    let key = format!(
        "model/{}/{}/{}/{}/{}/{}.json",
        data_version.as_hex(),
        config_hash.as_hex(),
        registry_version,
        MODEL_OBJECT_VERSION,
        image,
        ladder
    );
    let present = objects
        .exists(&key)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if present {
        // A content-addressed reference must resolve to the bytes the response
        // names. The key is fully derived from the inputs, so a mismatch means a
        // corrupted or collision-stale object; replace it with the computed one.
        let stored = objects
            .get(&key)
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
        if Digest::sha256(&stored) != Digest::sha256(&computed.bytes) {
            objects
                .put(&key, computed.bytes.clone())
                .await
                .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
        }
    } else {
        objects
            .put(&key, computed.bytes.clone())
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    }

    Ok((
        StatusCode::OK,
        Json(ModelObject {
            data_version,
            config_id,
            config_hash,
            model_version,
            timeframes: codes,
            object_key: key,
            sha256: Digest::sha256(&computed.bytes),
            bytes: computed.bytes.len() as u64,
        }),
    ))
}
