//! Stage submission, listing, detail, artifacts, cancellation, and cleanup.
//!
//! A stage run executes one engine outside the coupled run. The public surface
//! is profile-scoped and diagnostic: the record always projects `evidence:
//! false`, it has no canonical digest, and a stage id is never readable through
//! a run route. The route validates the referenced config and input through the
//! data service, derives the stage id from the stage contract, writes the row,
//! and publishes `stage.requested`.
//!
//! The submission carries only references. It never carries a candle, a
//! reading, a decision row, or a client path.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use quantrule_api::{
    DatasetReferenceKind, Digest, ErrorCode, ProfileId, StageArtifact, StageInput, StageKind,
    StageProvenance, StageRunDetail, StageRunDetailView, StageRunSummaryView, StageState,
    StageSubmitResponse,
};
use quantrule_runtime::client::DataClient;
use quantrule_runtime::clock;
use quantrule_runtime::queue::ROUTING_STAGE_CANCELLED;
use quantrule_service_api::NewStageRun;
use serde::Deserialize;

use crate::actions::stage_actions;
use crate::releases::ReferenceReleaseLog;
use crate::routes::runs::{
    artifact_body, artifact_content_type, check_artifact_name, model_version,
};
use crate::routes::{ApiFailure, data_failure, failure, request_profile};
use crate::runs::DatasetReferenceRelease;
use crate::stage::{
    StageCancelOutcome, StageCreateOutcome, StageDeleteOutcome, StageStore, retention,
};
use crate::state::EvidenceState;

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

/// The optional filters on a stage list.
#[derive(Debug, Deserialize)]
pub(crate) struct StageListQuery {
    kind: Option<String>,
    status: Option<String>,
    limit: Option<usize>,
}

fn parse_stage_id(id: &str) -> Result<String, ApiFailure> {
    Digest::parse(id)
        .map(|digest| digest.to_string())
        .map_err(|error| failure(ErrorCode::StageInvalid, error.to_string()))
}

