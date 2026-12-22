//! Shared fixtures and fakes for the backtest worker tests.

pub mod common;
// A single shared vocabulary for every worker test module.
#[allow(unused_imports)]
pub use quantrule_api::{ArtifactRef, Digest, ProfileId, RunState, StageName, StageStatus};
#[allow(unused_imports)]
pub use quantrule_backtest_service::backtest::{ProcessOutcome, WorkerServices, process};
#[allow(unused_imports)]
pub use quantrule_runtime::adapters::{
    Backend, BoxFuture, ObjectStore, Queue, QueueError, StoreError,
};
#[allow(unused_imports)]
pub use quantrule_runtime::client::{
    ClientError, DataClient, EvidenceClient, MemoryDataClient, MemoryEvidence, MemoryModel,
    MemoryStageClient, ModelClient, Service, StageClient,
};
#[allow(unused_imports)]
pub use quantrule_service_api::{
    ConfigBundle, DatasetObject, ModelBundleManifest, NewRun, RunManifest, RunRecord,
    derive_run_id as derive,
};
pub use std::path::Path;
pub use std::sync::{Arc, Mutex};
pub use std::time::Duration;

pub mod fakes;
pub mod fixtures;
pub mod services;

pub use fakes::*;
pub use fixtures::*;
pub use services::*;
