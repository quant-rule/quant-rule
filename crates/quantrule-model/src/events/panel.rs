//! Panel divergence and signal events.
//!
//! A panel divergence compares consecutive confirmed price pivots of one
//! instrument against a panel reading at the pivot timestamp: relative strength,
//! lead-lag, or breadth. A panel signal is a threshold crossing of one of the
//! five cross-asset readings. The events are keyed by instrument, because the
//! model event record does not carry an instrument field.

pub use crate::events::source_codes::{
    BREADTH_SOURCE_CODE, CO_MOVEMENT_SOURCE_CODE, DISPERSION_SOURCE_CODE, LEAD_LAG_SOURCE_CODE,
    LEADERSHIP_ROTATION_SOURCE_CODE, RELATIVE_STRENGTH_SOURCE_CODE,
};
use std::collections::BTreeMap;

use crate::events::EventRecord;
use crate::events::EventType;
use crate::events::codes;
use crate::events::extended::divergence_subtype;
use crate::panel::{PanelInstrument, PanelInstrumentReadings, PanelReadings};
use crate::readings::{PivotKind, PivotScale, PivotSeries};

/// Signal subtype for a cross-asset signal.
const CROSS_ASSET_SIGNAL_SUBTYPE: u8 = 22;
/// Dispersion crossing threshold, in ATR units.
const DISPERSION_THRESHOLD: f64 = 1.0;

/// The panel divergence events, grouped by instrument.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelEventSeries {
    instruments: BTreeMap<String, Vec<EventRecord>>,
}