fn parse_kind(value: &str) -> Result<StageKind, ApiFailure> {
    StageKind::parse(value).ok_or_else(|| {
        failure(
            ErrorCode::StageInvalid,
            format!("unknown stage kind {value}"),
        )
    })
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

async fn validate_dataset(
    state: &EvidenceState,
    profile: quantrule_api::ProfileId,
    data_version: &Digest,
) -> Result<(), ApiFailure> {
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    match data
        .dataset_object(profile, data_version.to_string())
        .await
        .map_err(data_failure)?
    {
        Some(_) => Ok(()),
        None => Err(failure(
            ErrorCode::DatasetNotFound,
            format!("dataset {data_version} is unknown"),
        )),
    }
}

/// Release a failed stage submission's dataset reference only when no stage
/// row owns it.
///
/// The stage store can commit the row and then fail its post-commit read. A
/// pre-row failure has no row and must release the reference; a committed row
/// must keep it. An unreadable store keeps the reference: a leak blocks an
/// erase, while deleting a live stage's reference loses its dataset input.
async fn release_unowned_stage(
    stages: &dyn StageStore,
    data: &dyn DataClient,
    releases: Option<&dyn ReferenceReleaseLog>,
    profile: &ProfileId,
    stage_run_id: &str,
    data_version: &Digest,
) {
    match stages.get(profile.clone(), stage_run_id.to_owned()).await {
        Ok(None) => {}
        Ok(Some(_)) => {
            tracing::warn!(
                stage_run_id,
                "the failed submission already owns a stage; keeping its dataset reference"
            );
            return;
        }
        Err(error) => {
            tracing::warn!(
                stage_run_id,
                %error,
                "the failed submission's stage could not be read; keeping its dataset reference"
            );
            return;
        }
    }
    let reference_id = format!("stage:{stage_run_id}");
    if let Some(releases) = releases {
        let release = DatasetReferenceRelease {
            profile: profile.clone(),
            data_version: data_version.clone(),
            reference_id: reference_id.clone(),
            kind: DatasetReferenceKind::Stage,
        };
        if let Err(error) = releases.record(release).await {
            tracing::warn!(
                stage_run_id,
                %error,
                "the failed stage submission's release was not recorded"
            );
        }
    }
    if let Err(error) = data
        .release_dataset_reference(profile.clone(), data_version.clone(), reference_id)
        .await
    {
        tracing::warn!(
            stage_run_id,
            %error,
            "the failed stage submission's dataset reference was not released"
        );
    }
}

/// The v12 strategy model selection parsed from a config bundle, when present.
struct StrategySelection {
    models: Vec<String>,
    baselines: Vec<(String, String)>,
}

fn parse_strategy_selection(
    files: &std::collections::BTreeMap<String, String>,
) -> Result<Option<StrategySelection>, ApiFailure> {
    let Some(run_text) = files.get("run.json") else {
        return Ok(None);
    };
    let Ok(run) = serde_json::from_str::<serde_json::Value>(run_text) else {
        return Ok(None);
    };
    let Some(strategy_name) = run.get("strategy").and_then(serde_json::Value::as_str) else {
        return Ok(None);
    };
    let strategy_text = files.get(strategy_name).ok_or_else(|| {
        failure(
            ErrorCode::StageInvalid,
            format!("the config bundle has no strategy file {strategy_name}"),
        )
    })?;
    let Ok(strategy) = serde_json::from_str::<serde_json::Value>(strategy_text) else {
        return Ok(None);
    };
    if strategy.get("schema").and_then(serde_json::Value::as_str) != Some("quantrule.strategy/v12")
    {
        return Ok(None);
    }
    let models = strategy
        .get("models")
        .and_then(serde_json::Value::as_array)
        .filter(|values| !values.is_empty())
        .ok_or_else(|| {
            failure(
                ErrorCode::StageInvalid,
                "a v12 strategy needs a non-empty models selection",
            )
        })?
        .iter()
        .map(|value| {
            value
                .as_str()
                .filter(|model| !model.trim().is_empty())
                .map(str::to_owned)
                .ok_or_else(|| {
                    failure(
                        ErrorCode::StageInvalid,
                        "a selected model identity is not a non-empty string",
                    )
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if models
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        != models.len()
    {
        return Err(failure(
            ErrorCode::StageInvalid,
            "the strategy repeats a selected model identity",
        ));
    }
    let baseline_map = strategy
        .get("model_baselines")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(|| {
            failure(
                ErrorCode::StageInvalid,
                "a v12 strategy needs a model_baselines map (model-baseline-missing)",
            )
        })?;
    let mut baselines = Vec::with_capacity(models.len());
    for model in &models {
        let Some(baseline) = baseline_map
            .get(model)
            .and_then(serde_json::Value::as_str)
            .filter(|baseline| !baseline.trim().is_empty())
        else {
            return Err(failure(
                ErrorCode::StageInvalid,
                format!("model-baseline-missing: {model} has no baseline reference"),
            ));
        };
        baselines.push((model.clone(), baseline.to_owned()));
    }
    Ok(Some(StrategySelection { models, baselines }))
}

async fn require_accepted_model_baselines(
    state: &EvidenceState,
    profile: &ProfileId,
    baselines: &[(String, String)],
) -> Result<(), ApiFailure> {
    let accepted: std::collections::BTreeMap<String, Option<String>> =
        super::research::store(state)?
            .baselines(profile.clone())
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
            .into_iter()
            .map(|record| (record.baseline_id, record.model_version))
            .collect();
    for (model, baseline) in baselines {
        let Some(owner) = accepted.get(baseline) else {
            return Err(failure(
                ErrorCode::StageInvalid,
                format!(
                    "model-baseline-unknown: {model} names baseline {baseline}, which is not an accepted baseline"
                ),
            ));
        };
        if owner.as_deref() != Some(model.as_str()) {
            return Err(failure(
                ErrorCode::StageInvalid,
                format!(
                    "model-baseline-mismatch: baseline {baseline} belongs to {}, not {model}",
                    owner.as_deref().unwrap_or("no model identity")
                ),
            ));
        }
    }
    Ok(())
}

pub(crate) async fn submit_stage(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(kind): Path<String>,
    payload: Result<Json<StageSubmitBody>, JsonRejection>,
) -> Result<(StatusCode, Json<StageSubmitResponse>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = parse_kind(&kind)?;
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
    let multi_model_strategy = matches!(body.input, StageInput::ModelArtifacts { .. });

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

    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    let supplied_data_version = resolve_data_version(&body, kind, body.provenance.as_ref());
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
                let selection = parse_strategy_selection(&config.files)?.ok_or_else(|| {
                    failure(
                        ErrorCode::StageInvalid,
                        "a multi-model strategy stage needs a quantrule.strategy/v12 selection",
                    )
                })?;
                require_accepted_model_baselines(&state, &profile, &selection.baselines).await?;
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
                if let Some(selection) = parse_strategy_selection(&config.files)?
                    && !selection.models.contains(&config_model_version)
                {
                    return Err(failure(
                        ErrorCode::StageInvalid,
                        "the strategy models list does not contain the upstream model stage",
                    ));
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
    let model_version = multi_model_version.unwrap_or(config_model_version);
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
        config_hash,
        model_version,
        image_digest,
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

pub(crate) async fn list_stages(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    query: Result<Query<StageListQuery>, QueryRejection>,
) -> Result<Json<Vec<StageRunSummaryView>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::StageInvalid, "the query is not a stage filter"))?;
    let kind = query.kind.as_deref().map(parse_kind).transpose()?;
    let status = query
        .status
        .as_deref()
        .map(|value| {
            StageState::parse(value).ok_or_else(|| {
                failure(
                    ErrorCode::StageInvalid,
                    format!("unknown stage status {value}"),
                )
            })
        })
        .transpose()?;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    let summaries = stages
        .list(profile, kind, status, limit)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(
        summaries
            .into_iter()
            .map(|summary| StageRunSummaryView {
                allowed_actions: stage_actions(summary.state, summary.artifact_id.is_some()),
                stage: summary,
            })
            .collect(),
    ))
}

pub(crate) async fn get_stage(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<StageRunDetailView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    match stages.get(profile, id.clone()).await {
        Ok(Some(record)) => Ok(Json(stage_detail_view(record.detail()))),
        Ok(None) => Err(failure(
            ErrorCode::StageNotFound,
            format!("stage {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

/// Build the detail view with the actions its state allows.
fn stage_detail_view(detail: StageRunDetail) -> StageRunDetailView {
    let allowed_actions = stage_actions(detail.state, detail.artifact.is_some());
    StageRunDetailView {
        stage: detail,
        allowed_actions,
    }
}

pub(crate) async fn get_stage_artifacts(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<StageArtifact>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    match stages.get(profile, id.clone()).await {
        Ok(Some(record)) => record.artifact.map(Json).ok_or_else(|| {
            failure(
                ErrorCode::StageConflict,
                format!("stage {id} has not produced an artifact"),
            )
        }),
        Ok(None) => Err(failure(
            ErrorCode::StageNotFound,
            format!("stage {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

pub(crate) async fn get_stage_artifact(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path((id, name)): Path<(String, String)>,
) -> Result<impl IntoResponse, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    check_artifact_name(&name).map_err(|message| failure(ErrorCode::StageInvalid, message))?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    let record = match stages.get(profile, id.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::StageNotFound,
                format!("stage {id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    let artifact = record.artifact.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::StageConflict,
            format!("stage {id} has not produced an artifact"),
        )
    })?;
    let file = artifact
        .files
        .iter()
        .find(|file| file.name == name)
        .ok_or_else(|| {
            failure(
                ErrorCode::StageNotFound,
                format!("stage {id} has no artifact {name}"),
            )
        })?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let staged =
        crate::evidence::staged::stage_stage_blob(objects, &file.sha256, &file.name, file.bytes)
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let etag = format!("\"{}\"", file.sha256);
    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                artifact_content_type(&name).to_owned(),
            ),
            (header::ETAG, etag),
        ],
        artifact_body(staged),
    ))
}

pub(crate) async fn cancel_stage(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<StageRunDetailView>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    match stages.cancel(profile, id.clone()).await {
        Ok(StageCancelOutcome::Cancelled(record)) => {
            // The stage row is authoritative; the message is an observation for
            // the worker's queue. A publish failure must not undo the cancel.
            if let Some(queue) = state.queue.as_ref() {
                let payload = serde_json::to_vec(&serde_json::json!({
                    "stage_run_id": record.stage_run_id.to_string(),
                }))
                .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
                if let Err(error) = queue.publish(ROUTING_STAGE_CANCELLED, payload).await {
                    tracing::warn!(stage_run_id = %record.stage_run_id, %error, "stage cancel message was not published");
                }
            }
            Ok((
                StatusCode::ACCEPTED,
                Json(stage_detail_view(record.detail())),
            ))
        }
        Ok(StageCancelOutcome::Conflict(record)) => Err(failure(
            ErrorCode::StageConflict,
            format!(
                "stage {} is already {}",
                record.stage_run_id,
                record.state.as_str()
            ),
        )),
        Ok(StageCancelOutcome::Missing) => Err(failure(
            ErrorCode::StageNotFound,
            format!("stage {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

pub(crate) async fn delete_stage(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    let stages: &Arc<dyn StageStore> = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    // The record path holds the same gate while it verifies blobs and marks the
    // row succeeded; the delete waits, then sees whether the row still exists.
    let _guard = state
        .stage_gate
        .lock()
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let deletion = match stages
        .delete(profile, id.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    {
        StageDeleteOutcome::Deleted(deletion) => deletion,
        StageDeleteOutcome::Missing => {
            return Err(failure(
                ErrorCode::StageNotFound,
                format!("stage {id} is unknown"),
            ));
        }
        StageDeleteOutcome::Protected => {
            return Err(failure(
                ErrorCode::HistoryProtected,
                format!("stage {id} is cited by a run or signal"),
            ));
        }
    };
    if let Some(objects) = state.objects.as_ref()
        && let Err(error) = retention::remove_deleted(
            stages.as_ref(),
            objects.as_ref(),
            state.releases.as_deref(),
            state.data.as_deref(),
            &deletion,
        )
        .await
    {
        tracing::warn!(stage_run_id = %deletion.stage_run_id, %error, "stage objects were not fully deleted");
    }
    // A cancelled publish is best effort: the row is gone, so a pending worker
    // delivery finds nothing and stops.
    if let Some(queue) = state.queue.as_ref() {
        let payload = serde_json::json!({
            "stage_run_id": deletion.stage_run_id.to_string(),
        });
        if let Ok(payload) = serde_json::to_vec(&payload)
            && let Err(error) = queue.publish(ROUTING_STAGE_CANCELLED, payload).await
        {
            tracing::warn!(stage_run_id = %deletion.stage_run_id, %error, "stage cleanup message was not published");
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
