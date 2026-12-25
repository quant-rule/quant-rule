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

/// The declared timestamp convention from model provenance, defaulting to
/// `open` for legacy bundles that predate the field.
pub(super) fn timestamp_convention(bytes: Option<&[u8]>) -> String {
    bytes
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(bytes).ok())
        .and_then(|value| {
            value
                .get("timestamp_convention")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .filter(|value| value == "close")
        .unwrap_or_else(|| "open".to_owned())
}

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
    let columns: Vec<&str> = header.split(',').collect();
    let index = |name: &str| {
        columns
            .iter()
            .position(|column| *column == name)
            .ok_or_else(|| format!("readings.csv has no {name} column"))
    };
    let timeframe_index = index("timeframe_secs")?;
    let timestamp_index = index("timestamp")?;
    let close_index = index("close")?;
    let mut candles = Vec::new();
    for (row, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() <= timeframe_index.max(timestamp_index).max(close_index) {
            return Err(format!("readings.csv row {} is short", row + 2));
        }
        let row_timeframe: u64 = fields[timeframe_index]
            .parse()
            .map_err(|_| format!("readings.csv row {} has invalid timeframe", row + 2))?;
        if row_timeframe != timeframe_secs {
            continue;
        }
        let raw_time: i64 = fields[timestamp_index]
            .parse()
            .map_err(|_| format!("readings.csv row {} has invalid timestamp", row + 2))?;
        let time = if timestamp_convention == "close" {
            let interval = i64::try_from(timeframe_secs).unwrap_or(i64::MAX);
            raw_time.saturating_sub(interval)
        } else {
            raw_time
        };
        let close: f64 = fields[close_index]
            .parse()
            .map_err(|_| format!("readings.csv row {} has invalid close", row + 2))?;
        candles.push(quantrule_research::analysis::Candle { time, close });
    }
    candles.sort_by_key(|candle| candle.time);
    Ok(candles)
}
