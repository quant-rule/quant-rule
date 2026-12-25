//! The dataset and configuration catalog.
//!
//! A catalog entry is metadata over content-addressed bytes. Two profiles may
//! point at the same object; neither duplicates it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::action::ActionId;
use crate::digest::Digest;

/// Where a configuration came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigOrigin {
    /// A file under the read-only repository mount.
    Repository,
    /// A file uploaded through the API.
    Upload,
}

/// A dataset in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetSummary {
    /// Content identity of the normalized candles.
    pub data_version: Digest,
    /// A human label, usually the source file name.
    pub name: String,
    /// Number of M1 candles.
    pub candles: u64,
    /// First open time, Unix seconds UTC.
    pub first_bar: u64,
    /// Last open time, Unix seconds UTC.
    pub last_bar: u64,
    /// Stored size in bytes.
    pub bytes: u64,
    /// When the dataset was archived, RFC 3339 UTC. Absent while active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
}

/// The kind of record that holds a dataset reference.
///
/// A reference is the consumer's promise that it still needs the dataset. The
/// data service never inspects another service's rows; it counts these
/// registered references instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatasetReferenceKind {
    /// A coupled pipeline run.
    Run,
    /// A diagnostic stage run.
    Stage,
    /// A research record.
    Research,
    /// A simulation run.
    Simulation,
    /// An accepted baseline.
    Baseline,
}

impl DatasetReferenceKind {
    /// The wire and storage token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Stage => "stage",
            Self::Research => "research",
            Self::Simulation => "simulation",
            Self::Baseline => "baseline",
        }
    }

    /// Parse a stored token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "run" => Some(Self::Run),
            "stage" => Some(Self::Stage),
            "research" => Some(Self::Research),
            "simulation" => Some(Self::Simulation),
            "baseline" => Some(Self::Baseline),
            _ => None,
        }
    }
}

/// One registered reference to a dataset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetReference {
    /// Stable identity of the consumer record.
    pub reference_id: String,
    /// What kind of record holds the reference.
    pub kind: DatasetReferenceKind,
    /// When the reference was registered, RFC 3339 UTC.
    pub created_at: String,
}

/// A request to register or release a dataset reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetReferenceRequest {
    /// Stable identity of the consumer record.
    pub reference_id: String,
    /// What kind of record holds the reference.
    pub kind: DatasetReferenceKind,
}

/// A request to release one registered reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseDatasetReferenceRequest {
    /// Stable identity of the consumer record.
    pub reference_id: String,
}

/// The number of references a dataset still has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetReferenceCount {
    /// Registered references, across every consumer kind.
    pub references: u64,
}

/// The result of erasing a dataset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EraseDatasetResponse {
    /// The erased content version.
    pub data_version: Digest,
    /// Bytes removed from the object store, or zero when another profile still
    /// shares the same content.
    pub bytes: u64,
}

/// One row skipped by a tolerant ingest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedRow {
    /// One-based line number.
    pub line: u64,
    /// A stable reason code: `line_too_long`, `field_count`,
    /// `unexpected_header`, `row_limit`, `misaligned`, `duplicate`,
    /// `out_of_order`, `timestamp`, `number`, `price`, `volume`, or `ohlc`.
    pub reason: String,
}

/// The quality report of a tolerant ingest.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct QualityReport {
    /// Data rows read, excluding the header and blank lines.
    pub rows_read: u64,
    /// Candles accepted.
    pub accepted: u64,
    /// Rows rejected.
    pub rejected: u64,
    /// Rows repeating the previous timestamp.
    pub duplicates: u64,
    /// Rows earlier than the previous timestamp.
    pub out_of_order: u64,
    /// Rows with a field-count, parse, or alignment failure.
    pub invalid: u64,
    /// The skipped rows, in file order.
    pub skipped: Vec<SkippedRow>,
}

/// A dataset record, including where its bytes live.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetRecord {
    /// The list projection.
    pub summary: DatasetSummary,
    /// The object key inside the content-addressed store.
    pub object_key: String,
    /// The hash of the stored bytes.
    pub sha256: Digest,
    /// The tolerant quality report; absent for a strict upload.
    pub quality: Option<QualityReport>,
    /// Server-assigned creation time, RFC 3339 UTC.
    pub created_at: String,
}

/// A configuration in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigSummary {
    /// Stable configuration id.
    pub config_id: String,
    /// A human label.
    pub name: String,
    /// Repository or upload.
    pub origin: ConfigOrigin,
    /// Whether the configuration passes schema and cross-config validation.
    pub valid: bool,
    /// The parser message when invalid.
    pub message: Option<String>,
    /// The canonical hash, present when valid.
    pub config_hash: Option<Digest>,
}

/// One configuration with its normalized, path-redacted sections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigDetail {
    /// The catalog summary.
    pub summary: ConfigSummary,
    /// The first-seen time, RFC 3339 UTC.
    pub created_at: String,
    /// The run section, or `None` when the bundle is invalid.
    pub run: Option<serde_json::Value>,
    /// The data section, or `None` when absent or invalid.
    pub data: Option<serde_json::Value>,
    /// The model section, or `None` when absent or invalid.
    pub model: Option<serde_json::Value>,
    /// The execution section, or `None` when absent or invalid.
    pub execution: Option<serde_json::Value>,
    /// The portfolio section, or `None` when absent or invalid.
    pub portfolio: Option<serde_json::Value>,
    /// The strategy section, or `None` when absent or invalid.
    pub strategy: Option<serde_json::Value>,
    /// The v5 reference set, empty for v3/v4.
    pub references: Vec<crate::research::RunArtifactReference>,
}

