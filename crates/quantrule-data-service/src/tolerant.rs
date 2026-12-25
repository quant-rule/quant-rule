//! Tolerant CSV ingest: skip row-level failures and report them.
//!
//! The accepted candles are hashed exactly as a strict upload would hash the
//! same rows, so the report changes the evidence, not the identity.

use quantrule_api::{QualityReport, SkippedRow};
use quantrule_data::{Candle, CandleError, RawCandle, SourceCadence, TimeframeError};

use crate::ingest::{
    CsvShape, IngestError, Ingested, MAX_LINE_BYTES, MAX_ROWS, ShapeError, read_source_line,
};

/// The greatest number of skipped rows whose line and reason are reported.
///
/// The counts always cover every skipped row; the detail is bounded so a
/// malformed upload cannot grow the catalog row without limit.
pub const MAX_SKIPPED_DETAIL: usize = 100;

/// A tolerant ingest: the accepted dataset and its quality report.
#[derive(Debug, Clone, PartialEq)]
pub struct TolerantIngested {
    /// The accepted dataset.
    pub dataset: Ingested,
    /// What was read and skipped.
    pub quality: QualityReport,
}

/// Parse a CSV from a buffered reader, skipping a bad row instead of failing
/// the upload.
///
/// The reader is consumed one line at a time and the canonical bytes are built
/// in place, so a large upload is not held as source text, candle vector, and
/// canonical text at once.
///
/// # Errors
///
/// Returns [`IngestError`] for the whole-file failures above.
pub fn ingest_tolerant_reader<R: std::io::BufRead>(
    name: &str,
    reader: R,
) -> Result<TolerantIngested, IngestError> {
    ingest_tolerant_reader_with_limit(name, reader, MAX_ROWS)
}

/// The bounded form of [`ingest_tolerant_reader`]; the limit is a parameter so a
/// test can prove the row cap and the detail cap without a huge fixture.
fn ingest_tolerant_reader_with_limit<R: std::io::BufRead>(
    name: &str,
    mut reader: R,
    limit: u64,
) -> Result<TolerantIngested, IngestError> {
    if name.trim().is_empty() {
        return Err(IngestError::EmptyName);
    }

    let mut content = Vec::new();
    let mut candles = 0_u64;
    let mut first_bar = 0_u64;
    let mut last_bar = 0_u64;
    let mut quality = QualityReport::default();
    let mut cadence = SourceCadence::new();
    let mut previous: Option<i64> = None;
    let mut shape = CsvShape::new();
    let mut buffer = Vec::new();
    let mut line_number = 0_usize;

    while let Some(source) = read_source_line(&mut reader, &mut buffer, MAX_LINE_BYTES)
        .map_err(|error| IngestError::Io(error.to_string()))?
    {
        line_number += 1;
        if source.truncated {
            quality.rows_read += 1;
            skip(
                &mut quality,
                line_number as u64,
                "line_too_long",
                Kind::Invalid,
            );
            continue;
        }
        let line = std::str::from_utf8(&buffer).map_err(|_| IngestError::NotUtf8)?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        let line_number = line_number as u64;
        match shape.classify(&fields) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(ShapeError::BadHeader) => {
                return Err(IngestError::BadHeader {
                    line: line_number as usize,
                });
            }
            Err(ShapeError::BadFields) => {
                quality.rows_read += 1;
                skip(&mut quality, line_number, "field_count", Kind::Invalid);
                continue;
            }
            Err(ShapeError::UnexpectedHeader) => {
                quality.rows_read += 1;
                skip(
                    &mut quality,
                    line_number,
                    "unexpected_header",
                    Kind::Invalid,
                );
                continue;
            }
        }
        quality.rows_read += 1;
        if candles >= limit {
            skip(&mut quality, line_number, "row_limit", Kind::Limit);
            continue;
        }
        let raw = RawCandle {
            date: fields[0],
            open: fields[1],
            high: fields[2],
            low: fields[3],
            close: fields[4],
            volume: fields.get(5).copied(),
        };
        let candle = match Candle::parse(candles, raw) {
            Ok(candle) => candle,
            Err(source) => {
                skip(
                    &mut quality,
                    line_number,
                    candle_reason(&source),
                    Kind::Invalid,
                );
                continue;
            }
        };
        let timestamp = candle.timestamp();
        if timestamp.rem_euclid(60) != 0 {
            skip(&mut quality, line_number, "misaligned", Kind::Invalid);
            continue;
        }
        if let Some(previous) = previous {
            if timestamp == previous {
                skip(&mut quality, line_number, "duplicate", Kind::Duplicate);
                continue;
            }
            if timestamp < previous {
                skip(&mut quality, line_number, "out_of_order", Kind::OutOfOrder);
                continue;
            }
        }
        cadence.observe(timestamp);
        previous = Some(timestamp);
        if candles == 0 {
            first_bar = timestamp as u64;
        }
        last_bar = timestamp as u64;
        if candles > 0 {
            content.push(b'\n');
        }
        content.extend_from_slice(candle.canonical_line().as_bytes());
        candles = candles.saturating_add(1);
    }

    if candles == 0 {
        return Err(IngestError::NoCandles);
    }
    if let Err(TimeframeError::SourceCadence { observed_seconds }) = cadence.require_m1() {
        return Err(IngestError::Cadence { observed_seconds });
    }

    quality.accepted = candles;
    let data_version = quantrule_api::Digest::sha256(&content);
    let bytes = content.len() as u64;

    Ok(TolerantIngested {
        dataset: Ingested {
            data_version,
            name: name.trim().to_owned(),
            candles,
            first_bar,
            last_bar,
            bytes,
            content,
        },
        quality,
    })
}

