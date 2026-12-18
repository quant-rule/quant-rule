//! Run submission and the validation it shares with the research route.
//!
//! The submission path validates the dataset and configuration through the data
//! service, freezes the pack references, derives the content-addressed id, and
//! records the `run.requested` intent in the same transaction.

use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, State};
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{
    ArtifactKind, DatasetReferenceKind, Digest, ErrorCode, ProfileId, ReferenceKind, StageKind,
    SubmitRunRequest, SubmitRunResponse,
};
use quantrule_runtime::clock;
use quantrule_service_api::{ConfigBundle, StageArtifactReferenceKind};

use crate::lineage::normalize;
use crate::routes::{ApiFailure, data_failure, failure, request_profile};
use crate::runs::{NewRun, RunRecord, derive_with_model};
use crate::state::EvidenceState;

use super::model::{model_version, run_models};
use super::validation::require_frozen_packs;
use super::{UnownedRunReferences, release_unowned_run};

/// Validate the dataset and configuration referenced by a run submission.
///
/// A missing dataset, an invalid bundle, or a bundle with no hash is the
/// caller's error. The route that owns the command maps it to its own stable
/// code; the run submission path uses the run codes directly.
pub(crate) async fn validated_config(
    state: &EvidenceState,
    profile: &ProfileId,
    request: &SubmitRunRequest,
) -> Result<ConfigBundle, ApiFailure> {
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    match data
        .dataset_object(profile.clone(), request.data_version.to_string())
        .await
        .map_err(data_failure)?
    {
        Some(_) => {}
        None => {
            return Err(failure(
                ErrorCode::DatasetNotFound,
                format!("dataset {} is unknown", request.data_version),
            ));
        }
    }

    let config = data
        .config_bundle(profile.clone(), request.config_id.clone())
        .await
        .map_err(data_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                format!("config {} is unknown", request.config_id),
            )
        })?;
    if !config.valid {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            config
                .message
                .unwrap_or_else(|| "the config is invalid".to_owned()),
        ));
    }
    if config.config_hash.is_none() {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            "a valid config carries no hash",
        ));
    }
    if !config.references.is_empty() {
        normalize(config.references.clone())
            .map_err(|error| failure(ErrorCode::RunInvalid, error.to_string()))?;
    }
    Ok(config)
}

