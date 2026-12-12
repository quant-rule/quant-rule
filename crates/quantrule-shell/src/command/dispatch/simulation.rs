//! The simulation command handlers.

use std::io::Write;

use quantrule_api::{CreateSimulationRequest, Digest, SimulationSummary};
use serde_json::{Value, json};

use super::path::with_query;
use crate::client::{Client, encode};
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

pub(super) fn simulation_list(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    status: Option<quantrule_api::SimulationStatus>,
    limit: Option<usize>,
) -> Result<(), RunError> {
    let mut query = Vec::new();
    if let Some(status) = status {
        query.push(format!("status={}", simulation_status(status)));
    }
    if let Some(limit) = limit {
        query.push(format!("limit={limit}"));
    }
    let path = with_query("/simulation/runs", &query);
    let response = client.get(&path)?;
    let rows: Vec<SimulationSummary> = decode_json!(Vec<SimulationSummary>, response, &path);
    output::emit(globals.json, json_view!(&rows), stdout, |writer| {
        output::simulation_list(writer, &rows)
    })
}

pub(super) struct SimulationInput<'a> {
    pub(super) premise: &'a str,
    pub(super) bundle: &'a Digest,
    pub(super) inputs: &'a str,
    pub(super) seed: u64,
    pub(super) criteria: &'a str,
}

pub(super) fn simulation_create(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    input: &SimulationInput<'_>,
) -> Result<(), RunError> {
    let request = CreateSimulationRequest {
        premise: input.premise.to_owned(),
        bundle: input.bundle.clone(),
        inputs: input.inputs.to_owned(),
        seed: input.seed,
        criteria: input.criteria.to_owned(),
    };
    let body = serde_json::to_string(&request)
        .map_err(|error| RunError::decode("the simulation request", error))?;
    let response = client.post_json("/simulation/runs", &body)?;
    let value: Value = decode_json!(Value, response, "/simulation/runs");
    let sim_id = value
        .get("sim_id")
        .and_then(Value::as_str)
        .ok_or_else(|| RunError::Decode {
            path: String::from("/simulation/runs"),
            message: String::from("the response carries no sim_id"),
        })?
        .to_owned();
    output::emit(globals.json, value, stdout, |writer| {
        writeln!(writer, "sim_id: {sim_id}")
    })
}

pub(super) fn simulation_windows(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}/windows", encode(sim_id));
    let response = client.post_empty(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit_raw(globals.json, value.clone(), stdout, |writer| {
        output::write_records(writer, &value)
    })
}

pub(super) struct MarkInput<'a> {
    pub(super) sim_id: &'a str,
    pub(super) chart: &'a str,
    pub(super) bar: u64,
    pub(super) action: quantrule_api::MarkAction,
    pub(super) quality: quantrule_api::MarkQuality,
    pub(super) side: quantrule_api::Side,
    pub(super) note: &'a str,
}

pub(super) fn simulation_series(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
    chart: u64,
    candles: Option<usize>,
    context_bars: Option<usize>,
) -> Result<(), RunError> {
    let path = series_path(sim_id, chart, candles, context_bars);
    let response = client.get(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit_raw(globals.json, value.clone(), stdout, |writer| {
        output::simulation_series(writer, &value).map_err(RunError::Output)
    })
}

fn series_path(
    sim_id: &str,
    chart: u64,
    candles: Option<usize>,
    context_bars: Option<usize>,
) -> String {
    let mut query = Vec::new();
    if let Some(candles) = candles {
        query.push(format!("candles={candles}"));
    }
    if let Some(context_bars) = context_bars {
        query.push(format!("context_bars={context_bars}"));
    }
    with_query(
        &format!(
            "/simulation/runs/{}/windows/{}/series",
            encode(sim_id),
            chart
        ),
        &query,
    )
}

/// The chart download input.
pub(super) struct SimulationChartInput<'a> {
    pub(super) sim_id: &'a str,
    pub(super) chart: u64,
    pub(super) candles: Option<usize>,
    pub(super) context_bars: Option<usize>,
    pub(super) origin: Option<&'a str>,
    pub(super) out: Option<&'a std::path::Path>,
    pub(super) stdout: bool,
}

