//! The run list, create, detail, window selection, and series routes.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{
    CreateSimulationRequest, Digest, ErrorCode, SimulationDecisionKind, SimulationDecisionView,
    SimulationDetailView, SimulationEraseResponse, SimulationId, SimulationSummaryView,
};
use quantrule_runtime::clock;
use serde::{Deserialize, Serialize};

use crate::actions::simulation_actions;
use crate::bundle::{self, LoadedBundle};
use crate::criteria::Criteria;
use crate::records::{
    DecisionKind, DecisionRecord, NewSimulation, RunRecord, SimulationSummary, WindowView,
    parse_status, status_text,
};
use crate::research::{self, SeriesOptions, SeriesView};
use crate::routes::{
    ApiFailure, bundle_failure, failure, load_run, objects, request_profile, research_failure,
    store, store_failure,
};
use crate::state::SimulationState;
use crate::store::{ArchiveOutcome, EraseOutcome};

/// The optional filters on a run list.
#[derive(Debug, Deserialize)]
pub(crate) struct RunListQuery {
    status: Option<String>,
    limit: Option<usize>,
    include_archived: Option<bool>,
}

/// The small ack a create returns.
#[derive(Debug, Serialize)]
pub(crate) struct Ack {
    sim_id: String,
}

pub(crate) async fn list_runs(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    query: Result<Query<RunListQuery>, QueryRejection>,
) -> Result<Json<Vec<SimulationSummaryView>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::SimulationMarkInvalid,
            "the run query is malformed",
        )
    })?;
    let status = query
        .status
        .as_deref()
        .map(|value| {
            parse_status(value).ok_or_else(|| {
                failure(
                    ErrorCode::SimulationMarkInvalid,
                    format!("the status {value:?} is unknown"),
                )
            })
        })
        .transpose()?;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let runs = if query.include_archived.unwrap_or(false) {
        store(&state)?
            .list_including_archived(profile, status, limit)
            .await
    } else {
        store(&state)?.list(profile, status, limit).await
    }
    .map_err(store_failure)?;
    Ok(Json(runs.into_iter().map(summary_view).collect()))
}

/// The typed confirmation required by a simulation erase.
#[derive(Debug, Deserialize)]
pub(crate) struct EraseQuery {
    confirm: Option<String>,
}

pub(crate) async fn archive_run(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path(sim_id): Path<String>,
) -> Result<Json<SimulationSummaryView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let archived_at =
        clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    match store(&state)?
        .archive(profile, sim_id, archived_at)
        .await
        .map_err(store_failure)?
    {
        ArchiveOutcome::Archived(summary) => Ok(Json(summary_view(summary))),
        ArchiveOutcome::NotFound => Err(failure(
            ErrorCode::SimulationNotFound,
            "the simulation run is unknown",
        )),
        ArchiveOutcome::AlreadyArchived => Err(failure(
            ErrorCode::HistoryState,
            "the simulation run is already archived",
        )),
    }
}

