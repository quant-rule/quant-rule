//! What the evidence routes need.
//!
//! The service state is narrower than the old gateway's: a run store, a
//! hypothesis store, the object store, the control-plane queue, and the data
//! client used to validate a submission. It holds no profile store, so evidence
//! cannot read the `gateway` schema.

use std::sync::Arc;

use quantrule_api::VersionInfo;
use quantrule_runtime::Config;
use quantrule_runtime::adapters::{ObjectStore, Queue};
use quantrule_runtime::client::DataClient;
use quantrule_runtime::health::HealthRegistry;

use crate::annotations::AnnotationStore;
use crate::governance::GovernanceStore;
use crate::lineage::RunLineageStore;
use crate::object_locks::{MemoryObjectLocks, ObjectLocks};
use crate::operations::OperationsStatus;
use crate::outbox::RunOutbox;
use crate::releases::ReferenceReleaseLog;
use crate::research::{HypothesisStore, ImprovementStore};
use crate::runs::RunStore;
use crate::stage::{MemoryStageGate, StageGate, StageOutbox, StageStore};

/// The backing services the evidence routes call.
#[derive(Default)]
pub struct EvidenceServices {
    /// Where runs are recorded.
    pub runs: Option<Arc<dyn RunStore>>,
    /// Where run notifications are recorded and retried.
    pub outbox: Option<Arc<dyn RunOutbox>>,
    /// Where dataset-reference release tombstones are recorded and retried.
    pub releases: Option<Arc<dyn ReferenceReleaseLog>>,
    /// Where diagnostic stage runs are recorded.
    pub stages: Option<Arc<dyn StageStore>>,
    /// Where stage request notifications are recorded and retried.
    pub stage_outbox: Option<Arc<dyn StageOutbox>>,
    /// Where sealed hypotheses live.
    pub hypotheses: Option<Arc<dyn HypothesisStore>>,
    /// Where improvement runs, baselines, and invalidations live.
    pub improvements: Option<Arc<dyn ImprovementStore>>,
    /// Where multi-model governance records live.
    pub governance: Option<Arc<dyn GovernanceStore>>,
    /// Where a run's research artifact lineage lives.
    pub lineage: Option<Arc<dyn RunLineageStore>>,
    /// Where run notes and tags live.
    pub annotations: Option<Arc<dyn AnnotationStore>>,
    /// Where artifact bytes live.
    pub objects: Option<Arc<dyn ObjectStore>>,
    /// The control-plane queue; evidence publishes every run message.
    pub queue: Option<Arc<dyn Queue>>,
    /// The data service's typed reads, for submission validation.
    pub data: Option<Arc<dyn DataClient>>,
    /// The cross-replica stage recording and retention gate.
    pub stage_gate: Option<Arc<dyn StageGate>>,
    /// The cross-replica history gate, when the caller has a database.
    pub history_gate: Option<Arc<dyn crate::history_gate::HistoryGate>>,
    /// Per-object locks shared by artifact commit verification and deletion.
    pub object_locks: Option<Arc<dyn ObjectLocks>>,
}

