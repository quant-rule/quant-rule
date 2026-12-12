//! Uploaded CSV to a dataset identity.

use quantrule_api::Digest;
use quantrule_data::{
    Candle, CandleError, EXTENDED_SERIES, RawCandle, SourceCadence, TimeframeError,
};

/// The longest source line the service accepts, in bytes.
///
/// A canonical candle line is far shorter than this; the bound exists so a
/// malformed upload cannot make the service allocate a line as large as the
/// upload. A line over the bound is refused by the strict path and skipped with
/// the `line_too_long` reason by the tolerant path.
pub const MAX_LINE_BYTES: usize = 4 * 1024;

/// The most fields a source row may hold. OHLCV has five or six.
///
/// The line bound already caps a row's bytes; this makes the field-count rule
/// explicit before the row is split.
pub const MAX_FIELDS: usize = 6;

/// The maximum number of accepted candles in one upload.
///
/// It mirrors the data engine's extended-series bound, so a dataset is never
/// catalogued with more rows than a full-period model run can process.
pub const MAX_ROWS: u64 = EXTENDED_SERIES as u64;

/// A dataset that was ingested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingested {
    /// Content identity of the normalized candles.
    pub data_version: Digest,
    /// The name the upload carried.
    pub name: String,
    /// Candles in the dataset.
    pub candles: u64,
    /// First bar, Unix seconds UTC.
    pub first_bar: u64,
    /// Last bar, Unix seconds UTC.
    pub last_bar: u64,
    /// Size of the canonical form in bytes.
    pub bytes: u64,
    /// The canonical bytes that were hashed; these are the object contents.
    pub content: Vec<u8>,
}

/// Why an upload cannot become a dataset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IngestError {
    /// The name is blank.
    EmptyName,
    /// The upload is not UTF-8.
    NotUtf8,
    /// The upload holds no candles.
    NoCandles,
    /// The spooled upload could not be read.
    Io(String),
    /// A line does not have five or six fields.
    BadFields {
        /// One-based line number.
        line: usize,
    },
    /// A line is longer than [`MAX_LINE_BYTES`].
    LineTooLong {
        /// One-based line number.
        line: usize,
        /// The configured byte limit.
        limit: usize,
    },
    /// The input holds more accepted candles than [`MAX_ROWS`].
    TooManyRows {
        /// The configured row limit.
        limit: u64,
    },
    /// The first line looks like a header but is not the expected OHLCV header.
    BadHeader {
        /// One-based line number.
        line: usize,
    },
    /// A header-like line appears after the data has started.
    UnexpectedHeader {
        /// One-based line number.
        line: usize,
    },
    /// A candle was rejected by the engine.
    Candle {
        /// One-based line number.
        line: usize,
        /// The engine's reason.
        source: CandleError,
    },
    /// A timestamp is not aligned to a whole minute.
    Misaligned {
        /// One-based line number.
        line: usize,
        /// The rejected timestamp, Unix seconds UTC.
        timestamp: i64,
    },
    /// A timestamp repeats the previous bar.
    Duplicate {
        /// One-based line number.
        line: usize,
        /// The repeated timestamp, Unix seconds UTC.
        timestamp: i64,
    },
    /// A timestamp precedes the previous bar.
    OutOfOrder {
        /// One-based line number.
        line: usize,
        /// The rejected timestamp, Unix seconds UTC.
        timestamp: i64,
        /// The previous timestamp, Unix seconds UTC.
        previous: i64,
    },
    /// The rows are spaced as a coarser timeframe than M1.
    Cadence {
        /// The smallest spacing observed, in seconds.
        observed_seconds: i64,
    },
}

impl std::fmt::Display for IngestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyName => formatter.write_str("a dataset needs a name"),
            Self::NotUtf8 => formatter.write_str("the upload is not UTF-8"),
            Self::NoCandles => formatter.write_str("the upload holds no candles"),
            Self::Io(message) => write!(formatter, "the upload could not be read: {message}"),
            Self::BadFields { line } => write!(
                formatter,
                "line {line} does not have five or six fields; expected timestamp,open,high,low,close[,volume]"
            ),
            Self::LineTooLong { line, limit } => write!(
                formatter,
                "line {line} is longer than the {limit}-byte limit"
            ),
            Self::TooManyRows { limit } => write!(
                formatter,
                "the upload holds more than {limit} accepted candles"
            ),
            Self::BadHeader { line } => write!(
                formatter,
                "line {line} is not the expected OHLCV header; expected date|timestamp|time,open,high,low,close[,volume]"
            ),
            Self::UnexpectedHeader { line } => {
                write!(formatter, "line {line} is a header after the data started")
            }
            Self::Candle { line, source } => write!(formatter, "line {line}: {source}"),
            Self::Misaligned { line, timestamp } => write!(
                formatter,
                "line {line}: timestamp {timestamp} is not aligned to one minute"
            ),
            Self::Duplicate { line, timestamp } => {
                write!(
                    formatter,
                    "line {line}: timestamp {timestamp} repeats the previous bar"
                )
            }
            Self::OutOfOrder {
                line,
                timestamp,
                previous,
            } => write!(
                formatter,
                "line {line}: timestamp {timestamp} precedes {previous}"
            ),
            Self::Cadence { observed_seconds } => write!(
                formatter,
                "the source cadence is {observed_seconds}s, not 60s"
            ),
        }
    }
}

