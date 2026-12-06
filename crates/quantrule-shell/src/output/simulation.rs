//! Simulation list and check rendering.

use std::io::{self, Write};

use quantrule_api::{SimulationStatus, SimulationSummary};
use serde_json::Value;

/// Render the simulation table.
pub(crate) fn simulation_list(
    writer: &mut dyn Write,
    simulations: &[SimulationSummary],
) -> io::Result<()> {
    let mut rows = simulations.to_vec();
    rows.sort_by(|left, right| left.sim_id.cmp(&right.sim_id));
    writeln!(writer, "simulations: {}", rows.len())?;
    for simulation in rows {
        writeln!(
            writer,
            "{} status={} windows={} marks={} premise={}",
            simulation.sim_id,
            simulation_status(simulation.status),
            simulation.windows,
            simulation.marks,
            simulation.premise
        )?;
    }
    Ok(())
}
fn simulation_status(status: SimulationStatus) -> &'static str {
    match status {
        SimulationStatus::Draft => "draft",
        SimulationStatus::Marking => "marking",
        SimulationStatus::Reviewed => "reviewed",
        SimulationStatus::Checked => "checked",
        SimulationStatus::Decided => "decided",
    }
}

/// Render one simulation run's recorded detail.
pub(crate) fn simulation_show(writer: &mut dyn Write, value: &Value) -> io::Result<()> {
    let text = |name: &str| {
        value
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or("none")
            .to_owned()
    };
    let number = |name: &str| match value.get(name) {
        None | Some(Value::Null) => String::from("none"),
        Some(value) => value.to_string(),
    };
    writeln!(writer, "sim_id: {}", text("sim_id"))?;
    writeln!(writer, "status: {}", text("status"))?;
    writeln!(writer, "premise: {}", text("premise"))?;
    writeln!(writer, "bundle: {}", text("bundle"))?;
    writeln!(writer, "inputs: {}", text("inputs"))?;
    writeln!(writer, "inputs_digest: {}", text("inputs_digest"))?;
    writeln!(writer, "seed: {}", number("seed"))?;
    writeln!(writer, "criteria: {}", text("criteria"))?;
    writeln!(writer, "data_version: {}", text("data_version"))?;
    writeln!(writer, "model_version: {}", text("model_version"))?;
    writeln!(writer, "registry_version: {}", text("registry_version"))?;
    writeln!(writer, "partition: {}", text("partition"))?;
    writeln!(writer, "created_at: {}", text("created_at"))?;
    if let Some(counts) = value.get("counts") {
        writeln!(
            writer,
            "counts: windows={} marked_windows={} human_marks={} oracle_marks={}",
            counts
                .get("windows")
                .map_or_else(|| String::from("none"), Value::to_string),
            counts
                .get("marked_windows")
                .map_or_else(|| String::from("none"), Value::to_string),
            counts
                .get("human_marks")
                .map_or_else(|| String::from("none"), Value::to_string),
            counts
                .get("oracle_marks")
                .map_or_else(|| String::from("none"), Value::to_string)
        )?;
    }
    if let Some(decision) = value.get("decision").filter(|value| !value.is_null()) {
        writeln!(writer, "decision: {decision}")?;
    }
    Ok(())
}

/// Render the simulation check table and verdict.
///
/// The check payload is a research diagnostic; the shell prints its numbers
/// and the side verdicts without adding a label.
pub(crate) fn simulation_exit_lab(writer: &mut dyn Write, value: &Value) -> io::Result<()> {
    let field = |name: &str| match value.get(name) {
        None | Some(Value::Null) => String::from("none"),
        Some(value) => match value {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        },
    };
    let window = |name: &str| {
        let window = value.get(name);
        let from = window
            .and_then(|window| window.get("from"))
            .and_then(Value::as_str)
            .unwrap_or("none");
        let to = window
            .and_then(|window| window.get("to"))
            .and_then(Value::as_str)
            .unwrap_or("none");
        format!("{from}..{to}")
    };
    writeln!(writer, "sim_id: {}", field("sim_id"))?;
    writeln!(writer, "horizon_bars: {}", field("horizon_bars"))?;
    writeln!(writer, "cost_bps: {}", field("cost_bps"))?;
    writeln!(writer, "label_window: {}", window("label_window"))?;
    writeln!(writer, "check_window: {}", window("check_window"))?;
    writeln!(writer, "label_entries: {}", field("label_entries"))?;
    writeln!(writer, "check_entries: {}", field("check_entries"))?;
    for (set, key) in [("label", "label_table"), ("check", "check_table")] {
        for row in value
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let row_field = |name: &str| match row.get(name) {
                None | Some(Value::Null) => String::from("none"),
                Some(Value::String(text)) => text.clone(),
                Some(other) => other.to_string(),
            };
            writeln!(
                writer,
                "{set} side={} rule={} n={} mean_return={} hit_rate={} mean_captured={}",
                row_field("side"),
                row_field("rule"),
                row_field("n"),
                row_field("mean_return"),
                row_field("hit_rate"),
                row_field("mean_captured")
            )?;
        }
    }
    writeln!(writer, "claim: {}", field("claim"))?;
    Ok(())
}