/// A dataset summary with the actions its state allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetSummaryView {
    /// The summary fields at the top level.
    #[serde(flatten)]
    pub dataset: DatasetSummary,
    /// Actions this record currently allows.
    #[serde(default)]
    pub allowed_actions: Vec<ActionId>,
}

/// A dataset detail with the actions its state allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetRecordView {
    /// The detail fields at the top level.
    #[serde(flatten)]
    pub dataset: DatasetRecord,
    /// Actions this record currently allows.
    #[serde(default)]
    pub allowed_actions: Vec<ActionId>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest() -> Digest {
        Digest::parse(&"b".repeat(64)).expect("fixture")
    }

    #[test]
    fn origins_serialize_in_snake_case() {
        assert_eq!(
            serde_json::to_string(&ConfigOrigin::Repository).expect("encode"),
            "\"repository\""
        );
        assert_eq!(
            serde_json::to_string(&ConfigOrigin::Upload).expect("encode"),
            "\"upload\""
        );
    }

    #[test]
    fn a_record_round_trips() {
        let record = DatasetRecord {
            summary: DatasetSummary {
                data_version: digest(),
                name: "candles.csv".to_owned(),
                candles: 1_000,
                first_bar: 1_546_300_800,
                last_bar: 1_549_065_600,
                bytes: 65_536,
                archived_at: None,
            },
            object_key: "candles/abc".to_owned(),
            sha256: digest(),
            quality: None,
            created_at: "2026-11-12T00:00:00Z".to_owned(),
        };
        let text = serde_json::to_string(&record).expect("encode");
        let back: DatasetRecord = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, record);
    }

    #[test]
    fn an_invalid_config_carries_a_message_and_no_hash() {
        let summary = ConfigSummary {
            config_id: "cfg-1".to_owned(),
            name: "run".to_owned(),
            origin: ConfigOrigin::Repository,
            valid: false,
            message: Some("portfolio.initial_cash must be positive".to_owned()),
            config_hash: None,
        };
        assert!(summary.message.is_some());
        assert!(summary.config_hash.is_none());
    }
}

/// One timeframe's bars and coverage in an inspection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeframeBars {
    /// Short code, such as `5m`.
    pub timeframe: String,
    /// Complete bars.
    pub bars: u64,
    /// Trailing buckets missing at least one M1 candle.
    pub partial_buckets: u64,
    /// Gap events: a missing whole bucket or an incomplete bucket before the
    /// end of the input.
    #[serde(default)]
    pub gaps: u64,
    /// Buckets entirely absent from the input.
    #[serde(default)]
    pub missing: u64,
    /// First complete bar, Unix seconds UTC.
    pub first_bar: Option<u64>,
    /// Last complete bar, Unix seconds UTC.
    pub last_bar: Option<u64>,
}

/// A dataset's timeframe ladder, counted from its stored bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeframeInspection {
    /// Content identity.
    pub data_version: Digest,
    /// One entry per timeframe, in ascending order.
    pub timeframes: Vec<TimeframeBars>,
}

/// One timeframe's coverage in a coverage report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeframeCoverage {
    /// Short code, such as `5m`.
    pub timeframe: String,
    /// Complete bars.
    pub bars: u64,
    /// Trailing buckets missing at least one M1 candle.
    pub partial_buckets: u64,
    /// Gap events.
    pub gaps: u64,
    /// Buckets entirely absent.
    pub missing: u64,
    /// `bars / (bars + missing + partial_buckets)`, or `None` when empty.
    pub coverage_share: Option<f64>,
    /// First complete bar, Unix seconds UTC.
    pub first_bar: Option<u64>,
    /// Last complete bar, Unix seconds UTC.
    pub last_bar: Option<u64>,
}

/// The overlap between one dataset and one fixed research partition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartitionCoverage {
    /// The declared partition.
    pub partition: crate::improvement::ImprovementPartition,
    /// The partition start date, `YYYY-MM-DD`.
    pub from: String,
    /// The partition end date, `YYYY-MM-DD`.
    pub to: String,
    /// The overlap start, RFC 3339 UTC.
    pub overlap_from: Option<String>,
    /// The overlap end, RFC 3339 UTC.
    pub overlap_to: Option<String>,
    /// Whole or partial days of overlap.
    pub overlap_days: u64,
    /// Whether the dataset overlaps the partition's date window.
    ///
    /// This is temporal coverage only; the partition's instrument list is
    /// reported in `instruments`, and an instrument outside that list is not a
    /// valid partition match even when the dates overlap.
    pub covered: bool,
    /// The instruments the declared partition covers.
    #[serde(default)]
    pub instruments: Vec<String>,
}

/// A dataset's timeframe coverage and research-partition context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoverageReport {
    /// Content identity.
    pub data_version: Digest,
    /// First M1 bar, Unix seconds UTC.
    pub first_bar: u64,
    /// Last M1 bar, Unix seconds UTC.
    pub last_bar: u64,
    /// One entry per timeframe, ascending.
    pub timeframes: Vec<TimeframeCoverage>,
    /// The declared partitions, in fixed order.
    pub partitions: Vec<PartitionCoverage>,
    /// Whether the dataset overlaps the portfolio holdout.
    pub holdout_covered: bool,
    /// Compatibility flag for older clients; always false because 2023
    /// belongs only to `model_confirmation`.
    pub excluded_2023: bool,
}

/// A run-config bundle uploaded as one body.
///
/// The keys are relative paths inside the bundle; `run.json` is required and
/// every referenced file must be present. No key may escape the bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UploadConfigRequest {
    /// A human label for the catalog row.
    pub name: String,
    /// Relative path to file body.
    pub files: BTreeMap<String, String>,
}
