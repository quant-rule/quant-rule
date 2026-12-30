//! Stage submission route and its validation, provenance, and release helpers.
//!
//! The HTTP handler in this module parses one submission, validates its config
//! and upstream artifact references, derives the immutable provenance, and
//! commits the stage row plus its request intent.

use std::sync::Arc;

use axum::Json;
use axum::extract::Path;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{
    DatasetReferenceKind, Digest, ErrorCode, ProfileId, StageInput, StageKind, StageProvenance,
    StageSubmitResponse,
};
use quantrule_runtime::clock;
use quantrule_service_api::{ConfigBundle, NewStageRun};
use serde::Deserialize;

use crate::routes::runs::model_version;
use crate::routes::strategy_selection::{
    parse_strategy_selection, require_accepted_model_baselines,
};
use crate::routes::{ApiFailure, data_failure, failure, request_profile};
use crate::stage::{StageCreateOutcome, StageStore};
use crate::state::EvidenceState;

use super::{parse_kind, release_unowned_stage, validate_dataset};

/// A stage submission: a [`StageRunRequest`](quantrule_api::StageRunRequest) and
/// the provenance fields a later stage must resolve from its frozen input.
///
/// A model stage derives `data_version` from its dataset input. A strategy or
/// portfolio stage names the dataset the frozen upstream artifact records; that
/// value cannot be read until the vertical slice lands, so the caller supplies
/// it and the route validates it through the data service. Every other
/// provenance field is derived by the server; a supplied value is accepted only
/// when it equals the derived one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StageSubmitBody {
    kind: StageKind,
    config_id: String,
    input: StageInput,
    #[serde(default)]
    data_version: Option<Digest>,
    #[serde(default)]
    config_hash: Option<Digest>,
    #[serde(default)]
    model_version: Option<String>,
    #[serde(default)]
    image_digest: Option<Digest>,
    #[serde(default)]
    provenance: Option<StageProvenance>,
}

fn supplied<T: PartialEq>(value: Option<T>, expected: &T, field: &str) -> Result<(), ApiFailure> {
    if value.is_some_and(|value| &value != expected) {
        return Err(failure(
            ErrorCode::StageInvalid,
            format!("the supplied {field} does not match the one the server derived"),
        ));
    }
    Ok(())
}

fn resolve_data_version(
    body: &StageSubmitBody,
    kind: StageKind,
    provenance: Option<&StageProvenance>,
) -> Option<Digest> {
    let supplied = body
        .data_version
        .clone()
        .or_else(|| provenance.map(|value| value.data_version.clone()));
    match kind {
        StageKind::Model => None,
        StageKind::Strategy | StageKind::Portfolio => supplied,
    }
}

struct SubmissionIdentity {
    config: ConfigBundle,
    config_hash: Digest,
    config_model_version: String,
    image_digest: Digest,
}

fn parse_submission(
    headers: &HeaderMap,
    kind_path: &str,
    payload: Result<Json<StageSubmitBody>, JsonRejection>,
) -> Result<(ProfileId, StageKind, StageSubmitBody), ApiFailure> {
    let profile = request_profile(headers)?;
    let kind = parse_kind(kind_path)?;
    let Json(body) = payload.map_err(|_| {
        failure(
            ErrorCode::StageInvalid,
            "the body is not a stage submission",
        )
    })?;
    if body.kind != kind {
        return Err(failure(
            ErrorCode::StageInvalid,
            "the body kind does not match the path",
        ));
    }
    if !body.input.matches(kind) {
        return Err(failure(
            ErrorCode::StageInvalid,
            format!(
                "a {} stage cannot consume a {} input",
                kind.as_str(),
                body.input.label()
            ),
        ));
    }
    if !body.input.is_consistent() {
        return Err(failure(
            ErrorCode::StageInvalid,
            "the stage input is not canonical",
        ));
    }
    quantrule_runtime::client::validate_reference_id(&body.config_id)
        .map_err(|reason| failure(ErrorCode::ConfigInvalid, format!("the config id {reason}")))?;
    Ok((profile, kind, body))
}

