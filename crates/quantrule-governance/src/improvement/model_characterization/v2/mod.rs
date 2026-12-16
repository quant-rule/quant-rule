//! Version 2 RVOL characterization protocol, extraction, and window counting.
//!
//! V2 is intentionally separate from the v1 evaluator so historical evidence
//! remains reproducible. This module owns only the v2 schema, cohort/extraction
//! validation, matched-pair time identities, and non-overlap counting. The v2
//! inference and runner layers build on these types without changing v1.

pub mod count;
pub mod extract;
pub mod inference;
pub mod protocol;

pub use count::{
    non_overlapping_pair_count, non_overlapping_pair_indices, non_overlapping_reading_count,
    non_overlapping_reading_indices,
};
pub use extract::{
    ExtractedCellV2, ExtractedData, MatchedPairObservation, ObservationTime, ObservedValue,
    PurgeCounts, ReadingObservation, extract_cell, load_bundle_bars, validate_bundle_cohort,
};
pub use inference::{SeriesSet, StratumSeries, dependence_horizon_bars, scale_set};
pub use protocol::{
    COHORT_MANIFEST_SCHEMA, Cell, Cohort, CohortManifest, Direction, ManifestSlice,
    PROTOCOL_SCHEMA, Protocol, StratumKey,
};

#[cfg(test)]
mod tests;
