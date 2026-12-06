//! The trader overview read model.
//!
//! The route composes records the data, run, and research stores already own.
//! It writes nothing, computes no metric, and never reads a strategy or model
//! artifact. The browser and the shell render the same rows.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use quantrule_api::{
    ErrorCode, ImprovementRunState, ImprovementTier, Overview, OverviewCounts, OverviewDataset,
    OverviewResearch, OverviewRun, RunState,
};

use super::research::{current_baseline, store as research_store};
use super::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

/// Read the trader overview for one profile.
pub(crate) async fn get_overview(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
) -> Result<Json<Overview>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let improvements = research_store(&state)?;

    let all_runs = runs
        .list(profile.clone(), None, 200)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let active_count = all_runs
        .iter()
        .filter(|run| !run.status.is_terminal())
        .count();
    let active_runs: Vec<OverviewRun> = all_runs
        .iter()
        .filter(|run| !run.status.is_terminal())
        .take(10)
        .map(OverviewRun::from)
        .collect();
    let succeeded = runs
        .list(profile.clone(), Some(RunState::Succeeded), 200)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let mut recent_results: Vec<OverviewRun> =
        succeeded.iter().take(10).map(OverviewRun::from).collect();
    // The landing screen shows the published result, so the overview carries the
    // metrics the run already recorded. A missing report leaves `None`; the
    // client never fills it with zero.
    for run in &mut recent_results {
        let Ok(Some(record)) = runs.get(profile.clone(), run.run_id.to_string()).await else {
            continue;
        };
        run.digest = record.digest.clone();
        let Ok(Some(bytes)) = super::runs::read_metrics_artifact(&state, &record).await else {
            continue;
        };
        let Ok(metrics) = super::runs::report::parse_metrics(&bytes) else {
            continue;
        };
        run.total_return = Some(metrics.total_return);
        run.max_drawdown = Some(metrics.max_drawdown);
        run.trades = Some(metrics.trades as u64);
        run.profit_factor = metrics.profit_factor;
    }

    let research_rows = improvements
        .list(profile.clone(), 200)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let pending_count = research_rows
        .iter()
        .filter(|row| row.state == ImprovementRunState::Submitted)
        .count();
    let pending_decisions: Vec<OverviewResearch> = research_rows
        .iter()
        .filter(|row| row.state == ImprovementRunState::Submitted)
        .take(10)
        .map(|row| OverviewResearch {
            improvement_id: row.improvement_id.clone(),
            tier: row.tier,
            state: row.state,
            submitted_at: row.submitted_at.clone(),
        })
        .collect();

    let baseline_rows = improvements
        .baselines(profile.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let baselines: Vec<_> = [
        ImprovementTier::Model,
        ImprovementTier::Strategy,
        ImprovementTier::Portfolio,
    ]
    .into_iter()
    .filter_map(|tier| current_baseline(&baseline_rows, tier).cloned())
    .collect();

    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let datasets = data
        .dataset_summaries(profile)
        .await
        .map_err(|error| failure(ErrorCode::ServiceUnavailable, error.to_string()))?;
    let latest_datasets: Vec<OverviewDataset> = datasets
        .iter()
        .take(5)
        .map(|dataset| OverviewDataset {
            data_version: dataset.data_version.clone(),
            name: dataset.name.clone(),
            candles: dataset.candles,
            first_bar: dataset.first_bar,
            last_bar: dataset.last_bar,
            bytes: dataset.bytes,
        })
        .collect();

    Ok(Json(Overview {
        counts: OverviewCounts {
            active_runs: active_count as u64,
            recent_results: succeeded.len() as u64,
            pending_decisions: pending_count as u64,
            baselines: baselines.len() as u64,
            datasets: datasets.len() as u64,
        },
        active_runs,
        recent_results,
        pending_decisions,
        baselines,
        latest_datasets,
    }))
}