async fn validate_config_identity(
    state: &EvidenceState,
    profile: &ProfileId,
    kind: StageKind,
    body: &StageSubmitBody,
    multi_model_strategy: bool,
) -> Result<SubmissionIdentity, ApiFailure> {
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let config = data
        .config_bundle(profile.clone(), body.config_id.clone())
        .await
        .map_err(data_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                format!("config {} is unknown", body.config_id),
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
    let Some(config_hash) = config.config_hash.clone() else {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            "a valid config carries no hash",
        ));
    };
    if matches!(kind, StageKind::Strategy | StageKind::Portfolio) {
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
        if schema.as_deref() == Some("quantrule.run/v5") {
            return Err(failure(
                ErrorCode::StageInvalid,
                "the strategy and portfolio stages support quantrule.run/v4; a v5 config is a coupled run",
            ));
        }
    }
    let config_model_version =
        model_version(config.files.get("run.json").map_or("", String::as_str));
    // A stage identity names the build that executed it. If the server has no
    // image digest, refuse the submission instead of recording a synthetic
    // identity that two different builds would share.
    let Some(image_digest) = state.version.image_digest.clone() else {
        return Err(failure(
            ErrorCode::Internal,
            "the server has no image digest; set QR_IMAGE_DIGEST to the image digest",
        ));
    };

    supplied(body.config_hash.clone(), &config_hash, "config_hash")?;
    if !multi_model_strategy {
        supplied(
            body.model_version.clone(),
            &config_model_version,
            "model_version",
        )?;
    }
    supplied(body.image_digest.clone(), &image_digest, "image_digest")?;
    if let Some(provenance) = &body.provenance {
        supplied(
            Some(provenance.config_hash.clone()),
            &config_hash,
            "config_hash",
        )?;
        if !multi_model_strategy {
            supplied(
                Some(provenance.model_version.clone()),
                &config_model_version,
                "model_version",
            )?;
        }
        supplied(
            Some(provenance.image_digest.clone()),
            &image_digest,
            "image_digest",
        )?;
    }
    Ok(SubmissionIdentity {
        config,
        config_hash,
        config_model_version,
        image_digest,
    })
}