pub(crate) async fn erase_run(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path(sim_id): Path<String>,
    query: Result<Query<EraseQuery>, QueryRejection>,
) -> Result<Json<SimulationEraseResponse>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::SimulationMarkInvalid,
            "the query is not a simulation erase confirmation",
        )
    })?;
    if query.confirm.as_deref() != Some(sim_id.as_str()) {
        return Err(failure(
            ErrorCode::HistoryState,
            "erase requires --confirm with the exact simulation id",
        ));
    }
    match store(&state)?
        .erase(profile.clone(), sim_id.clone())
        .await
        .map_err(store_failure)?
    {
        EraseOutcome::Erased(receipt) => {
            // The erase transaction wrote a durable tombstone naming both mark
            // mirrors. A deterministic sim_id can be re-created before this
            // cleanup runs, and the live run owns the mirrors again: recheck
            // ownership before deleting, exactly like the retention sweep, and
            // complete the event without touching the re-created run's files.
            let recreated = store(&state)?
                .get(profile, receipt.sim_id.clone())
                .await
                .map_err(store_failure)?
                .is_some();
            if let Some(objects) = state.objects.as_ref() {
                if recreated {
                    tracing::debug!(
                        sim_id = %receipt.sim_id,
                        "erased simulation was re-created; keeping its mark mirrors"
                    );
                } else {
                    let mut failed = false;
                    for key in &receipt.object_keys {
                        if let Err(error) = objects.delete(key).await {
                            tracing::warn!(
                                %error,
                                sim_id = %receipt.sim_id,
                                %key,
                                "erased simulation left a mark mirror; the sweep will retry"
                            );
                            failed = true;
                        }
                    }
                    if failed {
                        return Err(failure(
                            ErrorCode::ServiceUnavailable,
                            "the erased simulation's mark mirrors could not be deleted; the sweep will retry",
                        ));
                    }
                }
                store(&state)?
                    .complete_erase_objects(receipt.event_id)
                    .await
                    .map_err(store_failure)?;
            }
            Ok(Json(SimulationEraseResponse {
                sim_id: SimulationId(receipt.sim_id),
            }))
        }
        EraseOutcome::NotFound => Err(failure(
            ErrorCode::SimulationNotFound,
            "the simulation run is unknown",
        )),
        EraseOutcome::NotArchived => Err(failure(
            ErrorCode::HistoryState,
            "archive the simulation run before erasing it",
        )),
        EraseOutcome::Protected(status) => Err(failure(
            ErrorCode::HistoryProtected,
            format!(
                "a {} simulation run is protected and cannot be erased",
                status_text(status)
            ),
        )),
    }
}

pub(crate) async fn create_run(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    payload: Result<Json<CreateSimulationRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<Ack>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(mut request) = payload.map_err(|_| {
        failure(
            ErrorCode::SimulationMarkInvalid,
            "the body is not a simulation run",
        )
    })?;
    if request.premise.trim().is_empty() {
        return Err(failure(
            ErrorCode::SimulationMarkInvalid,
            "the premise must not be empty",
        ));
    }
    if request.criteria.trim().is_empty() {
        return Err(failure(
            ErrorCode::SimulationMarkInvalid,
            "the criteria must not be empty",
        ));
    }
    if request.seed > i64::MAX as u64 {
        return Err(failure(
            ErrorCode::SimulationMarkInvalid,
            "the seed does not fit a signed 64-bit integer",
        ));
    }
    request.premise = request.premise.trim().to_owned();
    request.criteria = request.criteria.trim().to_owned();
    // The shell's create form names the premise, bundle, seed, and criteria;
    // the browser adds the context inputs. An absent value is recorded as
    // unspecified rather than refused, so both clients reach one use case.
    request.inputs = if request.inputs.trim().is_empty() {
        "unspecified".to_owned()
    } else {
        request.inputs.trim().to_owned()
    };
    let criteria = Criteria::parse(&request.criteria)
        .map_err(|error| failure(ErrorCode::SimulationMarkInvalid, error.to_string()))?;
    let objects = objects(&state)?;
    let loaded = bundle::load(objects, &request.bundle)
        .await
        .map_err(bundle_failure)?;
    crate::criteria::ensure_entry_identity(&loaded)
        .map_err(|error| failure(ErrorCode::SimulationMarkInvalid, error.to_string()))?;
    crate::criteria::ensure_partition_coverage(&loaded)
        .map_err(|error| failure(ErrorCode::SimulationMarkInvalid, error.to_string()))?;
    let window_spec = criteria
        .window_spec(&loaded, request.seed)
        .map_err(|error| failure(ErrorCode::SimulationMarkInvalid, error.to_string()))?;
    let oracle_spec = criteria
        .oracle_spec()
        .map_err(|error| failure(ErrorCode::SimulationMarkInvalid, error.to_string()))?;
    let (panel_code, _) = criteria
        .panel()
        .map_err(|error| failure(ErrorCode::SimulationMarkInvalid, error.to_string()))?;
    let sim_id = simulation_id(&profile, &request);
    let check_config = criteria
        .check_config(&sim_id, &window_spec)
        .map_err(|error| failure(ErrorCode::SimulationMarkInvalid, error.to_string()))?;
    let inputs_digest = inputs_digest(
        &request,
        &window_spec,
        &oracle_spec,
        &check_config,
        panel_code,
    )?;

    let run = NewSimulation {
        sim_id: sim_id.clone(),
        premise: request.premise.clone(),
        bundle: request.bundle,
        inputs: request.inputs.clone(),
        inputs_digest,
        seed: request.seed,
        criteria: request.criteria,
        data_version: loaded.data_version.clone(),
        model_version: loaded.model_version.clone(),
        registry_version: loaded.registry_version.clone(),
        partition: crate::criteria::SIMULATION_PARTITION.to_owned(),
        window_spec,
        oracle_spec,
        check_config,
        created_at: clock::now_utc()
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    };
    store(&state)?
        .create(profile, run)
        .await
        .map_err(store_failure)?;
    Ok((StatusCode::CREATED, Json(Ack { sim_id })))
}

