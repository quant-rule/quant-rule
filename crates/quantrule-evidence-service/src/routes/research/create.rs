//! Research create, list, show, and submit.

use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Json, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{
    CreateImprovementRequest, DatasetReferenceKind, Digest, EraseReceipt, ErrorCode,
    ImprovementRunDetailView, ImprovementRunState, ImprovementRunSummaryView, ProfileId,
    SubmitRunRequest,
};
use quantrule_runtime::client::DataClient;
use serde::Deserialize;

use super::{
    date_of, detail_view, ensure_partition_window, load, manifest, model_artifact_id, next_id, now,
    parse_state, parse_tier, refresh_digest, require_coupled, store, store_failure, summary_view,
    validation_failure,
};
use crate::research::{ImprovementStore, ResearchArchiveOutcome, ResearchEraseOutcome};
use crate::routes::runs::{submit_validated_pipeline, validated_config};
use crate::routes::{ApiFailure, data_failure, failure, request_profile};
use crate::runs::DatasetReferenceRelease;
use crate::state::EvidenceState;

/// The optional filters on a research list.
#[derive(Debug, Deserialize)]
pub(crate) struct ResearchListQuery {
    tier: Option<String>,
    state: Option<String>,
    limit: Option<usize>,
    include_archived: Option<bool>,
}

/// Create one v3 pre-registration.
pub(crate) async fn create(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    payload: Result<Json<CreateImprovementRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ImprovementRunDetailView>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the body is not an improvement-run request",
        )
    })?;
    let store = store(&state)?;
    let created_utc = now()?;
    let date = date_of(&created_utc);

    let submit = SubmitRunRequest {
        data_version: request.data_version.clone(),
        config_id: request.config_id.clone(),
        model_artifact_id: None,
    };
    let config = validated_config(&state, &profile, &submit)
        .await
        .map_err(validation_failure)?;
    require_coupled(&config).map_err(|message| failure(ErrorCode::ResearchInvalid, message))?;
    ensure_partition_window(
        &state,
        &profile,
        &config,
        request.partition,
        &request.data_version,
    )
    .await?;

    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let placeholder_id = format!("{}-{date}-01", request.tier.id_prefix());
    let template = manifest(&request, placeholder_id, created_utc.clone());
    template
        .validate()
        .map_err(|error| failure(ErrorCode::ResearchInvalid, error.to_string()))?;
    for _ in 0..8 {
        // A duplicate determinism rerun or an invalid manifest must be refused
        // before the daily sequence is consumed, so retries cannot exhaust the
        // day's ids without creating a record.
        if let Some(existing) = store
            .find_rerun(profile.clone(), template.clone())
            .await
            .map_err(store_failure)?
        {
            return Ok((StatusCode::OK, Json(detail_view(existing))));
        }
        let improvement_id = next_id(store.as_ref(), &profile, request.tier, &date).await?;
        let manifest = manifest(&request, improvement_id.clone(), created_utc.clone());
        manifest
            .validate()
            .map_err(|error| failure(ErrorCode::ResearchInvalid, error.to_string()))?;
        let reference_id = format!("research:{improvement_id}");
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
            DatasetReferenceKind::Research,
        )
        .await
        .map_err(data_failure)?;
        match store
            .create(profile.clone(), manifest, created_utc.clone())
            .await
        {
            Ok(outcome) => {
                let status = if outcome.created() {
                    StatusCode::CREATED
                } else {
                    StatusCode::OK
                };
                // A concurrent create can win the gated rerun lookup after this
                // request registered its own `research:<new_id>` reference. The
                // record that won owns a different reference, so this attempt's
                // reference is an orphan and must be released.
                if !outcome.created() && outcome.record().improvement_id != improvement_id {
                    release_unowned_reference(
                        &state,
                        store.as_ref(),
                        data.as_ref(),
                        &profile,
                        &improvement_id,
                        &request.data_version,
                        reference_id.clone(),
                    )
                    .await;
                }
                return Ok((status, Json(detail_view(outcome.record().clone()))));
            }
            Err(error) => {
                release_unowned_reference(
                    &state,
                    store.as_ref(),
                    data.as_ref(),
                    &profile,
                    &improvement_id,
                    &request.data_version,
                    reference_id,
                )
                .await;
                if error.is_id_conflict() {
                    continue;
                }
                return Err(store_failure(error));
            }
        }
    }
    Err(failure(
        ErrorCode::ResearchConflict,
        "the improvement-id sequence could not be allocated",
    ))
}

