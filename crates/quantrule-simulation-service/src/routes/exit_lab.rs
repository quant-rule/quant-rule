//! The exit lab route.
//!
//! The lab compares five fixed exit rules over the entries the human marked and
//! repeats the comparison over the run's recorded check event in the check
//! window. It reads the recorded bundle and the stored marks, computes no
//! model, writes no run artifact, and never feeds the signal path. The label
//! window is derived from published bar times, never from the client clock; the
//! check window is the one the run pre-registered in its check config.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use quantrule_api::{ErrorCode, ExitLab, ExitLabRow, ExitLabWindow, MarkOrigin, SimulationId};
use quantrule_simulation::exit::{Entry, ExitConfig, build_with_entries, entries_from_events};
use quantrule_simulation::{
    Mark as DomainMark, MarkAction as DomainAction, MarkQuality as DomainQuality,
    Side as DomainSide, utc_from_seconds,
};
use serde::Deserialize;

use crate::bundle::{self, LoadedBundle};
use crate::records::{MarkRecord, RunRecord};
use crate::research::recorded_selection;
use crate::routes::{
    ApiFailure, bundle_failure, failure, load_run, objects, request_profile, store, store_failure,
};
use crate::state::SimulationState;

/// The default horizon, in bars.
const DEFAULT_HORIZON_BARS: u64 = 60;
/// The default fixed target, in ATR.
const DEFAULT_TARGET_ATR: f64 = 2.0;
/// The default fixed stop, in ATR.
const DEFAULT_STOP_ATR: f64 = 1.0;
/// The default partial target, in ATR.
const DEFAULT_PARTIAL_ATR: f64 = 1.0;
/// The default round-trip cost proxy, in basis points.
const DEFAULT_COST_BPS: f64 = 6.0;
/// The longest horizon the lab accepts.
const MAX_HORIZON_BARS: u64 = 10_000;

/// The body an exit-lab request carries; every field is optional.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExitLabRequest {
    horizon_bars: Option<u64>,
    target_atr: Option<f64>,
    stop_atr: Option<f64>,
    partial_atr: Option<f64>,
    cost_bps: Option<f64>,
}

/// Run the exit comparison over one simulation run's marks and check event.
pub(crate) async fn run_exit_lab(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path(sim_id): Path<String>,
    payload: Result<Json<ExitLabRequest>, JsonRejection>,
) -> Result<Json<ExitLab>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::SimulationMarkInvalid,
            "the body is not an exit-lab configuration",
        )
    })?;
    let run = load_run(&state, &profile, &sim_id).await?;
    let objects = objects(&state)?;
    let loaded = bundle::load(objects, &run.bundle)
        .await
        .map_err(bundle_failure)?;
    let marks = store(&state)?
        .list_marks(profile, sim_id, None)
        .await
        .map_err(store_failure)?;
    let lab = build(&run, &loaded, &marks, &request)?;
    Ok(Json(lab))
}

/// Validate the configuration, translate the marks, and build the comparison.
fn build(
    run: &RunRecord,
    loaded: &LoadedBundle,
    marks: &[MarkRecord],
    request: &ExitLabRequest,
) -> Result<ExitLab, ApiFailure> {
    let horizon = request.horizon_bars.unwrap_or(DEFAULT_HORIZON_BARS);
    if horizon == 0 || horizon > MAX_HORIZON_BARS {
        return Err(invalid(format!(
            "horizon bars must be between 1 and {MAX_HORIZON_BARS}"
        )));
    }
    let target = positive(
        request.target_atr.unwrap_or(DEFAULT_TARGET_ATR),
        "target ATR",
    )?;
    let stop = positive(request.stop_atr.unwrap_or(DEFAULT_STOP_ATR), "stop ATR")?;
    let partial = positive(
        request.partial_atr.unwrap_or(DEFAULT_PARTIAL_ATR),
        "partial ATR",
    )?;
    let cost = non_negative(
        request.cost_bps.unwrap_or(DEFAULT_COST_BPS),
        "cost basis points",
    )?;
    let selection = recorded_selection(run).map_err(|_| {
        invalid("the run has no selected windows; select windows before the exit lab")
    })?;
    let human: Vec<DomainMark> = marks
        .iter()
        .filter(|mark| mark.origin == MarkOrigin::Human)
        .filter_map(|mark| domain_mark(mark, selection, loaded))
        .collect();
    let label_window = window_of(&human, selection, loaded);
    let check_entries: Vec<Entry> = entries_from_events(
        &loaded.bundle,
        run.check_config.event_code,
        run.check_config.from,
        run.check_config.to,
    );
    let config = ExitConfig {
        run_id: run.sim_id.clone(),
        from: label_window.from_seconds,
        to: label_window.to_seconds,
        check_from: run.check_config.from,
        check_to: run.check_config.to,
        from_text: label_window.from.clone(),
        to_text: label_window.to.clone(),
        check_from_text: run.check_config.from_text.clone(),
        check_to_text: run.check_config.to_text.clone(),
        event_code: run.check_config.event_code,
        horizon_bars: usize::try_from(horizon).unwrap_or(usize::MAX),
        target_atr: target,
        stop_atr: stop,
        partial_atr: partial,
        cost_bps: cost,
    };
    let record = build_with_entries(&loaded.bundle, &config, Some(&human), &check_entries)
        .map_err(|error| invalid(error.to_string()))?;
    Ok(ExitLab {
        sim_id: SimulationId(run.sim_id.clone()),
        horizon_bars: record.horizon_bars as u64,
        cost_bps: record.cost_bps,
        label_window: ExitLabWindow {
            from: record.label_window.from.clone(),
            to: record.label_window.to.clone(),
        },
        check_window: ExitLabWindow {
            from: record.check_window.from.clone(),
            to: record.check_window.to.clone(),
        },
        label_entries: record.label_entries as u64,
        check_entries: record.check_entries as u64,
        label_table: record.label_table.into_iter().map(row).collect(),
        check_table: record.check_table.into_iter().map(row).collect(),
        claim: record.claim,
    })
}

