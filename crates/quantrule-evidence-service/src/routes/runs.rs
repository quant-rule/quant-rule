//! Run submission, listing, detail, cancellation, artifacts, and digest.
//!
//! The run module is the facade: it declares the resource child modules and
//! re-exports the handlers the route table names. Submission, the run
//! lifecycle, and artifact serving are separate modules.

mod analysis;
mod annotations;
mod artifact;
mod artifact_read;
mod chart_series;
mod chart_zip;
mod charts;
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

pub(crate) use self::analysis::get_run_analysis;
pub(crate) use self::annotations::{append as append_annotation, list as list_annotations};
pub(crate) use self::charts::{get_run_chart, get_run_chart_zip, get_run_charts};
pub(crate) use self::download::{
    artifact_body, artifact_content_type, check_artifact_name, get_run_artifact, get_run_digest,
};

/// The one artifact the published portfolio metrics live in.
const METRICS_ARTIFACT: &str = "portfolio/metrics.json";

/// Read the published portfolio metrics artifact for one recorded run.
///
/// The overview and the report present the same bytes; neither recomputes a
/// metric. A run that does not record the artifact returns `None`.
pub(crate) async fn read_metrics_artifact(
    state: &crate::state::EvidenceState,
    record: &crate::runs::RunRecord,
) -> Result<Option<Vec<u8>>, crate::routes::ApiFailure> {
    artifact::read(state, record, METRICS_ARTIFACT).await
}
pub(crate) use self::lifecycle::{
    archive_run, cancel_run, erase_run, get_run, list_runs, parse_run_id,
};
pub(crate) use self::model::{model_version, run_models};
use self::references::{UnownedRunReferences, release_unowned_run};
pub(crate) use self::submit::{submit_run, submit_validated_pipeline, validated_config};

#[cfg(test)]
mod tests;
