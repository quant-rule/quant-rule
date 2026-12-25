//! Inspection rendering.

use std::io::{self, Write};

use quantrule_api::TimeframeInspection;

/// Render a timeframe inspection.
pub(crate) fn timeframes(
    writer: &mut dyn Write,
    inspection: &TimeframeInspection,
) -> io::Result<()> {
    writeln!(writer, "data_version: {}", inspection.data_version)?;
    writeln!(writer, "timeframes: {}", inspection.timeframes.len())?;
    for timeframe in &inspection.timeframes {
        writeln!(
            writer,
            "{}: bars={} partial_buckets={} gaps={} missing={} first_bar={} last_bar={}",
            timeframe.timeframe,
            timeframe.bars,
            timeframe.partial_buckets,
            timeframe.gaps,
            timeframe.missing,
            optional_number(timeframe.first_bar),
            optional_number(timeframe.last_bar)
        )?;
    }
    Ok(())
}
fn optional_number(value: Option<u64>) -> String {
    value.map_or_else(|| String::from("-"), |value| value.to_string())
}

/// Render a coverage and partition report.
pub(crate) fn coverage(
    writer: &mut dyn Write,
    report: &quantrule_api::CoverageReport,
) -> io::Result<()> {
    writeln!(writer, "data_version: {}", report.data_version)?;
    writeln!(writer, "first_bar: {}", report.first_bar)?;
    writeln!(writer, "last_bar: {}", report.last_bar)?;
    writeln!(writer, "holdout_covered: {}", report.holdout_covered)?;
    writeln!(writer, "excluded_2023: {}", report.excluded_2023)?;
    for frame in &report.timeframes {
        writeln!(
            writer,
            "coverage {}: bars={} partial={} gaps={} missing={} share={}",
            frame.timeframe,
            frame.bars,
            frame.partial_buckets,
            frame.gaps,
            frame.missing,
            frame
                .coverage_share
                .map_or_else(|| String::from("none"), |value| value.to_string()),
        )?;
    }
    for partition in &report.partitions {
        let instruments = if partition.instruments.is_empty() {
            String::from("none")
        } else {
            partition.instruments.join(",")
        };
        writeln!(
            writer,
            "partition {}: {}..{} overlap={}..{} days={} covered={} instruments={}",
            partition.partition.as_str(),
            partition.from,
            partition.to,
            partition.overlap_from.as_deref().unwrap_or("none"),
            partition.overlap_to.as_deref().unwrap_or("none"),
            partition.overlap_days,
            partition.covered,
            instruments,
        )?;
    }
    Ok(())
}
