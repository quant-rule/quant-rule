//! The worker's public types.
//!
//! The error, outcome, and service bundle are shared by the run sequence and
//! its child modules. They live here so the root reads as the sequence and the
//! lease, failure, and artifact seams can name them without a cycle.

use std::sync::Arc;
use std::time::Duration;

use quantrule_api::Digest;
use quantrule_runtime::adapters::{ObjectStore, Queue};
use quantrule_runtime::client::{DataClient, EvidenceClient, ModelClient, StageClient};

/// A worker failure with a human-readable message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerError(pub String);

impl std::fmt::Display for WorkerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for WorkerError {}

/// What one delivery did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessOutcome {
    /// The run's artifacts and canonical digest were recorded; evidence still
    /// has to verify and finalize it.
    Computed,
    /// The run failed terminally on this attempt.
    Failed,
    /// A retryable failure; hold the delivery for the delay and try again.
    Retry {
        /// How long to wait before the next attempt.
        delay: Duration,
        /// The term the same holder continues on the next attempt.
        term: u64,
    },
    /// The retry budget is spent; the run is failed and dead-lettered.
    Exhausted,
    /// There was nothing to do: missing, running, computed, or terminal.
    Skipped,
}

/// The stores a worker needs.
pub struct WorkerServices {
    /// The evidence lifecycle.
    pub evidence: Arc<dyn EvidenceClient>,
    /// The data service's internal reads.
    pub data: Arc<dyn DataClient>,
    /// The model service's bundle reference.
    pub model: Arc<dyn ModelClient>,
    /// The evidence stage lookup, for a promoted run.
    pub stages: Arc<dyn StageClient>,
    /// The object store.
    pub objects: Arc<dyn ObjectStore>,
    /// The control-plane queue.
    pub queue: Arc<dyn Queue>,
    /// The worker identity recorded in the run lease.
    pub holder: String,
    /// The worker build's image digest, when the process has one.
    pub image_digest: Option<Digest>,
}
