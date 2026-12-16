//! V2 bundle loading, cohort-validated extraction, and pair identities.
//!
//! Every window is checked against exact timestamp cadence and bar continuity,
//! and every matched pair retains both event and control time identities.
//! Extraction never reads raw sources and never computes a model reading.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::super::{forward_range_atr, forward_return_atr, segment_range_atr, segment_return_atr};
use super::protocol::{Cell, Protocol, StratumKey};

/// Counts of candidate entries excluded for each extraction reason.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PurgeCounts {
    /// Missing expected bar/timestamp or a gap inside the forward window.
    pub gap_or_missing_window: usize,
    /// Entry or window end crosses the declared UTC year boundary.
    pub year_or_partition_boundary: usize,
    /// ATR or outcome could not be computed from the window.
    pub unavailable_outcome: usize,
}

/// Time identity of one outcome window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationTime {
    /// Entry bar index from the loaded series.
    pub bar_index: u64,
    /// Entry timestamp in UTC seconds.
    pub timestamp: i64,
    /// Timestamp of the last forward bar in the outcome window.
    pub window_end_timestamp: i64,
}

/// One measured outcome with its own time identity.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservedValue {
    /// Time identity at the observation's own entry/window position.
    pub time: ObservationTime,
    /// Forward outcome in ATR.
    pub value: f64,
}

/// One reading observation retained with its ordinal value group 0..4.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadingObservation {
    /// Analysis stratum.
    pub stratum: StratumKey,
    /// Frozen RVOL group ordinal, 0 through 4.
    pub group: u8,
    /// Outcome and own entry/window time.
    pub outcome: ObservedValue,
}

/// One matched event-control pair with both time identities preserved.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchedPairObservation {
    /// Deterministic pair identifier.
    pub pair_id: String,
    /// Analysis stratum.
    pub stratum: StratumKey,
    /// Reading group: 1 high, 0 low for C; 1 for B-style pairs.
    pub group: u8,
    /// Event outcome and its own time identity.
    pub event: ObservedValue,
    /// Matched control outcome and its own time identity.
    pub control: ObservedValue,
}

/// Extracted data for one cell.
#[derive(Debug, Clone, PartialEq)]
pub enum ExtractedData {
    /// Reading-cell observations carrying all five groups.
    Reading(Vec<ReadingObservation>),
    /// Matched event-control pairs.
    Matched(Vec<MatchedPairObservation>),
}

/// Result of extracting one v2 cell from one cohort-validated bundle slice.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedCellV2 {
    /// Extracted observations or pairs.
    pub data: ExtractedData,
    /// Purged candidate entries by reason.
    pub purge: PurgeCounts,
    /// Candidate entries skipped because the reading was unavailable.
    pub missing_reading: usize,
    /// Events with no matched control (matched cells only).
    pub unmatched_events: usize,
}

#[derive(Debug, Clone)]
struct Bar {
    bar: usize,
    timestamp: i64,
    high: f64,
    low: f64,
    close: f64,
    atr: Option<f64>,
    rvol_fast: Option<f64>,
}