pub(super) fn simulation_chart(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    input: &SimulationChartInput<'_>,
) -> Result<(), RunError> {
    if input.stdout && globals.json {
        return Err(RunError::Usage(String::from(
            "simulation chart --stdout cannot be combined with --json; use --out for the JSON view",
        )));
    }
    let series = {
        let path = series_path(input.sim_id, input.chart, input.candles, input.context_bars);
        let response = client.get(&path)?;
        let value: Value = decode_json!(Value, response, &path);
        value
    };
    let mut query = Vec::new();
    if let Some(candles) = input.candles {
        query.push(format!("candles={candles}"));
    }
    if let Some(context_bars) = input.context_bars {
        query.push(format!("context_bars={context_bars}"));
    }
    if let Some(origin) = input.origin {
        query.push(format!("origin={origin}"));
    }
    let path = with_query(
        &format!(
            "/simulation/runs/{}/windows/{}/chart.svg",
            encode(input.sim_id),
            input.chart
        ),
        &query,
    );
    let response = client.get(&path)?;
    if input.stdout {
        stdout.write_all(&response.body).map_err(RunError::Output)?;
        stdout.flush().map_err(RunError::Output)?;
        return Ok(());
    }
    let Some(out) = input.out else {
        return Err(RunError::Usage(String::from(
            "simulation chart needs --out or --stdout",
        )));
    };
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|error| RunError::file(parent.display(), error))?;
    }
    std::fs::write(out, &response.body).map_err(|error| RunError::file(out.display(), error))?;
    let view = json!({
        "sim_id": input.sim_id,
        "chart": input.chart,
        "timeframe_secs": series.get("timeframe_secs").cloned().unwrap_or(Value::Null),
        "marking_start": series.get("marking_start").cloned().unwrap_or(Value::Null),
        "marking_end": series.get("marking_end").cloned().unwrap_or(Value::Null),
        "context_start": series.get("context_start").cloned().unwrap_or(Value::Null),
        "context_end": series.get("context_end").cloned().unwrap_or(Value::Null),
        "path": out.display().to_string(),
        "bytes": response.body.len(),
    });
    output::emit(globals.json, view.clone(), stdout, |writer| {
        output::simulation_chart(writer, &view)
    })
}

