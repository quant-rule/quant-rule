//! Model-event CSV rendering with causal availability timestamps.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use quantrule_model::run::ModelRun;

use super::artifacts::{available_at_timestamp, event_completeness, optional};

/// The full event batch for every ladder timeframe.
pub(super) fn events_csv(run: &ModelRun, ladder: &[u64]) -> String {
    let mut csv = String::from(
        "timeframe_secs,event_index,event_code,event_type_code,event_subtype_code,source_code,occurred_bar_index,available_bar_index,direction_code,reference_code,primary_value,reference_value,data_completeness\n",
    );
    for &timeframe_secs in ladder {
        let Some(timeframe) = run.timeframe(timeframe_secs) else {
            continue;
        };
        for (event_index, event) in timeframe.all_events().iter().enumerate() {
            let _ = writeln!(
                csv,
                "{},{},{},{},{},{},{},{},{},{},{},{},{}",
                timeframe_secs,
                event_index,
                event.event_code,
                event.event_type.code(),
                event.event_subtype_code,
                event.source_code,
                event.occurred_bar_index,
                event.available_bar_index,
                event.direction_code,
                optional(event.reference_code.map(f64::from)),
                optional(event.primary_value),
                optional(event.reference_value),
                optional(event_completeness(event)),
            );
        }
    }
    csv
}

/// Domain-artifact event batch with timestamp availability columns.
pub(super) fn domain_events_csv(
    run: &ModelRun,
    ladder: &[u64],
    timestamp_convention: &str,
) -> String {
    let mut csv = String::from(
        "timeframe_secs,event_index,event_code,event_type_code,event_subtype_code,source_code,occurred_bar_index,available_bar_index,direction_code,reference_code,primary_value,reference_value,data_completeness,occurred_at,available_at\n",
    );
    for &timeframe_secs in ladder {
        let Some(timeframe) = run.timeframe(timeframe_secs) else {
            continue;
        };
        for (event_index, event) in timeframe.all_events().iter().enumerate() {
            let occurred_at = timeframe
                .candle(event.occurred_bar_index)
                .map_or_else(String::new, |candle| candle.timestamp().to_string());
            let available_at =
                timeframe
                    .candle(event.available_bar_index)
                    .map_or_else(String::new, |candle| {
                        available_at_timestamp(
                            candle.timestamp(),
                            timeframe_secs,
                            timestamp_convention,
                        )
                        .to_string()
                    });
            let _ = writeln!(
                csv,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                timeframe_secs,
                event_index,
                event.event_code,
                event.event_type.code(),
                event.event_subtype_code,
                event.source_code,
                event.occurred_bar_index,
                event.available_bar_index,
                event.direction_code,
                optional(event.reference_code.map(f64::from)),
                optional(event.primary_value),
                optional(event.reference_value),
                optional(event_completeness(event)),
                occurred_at,
                available_at,
            );
        }
    }
    csv
}

/// The v2 spec events: base, extended, session, and panel batches.
///
/// The active-event set filters the published rows. A row is one event record;
/// the event index is assigned after filtering so the artifact is stable.
pub(super) fn spec_events_csv(
    run: &quantrule_model::spec::v2::SpecRun,
    active: &[quantrule_model::spec::v2::SpecEventCode],
) -> String {
    let mut csv = String::from(
        "timeframe_secs,event_index,event_code,event_type_code,event_subtype_code,source_code,occurred_bar_index,available_bar_index,direction_code,reference_code,primary_value,reference_value,data_completeness\n",
    );
    let active_codes: BTreeSet<u16> = active.iter().map(|event| event.code).collect();
    let mut event_index = 0_usize;
    for event in run.prediction_events() {
        if !active_codes.is_empty() && !active_codes.contains(&event.event_code) {
            continue;
        }
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{},{},{},{},{},{},{}",
            run.evaluation_timeframe_secs(),
            event_index,
            event.event_code,
            event.event_type.code(),
            event.event_subtype_code,
            event.source_code,
            event.occurred_bar_index,
            event.available_bar_index,
            event.direction_code,
            optional(event.reference_code.map(f64::from)),
            optional(event.primary_value),
            optional(event.reference_value),
            optional(event_completeness(&event)),
        );
        event_index += 1;
    }
    csv
}

/// The spec events for a domain model whose owned event codes filter the rows.
pub(super) fn domain_spec_events_csv(
    run: &quantrule_model::spec::v2::SpecRun,
    owned_codes: &[u16],
    timestamp_convention: &str,
) -> String {
    let mut csv = String::from(
        "timeframe_secs,event_index,event_code,event_type_code,event_subtype_code,source_code,occurred_bar_index,available_bar_index,direction_code,reference_code,primary_value,reference_value,data_completeness,occurred_at,available_at\n",
    );
    let active_codes: BTreeSet<u16> = owned_codes.iter().copied().collect();
    let timeframe_secs = run.evaluation_timeframe_secs();
    let timeframe = run.base().timeframe(timeframe_secs);
    let mut event_index = 0_usize;
    for event in run.prediction_events() {
        if !active_codes.contains(&event.event_code) {
            continue;
        }
        let occurred_at = timeframe
            .and_then(|timeframe| timeframe.candle(event.occurred_bar_index))
            .map_or_else(String::new, |candle| candle.timestamp().to_string());
        let available_at = timeframe
            .and_then(|timeframe| timeframe.candle(event.available_bar_index))
            .map_or_else(String::new, |candle| {
                available_at_timestamp(candle.timestamp(), timeframe_secs, timestamp_convention)
                    .to_string()
            });
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            timeframe_secs,
            event_index,
            event.event_code,
            event.event_type.code(),
            event.event_subtype_code,
            event.source_code,
            event.occurred_bar_index,
            event.available_bar_index,
            event.direction_code,
            optional(event.reference_code.map(f64::from)),
            optional(event.primary_value),
            optional(event.reference_value),
            optional(event_completeness(&event)),
            occurred_at,
            available_at,
        );
        event_index += 1;
    }
    csv
}