pub(crate) async fn get_run(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path(sim_id): Path<String>,
) -> Result<Json<SimulationDetailView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let run = load_run(&state, &profile, &sim_id).await?;
    let timeframe = match run.selection.as_ref() {
        Some(selection) => Some(selection.timeframe_secs),
        None => match objects(&state) {
            Ok(objects) => load_bundle(objects, &run)
                .await
                .ok()
                .map(|loaded| loaded.bundle.timeframe_secs),
            Err(_) => None,
        },
    };
    Ok(Json(detail_view(&run, timeframe)))
}

pub(crate) async fn select_windows(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path(sim_id): Path<String>,
) -> Result<Json<Vec<WindowView>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let run = load_run(&state, &profile, &sim_id).await?;
    if let Some(selection) = &run.selection {
        return Ok(Json(window_views(selection)));
    }
    let objects = objects(&state)?;
    let loaded = bundle::load(objects, &run.bundle)
        .await
        .map_err(bundle_failure)?;
    let selection = research::selection_for(&run, &loaded).map_err(research_failure)?;
    let saved = store(&state)?
        .save_windows(profile, sim_id, selection)
        .await
        .map_err(store_failure)?;
    let selection = saved.selection.ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            "the stored selection vanished after the write",
        )
    })?;
    Ok(Json(window_views(&selection)))
}

/// The optional display window on one series read.
#[derive(Debug, Deserialize)]
pub(crate) struct SeriesQuery {
    candles: Option<usize>,
    context_bars: Option<usize>,
}

pub(crate) async fn get_series(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path((sim_id, chart)): Path<(String, String)>,
    query: Result<Query<SeriesQuery>, QueryRejection>,
) -> Result<Json<SeriesView>, ApiFailure> {
    let chart = chart.parse::<u64>().map_err(|_| {
        failure(
            ErrorCode::SimulationNotFound,
            "the chart index is not a number",
        )
    })?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::SimulationMarkInvalid,
            "the series query is malformed",
        )
    })?;
    let profile = request_profile(&headers)?;
    let run = load_run(&state, &profile, &sim_id).await?;
    let criteria = recorded_criteria(&run)?;
    let objects = objects(&state)?;
    let loaded = load_bundle(objects, &run).await?;
    let series = research::series(
        &run,
        &loaded,
        &criteria,
        chart,
        SeriesOptions {
            candles: query.candles,
            context_bars: query.context_bars.unwrap_or(250),
        },
    )
    .map_err(research_failure)?;
    Ok(Json(series))
}

/// The recorded criteria, which must decode because the create path wrote it.
pub(crate) fn recorded_criteria(run: &RunRecord) -> Result<Criteria, ApiFailure> {
    Criteria::parse(&run.criteria).map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the stored criteria do not decode: {error}"),
        )
    })
}

/// Load the bundle a run recorded.
pub(crate) async fn load_bundle(
    objects: &Arc<dyn quantrule_runtime::adapters::ObjectStore>,
    run: &RunRecord,
) -> Result<LoadedBundle, ApiFailure> {
    bundle::load(objects, &run.bundle)
        .await
        .map_err(bundle_failure)
}