/// List research runs, newest first.
pub(crate) async fn list(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    query: Result<Query<ResearchListQuery>, QueryRejection>,
) -> Result<Json<Vec<ImprovementRunSummaryView>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the query is not an improvement-run filter",
        )
    })?;
    let tier = query.tier.as_deref().map(parse_tier).transpose()?;
    let state_filter = query.state.as_deref().map(parse_state).transpose()?;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let store = store(&state)?;
    let rows = if query.include_archived.unwrap_or(false) {
        store.list_including_archived(profile, 1_000).await
    } else {
        store.list(profile, 1_000).await
    }
    .map_err(store_failure)?;
    let rows = rows
        .into_iter()
        .filter(|row| tier.is_none_or(|wanted| wanted == row.tier))
        .filter(|row| state_filter.is_none_or(|wanted| wanted == row.state))
        .take(limit)
        .map(summary_view)
        .collect();
    Ok(Json(rows))
}

/// Read one research run and lazily link its successful digest.
pub(crate) async fn show(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ImprovementRunDetailView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let store = store(&state)?;
    let detail = load(store.as_ref(), &profile, &id).await?;
    let detail = refresh_digest(&state, store.as_ref(), &profile, detail).await?;
    Ok(Json(detail_view(detail)))
}

/// Submit the coupled pipeline run for a created research record.
pub(crate) async fn submit(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<ImprovementRunDetailView>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let store = store(&state)?;
    let detail = load(store.as_ref(), &profile, &id).await?;
    if detail.state != ImprovementRunState::Created {
        return Err(failure(
            ErrorCode::ResearchConflict,
            format!(
                "improvement run {} is {} and cannot be submitted again",
                detail.improvement_id,
                detail.state.as_str()
            ),
        ));
    }
    let mut request = SubmitRunRequest {
        data_version: detail.manifest.data_version.clone(),
        config_id: detail.manifest.config_id.clone(),
        model_artifact_id: None,
    };
    let config = validated_config(&state, &profile, &request)
        .await
        .map_err(validation_failure)?;
    request.model_artifact_id = model_artifact_id(&config);
    require_coupled(&config).map_err(|message| failure(ErrorCode::ResearchInvalid, message))?;
    ensure_partition_window(
        &state,
        &profile,
        &config,
        detail.manifest.partition,
        &detail.manifest.data_version,
    )
    .await?;
    let (response, record) = submit_validated_pipeline(&state, &profile, request, config)
        .await
        .map_err(validation_failure)?;
    let detail = store
        .link_run(
            profile.clone(),
            detail.improvement_id.clone(),
            response.run_id,
            now()?,
        )
        .await
        .map_err(store_failure)?;
    let detail = if record.status == quantrule_api::RunState::Succeeded {
        if let Some(digest) = record.digest {
            match store
                .link_digest(profile.clone(), detail.improvement_id.clone(), digest)
                .await
            {
                Ok(updated) => updated,
                Err(error) if error.to_string().contains("already") => {
                    load(store.as_ref(), &profile, &detail.improvement_id).await?
                }
                Err(error) => return Err(store_failure(error)),
            }
        } else {
            detail
        }
    } else {
        detail
    };
    Ok((StatusCode::ACCEPTED, Json(detail_view(detail))))
}

/// The typed confirmation required by a research erase.
#[derive(Debug, Deserialize)]
pub(crate) struct EraseResearchQuery {
    confirm: Option<String>,
}

pub(crate) async fn archive(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ImprovementRunSummaryView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let store = store(&state)?;
    let archived_at = now()?;
    let _gate = state.history_gate.lock().await.map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the history gate failed: {error}"),
        )
    })?;
    match store
        .archive(profile, id, archived_at)
        .await
        .map_err(store_failure)?
    {
        ResearchArchiveOutcome::Archived(summary) => Ok(Json(summary_view(summary))),
        ResearchArchiveOutcome::Missing => Err(failure(
            ErrorCode::ResearchNotFound,
            "the research record is unknown",
        )),
        ResearchArchiveOutcome::AlreadyArchived => Err(failure(
            ErrorCode::HistoryState,
            "the research record is already archived",
        )),
    }
}

