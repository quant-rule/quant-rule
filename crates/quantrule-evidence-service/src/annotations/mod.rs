//! Run notes and tags.
//!
//! An annotation is append-only and profile-owned. The store writes one version
//! row per append; the route checks that the profile can see the run before it
//! writes. The shared run row and canonical digest are untouched.

mod memory;
mod postgres;

use quantrule_api::{ProfileId, RunAnnotation, RunId};
use quantrule_runtime::adapters::BoxFuture;

pub use memory::MemoryAnnotations;
pub use postgres::PgAnnotations;

/// Why an annotation write or read failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotationStoreError(pub String);

impl std::fmt::Display for AnnotationStoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for AnnotationStoreError {}

/// The annotation history store.
pub trait AnnotationStore: Send + Sync {
    /// Append one version and return it.
    fn append(
        &self,
        profile: ProfileId,
        run_id: RunId,
        owner: String,
        note: String,
        tags: Vec<String>,
        created_at: String,
    ) -> BoxFuture<Result<RunAnnotation, AnnotationStoreError>>;

    /// List a profile's versions for one run, newest first.
    fn list(
        &self,
        profile: ProfileId,
        run_id: RunId,
    ) -> BoxFuture<Result<Vec<RunAnnotation>, AnnotationStoreError>>;
}