/// Submit a pipeline run whose dataset and configuration are already validated.
///
/// The research route validates the coupled config once, then calls this helper;
/// the public run route validates and calls it in one step.
pub(crate) async fn submit_validated_pipeline(
    state: &EvidenceState,
    profile: &ProfileId,
    request: SubmitRunRequest,
    config: ConfigBundle,
) -> Result<(SubmitRunResponse, RunRecord), ApiFailure> {
    let schema = config
        .files
        .get("run.json")
        .and_then(|body| serde_json::from_str::<serde_json::Value>(body).ok())
        .and_then(|value| {
            value
                .get("schema")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        });
    if schema.as_deref() == Some("quantrule.run/v3") {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            "a coupled run requires quantrule.run/v4 with a strategy",
        ));
    }
    let Some(config_hash) = config.config_hash.clone() else {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            "a valid config carries no hash",
        ));
    };
    if !config.references.is_empty() {
        require_frozen_packs(&config)?;
        let v5_model = config
            .references
            .iter()
            .find(|reference| reference.kind == ReferenceKind::ModelArtifact)
            .map(|reference| reference.id.clone());
        match (&request.model_artifact_id, &v5_model) {
            (Some(request_model), Some(v5_model)) if request_model != v5_model => {
                return Err(failure(
                    ErrorCode::RunModelArtifactInvalid,
                    "the v5 model artifact must match the submitted model artifact id",
                ));
            }
            (None, Some(_)) => {
                return Err(failure(
                    ErrorCode::RunModelArtifactInvalid,
                    "the v5 config cites a model artifact the submission does not name",
                ));
            }
            (Some(_), None) => {
                return Err(failure(
                    ErrorCode::RunModelArtifactInvalid,
                    "the v5 config does not cite the submitted model artifact",
                ));
            }
            _ => {}
        }
    }

    let strategy_selection = crate::routes::stages::parse_strategy_selection(&config.files)
        .map_err(|message| failure(ErrorCode::ConfigInvalid, message))?;
    let declared_models = run_models(config.files.get("run.json").map_or("", String::as_str))
        .map_err(|message| failure(ErrorCode::ConfigInvalid, message))?;
    let mut model_version = model_version(config.files.get("run.json").map_or("", String::as_str));
    let selected_models = match (declared_models.is_empty(), &strategy_selection) {
        (false, Some(selection)) => {
            let mut strategy_models = selection.models.clone();
            strategy_models.sort();
            if declared_models != strategy_models {
                return Err(failure(
                    ErrorCode::ConfigInvalid,
                    "run.json.models and the strategy models selection disagree",
                ));
            }
            declared_models
        }
        (false, None) => declared_models,
        (true, Some(selection)) => {
            let mut models = selection.models.clone();
            models.sort();
            models
        }
        (true, None) => Vec::new(),
    };
    if selected_models.len() > 1 {
        if let Some(selection) = &strategy_selection {
            crate::routes::stages::require_accepted_model_baselines(
                state,
                profile,
                &selection.baselines,
            )
            .await
            .map_err(|message| failure(ErrorCode::ConfigInvalid, message))?;
        }
        if !selected_models.iter().any(|model| model == &model_version) {
            return Err(failure(
                ErrorCode::ConfigInvalid,
                format!("the run model_id {model_version} is not in the models selection"),
            ));
        }
        model_version = selected_models.join(",");
    }
    // A run identity names the build that executed it. If the server has no
    // image digest, refuse the submission instead of recording a synthetic
    // identity that two different builds would share.
    let Some(image_digest) = state.version.image_digest.clone() else {
        return Err(failure(
            ErrorCode::Internal,
            "the server has no image digest; set QR_IMAGE_DIGEST to the image digest",
        ));
    };
    let model_artifact_id = request.model_artifact_id.clone();
    if let Some(artifact_id) = &model_artifact_id {
        let stages = state.stages.as_ref().ok_or_else(|| {
            failure(
                ErrorCode::Internal,
                "no stage store is configured for a promoted run",
            )
        })?;
        let stage = stages
            .find_by_artifact(profile.clone(), StageKind::Model, artifact_id.clone())
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
            .ok_or_else(|| {
                failure(
                    ErrorCode::RunModelArtifactInvalid,
                    format!(
                        "no succeeded model stage publishes artifact {artifact_id} in this profile"
                    ),
                )
            })?;
        if stage.provenance.data_version != request.data_version {
            return Err(failure(
                ErrorCode::RunModelArtifactInvalid,
                "the model artifact belongs to another dataset",
            ));
        }
        // The full config hash must not invalidate a strategy cell: the
        // worker compares the frozen model bundle's model-input identity to
        // the submitted config before reuse.
        if stage.provenance.model_version != model_version {
            return Err(failure(
                ErrorCode::RunModelArtifactInvalid,
                "the model artifact belongs to another model version",
            ));
        }
    }
    let run_id = derive_with_model(
        &request.data_version,
        &config_hash,
        &model_version,
        &image_digest,
        model_artifact_id.as_ref(),
    );
    let reference_id = format!("run:{run_id}");
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let outbox = state
        .outbox
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run outbox is configured"))?;
    // A queue-less deployment still commits the run row and its outbox intent.
    // The publisher drains it when the broker is configured; refusing here
    // would contradict the documented degraded path.
    // The dataset reference is registered before the run row exists. A crash
    // between the two leaves a blocking reference, not an unprotected dataset,
    // and the registration is idempotent on a retry.
    let data_version = request.data_version.clone();
    let mut stage_artifacts: Vec<Digest> = model_artifact_id.iter().cloned().collect();
    let mut signal_artifacts: Vec<Digest> = Vec::new();
    for reference in &config.references {
        match reference.kind {
            ReferenceKind::ModelArtifact => stage_artifacts.push(reference.id.clone()),
            ReferenceKind::SignalArtifact => signal_artifacts.push(reference.id.clone()),
            _ => {}
        }
    }
    stage_artifacts.sort();
    stage_artifacts.dedup();
    signal_artifacts.sort();
    signal_artifacts.dedup();
    let run_id_text = run_id.to_string();
    let submission = async {
        if let Some(stages) = state.stages.as_ref() {
            // The run's citation insert is serialized with stage delete/TTL;
            // the stage record path and retention use the same gate.
            let _stage_gate = state
                .stage_gate
                .lock()
                .await
                .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
            for artifact_id in &stage_artifacts {
                let references = stages
                    .add_artifact_reference(
                        profile.clone(),
                        artifact_id.clone(),
                        reference_id.clone(),
                        StageArtifactReferenceKind::Run,
                    )
                    .await
                    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
                if references == 0 {
                    return Err(failure(
                        ErrorCode::StageNotFound,
                        format!("stage artifact {artifact_id} is unknown"),
                    ));
                }
            }
        }
        for artifact_id in &signal_artifacts {
            data.add_artifact_reference(
                profile.clone(),
                ArtifactKind::Signal,
                artifact_id.clone(),
                reference_id.clone(),
                DatasetReferenceKind::Run,
            )
            .await
            .map_err(data_failure)?;
        }
        let _gate = state.history_gate.lock().await.map_err(|error| {
            failure(
                ErrorCode::Internal,
                format!("the history gate failed: {error}"),
            )
        })?;
        data.register_dataset_reference(
            profile.clone(),
            request.data_version.clone(),
            reference_id.clone(),
            DatasetReferenceKind::Run,
        )
        .await
        .map_err(data_failure)?;
        runs.submit(
            profile.clone(),
            NewRun {
                run_id,
                config_id: request.config_id,
                data_version: request.data_version,
                config_hash,
                model_version,
                image_digest,
                model_artifact_id,
                lineage: config.references.clone(),
                owner: profile.as_str().to_owned(),
                submitted_at: clock::now_utc()
                    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
            },
        )
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))
    }
    .await;
    let outcome = match submission {
        Ok(outcome) => outcome,
        Err(error) => {
            release_unowned_run(UnownedRunReferences {
                runs: runs.as_ref(),
                data: data.as_ref(),
                stages: state.stages.as_ref().map(Arc::as_ref),
                releases: state.releases.as_ref().map(Arc::as_ref),
                profile,
                run_id: &run_id_text,
                data_version: &data_version,
                stage_artifacts: &stage_artifacts,
                signal_artifacts: &signal_artifacts,
            })
            .await;
            return Err(error);
        }
    };
    let record = outcome.record().clone();

    // The run row and its intent committed together. A publish failure leaves
    // the intent pending for the reconciler, so the run is not lost and a
    // repeated submission still finds the same run record.
    if let Some(queue) = state.queue.as_ref()
        && let Err(error) =
            crate::outbox::drain(outbox.as_ref(), queue.as_ref(), crate::outbox::DRAIN_LIMIT).await
    {
        tracing::warn!(run_id = %record.run_id, %error, "the run notification will be retried");
    }

    let response = SubmitRunResponse {
        run_id: record.run_id.clone(),
        status: record.status,
        created: outcome.created(),
    };
    Ok((response, record))
}

/// Validate and submit a coupled pipeline run for a profile.
pub(crate) async fn submit_pipeline_run(
    state: &EvidenceState,
    profile: &ProfileId,
    request: SubmitRunRequest,
) -> Result<(SubmitRunResponse, RunRecord), ApiFailure> {
    let config = validated_config(state, profile, &request).await?;
    submit_validated_pipeline(state, profile, request, config).await
}

pub(crate) async fn submit_run(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    payload: Result<Json<SubmitRunRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<SubmitRunResponse>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) =
        payload.map_err(|_| failure(ErrorCode::RunInvalid, "the body is not a run submission"))?;
    let (response, _) = submit_pipeline_run(&state, &profile, request).await?;
    let status = if response.created {
        StatusCode::ACCEPTED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(response)))
}
