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
/// Render the simulation check table and verdict.
///
/// The check payload is a research diagnostic; the shell prints its numbers
/// and the side verdicts without adding a label.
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
}