/// One recorded window over the marks' bar times.
struct Window {
    from_seconds: i64,
    to_seconds: i64,
    from: String,
    to: String,
}

/// The window the human entry marks cover, or the selected windows when none
/// were marked.
fn window_of(
    marks: &[DomainMark],
    selection: &quantrule_simulation::Selection,
    loaded: &LoadedBundle,
) -> Window {
    let mut times: Vec<i64> = marks
        .iter()
        .filter(|mark| mark.action == DomainAction::Entry)
        .filter_map(|mark| loaded.bundle.index_of(mark.bar))
        .filter_map(|index| loaded.bundle.bars.get(index).map(|bar| bar.timestamp))
        .collect();
    times.sort_unstable();
    let selected = selection
        .windows
        .first()
        .zip(selection.windows.last())
        .map(|(first, last)| {
            let from = loaded
                .bundle
                .bars
                .get(first.start_index)
                .map_or(0, |bar| bar.timestamp);
            let to = loaded
                .bundle
                .bars
                .get(last.end_index.saturating_sub(1))
                .map_or(from, |bar| bar.timestamp);
            (from, to)
        });
    let (from, to) = match (times.first(), times.last()) {
        (Some(from), Some(to)) => (*from, *to),
        _ => selected.unwrap_or_else(|| {
            (
                loaded.bundle.bars.first().map_or(0, |bar| bar.timestamp),
                loaded.bundle.bars.last().map_or(0, |bar| bar.timestamp),
            )
        }),
    };
    Window {
        from_seconds: from,
        to_seconds: to,
        from: utc_from_seconds(from),
        to: utc_from_seconds(to),
    }
}

/// Translate one stored mark into the lab's bundle coordinate.
///
/// A stored mark carries its window and its position inside that window; the
/// lab compares bundle bars, so the position is translated through the
/// recorded selection.
fn domain_mark(
    mark: &MarkRecord,
    selection: &quantrule_simulation::Selection,
    loaded: &LoadedBundle,
) -> Option<DomainMark> {
    let window = selection.windows.get(usize::try_from(mark.chart).ok()?)?;
    let position = window
        .start_index
        .checked_add(usize::try_from(mark.bar).ok()?)?;
    let bar = loaded.bundle.bars.get(position)?.bar;
    Some(DomainMark {
        chart: format!("chart-{}", mark.chart),
        bar,
        marked_time_utc: mark.marked_time_utc.clone(),
        action: match mark.action {
            quantrule_api::MarkAction::Entry => DomainAction::Entry,
            quantrule_api::MarkAction::Exit => DomainAction::Exit,
        },
        quality: match mark.quality {
            quantrule_api::MarkQuality::Good => DomainQuality::Good,
            quantrule_api::MarkQuality::Bad => DomainQuality::Bad,
            quantrule_api::MarkQuality::Neutral => DomainQuality::Neutral,
        },
        side: match mark.side {
            quantrule_api::Side::Long => DomainSide::Long,
            quantrule_api::Side::Short => DomainSide::Short,
        },
        note: mark.note.clone(),
    })
}

/// One aggregate row as the client reads it.
fn row(aggregate: quantrule_simulation::Aggregate) -> ExitLabRow {
    ExitLabRow {
        set: aggregate.set,
        side: aggregate.side.as_str().to_owned(),
        rule: aggregate.rule,
        n: aggregate.n as u64,
        mean_return: aggregate.mean_return,
        hit_rate: aggregate.hit_rate,
        mean_captured: aggregate.mean_captured,
    }
}

fn invalid(message: impl Into<String>) -> ApiFailure {
    failure(ErrorCode::SimulationMarkInvalid, message.into())
}

fn positive(value: f64, name: &str) -> Result<f64, ApiFailure> {
    if !value.is_finite() || value <= 0.0 {
        return Err(invalid(format!("{name} must be a positive number")));
    }
    Ok(value)
}

fn non_negative(value: f64, name: &str) -> Result<f64, ApiFailure> {
    if !value.is_finite() || value < 0.0 {
        return Err(invalid(format!("{name} must be a non-negative number")));
    }
    Ok(value)
}