impl std::error::Error for IngestError {}

/// Parse, validate, and identify a spooled CSV upload.
///
/// The spool keeps the receipt bounded; this step still materializes the
/// canonical bytes because the object-store contract takes a byte vector.
///
/// # Errors
///
/// Returns [`IngestError::Io`] when the spool cannot be read, and every
/// [`IngestError`] that [`ingest`] returns for the content.
pub fn ingest_file(name: &str, path: &std::path::Path) -> Result<Ingested, IngestError> {
    let file = std::fs::File::open(path).map_err(|error| IngestError::Io(error.to_string()))?;
    ingest_reader(name, std::io::BufReader::new(file))
}

/// Parse, validate, and identify a CSV upload from a buffered reader.
///
/// The reader is consumed one line at a time and the canonical bytes are built
/// in place, so the upload size does not become a second or third in-memory
/// copy. The returned content is still the one object-store payload.
///
/// # Errors
///
/// Returns [`IngestError::Io`] when a line cannot be read, and every
/// [`IngestError`] that [`ingest`] returns for the content.
pub fn ingest_reader<R: std::io::BufRead>(name: &str, reader: R) -> Result<Ingested, IngestError> {
    ingest_reader_with_limit(name, reader, MAX_ROWS)
}

/// The bounded form of [`ingest_reader`]; the limit is a parameter so a test
/// can prove the cap without a 600,001-row fixture.
fn ingest_reader_with_limit<R: std::io::BufRead>(
    name: &str,
    mut reader: R,
    limit: u64,
) -> Result<Ingested, IngestError> {
    if name.trim().is_empty() {
        return Err(IngestError::EmptyName);
    }

    let mut content = Vec::new();
    let mut candles = 0_u64;
    let mut first_bar = 0_u64;
    let mut last_bar = 0_u64;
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
            return Err(IngestError::LineTooLong {
                line: line_number,
                limit: MAX_LINE_BYTES,
            });
        }
        let line = std::str::from_utf8(&buffer).map_err(|_| IngestError::NotUtf8)?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        match shape.classify(&fields) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(ShapeError::BadHeader) => {
                return Err(IngestError::BadHeader { line: line_number });
            }
            Err(ShapeError::BadFields) => {
                return Err(IngestError::BadFields { line: line_number });
            }
            Err(ShapeError::UnexpectedHeader) => {
                return Err(IngestError::UnexpectedHeader { line: line_number });
            }
        }
        if candles >= limit {
            return Err(IngestError::TooManyRows { limit });
        }
        let raw = RawCandle {
            date: fields[0],
            open: fields[1],
            high: fields[2],
            low: fields[3],
            close: fields[4],
            volume: fields.get(5).copied(),
        };
        let candle = Candle::parse(candles, raw).map_err(|source| IngestError::Candle {
            line: line_number,
            source,
        })?;
        let timestamp = candle.timestamp();
        if timestamp.rem_euclid(60) != 0 {
            return Err(IngestError::Misaligned {
                line: line_number,
                timestamp,
            });
        }
        if let Some(previous) = previous {
            if timestamp == previous {
                return Err(IngestError::Duplicate {
                    line: line_number,
                    timestamp,
                });
            }
            if timestamp < previous {
                return Err(IngestError::OutOfOrder {
                    line: line_number,
                    timestamp,
                    previous,
                });
            }
        }
        cadence.observe(timestamp);
        previous = Some(timestamp);
        if content.is_empty() {
            first_bar = timestamp as u64;
        }
        last_bar = timestamp as u64;
        candles = candles.saturating_add(1);
        if candles > 1 {
            content.push(b'\n');
        }
        content.extend_from_slice(candle.canonical_line().as_bytes());
    }

    if candles == 0 {
        return Err(IngestError::NoCandles);
    }
    if let Err(TimeframeError::SourceCadence { observed_seconds }) = cadence.require_m1() {
        return Err(IngestError::Cadence { observed_seconds });
    }

    let data_version = Digest::sha256(&content);
    let bytes = content.len() as u64;

    Ok(Ingested {
        data_version,
        name: name.trim().to_owned(),
        candles,
        first_bar,
        last_bar,
        bytes,
        content,
    })
}