impl PanelEventSeries {
    /// Computes the panel divergences for every instrument.
    ///
    /// The pivot bar must be a common panel timestamp; a pivot outside the
    /// common timestamps is skipped. The event is emitted at the pivot's
    /// confirmation bar.
    #[must_use]
    pub fn compute(
        panel: &[PanelInstrument<'_>],
        readings: &PanelReadings,
        timeframe_secs: u64,
    ) -> Self {
        let positions: BTreeMap<i64, usize> = readings
            .timestamps
            .iter()
            .enumerate()
            .map(|(index, timestamp)| (*timestamp, index))
            .collect();
        let mut instruments = BTreeMap::new();
        for instrument in panel {
            let Some(series) = readings.instruments.get(instrument.name) else {
                continue;
            };
            let pivots = PivotSeries::compute(instrument.candles);
            let mut events = Vec::new();
            for (source, metric) in [
                (RELATIVE_STRENGTH_SOURCE_CODE, &series.relative_strength),
                (LEAD_LAG_SOURCE_CODE, &series.lead_lag),
                (BREADTH_SOURCE_CODE, &series.breadth),
            ] {
                let mut previous_high: Option<(f64, Option<f64>, usize, usize)> = None;
                let mut previous_low: Option<(f64, Option<f64>, usize, usize)> = None;
                for pivot in pivots.all_confirmed(PivotScale::Major) {
                    let Some(timestamp) = instrument
                        .candles
                        .get(pivot.occurred_at)
                        .map(|candle| candle.timestamp())
                    else {
                        match pivot.kind {
                            PivotKind::High => previous_high = None,
                            PivotKind::Low => previous_low = None,
                        }
                        continue;
                    };
                    let Some(&position) = positions.get(&timestamp) else {
                        // A pivot whose timestamp is absent from the common
                        // panel breaks the consecutive comparison, just as a
                        // missing reading does.
                        match pivot.kind {
                            PivotKind::High => previous_high = None,
                            PivotKind::Low => previous_low = None,
                        }
                        continue;
                    };
                    // Remember every confirmed pivot, including one whose
                    // reading is missing. A missing middle pivot must break the
                    // comparison; otherwise the outer pivots are compared as if
                    // they were consecutive.
                    let value = metric.get(position).copied().flatten();
                    let state = (pivot.price, value, pivot.occurred_at, pivot.available_at);
                    let previous = match pivot.kind {
                        PivotKind::High => previous_high.replace(state),
                        PivotKind::Low => previous_low.replace(state),
                    };
                    let Some(previous) = previous else { continue };
                    let (Some(value), Some(previous_value)) = (value, previous.1) else {
                        continue;
                    };
                    let Some((subtype, direction)) = divergence_subtype(
                        pivot.kind,
                        pivot.price - previous.0,
                        value - previous_value,
                    ) else {
                        continue;
                    };
                    let event_code = match source {
                        RELATIVE_STRENGTH_SOURCE_CODE if subtype == 1 => {
                            codes::DIVERGENCE_RS_REGULAR_BULLISH
                        }
                        RELATIVE_STRENGTH_SOURCE_CODE => codes::DIVERGENCE_RS_REGULAR_BEARISH,
                        LEAD_LAG_SOURCE_CODE if subtype == 1 => codes::DIVERGENCE_LEAD_LAG_BULLISH,
                        LEAD_LAG_SOURCE_CODE => codes::DIVERGENCE_LEAD_LAG_BEARISH,
                        BREADTH_SOURCE_CODE if subtype == 1 => {
                            codes::DIVERGENCE_BREADTH_REGULAR_BULLISH
                        }
                        _ => codes::DIVERGENCE_BREADTH_REGULAR_BEARISH,
                    };
                    events.push(EventRecord {
                        event_code,
                        event_type: EventType::Divergence,
                        event_subtype_code: subtype,
                        source_code: source,
                        timeframe_secs,
                        occurred_bar_index: pivot.occurred_at,
                        available_bar_index: pivot.available_at,
                        direction_code: direction,
                        reference_code: None,
                        primary_value: Some(pivot.price),
                        reference_value: Some(value),
                    });
                }
            }
            let bars: BTreeMap<i64, usize> = instrument
                .candles
                .iter()
                .enumerate()
                .map(|(index, candle)| (candle.timestamp(), index))
                .collect();
            panel_signal_events(
                series,
                &readings.timestamps,
                &bars,
                timeframe_secs,
                &mut events,
            );
            events.sort_by_key(|event| (event.available_bar_index, event.occurred_bar_index));
            let mut seen = BTreeMap::new();
            events.retain(|event| {
                seen.insert(
                    (
                        event.event_code,
                        event.occurred_bar_index,
                        event.reference_code,
                    ),
                    true,
                )
                .is_none()
            });
            instruments.insert(instrument.name.to_string(), events);
        }
        Self { instruments }
    }

    /// The events for one instrument, or an empty slice when absent.
    #[must_use]
    pub fn events(&self, instrument: &str) -> &[EventRecord] {
        self.instruments.get(instrument).map_or(&[], Vec::as_slice)
    }

    /// The instrument keys.
    pub fn instruments(&self) -> impl Iterator<Item = &String> {
        self.instruments.keys()
    }
}

/// Emits the five cross-asset signal families at their threshold crossings.
///
/// The reading position is a common panel position; the bar index is mapped
/// back to the instrument's own candles so the record keeps the bar identity
/// of the instrument it is grouped under.
fn panel_signal_events(
    series: &PanelInstrumentReadings,
    timestamps: &[i64],
    bars: &BTreeMap<i64, usize>,
    timeframe_secs: u64,
    events: &mut Vec<EventRecord>,
) {
    for (position, timestamp) in timestamps.iter().enumerate() {
        let Some(&bar) = bars.get(timestamp) else {
            continue;
        };
        if crossed_up(&series.relative_strength, position, 0.0) {
            push_signal(
                events,
                codes::SIGNAL_RELATIVE_STRENGTH_CROSS,
                RELATIVE_STRENGTH_SOURCE_CODE,
                timeframe_secs,
                bar,
                1,
                series.relative_strength[position],
                0.0,
            );
        } else if crossed_down(&series.relative_strength, position, 0.0) {
            push_signal(
                events,
                codes::SIGNAL_RELATIVE_STRENGTH_CROSS,
                RELATIVE_STRENGTH_SOURCE_CODE,
                timeframe_secs,
                bar,
                -1,
                series.relative_strength[position],
                0.0,
            );
        }
        if crossed_up(&series.leader_return, position, 1.0) {
            push_signal(
                events,
                codes::SIGNAL_LEAD_LAG_CROSS,
                LEAD_LAG_SOURCE_CODE,
                timeframe_secs,
                bar,
                1,
                series.leader_return[position],
                1.0,
            );
        } else if crossed_down(&series.leader_return, position, -1.0) {
            push_signal(
                events,
                codes::SIGNAL_LEAD_LAG_CROSS,
                LEAD_LAG_SOURCE_CODE,
                timeframe_secs,
                bar,
                -1,
                series.leader_return[position],
                -1.0,
            );
        }
        if crossed_up(&series.breadth, position, 0.67) {
            push_signal(
                events,
                codes::SIGNAL_BREADTH_CROSS,
                BREADTH_SOURCE_CODE,
                timeframe_secs,
                bar,
                1,
                series.breadth[position],
                0.67,
            );
        } else if crossed_down(&series.breadth, position, 0.33) {
            push_signal(
                events,
                codes::SIGNAL_BREADTH_CROSS,
                BREADTH_SOURCE_CODE,
                timeframe_secs,
                bar,
                -1,
                series.breadth[position],
                0.33,
            );
        }
        if crossed_up(&series.co_movement, position, 0.7) {
            push_signal(
                events,
                codes::SIGNAL_CO_MOVEMENT_CROSS,
                CO_MOVEMENT_SOURCE_CODE,
                timeframe_secs,
                bar,
                1,
                series.co_movement[position],
                0.7,
            );
        } else if crossed_down(&series.co_movement, position, 0.3) {
            push_signal(
                events,
                codes::SIGNAL_CO_MOVEMENT_CROSS,
                CO_MOVEMENT_SOURCE_CODE,
                timeframe_secs,
                bar,
                -1,
                series.co_movement[position],
                0.3,
            );
        }
        if crossed_up(&series.dispersion, position, DISPERSION_THRESHOLD) {
            push_signal(
                events,
                codes::SIGNAL_DISPERSION_CROSS,
                DISPERSION_SOURCE_CODE,
                timeframe_secs,
                bar,
                1,
                series.dispersion[position],
                DISPERSION_THRESHOLD,
            );
        }
        if position > 0
            && let (Some(now), Some(previous)) = (
                series.leadership_rotation[position],
                series.leadership_rotation[position - 1],
            )
            && now != 0.0
            && now != previous
        {
            push_signal(
                events,
                codes::SIGNAL_LEADERSHIP_ROTATION,
                LEADERSHIP_ROTATION_SOURCE_CODE,
                timeframe_secs,
                bar,
                if now > 0.0 { 1 } else { -1 },
                series.leadership_rotation[position],
                0.0,
            );
        }
    }
}

fn crossed_up(series: &[Option<f64>], position: usize, level: f64) -> bool {
    if position == 0 {
        return false;
    }
    match (
        series.get(position).copied().flatten(),
        series.get(position - 1).copied().flatten(),
    ) {
        (Some(now), Some(previous)) => now > level && previous <= level,
        _ => false,
    }
}

fn crossed_down(series: &[Option<f64>], position: usize, level: f64) -> bool {
    if position == 0 {
        return false;
    }
    match (
        series.get(position).copied().flatten(),
        series.get(position - 1).copied().flatten(),
    ) {
        (Some(now), Some(previous)) => now < level && previous >= level,
        _ => false,
    }
}

// The arguments mirror the event-record fields one-for-one; grouping them into
// a synthetic struct would add an allocation or a second mapping without
// removing a real invariant.
#[allow(clippy::too_many_arguments)]
fn push_signal(
    events: &mut Vec<EventRecord>,
    event_code: u16,
    source: u16,
    timeframe_secs: u64,
    bar: usize,
    direction: i8,
    primary: Option<f64>,
    threshold: f64,
) {
    events.push(EventRecord {
        event_code,
        event_type: EventType::Signal,
        event_subtype_code: CROSS_ASSET_SIGNAL_SUBTYPE,
        source_code: source,
        timeframe_secs,
        occurred_bar_index: bar,
        available_bar_index: bar,
        direction_code: direction,
        reference_code: None,
        primary_value: primary,
        reference_value: Some(threshold),
    });
}

#[cfg(test)]
mod row_tests;

#[cfg(test)]
mod tests;