/// What an evidence handler needs.
pub struct EvidenceState {
    /// Product and contract versions.
    pub version: VersionInfo,
    /// The dependency probes.
    pub health: HealthRegistry,
    /// Where runs are recorded; absent when no database is configured.
    pub runs: Option<Arc<dyn RunStore>>,
    /// Where run notifications are recorded; absent when no database is
    /// configured.
    pub outbox: Option<Arc<dyn RunOutbox>>,
    /// Where dataset-reference release tombstones are recorded; absent when no
    /// database is configured.
    pub releases: Option<Arc<dyn ReferenceReleaseLog>>,
    /// Where diagnostic stage runs are recorded; absent when no database is
    /// configured.
    pub stages: Option<Arc<dyn StageStore>>,
    /// Where stage request notifications are recorded; absent when no database
    /// is configured.
    pub stage_outbox: Option<Arc<dyn StageOutbox>>,
    /// Where sealed hypotheses live; absent when no database is configured.
    pub hypotheses: Option<Arc<dyn HypothesisStore>>,
    /// Where improvement runs, baselines, and invalidations live; absent when
    /// no database is configured.
    pub improvements: Option<Arc<dyn ImprovementStore>>,
    /// Where multi-model governance records live; absent when no database is
    /// configured.
    pub governance: Option<Arc<dyn GovernanceStore>>,
    /// Where a run's research artifact lineage lives; absent when no database
    /// is configured.
    pub lineage: Option<Arc<dyn RunLineageStore>>,
    /// Where run notes and tags live; absent when no database is configured.
    pub annotations: Option<Arc<dyn AnnotationStore>>,
    /// Where artifact bytes live; absent when no object store is configured.
    pub objects: Option<Arc<dyn ObjectStore>>,
    /// The control-plane queue; absent when no queue is configured.
    pub queue: Option<Arc<dyn Queue>>,
    /// The data service's typed reads; absent in a test that does not submit.
    pub data: Option<Arc<dyn DataClient>>,
    /// The configured retention window and the last cleanup.
    pub operations: Arc<OperationsStatus>,
    /// Serialises stage artifact recording with row/blob deletion.
    ///
    /// The record path verifies every blob and marks the row succeeded; the
    /// retention and explicit-delete paths remove the row and the now-unused
    /// blobs. Holding this gate across both prevents a delete from removing a
    /// blob after the reference check but before the row is recorded. A
    /// database-backed gate makes the same exclusion hold across replicas.
    pub stage_gate: Arc<dyn StageGate>,
    /// Serialises run submission with archive and erase.
    ///
    /// A run is content-addressed and shared. The gate keeps a last-submission
    /// erase from deleting the run row while another submission is being
    /// written, and keeps a dataset reference registered before its run exists.
    /// A database-backed gate makes the same exclusion hold across replicas.
    pub history_gate: Arc<dyn crate::history_gate::HistoryGate>,
    /// Per-object locks shared by artifact commit verification and deletion.
    pub object_locks: Arc<dyn ObjectLocks>,
}

impl std::fmt::Debug for EvidenceState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EvidenceState")
            .field("version", &self.version)
            .field("health", &self.health)
            .field("runs", &self.runs.is_some())
            .field("outbox", &self.outbox.is_some())
            .field("releases", &self.releases.is_some())
            .field("stages", &self.stages.is_some())
            .field("stage_outbox", &self.stage_outbox.is_some())
            .field("hypotheses", &self.hypotheses.is_some())
            .field("improvements", &self.improvements.is_some())
            .field("governance", &self.governance.is_some())
            .field("lineage", &self.lineage.is_some())
            .field("annotations", &self.annotations.is_some())
            .field("objects", &self.objects.is_some())
            .field("queue", &self.queue.is_some())
            .field("data", &self.data.is_some())
            .finish()
    }
}

impl EvidenceState {
    /// Build the state with whatever backing services are configured.
    #[must_use]
    pub fn with_services(
        config: &Config,
        health: HealthRegistry,
        services: EvidenceServices,
    ) -> Self {
        let stage_store = services.stages.is_some();
        Self {
            version: VersionInfo::current(env!("CARGO_PKG_VERSION"), config.image_digest.clone()),
            health,
            runs: services.runs,
            outbox: services.outbox,
            releases: services.releases,
            stages: services.stages,
            stage_outbox: services.stage_outbox,
            hypotheses: services.hypotheses,
            improvements: services.improvements,
            governance: services.governance,
            lineage: services.lineage,
            annotations: services.annotations,
            objects: services.objects,
            queue: services.queue,
            data: services.data,
            operations: OperationsStatus::new(config.stage_retention_days, stage_store),
            stage_gate: services
                .stage_gate
                .unwrap_or_else(|| Arc::new(MemoryStageGate::default())),
            history_gate: services
                .history_gate
                .unwrap_or_else(|| Arc::new(crate::history_gate::MemoryHistoryGate::default())),
            object_locks: services
                .object_locks
                .unwrap_or_else(|| Arc::new(MemoryObjectLocks::default())),
        }
    }
}
