//! The trader overview read model.
//!
//! The overview is a server composition of records the services already own:
//! active runs, recent succeeded results, pending research decisions, accepted
//! baselines, and dataset freshness. The browser renders it; the shell prints
//! it. Neither client aggregates the underlying stores itself.

use serde::{Deserialize, Serialize};

use crate::digest::Digest;
use crate::improvement::{BaselineRecord, ImprovementRunState, ImprovementTier};
use crate::run::{RunId, RunState};

/// One run in the overview.
///
/// The metrics are the published portfolio values the run already carries; the
/// overview never computes one. A run without a published report keeps `None`,
/// so a missing measurement is never rendered as zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OverviewRun {
    /// The run id.
    pub run_id: RunId,
    /// Its state.
    pub status: RunState,
    /// The configuration it used.
    pub config_id: String,
    /// The dataset it consumed.
    pub data_version: Digest,
    /// Server-assigned submission time, RFC 3339 UTC.
    pub submitted_at: String,
    /// Elapsed milliseconds once finished.
    pub elapsed_ms: Option<u64>,
    /// The canonical digest, once the run has one.
    pub digest: Option<Digest>,
    /// Published total return, or `None` without a report.
    pub total_return: Option<f64>,
    /// Published maximum drawdown, or `None` without a report.
    pub max_drawdown: Option<f64>,
    /// Published closed-trade count, or `None` without a report.
    pub trades: Option<u64>,
    /// Published profit factor, or `None` without a report or without trades.
    pub profit_factor: Option<f64>,
}

/// One pending research decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverviewResearch {
    /// The pre-registration id.
    pub improvement_id: String,
    /// The changed tier.
    pub tier: ImprovementTier,
    /// The lifecycle state.
    pub state: ImprovementRunState,
    /// The pipeline link time, when submitted.
    pub submitted_at: Option<String>,
}

/// One dataset's freshness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverviewDataset {
    /// Content identity.
    pub data_version: Digest,
    /// The human label.
    pub name: String,
    /// Number of M1 candles.
    pub candles: u64,
    /// First bar, Unix seconds UTC.
    pub first_bar: u64,
    /// Last bar, Unix seconds UTC.
    pub last_bar: u64,
    /// Stored size in bytes.
    pub bytes: u64,
}

/// The counts the overview shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverviewCounts {
    /// Runs currently queued or running.
    pub active_runs: u64,
    /// Succeeded runs in the recent result list.
    pub recent_results: u64,
    /// Submitted research records without a decision.
    pub pending_decisions: u64,
    /// Current accepted baselines.
    pub baselines: u64,
    /// Datasets visible to the profile.
    pub datasets: u64,
}

/// The trader overview.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Overview {
    /// The headline counts.
    pub counts: OverviewCounts,
    /// Queued and running runs, newest first.
    pub active_runs: Vec<OverviewRun>,
    /// Recent succeeded runs, newest first.
    pub recent_results: Vec<OverviewRun>,
    /// Submitted research records without a decision, newest first.
    pub pending_decisions: Vec<OverviewResearch>,
    /// The current accepted baseline per tier.
    pub baselines: Vec<BaselineRecord>,
    /// The freshest datasets, newest last bar first.
    pub latest_datasets: Vec<OverviewDataset>,
}

impl From<&crate::run::RunSummary> for OverviewRun {
    fn from(summary: &crate::run::RunSummary) -> Self {
        Self {
            run_id: summary.run_id.clone(),
            status: summary.status,
            config_id: summary.config_id.clone(),
            data_version: summary.data_version.clone(),
            submitted_at: summary.submitted_at.clone(),
            elapsed_ms: summary.elapsed_ms,
            digest: None,
            total_return: None,
            max_drawdown: None,
            trades: None,
            profit_factor: None,
        }
    }
}