pub(super) fn simulation_meta(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
    origin: Option<&str>,
) -> Result<(), RunError> {
    let query = origin
        .map(|value| vec![format!("origin={value}")])
        .unwrap_or_default();
    let path = with_query(&format!("/simulation/runs/{}/meta", encode(sim_id)), &query);
    let response = client.get(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit_raw(globals.json, value.clone(), stdout, |writer| {
        output::simulation_meta(writer, &value).map_err(RunError::Output)
    })
}

pub(super) fn simulation_unmark(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
    mark_id: &str,
) -> Result<(), RunError> {
    let path = format!(
        "/simulation/runs/{}/marks/{}",
        encode(sim_id),
        encode(mark_id)
    );
    client.delete_empty(&path)?;
    let value = json!({ "sim_id": sim_id, "mark_id": mark_id });
    output::emit(globals.json, value, stdout, |writer| {
        writeln!(writer, "unmarked {sim_id} {mark_id}")
    })
}

pub(super) fn simulation_mark(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    mark: &MarkInput<'_>,
) -> Result<(), RunError> {
    let body = json!({
        "chart": mark.chart,
        "bar": mark.bar,
        "action": mark.action,
        "quality": mark.quality,
        "side": mark.side,
        "note": mark.note,
    })
    .to_string();
    let path = format!("/simulation/runs/{}/marks", encode(mark.sim_id));
    let response = client.post_json(&path, &body)?;
    let value: Value = decode_json!(Value, response, &path);
    let mark_id = value
        .get("mark_id")
        .and_then(Value::as_str)
        .ok_or_else(|| RunError::Decode {
            path: path.clone(),
            message: String::from("the response carries no mark_id"),
        })?
        .to_owned();
    output::emit(globals.json, value, stdout, |writer| {
        writeln!(writer, "mark_id: {mark_id}")
    })
}

pub(super) fn simulation_marks(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
    origin: Option<quantrule_api::MarkOrigin>,
) -> Result<(), RunError> {
    let path = match origin {
        Some(origin) => format!(
            "/simulation/runs/{}/marks?origin={}",
            encode(sim_id),
            mark_origin(origin)
        ),
        None => format!("/simulation/runs/{}/marks", encode(sim_id)),
    };
    let response = client.get(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit_raw(globals.json, value.clone(), stdout, |writer| {
        output::write_records(writer, &value)
    })
}

pub(super) fn simulation_review(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}/review", encode(sim_id));
    let response = client.get(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit(globals.json, value.clone(), stdout, |writer| {
        output::simulation_review(writer, &value)
    })
}

pub(super) fn simulation_oracle(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}/oracle", encode(sim_id));
    let response = client.post_empty(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit_raw(globals.json, value.clone(), stdout, |writer| {
        output::write_records(writer, &value)
    })
}

pub(super) fn simulation_check(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}/check", encode(sim_id));
    let response = client.post_empty(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit(globals.json, value.clone(), stdout, |writer| {
        output::simulation_check(writer, &value)
    })
}

/// The optional bracket an exit-lab request carries.
pub(super) struct ExitLabOptions {
    /// Bars held at most.
    pub horizon_bars: Option<usize>,
    /// The fixed target, in ATR.
    pub target_atr: Option<f64>,
    /// The fixed stop, in ATR.
    pub stop_atr: Option<f64>,
    /// The partial target, in ATR.
    pub partial_atr: Option<f64>,
    /// The round-trip cost proxy, in basis points.
    pub cost_bps: Option<f64>,
}

pub(super) fn simulation_exit_lab(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
    options: &ExitLabOptions,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}/exit-lab", encode(sim_id));
    let mut body = serde_json::Map::new();
    if let Some(value) = options.horizon_bars {
        body.insert(String::from("horizon_bars"), serde_json::json!(value));
    }
    if let Some(value) = options.target_atr {
        body.insert(String::from("target_atr"), serde_json::json!(value));
    }
    if let Some(value) = options.stop_atr {
        body.insert(String::from("stop_atr"), serde_json::json!(value));
    }
    if let Some(value) = options.partial_atr {
        body.insert(String::from("partial_atr"), serde_json::json!(value));
    }
    if let Some(value) = options.cost_bps {
        body.insert(String::from("cost_bps"), serde_json::json!(value));
    }
    let body = serde_json::Value::Object(body).to_string();
    let response = client.post_json(&path, &body)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit(globals.json, value.clone(), stdout, |writer| {
        output::simulation_exit_lab(writer, &value)
    })
}

pub(super) fn simulation_check_show(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}/check", encode(sim_id));
    let response = client.get(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit(globals.json, value.clone(), stdout, |writer| {
        output::simulation_check(writer, &value)
    })
}

pub(super) fn simulation_decide(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
    decision: &str,
    note: &str,
) -> Result<(), RunError> {
    let body = json!({ "decision": decision, "note": note }).to_string();
    let path = format!("/simulation/runs/{}/decision", encode(sim_id));
    let response = client.post_json(&path, &body)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit_raw(globals.json, value.clone(), stdout, |writer| {
        output::write_json_line(writer, &value)
    })
}

pub(super) fn simulation_status(status: quantrule_api::SimulationStatus) -> &'static str {
    match status {
        quantrule_api::SimulationStatus::Draft => "draft",
        quantrule_api::SimulationStatus::Marking => "marking",
        quantrule_api::SimulationStatus::Reviewed => "reviewed",
        quantrule_api::SimulationStatus::Checked => "checked",
        quantrule_api::SimulationStatus::Decided => "decided",
    }
}

pub(super) fn mark_origin(origin: quantrule_api::MarkOrigin) -> &'static str {
    match origin {
        quantrule_api::MarkOrigin::Human => "human",
        quantrule_api::MarkOrigin::Oracle => "oracle",
    }
}

pub(super) fn simulation_show(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}", encode(sim_id));
    let response = client.get(&path)?;
    let value: Value = decode_json!(Value, response, &path);
    output::emit(globals.json, value.clone(), stdout, |writer| {
        output::simulation_show(writer, &value)
    })
}
