//! Run submission, listing, detail, cancellation, artifacts, and digest.
//!
//! The run module is the facade: it declares the resource child modules and
//! re-exports the handlers the route table names. Submission, the run
//! lifecycle, and artifact serving are separate modules.

mod annotations;
mod artifact;
pub(crate) mod compare;
mod download;
pub(crate) mod equity;
mod lifecycle;
mod model;
mod references;
pub(crate) mod report;
mod submit;
pub(crate) mod trades;
mod validation;

pub(crate) use self::annotations::{append as append_annotation, list as list_annotations};
pub(crate) use self::download::{
    artifact_content_type, check_artifact_name, get_run_artifact, get_run_digest,
};
pub(crate) use self::lifecycle::{
    archive_run, cancel_run, erase_run, get_run, list_runs, parse_run_id,
};
pub(crate) use self::model::model_version;
use self::references::{UnownedRunReferences, release_unowned_run};
pub(crate) use self::submit::{submit_run, submit_validated_pipeline, validated_config};

#[cfg(test)]
mod tests;