/// Parse a CSV file, skipping a bad row instead of failing the upload.
///
/// # Errors
///
/// Returns [`IngestError::Io`] when the file cannot be read, and every
/// [`IngestError`] that [`ingest_tolerant`] returns for the content.
pub fn ingest_tolerant_file(
    name: &str,
    path: &std::path::Path,
) -> Result<TolerantIngested, IngestError> {
    let file = std::fs::File::open(path).map_err(|error| IngestError::Io(error.to_string()))?;
    ingest_tolerant_reader(name, std::io::BufReader::new(file))
}

/// Parse a CSV held in memory, skipping a bad row instead of failing the upload.
///
/// # Errors
///
/// Returns [`IngestError`] for the whole-file failures above.
pub fn ingest_tolerant(name: &str, source: &[u8]) -> Result<TolerantIngested, IngestError> {
    ingest_tolerant_reader(name, std::io::Cursor::new(source))
}

enum Kind {
    Invalid,
    Duplicate,
    OutOfOrder,
    /// A row beyond the accepted-row cap. It has no dedicated counter; the
    /// report's `rejected` total carries it.
    Limit,
}

/// The stable reason code for an engine candle rejection.
///
/// The codes name the failing class, not the raw display text, so a client can
/// group a quality report without parsing prose.
fn candle_reason(error: &CandleError) -> &'static str {
    match error {
        CandleError::Timestamp(_) => "timestamp",
        CandleError::InvalidNumber { .. } | CandleError::NonFinite { .. } => "number",
        CandleError::NonPositivePrice { .. } => "price",
        CandleError::NegativeVolume => "volume",
        CandleError::HighBelowLow
        | CandleError::OpenAboveHigh
        | CandleError::CloseAboveHigh
        | CandleError::OpenBelowLow
        | CandleError::CloseBelowLow => "ohlc",
    }
}