async fn resolve_submission_data_version(
    state: &EvidenceState,
    stages: &dyn StageStore,
    profile: &ProfileId,
    body: &StageSubmitBody,
    config: &ConfigBundle,
    config_model_version: &str,
) -> Result<(Digest, Option<String>), ApiFailure> {
    let config_model_version = config_model_version.to_owned();
    let kind = body.kind;
    let multi_model_strategy = matches!(&body.input, StageInput::ModelArtifacts { .. });
    let supplied_data_version = resolve_data_version(body, kind, body.provenance.as_ref());
    let mut multi_model_version = None;
    let data_version = match kind {
        StageKind::Model => body.input.digest().clone(),
        StageKind::Strategy => {
            let artifact_ids = body.input.model_artifact_ids().ok_or_else(|| {
                failure(
                    ErrorCode::StageInvalid,
                    "a strategy stage needs a model artifact input",
                )
            })?;
            let mut upstreams = Vec::with_capacity(artifact_ids.len());
            for artifact_id in &artifact_ids {
                let upstream = stages
                    .find_by_artifact(profile.clone(), StageKind::Model, artifact_id.clone())
                    .await
                    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
                    .ok_or_else(|| {
                        failure(
                            ErrorCode::StageNotFound,
                            format!(
                                "no succeeded model stage publishes artifact {artifact_id} in this profile"
                            ),
                        )
                    })?;
                upstreams.push(upstream);
            }
            let first = upstreams
                .first()
                .ok_or_else(|| {
                    failure(
                        ErrorCode::StageInvalid,
                        "a strategy stage needs at least one model artifact",
                    )
                })?
                .provenance
                .data_version
                .clone();
            if upstreams
                .iter()
                .any(|upstream| upstream.provenance.data_version != first)
            {
                return Err(failure(
                    ErrorCode::StageInvalid,
                    "the selected model artifacts belong to different datasets",
                ));
            }
            if multi_model_strategy {
                let selection = parse_strategy_selection(&config.files)
                    .map_err(|message| failure(ErrorCode::StageInvalid, message))?
                    .ok_or_else(|| {
                        failure(
                            ErrorCode::StageInvalid,
                            "a multi-model strategy stage needs a quantrule.strategy/v12 selection",
                        )
                    })?;
                require_accepted_model_baselines(state, profile, &selection.baselines)
                    .await
                    .map_err(|message| failure(ErrorCode::StageInvalid, message))?;
                let upstream_versions: Vec<String> = upstreams
                    .iter()
                    .map(|upstream| upstream.provenance.model_version.clone())
                    .collect();
                let unique: std::collections::BTreeSet<&String> =
                    upstream_versions.iter().collect();
                if unique.len() != upstream_versions.len() {
                    return Err(failure(
                        ErrorCode::StageInvalid,
                        "the selected model artifacts repeat a model version",
                    ));
                }
                let selected: std::collections::BTreeSet<&String> =
                    selection.models.iter().collect();
                if unique != selected {
                    return Err(failure(
                        ErrorCode::StageInvalid,
                        "the selected model artifacts do not match the strategy models list",
                    ));
                }
                let mut versions = upstream_versions;
                versions.sort();
                let joined = versions.join(",");
                supplied(body.model_version.clone(), &joined, "model_version")?;
                if let Some(provenance) = &body.provenance {
                    supplied(
                        Some(provenance.model_version.clone()),
                        &joined,
                        "model_version",
                    )?;
                }
                multi_model_version = Some(joined);
            } else {
                let upstream = &upstreams[0];
                if config_model_version != upstream.provenance.model_version {
                    return Err(failure(
                        ErrorCode::StageInvalid,
                        "the strategy config model_version disagrees with the upstream model stage",
                    ));
                }
                if let Some(selection) = parse_strategy_selection(&config.files)
                    .map_err(|message| failure(ErrorCode::StageInvalid, message))?
                {
                    require_accepted_model_baselines(state, profile, &selection.baselines)
                        .await
                        .map_err(|message| failure(ErrorCode::StageInvalid, message))?;
                    if selection.models.len() != 1 || selection.models[0] != config_model_version {
                        return Err(failure(
                            ErrorCode::StageInvalid,
                            "the strategy models list does not match the upstream model stage",
                        ));
                    }
                }
            }
            if let Some(supplied) = &supplied_data_version
                && supplied != &first
            {
                return Err(failure(
                    ErrorCode::StageInvalid,
                    "the supplied data_version disagrees with the upstream model stage",
                ));
            }
            first
        }
        StageKind::Portfolio => {
            let artifact_id = body.input.decisions_artifact_id().cloned().ok_or_else(|| {
                failure(
                    ErrorCode::StageInvalid,
                    "a portfolio stage needs a decisions artifact input",
                )
            })?;
            let upstream = stages
                .find_by_artifact(profile.clone(), StageKind::Strategy, artifact_id.clone())
                .await
                .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
                .ok_or_else(|| {
                    failure(
                        ErrorCode::StageNotFound,
                        format!(
                            "no succeeded strategy stage publishes artifact {artifact_id} in this profile"
                        ),
                    )
                })?;
            if config_model_version != upstream.provenance.model_version {
                return Err(failure(
                    ErrorCode::StageInvalid,
                    "the portfolio config model_version disagrees with the upstream strategy stage",
                ));
            }
            if let Some(supplied) = &supplied_data_version
                && supplied != &upstream.provenance.data_version
            {
                return Err(failure(
                    ErrorCode::StageInvalid,
                    "the supplied data_version disagrees with the upstream strategy stage",
                ));
            }
            upstream.provenance.data_version
        }
    };
    Ok((data_version, multi_model_version))
}

