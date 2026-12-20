//! The shared ELPM diagnostic reporting API.
//!
//! One response is consumed by both the shell and the browser. It carries the
//! as-of bar identity, grid metadata, availability, coverage, out-of-range
//! accounting, and the in-grid sparse distribution for the selected bar. Mass
//! values are decimal strings so exact integer units survive JSON transport.

use serde::{Deserialize, Serialize};

use crate::digest::Digest;

/// Schema token for the ELPM reporting response.
pub const ELPM_REPORT_VIEW_SCHEMA: &str = "quantrule.elpm-report/v1";

/// Registered grid metadata needed to interpret a report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElpmGridMetadata {
    /// Lowest signed boundary index.
    pub k_min: i32,
    /// Highest signed boundary index.
    pub k_max: i32,
    /// Positive anchor at mathematical index zero.
    pub anchor: f64,
    /// Multiplicative step above one.
    pub multiplier: f64,
    /// Registered price quantization scale.
    pub price_scale: u64,
    /// Registered integer mass scale.
    pub mass_scale: u64,
    /// Number of registered boundaries.
    pub boundary_count: usize,
    /// Number of valid price bins.
    pub bin_count: usize,
    /// Content hash of the quantized grid.
    pub grid_hash: String,
}

/// One named mass field; null when the bar is unavailable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElpmMassField {
    /// Stable field name.
    pub name: String,
    /// Decimal integer mass units, or null when unavailable.
    pub mass_units: Option<String>,
}

/// One in-grid sparse distribution record for the as-of bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElpmDistributionRecord {
    /// Side code: 1 long, 2 short.
    pub side_code: u8,
    /// Registered leverage scenario token, for example `5x`.
    pub leverage_scenario_id: String,
    /// Signed destination price-bin index.
    pub price_bin_index: i32,
    /// Decimal integer in-grid pressure mass.
    pub pressure_mass_units: String,
}

/// The shared ELPM reporting view for one bar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElpmReportView {
    /// Schema token.
    pub schema: String,
    /// Model identity.
    pub model_version: String,
    /// Dataset identity.
    pub data_version: Digest,
    /// Timeframe code.
    pub timeframe: String,
    /// Timeframe length in seconds.
    pub timeframe_secs: u64,
    /// Zero-based as-of bar index.
    pub as_of_bar_index: usize,
    /// As-of bar timestamp.
    pub as_of_timestamp: i64,
    /// Whether the complete source window was evaluated.
    pub available: bool,
    /// Stable unavailable reason code, when unavailable.
    pub unavailable_reason_code: Option<u8>,
    /// Destination coverage code: 1 complete, 2 partial.
    pub distribution_coverage_code: Option<u8>,
    /// Completed-bar reference close when available.
    pub reference_close: Option<f64>,
    /// First source-window bar index when available.
    pub window_start_bar_index: Option<usize>,
    /// Last source-window bar index when available.
    pub window_end_bar_index: Option<usize>,
    /// Registered source-window lookback in bars.
    pub lookback: usize,
    /// Grid metadata and hash.
    pub grid: ElpmGridMetadata,
    /// The 70 fixed band readings, in canonical order.
    pub readings: Vec<ElpmMassField>,
    /// The 10 out-of-range accounting fields, in canonical order.
    pub out_of_range: Vec<ElpmMassField>,
    /// In-grid sparse distribution rows for this bar, canonical order.
    pub distribution: Vec<ElpmDistributionRecord>,
    /// Schema token of the separate distribution artifact.
    pub distribution_schema: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elpm_report_view_round_trips() {
        let view = ElpmReportView {
            schema: ELPM_REPORT_VIEW_SCHEMA.to_owned(),
            model_version: "model:liquidation-pressure@2026-12-20".to_owned(),
            data_version: Digest::sha256(b"data"),
            timeframe: "5m".to_owned(),
            timeframe_secs: 300,
            as_of_bar_index: 10,
            as_of_timestamp: 1_700_000_000,
            available: true,
            unavailable_reason_code: None,
            distribution_coverage_code: Some(2),
            reference_close: Some(100.0),
            window_start_bar_index: Some(9),
            window_end_bar_index: Some(10),
            lookback: 2,
            grid: ElpmGridMetadata {
                k_min: -1,
                k_max: 1,
                anchor: 1.0,
                multiplier: 1.0025,
                price_scale: 10_000,
                mass_scale: 100,
                boundary_count: 3,
                bin_count: 2,
                grid_hash: format!("sha256:{}", "a".repeat(64)),
            },
            readings: vec![ElpmMassField {
                name: "long_5x_band_a_mass".to_owned(),
                mass_units: Some("184467440737095516160".to_owned()),
            }],
            out_of_range: vec![ElpmMassField {
                name: "long_5x_out_of_range_mass".to_owned(),
                mass_units: None,
            }],
            distribution: vec![ElpmDistributionRecord {
                side_code: 1,
                leverage_scenario_id: "5x".to_owned(),
                price_bin_index: -1,
                pressure_mass_units: "5".to_owned(),
            }],
            distribution_schema: "quantrule.elpm-distribution/v1".to_owned(),
        };
        let text = serde_json::to_string(&view).expect("encode");
        let back: ElpmReportView = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, view);
    }
}