pub(crate) async fn erase(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    query: Result<Query<EraseResearchQuery>, QueryRejection>,
) -> Result<Json<EraseReceipt>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let store = store(&state)?;
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the query is not an erase confirmation",
        )
    })?;
    if query.confirm.as_deref() != Some(id.as_str()) {
        return Err(failure(
            ErrorCode::HistoryState,
            "erase requires --confirm with the exact research id",
        ));
    }
    let _gate = state.history_gate.lock().await.map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the history gate failed: {error}"),
        )
    })?;
    match store
        .erase(profile.clone(), id.clone())
        .await
        .map_err(store_failure)?
    {
        ResearchEraseOutcome::Erased(receipt) => {
            let reference_id = format!("research:{}", receipt.improvement_id);
            if let Some(releases) = state.releases.as_ref() {
                let release = DatasetReferenceRelease {
                    profile: profile.clone(),
                    data_version: receipt.data_version.clone(),
                    reference_id: reference_id.clone(),
                    kind: DatasetReferenceKind::Research,
                };
                if let Err(error) = releases.record(release).await {
                    tracing::warn!(%error, "the erased research record's release was not recorded");
                }
                if let Err(error) =
                    crate::reconcile::release_all(releases.as_ref(), data.as_ref()).await
                {
                    tracing::warn!(
                        improvement_id = %receipt.improvement_id,
                        %error,
                        "the erased research record's dataset reference will be retried"
                    );
                }
            } else if let Err(error) = data
                .release_dataset_reference(profile, receipt.data_version, reference_id)
                .await
            {
                tracing::warn!(
                    improvement_id = %receipt.improvement_id,
                    %error,
                    "erased research record left its dataset reference behind"
                );
            }
            Ok(Json(EraseReceipt {
                record_id: id,
                bytes: 0,
            }))
        }
        ResearchEraseOutcome::Missing => Err(failure(
            ErrorCode::ResearchNotFound,
            "the research record is unknown",
        )),
        ResearchEraseOutcome::NotArchived => Err(failure(
            ErrorCode::HistoryState,
            "archive the research record before erasing it",
        )),
        ResearchEraseOutcome::Protected => Err(failure(
            ErrorCode::HistoryProtected,
            "a decided research record is evidence and cannot be erased",
        )),
    }
}

/// Release the reference registered by a failed create unless a record owns it.
///
/// The id is allocated before the record exists, so a create error can report a
/// concurrent create or an archived record with the same id rather than this
/// attempt. A record that names the same dataset owns the reference and must
/// keep it. A record that names another dataset, or no record at all, leaves
/// the reference with this attempt, so it is released. When the record cannot
/// be read, the reference is kept: a leaked reference blocks a dataset erase,
/// while deleting a live one loses the record's input.
async fn release_unowned_reference(
    state: &EvidenceState,
    store: &dyn ImprovementStore,
    data: &dyn DataClient,
    profile: &ProfileId,
    improvement_id: &str,
    data_version: &Digest,
    reference_id: String,
) {
    match store.get(profile.clone(), improvement_id.to_owned()).await {
        Ok(Some(existing)) if existing.manifest.data_version == *data_version => {}
        Ok(_) => {
            release_failed_reference(
                state,
                data,
                profile.clone(),
                data_version.clone(),
                reference_id,
            )
            .await;
        }
        Err(error) => {
            tracing::warn!(
                %error,
                improvement_id,
                "the failed create's record could not be read; keeping its dataset reference"
            );
        }
    }
}

/// Release a reference a failed create registered.
///
/// The tombstone is written before the data-service call, so a failed or
/// interrupted release is retried by the reconciler instead of leaving a
/// reference that blocks the dataset forever. The tombstone is evidence-owned;
/// the release itself is a separate call with no cross-database transaction.
async fn release_failed_reference(
    state: &EvidenceState,
    data: &dyn DataClient,
    profile: ProfileId,
    data_version: Digest,
    reference_id: String,
) {
    if let Some(releases) = state.releases.as_ref()
        && let Err(error) = releases
            .record(DatasetReferenceRelease {
                profile: profile.clone(),
                data_version: data_version.clone(),
                reference_id: reference_id.clone(),
                kind: DatasetReferenceKind::Research,
            })
            .await
    {
        tracing::warn!(%error, "the failed create's release was not recorded");
    }
    if let Err(error) = data
        .release_dataset_reference(profile, data_version, reference_id)
        .await
    {
        tracing::warn!(%error, "a failed research create left its dataset reference for retry");
    }
}