pub(crate) async fn submit_stage(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(kind): Path<String>,
    payload: Result<Json<StageSubmitBody>, JsonRejection>,
) -> Result<(StatusCode, Json<StageSubmitResponse>), ApiFailure> {
    let (profile, kind, body) = parse_submission(&headers, &kind, payload)?;
    let multi_model_strategy = matches!(body.input, StageInput::ModelArtifacts { .. });
    let identity =
        validate_config_identity(&state, &profile, kind, &body, multi_model_strategy).await?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    let (data_version, multi_model_version) = resolve_submission_data_version(
        &state,
        stages.as_ref(),
        &profile,
        &body,
        &identity.config,
        &identity.config_model_version,
    )
    .await?;
    let model_version = multi_model_version.unwrap_or(identity.config_model_version);
    if kind == StageKind::Model {
        supplied(body.data_version.clone(), &data_version, "data_version")?;
        supplied(
            body.provenance
                .as_ref()
                .map(|value| value.data_version.clone()),
            &data_version,
            "data_version",
        )?;
    } else if let Some(provenance) = &body.provenance
        && provenance.data_version != data_version
    {
        return Err(failure(
            ErrorCode::StageInvalid,
            "the supplied data_version disagrees with the stage input",
        ));
    }
    validate_dataset(&state, profile.clone(), &data_version).await?;

    let provenance = StageProvenance {
        data_version,
        config_hash: identity.config_hash,
        model_version,
        image_digest: identity.image_digest,
    };
    let submitted_at =
        clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let run = NewStageRun::new(
        kind,
        body.config_id,
        body.input,
        provenance,
        profile.as_str().to_owned(),
        submitted_at,
    );
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let stage_run_id = run.stage_run_id.to_string();
    let reference_id = format!("stage:{stage_run_id}");
    let data_version = run.provenance.data_version.clone();
    // The dataset reference is registered before the stage row exists. A crash
    // between the two leaves a blocking reference, not an unprotected dataset;
    // the reconciler registers any row whose reference is missing.
    if let Err(error) = data
        .register_dataset_reference(
            profile.clone(),
            data_version.clone(),
            reference_id.clone(),
            DatasetReferenceKind::Stage,
        )
        .await
    {
        release_unowned_stage(
            stages.as_ref(),
            data.as_ref(),
            state.releases.as_ref().map(Arc::as_ref),
            &profile,
            &stage_run_id,
            &data_version,
        )
        .await;
        return Err(data_failure(error));
    }
    let outcome = match stages.create(profile.clone(), run).await {
        Ok(outcome) => outcome,
        Err(error) => {
            release_unowned_stage(
                stages.as_ref(),
                data.as_ref(),
                state.releases.as_ref().map(Arc::as_ref),
                &profile,
                &stage_run_id,
                &data_version,
            )
            .await;
            return Err(failure(ErrorCode::Internal, error.to_string()));
        }
    };
    let record = outcome.record().clone();

    // The stage row and its request intent committed together. A publish
    // failure leaves the intent pending for the reconciler, so a repeated
    // submission still finds the same stage record and never executes twice.
    let outbox = state
        .stage_outbox
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage outbox is configured"))?;
    let queue = state
        .queue
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::QueueUnavailable, "no stage queue is configured"))?;
    if let Err(error) = crate::stage::outbox::drain(
        outbox.as_ref(),
        queue.as_ref(),
        crate::stage::outbox::DRAIN_LIMIT,
    )
    .await
    {
        tracing::warn!(stage_run_id = %record.stage_run_id, %error, "the stage notification will be retried");
    }

    let response = StageSubmitResponse {
        stage_run_id: record.stage_run_id,
        state: record.state,
        created: outcome.created(),
    };
    let status = match outcome {
        StageCreateOutcome::Created(_) => StatusCode::ACCEPTED,
        StageCreateOutcome::Existing(_) => StatusCode::OK,
    };
    Ok((status, Json(response)))
}
