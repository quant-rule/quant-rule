//! The execution stage: turn strategy decisions into orders, fills, and
//! rejections.
//!
//! The stage consumes a strategy decisions bundle and the run's data,
//! execution, and sizing configuration. It does not decide direction or
//! strategy. The standalone command sizes from initial cash; the diagnostic
//! portfolio stage uses [`run_ledger_sized`], where the orchestration keeps a
//! ledger in step with the fill engine so sizing sees current equity.

mod decisions;
pub(crate) mod policy;
mod run;

pub use run::{
    ExecutionArtifactMeta, ExecutionOutcome, ExecutionRequest, ExecutionRunError, run,
    run_ledger_sized, write_bundle,
};