/// Parse, validate, and identify a CSV upload held in memory.
///
/// # Errors
///
/// Returns [`IngestError`] when the name is blank, the bytes are not UTF-8, no
/// candle remains, a line is short, or the engine rejects a candle.
pub fn ingest(name: &str, source: &[u8]) -> Result<Ingested, IngestError> {
    ingest_reader(name, std::io::Cursor::new(source))
}

/// One line read under a byte bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SourceLine {
    /// Whether the line's content exceeded the bound. The rest of the line was
    /// consumed so the next read starts at the next row.
    pub(crate) truncated: bool,
}

/// Read one line into `buffer`, bounded by `limit` content bytes.
///
/// Unlike [`std::io::BufRead::read_until`], the buffer never grows past the
/// bound: an over-long line is drained from the reader but only the bounded
/// prefix is retained. The boolean on the result says whether the line was
/// longer than the limit, so the caller can refuse or skip it by line number.
pub(crate) fn read_source_line<R: std::io::BufRead>(
    reader: &mut R,
    buffer: &mut Vec<u8>,
    limit: usize,
) -> std::io::Result<Option<SourceLine>> {
    buffer.clear();
    let capacity = limit.saturating_add(1);
    let mut total = 0_usize;
    let mut saw_newline = false;
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            break;
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let taken = newline.map_or(available.len(), |position| position + 1);
        let room = capacity.saturating_sub(buffer.len());
        let copy = taken.min(room);
        buffer.extend_from_slice(&available[..copy]);
        total = total.saturating_add(taken);
        if newline.is_some() {
            saw_newline = true;
        }
        reader.consume(taken);
        if newline.is_some() {
            break;
        }
    }
    if total == 0 {
        return Ok(None);
    }
    let content = total.saturating_sub(usize::from(saw_newline));
    Ok(Some(SourceLine {
        truncated: content > limit,
    }))
}

/// Why a line does not match the CSV shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShapeError {
    /// The first header-like line is not the expected OHLCV header.
    BadHeader,
    /// A data row does not have five or six fields.
    BadFields,
    /// A header-like line appears after the first header or data row.
    UnexpectedHeader,
}

/// The header and row-arity state machine shared by strict and tolerant ingest.
#[derive(Debug, Default)]
pub(crate) struct CsvShape {
    columns: Option<usize>,
    header_seen: bool,
    data_seen: bool,
}

impl CsvShape {
    /// Starts with no header and no data row.
    pub(crate) const fn new() -> Self {
        Self {
            columns: None,
            header_seen: false,
            data_seen: false,
        }
    }

    /// Classifies one line. Returns `true` for a header, `false` for a data row.
    ///
    /// Only the first non-empty line may be a header. A header sets the expected
    /// arity; a headerless first data row sets it instead. Every later row must
    /// match that arity.
    pub(crate) fn classify(&mut self, fields: &[&str]) -> Result<bool, ShapeError> {
        if fields.len() > MAX_FIELDS && !looks_like_header(fields) {
            return Err(ShapeError::BadFields);
        }
        if looks_like_header(fields) {
            if self.header_seen || self.data_seen {
                return Err(ShapeError::UnexpectedHeader);
            }
            let Some(columns) = header_columns(fields) else {
                return Err(ShapeError::BadHeader);
            };
            self.header_seen = true;
            self.columns = Some(columns);
            return Ok(true);
        }
        let columns = fields.len();
        if columns != 5 && columns != 6 {
            return Err(ShapeError::BadFields);
        }
        if let Some(expected) = self.columns
            && expected != columns
        {
            return Err(ShapeError::BadFields);
        }
        self.columns = Some(columns);
        self.data_seen = true;
        Ok(false)
    }
}

/// A header's first cell is a word such as `date`. A timestamp contains digits,
/// so a malformed date is a data row, not a header.
fn looks_like_header(fields: &[&str]) -> bool {
    fields
        .first()
        .is_some_and(|first| !first.is_empty() && first.chars().all(|c| c.is_ascii_alphabetic()))
}

