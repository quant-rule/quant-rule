//! The shared readings CSV and timeframe parsers for the run read models.
//!
//! The chart and analysis routes read the same `model/readings.csv` columns and
//! the same timeframe ladder. One parser keeps a column or ladder change from
//! drifting between the two read models.

pub(super) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub(super) fn timeframe_seconds(code: &str) -> Option<u64> {
    Some(match code {
        "1m" => 60,
        "5m" => 300,
        "15m" => 900,
        "30m" => 1_800,
        "1h" => 3_600,
        "2h" => 7_200,
        "4h" => 14_400,
        "6h" => 21_600,
        "12h" => 43_200,
        "1d" => 86_400,
        "1w" => 604_800,
        _ => return None,
    })
}

/// The declared timestamp convention from model provenance.
///
/// An absent field is legacy provenance and defaults to `open`; any other
/// token is returned verbatim so [`parse_candles`] rejects it instead of
/// silently shifting bar times.
pub(super) fn timestamp_convention(bytes: Option<&[u8]>) -> String {
    let Some(bytes) = bytes else {
        return "open".to_owned();
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return "invalid:provenance-json".to_owned();
    };
    let Some(object) = value.as_object() else {
        return "invalid:provenance-shape".to_owned();
    };
    match object.get("timestamp_convention") {
        None => "open".to_owned(),
        Some(serde_json::Value::String(token)) => token.clone(),
        Some(_) => "invalid:non-string".to_owned(),
    }
}

#[cfg(test)]
pub(super) fn parse_candles(
    bytes: &[u8],
    timeframe_secs: u64,
    timestamp_convention: &str,
) -> Result<Vec<quantrule_research::analysis::Candle>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| String::from("readings.csv has no header"))?;
    let (close_convention, interval, columns) =
        prepare_columns(header, timeframe_secs, timestamp_convention)?;
    let mut candles = Vec::new();
    for (row, line) in lines.enumerate() {
        push_candle_line(
            line,
            row + 2,
            &columns,
            timeframe_secs,
            close_convention,
            interval,
            &mut candles,
        )?;
    }
    candles.sort_by_key(|candle| candle.time);
    Ok(candles)
}

/// Stream a staged `readings.csv` file and project only the columns analysis
/// and charts need (`timeframe_secs`, `timestamp`, `close`).
pub(super) fn parse_candles_file(
    path: &std::path::Path,
    timeframe_secs: u64,
    timestamp_convention: &str,
) -> Result<Vec<quantrule_research::analysis::Candle>, String> {
    use std::io::BufRead;

    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let mut reader = std::io::BufReader::new(file);
    let mut line = String::new();
    if reader
        .read_line(&mut line)
        .map_err(|error| error.to_string())?
        == 0
    {
        return Err(String::from("readings.csv has no header"));
    }
    let header = line.trim_end_matches(['\r', '\n']);
    let (close_convention, interval, columns) =
        prepare_columns(header, timeframe_secs, timestamp_convention)?;
    let mut candles = Vec::new();
    let mut row = 1usize;
    loop {
        line.clear();
        if reader
            .read_line(&mut line)
            .map_err(|error| error.to_string())?
            == 0
        {
            break;
        }
        row += 1;
        let text = line.trim_end_matches(['\r', '\n']);
        push_candle_line(
            text,
            row,
            &columns,
            timeframe_secs,
            close_convention,
            interval,
            &mut candles,
        )?;
    }
    candles.sort_by_key(|candle| candle.time);
    Ok(candles)
}

struct CandleColumns {
    timeframe: usize,
    timestamp: usize,
    close: usize,
}