/// Build the summary view with the actions its state allows.
fn summary_view(summary: SimulationSummary) -> SimulationSummaryView {
    let has_selection =
        summary.windows > 0 || summary.status != quantrule_api::SimulationStatus::Draft;
    let has_marks = summary.marks > 0;
    let allowed_actions = simulation_actions(summary.status, has_selection, has_marks);
    SimulationSummaryView {
        simulation: summary,
        allowed_actions,
    }
}

/// Map one recorded decision onto the shared API view.
fn decision_view(decision: DecisionRecord) -> SimulationDecisionView {
    SimulationDecisionView {
        decision: match decision.decision {
            DecisionKind::Test => SimulationDecisionKind::Test,
            DecisionKind::Refine => SimulationDecisionKind::Refine,
            DecisionKind::Stop => SimulationDecisionKind::Stop,
        },
        note: decision.note,
        decided_at_utc: decision.decided_at_utc,
    }
}

/// Build the detail view with the actions its state allows.
fn detail_view(run: &RunRecord, timeframe_secs: Option<u64>) -> SimulationDetailView {
    let detail = run.detail();
    let has_selection = run.selection.is_some();
    let has_marks = run.human_marks > 0;
    let allowed_actions = simulation_actions(detail.status, has_selection, has_marks);
    SimulationDetailView {
        sim_id: SimulationId(detail.sim_id),
        premise: detail.premise,
        status: detail.status,
        bundle: detail.bundle,
        inputs: detail.inputs,
        inputs_digest: detail.inputs_digest,
        seed: detail.seed,
        criteria: detail.criteria,
        data_version: detail.data_version,
        model_version: detail.model_version,
        registry_version: detail.registry_version,
        partition: detail.partition,
        timeframe_secs,
        counts: quantrule_api::SimulationCounts {
            windows: detail.counts.windows,
            marked_windows: detail.counts.marked_windows,
            human_marks: detail.counts.human_marks,
            oracle_marks: detail.counts.oracle_marks,
        },
        decision: detail.decision.map(decision_view),
        created_at: detail.created_at,
        allowed_actions,
    }
}

fn window_views(selection: &quantrule_simulation::Selection) -> Vec<WindowView> {
    selection
        .windows
        .iter()
        .enumerate()
        .map(|(index, window)| WindowView {
            index: u64::try_from(index).unwrap_or(u64::MAX),
            start: window.start_index,
            end: window.end_index,
            timeframe_secs: selection.timeframe_secs,
        })
        .collect()
}

fn simulation_id(profile: &quantrule_api::ProfileId, request: &CreateSimulationRequest) -> String {
    let identity = serde_json::json!({
        "schema": "quantrule.simulation-run/v1",
        "profile": profile.as_str(),
        "premise": request.premise.as_str(),
        "bundle": request.bundle.to_string(),
        "inputs": request.inputs.as_str(),
        "seed": request.seed,
        "criteria": request.criteria.as_str(),
    });
    let digest = Digest::sha256(identity.to_string().as_bytes());
    format!("sim_{}", &digest.as_hex()[..24])
}

fn inputs_digest(
    request: &CreateSimulationRequest,
    window_spec: &quantrule_simulation::WindowSpec,
    oracle_spec: &quantrule_simulation::OracleSpec,
    check_config: &quantrule_simulation::CheckConfig,
    panel_code: u32,
) -> Result<Digest, ApiFailure> {
    let identity = serde_json::json!({
        "schema": "quantrule.simulation-inputs/v1",
        "premise": request.premise.as_str(),
        "bundle": request.bundle.to_string(),
        "inputs": request.inputs.as_str(),
        "seed": request.seed,
        "criteria": request.criteria.as_str(),
        "window": window_spec,
        "oracle": oracle_spec,
        "check": check_config,
        "panel": panel_code,
    });
    let bytes = serde_json::to_vec(&identity).map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the inputs digest could not encode: {error}"),
        )
    })?;
    Ok(Digest::sha256(&bytes))
}