/// Returns the header arity when every name is the expected OHLCV name.
///
/// `date`, `timestamp`, and `time` are accepted for the first column; the four
/// price columns and `volume` are fixed. A five-column header has no volume.
fn header_columns(fields: &[&str]) -> Option<usize> {
    let timestamp = fields.first().is_some_and(|value| {
        value.eq_ignore_ascii_case("date")
            || value.eq_ignore_ascii_case("timestamp")
            || value.eq_ignore_ascii_case("time")
    });
    if !timestamp {
        return None;
    }
    let names = ["open", "high", "low", "close", "volume"];
    match fields.len() {
        6 if fields[1..]
            .iter()
            .zip(names)
            .all(|(actual, expected)| actual.eq_ignore_ascii_case(expected)) =>
        {
            Some(6)
        }
        5 if fields[1..]
            .iter()
            .zip(&names[..4])
            .all(|(actual, expected)| actual.eq_ignore_ascii_case(expected)) =>
        {
            Some(5)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSV: &str = "date,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100.0,101.0,99.0,100.5,10\n\
2024-01-01 00:01:00+00:00,100.5,101.5,100.0,101.0,12\n";

    #[test]
    fn an_upload_becomes_a_dataset() {
        let dataset = ingest("candles.csv", CSV.as_bytes()).expect("ingest");
        assert_eq!(dataset.name, "candles.csv");
        assert_eq!(dataset.candles, 2);
        assert_eq!(dataset.first_bar, 1_704_067_200);
        assert_eq!(dataset.last_bar, 1_704_067_260);
        assert!(dataset.data_version.to_string().starts_with("sha256:"));
    }

    #[test]
    fn the_content_is_the_canonical_form() {
        let dataset = ingest("candles.csv", CSV.as_bytes()).expect("ingest");
        assert_eq!(
            dataset.content,
            b"1704067200,100,101,99,100.5,10\n1704067260,100.5,101.5,100,101,12"
        );
        assert_eq!(dataset.data_version, Digest::sha256(&dataset.content));
        assert_eq!(dataset.bytes, dataset.content.len() as u64);
    }

    #[test]
    fn the_data_version_is_golden() {
        let dataset = ingest("candles.csv", CSV.as_bytes()).expect("ingest");
        assert_eq!(
            dataset.data_version.to_string(),
            "sha256:ae392d2b27fd6960a4d9af79e68a5ad67786a6494c3bb0127aa394e153bbd934"
        );
    }

    #[test]
    fn the_same_bytes_give_the_same_version() {
        let first = ingest("a.csv", CSV.as_bytes()).expect("first");
        let second = ingest("b.csv", CSV.as_bytes()).expect("second");
        assert_eq!(first.data_version, second.data_version);
    }

    #[test]
    fn a_changed_price_changes_the_version() {
        let changed = CSV.replace("101.0", "101.25");
        let first = ingest("a.csv", CSV.as_bytes()).expect("first");
        let second = ingest("a.csv", changed.as_bytes()).expect("second");
        assert_ne!(first.data_version, second.data_version);
    }

    #[test]
    fn the_header_is_skipped() {
        let dataset = ingest("candles.csv", CSV.as_bytes()).expect("ingest");
        assert_eq!(dataset.candles, 2);
    }

    #[test]
    fn a_seven_column_header_is_refused() {
        let csv = "date,open,high,low,close,adj_close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,99.9,10\n";
        assert_eq!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::BadHeader { line: 1 })
        );
    }

    #[test]
    fn a_wrong_header_is_refused() {
        let csv = "date,open,high,low,close,vol\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n";
        assert_eq!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::BadHeader { line: 1 })
        );
    }

    #[test]
    fn a_seven_column_row_is_refused() {
        let csv = "date,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10,extra\n";
        assert_eq!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::BadFields { line: 2 })
        );
    }

    #[test]
    fn a_mid_file_header_is_refused() {
        let csv = "date,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
null,100,101,99,100.5,10\n";
        assert_eq!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::UnexpectedHeader { line: 3 })
        );
    }

    #[test]
    fn a_timestamp_header_is_accepted() {
        let csv = "timestamp,open,high,low,close,volume\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n";
        let dataset = ingest("x.csv", csv.as_bytes()).expect("the timestamp header is accepted");
        assert_eq!(dataset.candles, 1);
    }

    #[test]
    fn a_timestamp_with_letters_is_not_a_header() {
        let csv = "2024-01-01T00:00:00Z,100,101,99,100.5,10\n";
        assert!(matches!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::Candle { .. })
        ));
    }

    #[test]
    fn a_bad_line_is_reported_with_its_number() {
        let broken = "date,open,high,low,close\n2024-01-01 00:00:00+00:00,100,90,95,99\n";
        match ingest("x.csv", broken.as_bytes()) {
            Err(IngestError::Candle { line, .. }) => assert_eq!(line, 2),
            other => panic!("expected a candle error, got {other:?}"),
        }
    }

    #[test]
    fn an_empty_upload_is_refused() {
        assert_eq!(ingest("x.csv", b""), Err(IngestError::NoCandles));
        assert_eq!(ingest("  ", b"x"), Err(IngestError::EmptyName));
    }

    #[test]
    fn non_utf8_is_refused() {
        assert_eq!(ingest("x.csv", &[0xff, 0xfe]), Err(IngestError::NotUtf8));
    }

    #[test]
    fn an_absent_volume_is_kept_absent() {
        let csv = "2024-01-01 00:00:00+00:00,100,101,99,100\n";
        let dataset = ingest("x.csv", csv.as_bytes()).expect("ingest");
        assert_eq!(dataset.candles, 1);
    }
    #[test]
    fn a_coarse_source_is_refused() {
        let csv = "2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:05:00+00:00,100,101,99,100.5,10\n";
        assert_eq!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::Cadence {
                observed_seconds: 300
            })
        );
    }

    #[test]
    fn an_out_of_order_row_is_refused() {
        let csv = "2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n";
        assert_eq!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::OutOfOrder {
                line: 2,
                timestamp: 1_704_067_200,
                previous: 1_704_067_260,
            })
        );
    }

    #[test]
    fn a_duplicate_row_is_refused() {
        let csv = "2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n";
        assert_eq!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::Duplicate {
                line: 2,
                timestamp: 1_704_067_200,
            })
        );
    }

    #[test]
    fn a_misaligned_row_is_refused() {
        let csv = "2024-01-01 00:00:30+00:00,100,101,99,100.5,10\n";
        assert_eq!(
            ingest("x.csv", csv.as_bytes()),
            Err(IngestError::Misaligned {
                line: 1,
                timestamp: 1_704_067_230,
            })
        );
    }

    #[test]
    fn a_gap_is_accepted_while_one_adjacent_pair_is_one_minute() {
        let csv = "2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:10:00+00:00,100,101,99,100.5,10\n";
        let dataset = ingest("x.csv", csv.as_bytes()).expect("a sparse M1 source is valid");
        assert_eq!(dataset.candles, 3);
    }

    #[test]
    fn a_streamed_upload_matches_the_in_memory_identity() {
        let mut csv = String::from("date,open,high,low,close,volume\n");
        for offset in 0..10_000 {
            let day = offset / 1_440 + 1;
            let hour = (offset % 1_440) / 60;
            let minute = offset % 60;
            csv.push_str(&format!(
                "2024-01-{day:02} {hour:02}:{minute:02}:00+00:00,100,101,99,100.5,10\n"
            ));
        }
        let streamed = ingest_reader("large.csv", std::io::Cursor::new(csv.as_bytes()))
            .expect("the streamed upload");
        let held = ingest("large.csv", csv.as_bytes()).expect("the in-memory upload");
        assert_eq!(streamed.data_version, held.data_version);
        assert_eq!(streamed.content, held.content);
        assert_eq!(streamed.candles, 10_000);
    }

    #[test]
    fn a_streamed_upload_still_refuses_invalid_utf8() {
        let bytes = b"2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\xff\n";
        assert_eq!(
            ingest_reader("bad.csv", std::io::Cursor::new(bytes)),
            Err(IngestError::NotUtf8)
        );
    }

    #[test]
    fn a_line_over_the_byte_limit_is_refused() {
        let mut bytes = vec![b'1'; MAX_LINE_BYTES + 1];
        bytes.extend_from_slice(b"\n2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n");
        assert_eq!(
            ingest("long.csv", &bytes),
            Err(IngestError::LineTooLong {
                line: 1,
                limit: MAX_LINE_BYTES,
            })
        );
    }

    #[test]
    fn a_row_over_the_field_limit_is_refused() {
        let mut line = String::new();
        for _ in 0..=MAX_FIELDS {
            line.push_str("1,");
        }
        line.pop();
        line.push('\n');
        assert_eq!(
            ingest("fields.csv", line.as_bytes()),
            Err(IngestError::BadFields { line: 1 })
        );
    }

    #[test]
    fn the_row_cap_is_the_extended_series_cap_and_is_enforced() {
        assert_eq!(MAX_ROWS, quantrule_data::EXTENDED_SERIES as u64);
        let csv = "2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:01:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:02:00+00:00,100,101,99,100.5,10\n\
2024-01-01 00:03:00+00:00,100,101,99,100.5,10\n";
        assert_eq!(
            ingest_reader_with_limit("capped.csv", std::io::Cursor::new(csv.as_bytes()), 3),
            Err(IngestError::TooManyRows { limit: 3 })
        );
    }
}