pub(crate) fn simulation_check(writer: &mut dyn Write, value: &Value) -> io::Result<()> {
    let field = |name: &str| match value.get(name) {
        None | Some(Value::Null) => String::from("none"),
        Some(value) => value.to_string(),
    };
    writeln!(
        writer,
        "check: {}",
        value
            .get("verdict")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
    )?;
    writeln!(
        writer,
        "event: {} ({})",
        value.get("event").and_then(Value::as_str).unwrap_or("none"),
        field("event_code")
    )?;
    writeln!(writer, "from: {}", field("from"))?;
    writeln!(writer, "to: {}", field("to"))?;
    writeln!(writer, "cost_bps: {}", field("cost_bps"))?;
    writeln!(writer, "control_mode: {}", field("control_mode"))?;
    writeln!(writer, "events: {}", field("events"))?;
    writeln!(writer, "mean_net: {}", field("mean_net"))?;
    writeln!(writer, "hit_rate: {}", field("hit_rate"))?;
    writeln!(writer, "control: {}", field("control"))?;
    writeln!(writer, "control_mean_net: {}", field("control_mean_net"))?;
    writeln!(writer, "control_hit_rate: {}", field("control_hit_rate"))?;
    writeln!(
        writer,
        "positive_half_years: {}",
        field("positive_half_years")
    )?;
    writeln!(writer, "passed: {}", field("passed"))?;
    for failure in value
        .get("failures")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        writeln!(writer, "failure: {}", failure.as_str().unwrap_or("-"))?;
    }
    for side in value
        .get("sides")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        writeln!(
            writer,
            "side {}: {} filter={}",
            side.get("side").and_then(Value::as_str).unwrap_or("none"),
            side.get("verdict")
                .and_then(Value::as_str)
                .unwrap_or("none"),
            side.get("filter")
                .map_or_else(|| String::from("none"), Value::to_string)
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_missing_measurement_prints_none() {
        let value = json!({
            "event": "signal.ema_pair_cross",
            "event_code": 149,
            "from": "2018-01-01",
            "to": "2022-12-31",
            "cost_bps": 6.0,
            "control_mode": "event",
            "events": 0,
            "mean_net": null,
            "hit_rate": null,
            "control": 0,
            "control_mean_net": null,
            "control_hit_rate": null,
            "positive_half_years": null,
            "passed": false,
            "failures": ["long: fewer than 30 non-overlapping events"],
            "verdict": "underpowered",
            "sides": [
                { "side": "long", "verdict": "underpowered", "filter": {} }
            ]
        });
        let mut out = Vec::new();
        simulation_check(&mut out, &value).expect("render");
        let text = String::from_utf8(out).expect("utf8");
        assert!(text.contains("mean_net: none"), "{text}");
        assert!(text.contains("positive_half_years: none"), "{text}");
        assert!(text.contains("control_mode: \"event\""), "{text}");
    }

    #[test]
    fn every_public_check_verdict_prints_exactly() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/client-parity/simulation-check.json"
        ))
        .expect("the shared verdict fixture is JSON");
        let payloads = fixture["payloads"].as_array().expect("payloads");
        assert_eq!(payloads.len(), 3);
        for payload in payloads {
            let mut out = Vec::new();
            simulation_check(&mut out, payload).expect("render");
            let text = String::from_utf8(out).expect("utf8");
            let verdict = payload["verdict"].as_str().expect("verdict");
            assert!(
                text.starts_with(&format!("check: {verdict}\n")),
                "{verdict} was not printed exactly: {text}"
            );
            assert!(
                text.lines().any(|line| line.starts_with("side ")),
                "a side verdict is missing: {text}"
            );
        }
    }
}