fn prepare_columns(
    header: &str,
    timeframe_secs: u64,
    timestamp_convention: &str,
) -> Result<(bool, i64, CandleColumns), String> {
    let close_convention = match timestamp_convention {
        "open" => false,
        "close" => true,
        other => {
            return Err(format!(
                "model provenance has an invalid timestamp_convention {other:?}"
            ));
        }
    };
    let interval = i64::try_from(timeframe_secs).unwrap_or(i64::MAX);
    let columns: Vec<&str> = header.split(',').collect();
    let index = |name: &str| {
        columns
            .iter()
            .position(|column| *column == name)
            .ok_or_else(|| format!("readings.csv has no {name} column"))
    };
    Ok((
        close_convention,
        interval,
        CandleColumns {
            timeframe: index("timeframe_secs")?,
            timestamp: index("timestamp")?,
            close: index("close")?,
        },
    ))
}

fn push_candle_line(
    line: &str,
    row: usize,
    columns: &CandleColumns,
    timeframe_secs: u64,
    close_convention: bool,
    interval: i64,
    candles: &mut Vec<quantrule_research::analysis::Candle>,
) -> Result<(), String> {
    if line.trim().is_empty() {
        return Ok(());
    }
    let mut fields = line.split(',');
    let max_index = columns.timeframe.max(columns.timestamp).max(columns.close);
    let mut selected = [None; 3];
    for (index, field) in fields.by_ref().enumerate() {
        if index == columns.timeframe {
            selected[0] = Some(field);
        }
        if index == columns.timestamp {
            selected[1] = Some(field);
        }
        if index == columns.close {
            selected[2] = Some(field);
        }
        if index == max_index {
            break;
        }
    }
    let (Some(raw_timeframe), Some(raw_timestamp), Some(raw_close)) =
        (selected[0], selected[1], selected[2])
    else {
        return Err(format!("readings.csv row {row} is short"));
    };
    let row_timeframe: u64 = raw_timeframe
        .parse()
        .map_err(|_| format!("readings.csv row {row} has invalid timeframe"))?;
    if row_timeframe != timeframe_secs {
        return Ok(());
    }
    let raw_time: i64 = raw_timestamp
        .parse()
        .map_err(|_| format!("readings.csv row {row} has invalid timestamp"))?;
    let time = if close_convention {
        raw_time.saturating_sub(interval)
    } else {
        raw_time
    };
    let close: f64 = raw_close
        .parse()
        .map_err(|_| format!("readings.csv row {row} has invalid close"))?;
    candles.push(quantrule_research::analysis::Candle { time, close });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{parse_candles, timestamp_convention};

    #[test]
    fn timestamp_convention_defaults_only_for_absent_legacy_provenance() {
        assert_eq!(timestamp_convention(None), "open");
        assert_eq!(timestamp_convention(Some(b"{}")), "open");
        assert_eq!(
            timestamp_convention(Some(br#"{"timestamp_convention":"open"}"#)),
            "open"
        );
        assert_eq!(
            timestamp_convention(Some(br#"{"timestamp_convention":"close"}"#)),
            "close"
        );
        assert_eq!(
            timestamp_convention(Some(br#"{"timestamp_convention":"sideways"}"#)),
            "sideways"
        );
        assert_ne!(
            timestamp_convention(Some(br#"{"timestamp_convention":1}"#)),
            "open"
        );
        assert_ne!(timestamp_convention(Some(b"not-json")), "open");
    }

    #[test]
    fn invalid_timestamp_convention_fails_closed_in_parse() {
        let csv = "timeframe_secs,timestamp,close\n60,120,100\n";
        let invalid = timestamp_convention(Some(br#"{"timestamp_convention":"sideways"}"#));
        assert!(parse_candles(csv.as_bytes(), 60, &invalid).is_err());

        let malformed = timestamp_convention(Some(b"not-json"));
        assert!(parse_candles(csv.as_bytes(), 60, &malformed).is_err());

        let open = timestamp_convention(Some(b"{}"));
        let candles = parse_candles(csv.as_bytes(), 60, &open).expect("legacy open convention");
        assert_eq!(candles.len(), 1);
        assert_eq!(candles[0].time, 120);

        let close = timestamp_convention(Some(br#"{"timestamp_convention":"close"}"#));
        let candles = parse_candles(csv.as_bytes(), 60, &close).expect("close convention");
        assert_eq!(candles[0].time, 60);
    }
}
