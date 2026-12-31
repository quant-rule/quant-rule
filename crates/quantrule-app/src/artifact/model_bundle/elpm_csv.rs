//! ELPM columns appended to domain-model reading CSVs.
//!
//! The liquidity line publishes the existing proximity proxies beside the
//! fixed ELPM mass fields, metadata, and derived pressure shares. This module
//! formats those columns only; the sparse distribution remains a separate
//! NDJSON stream.

use quantrule_model::elpm::{DistributionCoverage, ElpmUnavailableReason};
use quantrule_model::elpm_artifact::{
    ElpmArtifactRow, out_of_range_field_names, pressure_field_names,
};
use quantrule_model::elpm_pressure::LiquidationPressureReadings;
use quantrule_model::timeframe::TimeframeModel;

/// ELPM metadata and derived-share columns placed before the fixed mass table.
pub(super) const ELPM_DOMAIN_HEADER: &str = "availability,unavailable_reason,distribution_coverage,reference_close,window_start_bar_index,window_end_bar_index,liquidation_pressure_long_share,liquidation_pressure_short_share,liquidation_pressure_imbalance,liquidation_pressure_abs_imbalance";

/// Appends the ELPM metadata, derived-share, and fixed mass header columns.
pub(super) fn append_header(csv: &mut String) {
    csv.push(',');
    csv.push_str(ELPM_DOMAIN_HEADER);
    for field in pressure_field_names() {
        csv.push(',');
        csv.push_str(&field);
    }
    for field in out_of_range_field_names() {
        csv.push(',');
        csv.push_str(&field);
    }
}

/// Formats one row's ELPM metadata, derived shares, and fixed mass fields.
///
/// A disabled or unavailable ELPM result publishes an unavailable status and
/// empty mass cells, never zero. Mass integers are serialized as exact decimal
/// strings to preserve `u128` values beyond `f64` precision.
pub(super) fn domain_values(
    timeframe: &TimeframeModel,
    bar: usize,
    candle_timestamp: i64,
    timeframe_secs: u64,
    timestamp_convention: &str,
) -> Vec<String> {
    let elpm_output = timeframe.elpm_at(bar);
    let elpm_row =
        elpm_output.map(|output| ElpmArtifactRow::from_output(bar, candle_timestamp, output));
    let derived = LiquidationPressureReadings::from_output(elpm_output);
    let availability = if elpm_row.as_ref().is_some_and(|row| row.available) {
        "available"
    } else {
        "unavailable"
    };
    let unavailable_reason = elpm_row
        .as_ref()
        .and_then(|row| row.unavailable_reason)
        .map(reason_name)
        .unwrap_or_default();
    let coverage = elpm_row
        .as_ref()
        .and_then(|row| row.distribution_coverage)
        .map(|coverage| match coverage {
            DistributionCoverage::Complete => "complete",
            DistributionCoverage::Partial => "partial",
        })
        .unwrap_or_default();
    let mut values = vec![
        availability.to_owned(),
        unavailable_reason.to_owned(),
        coverage.to_owned(),
        optional(elpm_row.as_ref().and_then(|row| row.reference_close)),
        elpm_row
            .as_ref()
            .and_then(|row| row.window_start_bar_index)
            .map(|value| value.to_string())
            .unwrap_or_default(),
        elpm_row
            .as_ref()
            .and_then(|row| row.window_end_bar_index)
            .map(|value| value.to_string())
            .unwrap_or_default(),
        optional(derived.long_share),
        optional(derived.short_share),
        optional(derived.imbalance),
        optional(derived.abs_imbalance),
    ];
    for value in elpm_row
        .as_ref()
        .map(|row| row.readings.as_slice())
        .unwrap_or(&[])
    {
        values.push(value.map(|mass| mass.to_string()).unwrap_or_default());
    }
    if elpm_row.is_none() {
        values.resize(values.len() + pressure_field_names().len(), String::new());
    }
    for value in elpm_row
        .as_ref()
        .map(|row| row.out_of_range.as_slice())
        .unwrap_or(&[])
    {
        values.push(value.map(|mass| mass.to_string()).unwrap_or_default());
    }
    if elpm_row.is_none() {
        values.resize(
            values.len() + out_of_range_field_names().len(),
            String::new(),
        );
    }
    values.push(
        available_at_timestamp(candle_timestamp, timeframe_secs, timestamp_convention).to_string(),
    );
    values
}

fn optional(value: Option<f64>) -> String {
    value.map_or_else(String::new, |value| value.to_string())
}

fn available_at_timestamp(timestamp: i64, timeframe_secs: u64, convention: &str) -> i64 {
    if convention == "close" {
        timestamp
    } else {
        timestamp.saturating_add(i64::try_from(timeframe_secs).unwrap_or(i64::MAX))
    }
}

fn reason_name(reason: ElpmUnavailableReason) -> &'static str {
    match reason {
        ElpmUnavailableReason::WindowIncomplete => "window_incomplete",
        ElpmUnavailableReason::VolumeUnavailable => "volume_unavailable",
        ElpmUnavailableReason::VolumeNotConvertible => "volume_not_convertible",
        ElpmUnavailableReason::SourcePriceOutOfRange => "source_price_out_of_range",
        ElpmUnavailableReason::MassOverflow => "mass_overflow",
        ElpmUnavailableReason::InvalidPressure => "invalid_pressure",
        ElpmUnavailableReason::ConservationMismatch => "conservation_mismatch",
    }
}