fn skip(quality: &mut QualityReport, line: u64, reason: &str, kind: Kind) {
    quality.rejected = quality.rejected.saturating_add(1);
    if quality.skipped.len() < MAX_SKIPPED_DETAIL {
        quality.skipped.push(SkippedRow {
            line,
            reason: reason.to_owned(),
        });
    }
    match kind {
        Kind::Invalid => quality.invalid += 1,
        Kind::Duplicate => quality.duplicates += 1,
        Kind::OutOfOrder => quality.out_of_order += 1,
        Kind::Limit => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ingest::ingest;

    fn fixture() -> String {
        let mut text = String::from("date,open,high,low,close,volume\n");
        text.push_str("2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n");
        text.push_str("2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n");
        text.push_str("2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n");
        text.push_str("2024-01-01 00:02:30+00:00,100,101,99,100.5,10\n");
        text.push_str("2024-01-01 00:02:00+00:00,100,101,99,100.5,10\n");
        text.push_str("2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n");
        text.push_str("2024-01-01 00:03:00+00:00,100,90,95,99,10\n");
        text.push_str("2024-01-01 00:04:00+00:00,100,101,99,100.5,10\n");
        text
    }

    #[test]
    fn each_row_failure_is_counted_and_skipped() {
        let tolerant = ingest_tolerant("candles.csv", fixture().as_bytes()).expect("ingest");
        assert_eq!(tolerant.dataset.candles, 4);
        assert_eq!(tolerant.quality.rows_read, 8);
        assert_eq!(tolerant.quality.accepted, 4);
        assert_eq!(tolerant.quality.rejected, 4);
        assert_eq!(tolerant.quality.duplicates, 1);
        assert_eq!(tolerant.quality.out_of_order, 1);
        assert_eq!(tolerant.quality.invalid, 2);
        let reasons: Vec<&str> = tolerant
            .quality
            .skipped
            .iter()
            .map(|row| row.reason.as_str())
            .collect();
        assert_eq!(
            reasons,
            vec!["duplicate", "misaligned", "out_of_order", "ohlc"]
        );
        assert_eq!(tolerant.quality.skipped[0].line, 4);
    }

    #[test]
    fn the_identity_is_the_clean_rows_identity() {
        let tolerant = ingest_tolerant("candles.csv", fixture().as_bytes()).expect("ingest");
        let clean = "date,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:02:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:04:00+00:00,100,101,99,100.5,10\n";
        let strict = ingest("candles.csv", clean.as_bytes()).expect("strict");
        assert_eq!(tolerant.dataset.data_version, strict.data_version);
        assert_eq!(tolerant.dataset.content, strict.content);
    }

    #[test]
    fn a_mid_file_header_is_counted_and_skipped() {
        let csv = "date,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
null,100,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n";
        let tolerant = ingest_tolerant("x.csv", csv.as_bytes()).expect("ingest");
        assert_eq!(tolerant.dataset.candles, 2);
        assert_eq!(tolerant.quality.rows_read, 3);
        assert_eq!(tolerant.quality.accepted, 2);
        assert_eq!(tolerant.quality.rejected, 1);
        assert_eq!(tolerant.quality.invalid, 1);
        assert_eq!(tolerant.quality.skipped[0].line, 3);
        assert_eq!(tolerant.quality.skipped[0].reason, "unexpected_header");
    }

    #[test]
    fn a_seven_column_row_is_counted_and_skipped() {
        let csv = "date,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10,extra\n\
2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n";
        let tolerant = ingest_tolerant("x.csv", csv.as_bytes()).expect("ingest");
        assert_eq!(tolerant.dataset.candles, 1);
        assert_eq!(tolerant.quality.rows_read, 2);
        assert_eq!(tolerant.quality.accepted, 1);
        assert_eq!(tolerant.quality.rejected, 1);
        assert_eq!(tolerant.quality.invalid, 1);
        assert_eq!(tolerant.quality.skipped[0].reason, "field_count");
    }

    #[test]
    fn a_whole_bad_file_is_refused() {
        let csv = "date,open,high,low,close\nnot,a,candle\n";
        assert_eq!(
            ingest_tolerant("x.csv", csv.as_bytes()),
            Err(IngestError::NoCandles)
        );
    }

    #[test]
    fn a_coarse_source_is_not_tolerated() {
        let csv = "date,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:05:00+00:00,100,101,99,100.5,10\n";
        assert_eq!(
            ingest_tolerant("x.csv", csv.as_bytes()),
            Err(IngestError::Cadence {
                observed_seconds: 300
            })
        );
    }

    #[test]
    fn the_same_bytes_give_the_same_report() {
        assert_eq!(
            ingest_tolerant("x.csv", fixture().as_bytes()).expect("first"),
            ingest_tolerant("x.csv", fixture().as_bytes()).expect("second")
        );
    }

    #[test]
    fn a_long_line_is_skipped_and_the_next_row_is_read() {
        let mut bytes = vec![b'9'; MAX_LINE_BYTES + 10];
        bytes.push(b'\n');
        bytes.extend_from_slice(
            b"2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n",
        );
        let tolerant = ingest_tolerant("long.csv", &bytes).expect("ingest");
        assert_eq!(tolerant.dataset.candles, 2);
        assert_eq!(tolerant.quality.rows_read, 3);
        assert_eq!(tolerant.quality.rejected, 1);
        assert_eq!(tolerant.quality.invalid, 1);
        assert_eq!(tolerant.quality.skipped[0].line, 1);
        assert_eq!(tolerant.quality.skipped[0].reason, "line_too_long");
    }

    #[test]
    fn each_candle_rejection_has_a_stable_reason() {
        let csv = "date,open,high,low,close,volume\n\
not-a-date,100,101,99,100.5,10\n\
2024-01-01 00:00:00+00:00,abc,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,90,95,99,10\n\
2024-01-01 00:02:00+00:00,100,101,99,100.5,-1\n\
2024-01-01 00:03:00+00:00,0,0,0,0,10\n\
2024-01-01 00:04:00+00:00,100,101,99,100.5,10\n";
        let tolerant = ingest_tolerant("reasons.csv", csv.as_bytes()).expect("ingest");
        let reasons: Vec<&str> = tolerant
            .quality
            .skipped
            .iter()
            .map(|row| row.reason.as_str())
            .collect();
        assert_eq!(
            reasons,
            vec!["timestamp", "number", "ohlc", "volume", "price"]
        );
    }

    #[test]
    fn the_row_cap_skips_the_rest_and_keeps_the_counts_whole() {
        let csv = "2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:02:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:03:00+00:00,100,101,99,100.5,10\n";
        let tolerant = ingest_tolerant_reader_with_limit(
            "capped.csv",
            std::io::Cursor::new(csv.as_bytes()),
            2,
        )
        .expect("ingest");
        assert_eq!(tolerant.dataset.candles, 2);
        assert_eq!(tolerant.quality.rows_read, 4);
        assert_eq!(tolerant.quality.accepted, 2);
        assert_eq!(tolerant.quality.rejected, 2);
        assert_eq!(tolerant.quality.invalid, 0);
        let reasons: Vec<&str> = tolerant
            .quality
            .skipped
            .iter()
            .map(|row| row.reason.as_str())
            .collect();
        assert_eq!(reasons, vec!["row_limit", "row_limit"]);
    }

    #[test]
    fn the_skipped_detail_is_bounded_but_the_counts_are_not() {
        let mut csv = String::from("2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n");
        for minute in 1..=150 {
            csv.push_str(&format!(
                "2024-01-01 00:{:02}:00+00:00,1,1,1,1,1,1\n",
                minute % 60
            ));
        }
        let tolerant = ingest_tolerant("detail.csv", csv.as_bytes()).expect("ingest");
        assert_eq!(tolerant.dataset.candles, 1);
        assert_eq!(tolerant.quality.rows_read, 151);
        assert_eq!(tolerant.quality.rejected, 150);
        assert_eq!(tolerant.quality.skipped.len(), MAX_SKIPPED_DETAIL);
        assert_eq!(tolerant.quality.skipped[0].reason, "field_count");
    }

    #[test]
    fn every_emitted_reason_code_is_declared_in_the_client_contract() {
        use std::collections::BTreeSet;

        const CONTRACT: &str = include_str!("../../../contracts/client-surface.json");
        let contract: serde_json::Value =
            serde_json::from_str(CONTRACT).expect("the client contract is JSON");
        let declared: BTreeSet<String> = contract["views"]["SkippedRow"]["fields"]
            .as_array()
            .expect("SkippedRow fields")
            .iter()
            .find(|field| field["name"] == "reason")
            .expect("SkippedRow.reason")["values"]
            .as_array()
            .expect("SkippedRow.reason values")
            .iter()
            .map(|value| value.as_str().expect("a reason string").to_owned())
            .collect();

        let mut emitted = BTreeSet::new();
        let mut collect = |tolerant: TolerantIngested| {
            emitted.extend(tolerant.quality.skipped.into_iter().map(|row| row.reason));
        };

        collect(ingest_tolerant("main.csv", fixture().as_bytes()).expect("main"));
        let header_and_shape = "date,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
null,100,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:02:00+00:00,100,101,99,100.5,10,extra\n\
2024-01-01 00:03:00+00:00,100,101,99,100.5,10\n";
        collect(ingest_tolerant("shape.csv", header_and_shape.as_bytes()).expect("shape"));
        let candle_reasons = "date,open,high,low,close,volume\n\
not-a-date,100,101,99,100.5,10\n\
2024-01-01 00:00:00+00:00,abc,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,90,95,99,10\n\
2024-01-01 00:02:00+00:00,100,101,99,100.5,-1\n\
2024-01-01 00:03:00+00:00,0,0,0,0,10\n\
2024-01-01 00:04:00+00:00,100,101,99,100.5,10\n";
        collect(ingest_tolerant("reasons.csv", candle_reasons.as_bytes()).expect("reasons"));
        collect(
            ingest_tolerant_reader_with_limit(
                "capped.csv",
                std::io::Cursor::new(
                    b"2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
                      2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n"
                        .as_slice(),
                ),
                1,
            )
            .expect("row limit"),
        );
        let mut long = vec![b'9'; MAX_LINE_BYTES + 10];
        long.push(b'\n');
        long.extend_from_slice(
            b"2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
              2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n",
        );
        collect(ingest_tolerant("long.csv", &long).expect("long line"));

        assert_eq!(emitted, declared);
    }
}
