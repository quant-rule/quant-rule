//! Version 2 RVOL characterization protocol, extraction, inference, and runner.
//!
//! V2 is intentionally separate from the v1 evaluator so historical evidence
//! remains reproducible. It owns the v2 schema, cohort/extraction validation,
//! matched-pair time identities, dependence/null inference, per-stratum gates,
//! non-overlap counting, and the separate v2 result writer.

/// The v2 result schema.
pub const RESULT_SCHEMA: &str = "quantrule.model-characterization-result/v2";

pub mod count;
pub mod evaluate;
pub mod extract;
pub mod inference;
pub mod protocol;
pub mod runner;

pub use count::{
    non_overlapping_indices, non_overlapping_pair_count, non_overlapping_pair_indices,
    non_overlapping_reading_count, non_overlapping_reading_indices,
};
pub use evaluate::evaluate_cell;
pub use extract::{
    ExtractedCellV2, ExtractedData, MatchedPairObservation, ObservationTime, ObservedValue,
    PurgeCounts, ReadingObservation, extract_cell, load_bundle_bars, validate_bundle_cohort,
};
pub use inference::{SeriesSet, StratumSeries, dependence_horizon_bars, scale_set};
pub use protocol::{
    COHORT_MANIFEST_SCHEMA, Cell, Cohort, CohortManifest, Direction, ManifestSlice,
    PROTOCOL_SCHEMA, PowerAssumption, Protocol, StratumKey,
};
pub use runner::run_cli;

#[cfg(test)]
mod calibration_tests;
#[cfg(test)]
mod tests;
