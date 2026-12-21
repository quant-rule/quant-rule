//! Extract prepared observations from a published model bundle for one cell.
//!
//! The extractor reads only `readings.csv` from the published bundle, uses the
//! frozen metric functions, purges incomplete/gap-crossing/year-crossing forward
//! windows, and never reads an outcome from the future beyond the declared
//! horizon. It performs no I/O on a source file and never computes a model.

use std::fs;
use std::path::Path;

use super::{
    Cell, MatchPoint, Observation, StratumKey, block_id, block_len, forward_range_atr,
    forward_return_atr, match_points, segment_range_atr, segment_return_atr,
};
use crate::improvement::store;

/// The extracted observations for one cell.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedCell {
    /// Whether the cell is a matched event-control contrast.
    pub matched: bool,
    /// Observations in extraction order.
    pub observations: Vec<Observation>,
    /// Candidate entries excluded by the continuity/year purge.
    pub purged: usize,
    /// Events with no matched control.
    pub unmatched_events: usize,
}

pub(super) struct Bar {
    bar: usize,
    timestamp: i64,
    high: f64,
    low: f64,
    close: f64,
    atr: Option<f64>,
    rvol_fast: Option<f64>,
}

fn read_csv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| format!("{} is empty", path.display()))?;
    let header = header
        .split(',')
        .map(|value| value.trim().to_owned())
        .collect::<Vec<_>>();
    let mut rows = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let row = line
            .split(',')
            .map(|value| value.trim().to_owned())
            .collect::<Vec<_>>();
        if row.len() != header.len() {
            return Err(format!(
                "{} has a row with the wrong field count",
                path.display()
            ));
        }
        rows.push(row);
    }
    Ok((header, rows))
}

fn column(header: &[String], name: &str, path: &Path) -> Result<usize, String> {
    header
        .iter()
        .position(|column| column == name)
        .ok_or_else(|| format!("{} has no {name} column", path.display()))
}

fn parse_f64(value: &str, path: &Path, name: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| format!("{} has a non-finite {name}", path.display()))
}

fn parse_optional_f64(value: &str) -> Option<f64> {
    if value.is_empty() {
        return None;
    }
    value.parse::<f64>().ok().filter(|value| value.is_finite())
}

pub(super) fn load_bars(path: &Path, timeframe_secs: i64) -> Result<Vec<Bar>, String> {
    let readings = path.join("readings.csv");
    let (header, rows) = read_csv(&readings)?;
    let tf = column(&header, "timeframe_secs", &readings)?;
    let bar = column(&header, "bar", &readings)?;
    let timestamp = column(&header, "timestamp", &readings)?;
    let high = column(&header, "high", &readings)?;
    let low = column(&header, "low", &readings)?;
    let close = column(&header, "close", &readings)?;
    let atr = column(&header, "atr", &readings)?;
    let rvol_fast = column(&header, "rvol_fast", &readings)?;
    let mut bars = Vec::new();
    for row in rows {
        let row_tf = row[tf]
            .parse::<i64>()
            .map_err(|_| format!("{} has a non-integer timeframe_secs", readings.display()))?;
        if row_tf != timeframe_secs {
            continue;
        }
        let bar_index = row[bar]
            .parse::<usize>()
            .map_err(|_| format!("{} has a non-integer bar", readings.display()))?;
        let open_time = row[timestamp]
            .parse::<i64>()
            .map_err(|_| format!("{} has a non-integer timestamp", readings.display()))?;
        let atr_value = parse_optional_f64(&row[atr]);
        bars.push(Bar {
            bar: bar_index,
            timestamp: open_time,
            high: parse_f64(&row[high], &readings, "high")?,
            low: parse_f64(&row[low], &readings, "low")?,
            close: parse_f64(&row[close], &readings, "close")?,
            atr: atr_value,
            rvol_fast: parse_optional_f64(&row[rvol_fast]),
        });
    }
    bars.sort_by_key(|bar| bar.bar);
    for pair in bars.windows(2) {
        if pair[0].bar == pair[1].bar {
            return Err(format!(
                "{} has duplicate bar {}",
                readings.display(),
                pair[0].bar
            ));
        }
    }
    Ok(bars)
}

fn year_from_timestamp(timestamp: i64) -> i64 {
    let days = timestamp.div_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    if month <= 2 { year + 1 } else { year }
}

fn window(bars: &[Bar], entry_bar: usize, forward_bars: usize) -> Option<&[Bar]> {
    let start = bars.binary_search_by_key(&entry_bar, |bar| bar.bar).ok()?;
    let end = start.checked_add(forward_bars)?;
    let slice = bars.get(start..=end)?;
    for (offset, bar) in slice.iter().enumerate() {
        if bar.bar != entry_bar + offset {
            return None;
        }
    }
    Some(slice)
}