/// Loaded bars for the two characterization timeframes.
pub struct BundleBars {
    h1: Vec<Bar>,
    m15: Vec<Bar>,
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

fn load_bars(path: &Path, timeframe_secs: i64) -> Result<Vec<Bar>, String> {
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
    if let Some(first) = bars.first() {
        let phase = first.timestamp.rem_euclid(timeframe_secs);
        for bar in &bars {
            if bar.timestamp.rem_euclid(timeframe_secs) != phase {
                return Err(format!(
                    "{} has off-phase timestamp {} for timeframe {}s",
                    readings.display(),
                    bar.timestamp,
                    timeframe_secs
                ));
            }
        }
        for pair in bars.windows(2) {
            if pair[1].timestamp <= pair[0].timestamp {
                return Err(format!(
                    "{} has non-monotonic or duplicate timestamp at bar {}",
                    readings.display(),
                    pair[1].bar
                ));
            }
            if pair[1].bar <= pair[0].bar {
                return Err(format!(
                    "{} has non-monotonic or duplicate bar {}",
                    readings.display(),
                    pair[1].bar
                ));
            }
        }
    }
    Ok(bars)
}

impl BundleBars {
    /// Timeframes present (non-empty) in this loaded bundle, ascending.
    #[must_use]
    pub fn available_timeframes(&self) -> Vec<i64> {
        let mut timeframes = Vec::new();
        if !self.m15.is_empty() {
            timeframes.push(900);
        }
        if !self.h1.is_empty() {
            timeframes.push(3600);
        }
        timeframes
    }
}

/// Load published bars for both v2 timeframes.
pub fn load_bundle_bars(bundle: &Path) -> Result<BundleBars, String> {
    Ok(BundleBars {
        h1: load_bars(bundle, 3600)?,
        m15: load_bars(bundle, 900)?,
    })
}

/// Validate that a bundle contains only bars from one declared cohort slice.
pub fn validate_bundle_cohort(
    protocol: &Protocol,
    instrument: &str,
    year: i32,
    loaded: &BundleBars,
) -> Result<(), String> {
    if instrument.trim().is_empty() {
        return Err("instrument provenance id must be non-empty".to_owned());
    }
    let mut any_bars = false;
    for (timeframe_secs, bars) in [(3600, &loaded.h1), (900, &loaded.m15)] {
        if bars.is_empty() {
            continue;
        }
        any_bars = true;
        let key = StratumKey {
            instrument: instrument.to_owned(),
            year,
            timeframe_secs,
        };
        if !protocol.cohort.contains(&key) {
            return Err(format!(
                "bundle slice {instrument} {year} {timeframe_secs}s is outside the declared cohort"
            ));
        }
        for bar in bars {
            if year_from_timestamp(bar.timestamp) != i64::from(year) {
                return Err(format!(
                    "bundle contains timestamp outside declared year {year} for {instrument} {timeframe_secs}s"
                ));
            }
        }
    }
    if !any_bars {
        return Err("bundle has no bars for the declared timeframes".to_owned());
    }
    Ok(())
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

fn window(
    bars: &[Bar],
    position: usize,
    forward_bars: usize,
    timeframe_secs: i64,
) -> Option<&[Bar]> {
    let entry = bars.get(position)?;
    let end = position.checked_add(forward_bars)?;
    let slice = bars.get(position..=end)?;
    for (offset, bar) in slice.iter().enumerate() {
        let offset_i64 = i64::try_from(offset).ok()?;
        let expected_bar = entry.bar.checked_add(offset)?;
        let expected_timestamp = entry
            .timestamp
            .checked_add(offset_i64.checked_mul(timeframe_secs)?)?;
        if bar.bar != expected_bar || bar.timestamp != expected_timestamp {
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
    let bars = if matches!(
        cell.metric.as_str(),
        "segment_return_atr" | "segment_range_atr"
    ) {
        cell.interval.map(|(_, b)| b)?
    } else {
        usize::try_from(cell.horizon_bars).ok()?
    };
    (bars > 0).then_some(bars)
}

#[derive(Debug, Clone, PartialEq)]
struct MatchCandidate {
    stratum: StratumKey,
    outcome: ObservedValue,
    match_value: f64,
}

fn match_candidates(
    events: Vec<MatchCandidate>,
    controls: Vec<MatchCandidate>,
    tolerance: f64,
) -> (Vec<(MatchCandidate, MatchCandidate)>, usize) {
    let mut events = events;
    events.sort_by(|left, right| {
        (
            &left.stratum,
            left.outcome.time.timestamp,
            left.outcome.time.bar_index,
            left.match_value.total_cmp(&right.match_value),
        )
            .cmp(&(
                &right.stratum,
                right.outcome.time.timestamp,
                right.outcome.time.bar_index,
                right.match_value.total_cmp(&left.match_value),
            ))
    });
    let mut controls = controls;
    controls.sort_by(|left, right| {
        (
            &left.stratum,
            left.outcome.time.timestamp,
            left.outcome.time.bar_index,
        )
            .cmp(&(
                &right.stratum,
                right.outcome.time.timestamp,
                right.outcome.time.bar_index,
            ))
    });
    let mut used = BTreeSet::new();
    let mut pairs = Vec::new();
    let mut unmatched = 0_usize;
    for event in events {
        let mut best: Option<usize> = None;
        for (index, control) in controls.iter().enumerate() {
            if used.contains(&index) || control.stratum != event.stratum {
                continue;
            }
            let difference = (control.match_value - event.match_value).abs();
            if difference > tolerance {
                continue;
            }
            match best {
                None => best = Some(index),
                Some(best_index) => {
                    let best_difference =
                        (controls[best_index].match_value - event.match_value).abs();
                    if difference < best_difference
                        || (difference == best_difference
                            && (
                                control.outcome.time.timestamp,
                                control.outcome.time.bar_index,
                            ) < (
                                controls[best_index].outcome.time.timestamp,
                                controls[best_index].outcome.time.bar_index,
                            ))
                    {
                        best = Some(index);
                    }
                }
            }
        }
        if let Some(index) = best {
            used.insert(index);
            pairs.push((event, controls[index].clone()));
        } else {
            unmatched += 1;
        }
    }
    (pairs, unmatched)
}

fn pair_id(
    stratum: &StratumKey,
    group: u8,
    event: &MatchCandidate,
    control: &MatchCandidate,
) -> String {
    format!(
        "{}:{}:{}:{}:{}:{}",
        stratum.instrument,
        stratum.year,
        stratum.timeframe_secs,
        group,
        event.outcome.time.bar_index,
        control.outcome.time.bar_index
    )
}

fn make_pair(
    stratum: &StratumKey,
    group: u8,
    event: &MatchCandidate,
    control: &MatchCandidate,
) -> MatchedPairObservation {
    MatchedPairObservation {
        pair_id: pair_id(stratum, group, event, control),
        stratum: stratum.clone(),
        group,
        event: event.outcome.clone(),
        control: control.outcome.clone(),
    }
}

/// Extract one v2 cell from a cohort-validated bundle.
///
/// The bundle slice is validated before any candidate is extracted. All five
/// reading groups are retained. Matched pairs keep separate event and control
/// timestamps, bars, window ends, and values.
pub fn extract_cell(
    cell: &Cell,
    protocol: &Protocol,
    instrument: &str,
    year: i32,
    loaded: &BundleBars,
) -> Result<ExtractedCellV2, String> {
    validate_bundle_cohort(protocol, instrument, year, loaded)?;
    let bars = if cell.timeframe_secs == 900 {
        &loaded.m15
    } else {
        &loaded.h1
    };
    if bars.is_empty() {
        return Err(format!(
            "no bars for timeframe {}s in declared slice",
            cell.timeframe_secs
        ));
    }
    let required = forward_bars(cell)
        .ok_or_else(|| format!("cell {} has no valid forward horizon", cell.cell_id))?;
    let reading_cell = cell.is_reading_cell();
    let cutpoints = cell
        .cutpoints_by_instrument
        .get(instrument)
        .map(Vec::as_slice)
        .unwrap_or(cell.cutpoints.as_slice());
    if reading_cell && cutpoints.len() != 4 {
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
    if !reading_cell && !tolerance.is_some_and(|value| value.is_finite() && value > 0.0) {
        return Err(format!(
            "cell {} needs a positive matching tolerance for {instrument}",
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
    let mut reading_observations = Vec::new();
    let mut pairs = Vec::new();
    let mut event_points = Vec::<MatchCandidate>::new();
    let mut control_points = Vec::<MatchCandidate>::new();
    let mut high_event_points = Vec::<MatchCandidate>::new();
    let mut high_control_points = Vec::<MatchCandidate>::new();
    let mut low_event_points = Vec::<MatchCandidate>::new();
    let mut low_control_points = Vec::<MatchCandidate>::new();
    let mut purge = PurgeCounts::default();
    let mut missing_reading = 0_usize;
    let mut unmatched_events = 0_usize;
    let threshold_value = threshold.unwrap_or(1.5);
    for position in 0..bars.len() {
        let Some(slice) = window(bars, position, required, cell.timeframe_secs) else {
            purge.gap_or_missing_window += 1;
            continue;
        };
        let entry = &slice[0];
        let end = &slice[slice.len() - 1];
        if year_from_timestamp(entry.timestamp) != i64::from(year)
            || year_from_timestamp(end.timestamp) != i64::from(year)
        {
            purge.year_or_partition_boundary += 1;
            continue;
        }
        let Some(value) = outcome(cell, slice) else {
            purge.unavailable_outcome += 1;
            continue;
        };
        let stratum = StratumKey {
            instrument: instrument.to_owned(),
            year,
            timeframe_secs: cell.timeframe_secs,
        };
        let time = ObservationTime {
            bar_index: u64::try_from(entry.bar).map_err(|_| "negative bar index".to_owned())?,
            timestamp: entry.timestamp,
            window_end_timestamp: end.timestamp,
        };
        if reading_cell {
            let Some(rvol) = entry.rvol_fast else {
                missing_reading += 1;
                continue;
            };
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
            reading_observations.push(ReadingObservation {
                stratum,
                group,
                outcome: ObservedValue { time, value },
            });
            continue;
        }
        let Some(rvol) = entry.rvol_fast else {
            missing_reading += 1;
            continue;
        };
        if rvol < 1.5 {
            continue;
        }
        let previous = position
            .checked_sub(1)
            .and_then(|previous| bars.get(previous))
            .and_then(|bar| bar.rvol_fast);
        let cross_up = rvol > 1.5 && previous.is_some_and(|value| value <= 1.5);
        let candidate = MatchCandidate {
            stratum: stratum.clone(),
            outcome: ObservedValue { time, value },
            match_value: rvol,
        };
        if cell.experiment == 'C' {
            let high = rvol >= threshold_value;
            match (high, cross_up) {
                (true, true) => high_event_points.push(candidate),
                (true, false) => high_control_points.push(candidate),
                (false, true) => low_event_points.push(candidate),
                (false, false) => low_control_points.push(candidate),
            }
        } else if cross_up {
            event_points.push(candidate);
        } else if previous.is_some_and(|value| value > 1.5) {
            control_points.push(candidate);
        }
    }
    let data = if reading_cell {
        reading_observations.sort_by(|left, right| {
            (
                &left.stratum,
                left.outcome.time.timestamp,
                left.outcome.time.bar_index,
                left.group,
            )
                .cmp(&(
                    &right.stratum,
                    right.outcome.time.timestamp,
                    right.outcome.time.bar_index,
                    right.group,
                ))
        });
        ExtractedData::Reading(reading_observations)
    } else {
        let tolerance = tolerance.ok_or_else(|| "missing matching tolerance".to_owned())?;
        if cell.experiment == 'C' {
            let (high_pairs, high_unmatched) =
                match_candidates(high_event_points, high_control_points, tolerance);
            let (low_pairs, low_unmatched) =
                match_candidates(low_event_points, low_control_points, tolerance);
            unmatched_events = high_unmatched + low_unmatched;
            for (event, control) in high_pairs {
                pairs.push(make_pair(&event.stratum, 1, &event, &control));
            }
            for (event, control) in low_pairs {
                pairs.push(make_pair(&event.stratum, 0, &event, &control));
            }
        } else {
            let (matched, unmatched) = match_candidates(event_points, control_points, tolerance);
            unmatched_events = unmatched;
            for (event, control) in matched {
                pairs.push(make_pair(&event.stratum, 1, &event, &control));
            }
        }
        pairs.sort_by(|left, right| {
            (
                &left.stratum,
                left.event.time.timestamp,
                left.event.time.bar_index,
                left.control.time.timestamp,
                left.control.time.bar_index,
                left.group,
                &left.pair_id,
            )
                .cmp(&(
                    &right.stratum,
                    right.event.time.timestamp,
                    right.event.time.bar_index,
                    right.control.time.timestamp,
                    right.control.time.bar_index,
                    right.group,
                    &right.pair_id,
                ))
        });
        ExtractedData::Matched(pairs)
    };
    Ok(ExtractedCellV2 {
        data,
        purge,
        missing_reading,
        unmatched_events,
    })
}
