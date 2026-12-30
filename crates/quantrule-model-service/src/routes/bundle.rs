//! The internal model-bundle compute route.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::extract::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::HeaderMap;
use quantrule_api::{Digest, ErrorCode};
use quantrule_runtime::http::{ApiFailure, failure, request_profile};
use quantrule_service_api::ModelBundleManifest;
use serde::Deserialize;

use super::inputs::{ModelInputs, load_inputs};
use crate::bundle::{self, BundleError};
use crate::state::ModelState;

/// One internal model-bundle request.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ModelBundleRequest {
    data_version: Digest,
    config_id: String,
    #[serde(default)]
    model_id: Option<String>,
}

/// Compute the model once, store the bundle artifacts, and return the manifest.
pub(super) async fn compute_bundle(
    State(state): State<Arc<ModelState>>,
    headers: HeaderMap,
    payload: Result<Json<ModelBundleRequest>, JsonRejection>,
) -> Result<Json<ModelBundleManifest>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::ConfigInvalid,
            "the body is not a model bundle request",
        )
    })?;
    let _permit = super::admit_compute(&state)?;
    let inputs = load_inputs(&state, profile, request.data_version, request.config_id).await?;
    let ModelInputs {
        data_version,
        config_id,
        config_hash,
        mut config,
        mut model,
        bytes,
    } = inputs;
    if let Some(model_id) = request.model_id {
        let identity = quantrule_api::Identity::parse(&model_id)
            .map_err(|error| failure(ErrorCode::ConfigInvalid, error.reason().to_owned()))?;
        if identity.kind() != quantrule_api::IdentityKind::Model
            || quantrule_model::candidate_model(identity.line()).is_none()
            || !quantrule_model::is_executable_model(identity.line())
        {
            return Err(failure(
                ErrorCode::ConfigInvalid,
                format!("{model_id} is not an executable candidate domain model"),
            ));
        }
        if identity.line() == "liquidation-pressure" && config.model.elpm().is_none() {
            return Err(failure(
                ErrorCode::ConfigInvalid,
                "the liquidation-pressure model requires an elpm configuration block",
            ));
        }
        config.model_id = Some(model_id.clone());
        model.model_id = Some(model_id);
    }

    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let ladder = bundle::ladder_codes(&model);
    let model_version = config
        .model_id
        .clone()
        .unwrap_or_else(|| "unknown".to_owned());
    let registry_token = bundle::registry_token(&config);
    let manifest_key = bundle::manifest_key_for(
        &data_version,
        &config_hash,
        state.version.image_digest.as_ref(),
        &ladder,
        &registry_token,
    );
    if let Some(manifest) = bundle::cached_manifest(
        objects.as_ref(),
        &manifest_key,
        &data_version,
        &config_id,
        &config_hash,
        &model_version,
        &ladder,
    )
    .await
    .map_err(bundle_failure)?
    {
        return Ok(Json(manifest));
    }

    let build_version = data_version.clone();
    let build_hash = config_hash.clone();
    let build_image = state.version.image_digest.clone();
    // A dropped request means the caller is gone; the guard tells the blocking
    // compute to stop between timeframes. It stays alive through publication so
    // a disconnect during the upload stops the next artifact too.
    let cancelled = Arc::new(AtomicBool::new(false));
    let _cancel_guard = CancelOnDrop(Arc::clone(&cancelled));
    let cancel_for_build = Arc::clone(&cancelled);
    let built = tokio::task::spawn_blocking(move || {
        bundle::build(
            &config,
            &model,
            &bytes,
            &build_version,
            &build_hash,
            build_image.as_ref(),
            &|| cancel_for_build.load(Ordering::SeqCst),
        )
    })
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    .map_err(bundle_failure)?;

    let manifest = bundle::publish(
        objects.as_ref(),
        &built,
        data_version,
        config_id,
        config_hash,
        Arc::clone(&cancelled),
    )
    .await
    .map_err(bundle_failure)?;
    Ok(Json(manifest))
}

/// Set a cancellation flag when the request future is dropped.
struct CancelOnDrop(Arc<AtomicBool>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// Map a bundle failure onto the public envelope.
fn bundle_failure(error: BundleError) -> ApiFailure {
    match error {
        BundleError::EmptyLadder => failure(ErrorCode::ConfigInvalid, error.to_string()),
        BundleError::EmptyPeriod | BundleError::Series(_) => {
            failure(ErrorCode::DatasetInvalid, error.to_string())
        }
        BundleError::Output(_) | BundleError::Store(_) => {
            failure(ErrorCode::Internal, error.to_string())
        }
        BundleError::Cancelled => failure(ErrorCode::ServiceUnavailable, error.to_string()),
    }
}