fn outcome(cell: &Cell, slice: &[Bar]) -> Option<f64> {
    let entry = &slice[0];
    let atr = entry.atr.filter(|value| *value > 0.0)?;
    let closes = slice.iter().map(|bar| bar.close).collect::<Vec<_>>();
    let highs = slice.iter().map(|bar| bar.high).collect::<Vec<_>>();
    let lows = slice.iter().map(|bar| bar.low).collect::<Vec<_>>();
    let horizon = slice.len().saturating_sub(1);
    match cell.metric.as_str() {
        "abs_return_atr" => forward_return_atr(&closes, atr, 0, horizon),
        "range_atr" => forward_range_atr(&highs, &lows, atr, 0, horizon),
        "segment_return_atr" => {
            let (a, b) = cell.interval?;
            if horizon < b {
                return None;
            }
            segment_return_atr(&closes, atr, 0, a, b)
        }
        "segment_range_atr" => {
            let (a, b) = cell.interval?;
            if horizon < b {
                return None;
            }
            segment_range_atr(&highs, &lows, atr, 0, a, b)
        }
        _ => None,
    }
}

fn forward_bars(cell: &Cell) -> Option<usize> {
    if matches!(
        cell.metric.as_str(),
        "segment_return_atr" | "segment_range_atr"
    ) {
        cell.interval.map(|(_, b)| b)
    } else {
        usize::try_from(cell.horizon_bars).ok()
    }
}

pub(super) fn is_a_cell(cell: &Cell) -> bool {
    cell.experiment == 'A' || cell.cell_id.contains("-A-")
}

fn a_observation(
    cell: &Cell,
    instrument: &str,
    year: i64,
    entry: &Bar,
    value: f64,
) -> Option<Observation> {
    let cutpoints = cell
        .cutpoints_by_instrument
        .get(instrument)
        .map(Vec::as_slice)
        .unwrap_or(cell.cutpoints.as_slice());
    let rvol = entry.rvol_fast?;
    if cutpoints.len() != 4 {
        return None;
    }
    let group = if rvol < cutpoints[0] {
        0_u8
    } else if rvol < cutpoints[1] {
        1
    } else if rvol < cutpoints[2] {
        2
    } else if rvol < cutpoints[3] {
        3
    } else {
        4
    };
    let positive = match group {
        4 => true,
        0 => false,
        _ => return None,
    };
    Some(Observation {
        stratum: StratumKey {
            instrument: instrument.to_owned(),
            year: i32::try_from(year).ok()?,
            timeframe: cell.timeframe_secs,
        },
        block_id: block_id(
            entry.bar as u64,
            block_len(cell.experiment, cell.timeframe_secs),
        ),
        bar_index: entry.bar as u64,
        positive,
        value,
    })
}

/// Loaded published bars for the two characterization timeframes.
pub(super) struct BundleBars {
    h1: Vec<Bar>,
    m15: Vec<Bar>,
}

pub(super) fn load_bundle_bars(bundle: &Path) -> Result<BundleBars, String> {
    Ok(BundleBars {
        h1: load_bars(bundle, 3600)?,
        m15: load_bars(bundle, 900)?,
    })
}

/// Extract observations for one protocol cell from one model bundle directory.
///
/// `instrument` is the canonical provenance instrument id; it is never derived
/// from a bundle or file label.
pub fn extract_cell(cell: &Cell, bundle: &Path, instrument: &str) -> Result<ExtractedCell, String> {
    let loaded = load_bundle_bars(bundle)?;
    extract_cell_with_bars(cell, &loaded, instrument)
}

pub(super) fn extract_cell_with_bars(
    cell: &Cell,
    loaded: &BundleBars,
    instrument: &str,
) -> Result<ExtractedCell, String> {
    if instrument.trim().is_empty() {
        return Err("instrument provenance id must be non-empty".to_owned());
    }
    let bars = if cell.timeframe_secs == 900 {
        &loaded.m15
    } else {
        &loaded.h1
    };
    if bars.is_empty() {
        return Err(format!("no bars for timeframe {}s", cell.timeframe_secs));
    }
    let required = forward_bars(cell)
        .ok_or_else(|| format!("cell {} has no valid forward horizon", cell.cell_id))?;
    let a_cell = is_a_cell(cell);
    let cutpoints = cell
        .cutpoints_by_instrument
        .get(instrument)
        .map(Vec::as_slice)
        .unwrap_or(cell.cutpoints.as_slice());
    if a_cell && cutpoints.len() != 4 {
        return Err(format!(
            "cell {} needs four cutpoints for {instrument}",
            cell.cell_id
        ));
    }
    let tolerance = cell
        .tolerance_by_instrument
        .get(instrument)
        .copied()
        .or(cell.tolerance);
    if !a_cell && !tolerance.is_some_and(|value| value.is_finite() && value > 0.0) {
        return Err(format!(
            "cell {} needs a matching tolerance for {instrument}",
            cell.cell_id
        ));
    }
    let threshold = cell
        .threshold_by_instrument
        .get(instrument)
        .copied()
        .or(cell.threshold);
    if cell.experiment == 'C' && !threshold.is_some_and(|value| value.is_finite() && value > 0.0) {
        return Err(format!(
            "cell {} needs a positive threshold for {instrument}",
            cell.cell_id
        ));
    }
    let mut observations = Vec::new();
    let mut purged = 0_usize;
    let mut unmatched_events = 0_usize;
    let mut event_points = Vec::<MatchPoint>::new();
    let mut control_points = Vec::<MatchPoint>::new();
    let mut high_event_points = Vec::<MatchPoint>::new();
    let mut high_control_points = Vec::<MatchPoint>::new();
    let mut low_event_points = Vec::<MatchPoint>::new();
    let mut low_control_points = Vec::<MatchPoint>::new();
    let threshold_value = threshold.unwrap_or(1.5);
    for (position, entry) in bars.iter().enumerate() {
        let Some(slice) = window(bars, entry.bar, required) else {
            purged += 1;
            continue;
        };
        let entry_year = year_from_timestamp(entry.timestamp);
        let Some(end) = slice.last() else {
            purged += 1;
            continue;
        };
        if year_from_timestamp(end.timestamp) != entry_year {
            purged += 1;
            continue;
        }
        let Some(value) = outcome(cell, slice) else {
            purged += 1;
            continue;
        };
        if a_cell {
            if let Some(observation) = a_observation(cell, instrument, entry_year, entry, value) {
                observations.push(observation);
            }
            continue;
        }
        let Some(rvol_fast) = entry.rvol_fast else {
            continue;
        };
        if rvol_fast < 1.5 {
            continue;
        }
        let previous = position
            .checked_sub(1)
            .and_then(|previous| bars.get(previous))
            .and_then(|bar| bar.rvol_fast);
        let cross_up = rvol_fast > 1.5 && previous.is_some_and(|value| value <= 1.5);
        let observation = Observation {
            stratum: StratumKey {
                instrument: instrument.to_owned(),
                year: i32::try_from(entry_year).map_err(|_| "year outside i32".to_owned())?,
                timeframe: cell.timeframe_secs,
            },
            block_id: block_id(
                entry.bar as u64,
                block_len(cell.experiment, cell.timeframe_secs),
            ),
            bar_index: entry.bar as u64,
            positive: cross_up,
            value,
        };
        let point = MatchPoint {
            observation,
            match_value: rvol_fast,
        };
        if cell.experiment == 'C' {
            let high = rvol_fast >= threshold_value;
            match (high, cross_up) {
                (true, true) => high_event_points.push(point),
                (true, false) => high_control_points.push(point),
                (false, true) => low_event_points.push(point),
                (false, false) => low_control_points.push(point),
            }
        } else if cross_up {
            event_points.push(point);
        } else if previous.is_some_and(|value| value > 1.5) {
            control_points.push(point);
        }
    }
    if cell.experiment == 'C' {
        let tolerance = tolerance.ok_or_else(|| "missing tolerance".to_owned())?;
        let (high_pairs, high_unmatched) =
            match_points(&high_event_points, &high_control_points, tolerance);
        let (low_pairs, low_unmatched) =
            match_points(&low_event_points, &low_control_points, tolerance);
        unmatched_events = high_unmatched + low_unmatched;
        for (positive, pairs) in [(true, high_pairs), (false, low_pairs)] {
            for pair in pairs {
                let event = pair.event;
                let control = pair.control;
                let entry_bar = event.bar_index;
                let stratum = StratumKey {
                    instrument: instrument.to_owned(),
                    year: event.stratum.year,
                    timeframe: cell.timeframe_secs,
                };
                observations.push(Observation {
                    stratum,
                    block_id: block_id(entry_bar, block_len(cell.experiment, cell.timeframe_secs)),
                    bar_index: entry_bar,
                    positive,
                    value: event.value - control.value,
                });
            }
        }
    } else if !a_cell {
        let tolerance = tolerance.ok_or_else(|| "missing tolerance".to_owned())?;
        let (pairs, unmatched) = match_points(&event_points, &control_points, tolerance);
        unmatched_events = unmatched;
        for pair in pairs {
            let event = pair.event;
            let control = pair.control;
            let entry_bar = event.bar_index;
            let year = event.stratum.year;
            let stratum = StratumKey {
                instrument: instrument.to_owned(),
                year,
                timeframe: cell.timeframe_secs,
            };
            let block = block_id(entry_bar, block_len(cell.experiment, cell.timeframe_secs));
            observations.push(Observation {
                stratum: stratum.clone(),
                block_id: block,
                bar_index: entry_bar,
                positive: true,
                value: event.value,
            });
            observations.push(Observation {
                stratum,
                block_id: block,
                bar_index: entry_bar,
                positive: false,
                value: control.value,
            });
        }
    }
    observations.sort_by(|left, right| {
        (
            &left.stratum,
            left.bar_index,
            left.block_id,
            left.positive,
            left.value.total_cmp(&right.value),
        )
            .cmp(&(
                &right.stratum,
                right.bar_index,
                right.block_id,
                right.positive,
                right.value.total_cmp(&left.value),
            ))
    });
    Ok(ExtractedCell {
        matched: !a_cell,
        observations,
        purged,
        unmatched_events,
    })
}

/// Read one bundle's provenance identity from `provenance.json` when present.
pub fn provenance_instrument(bundle: &Path) -> Option<String> {
    let document = store::read_json(&bundle.join("provenance.json")).ok()?;
    document
        .get("spec")
        .and_then(|spec| spec.get("instrument"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
}
