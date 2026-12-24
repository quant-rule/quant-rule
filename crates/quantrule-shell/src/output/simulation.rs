//! Simulation list and check rendering.

use std::io::{self, Write};

use quantrule_api::{SimulationStatus, SimulationSummary};
use serde_json::Value;

use super::labels_generated::{atr_bucket_label, ema_stack_label, rsi_zone_label};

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
    writeln!(writer, "timeframe_secs: {}", number("timeframe_secs"))?;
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

/// Render the human-versus-oracle review counts.
///
/// The matrix is a presentation of two published mark sets. The shell prints
/// the counts and the per-window rows; `--json` prints the server document.
pub(crate) fn simulation_review(writer: &mut dyn Write, value: &Value) -> io::Result<()> {
    let count = |name: &str| {
        value
            .get(name)
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    };
    writeln!(
        writer,
        "sim_id: {}",
        value
            .get("sim_id")
            .and_then(Value::as_str)
            .unwrap_or("none")
    )?;
    writeln!(
        writer,
        "matched: {} agreed: {} disagreed: {} human_only: {} oracle_only: {}",
        count("matched"),
        count("agreed"),
        count("disagreed"),
        count("human_only"),
        count("oracle_only")
    )?;
    for cell in value
        .get("cells")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let pairs = cell
            .get("pairs")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        if pairs == 0 {
            continue;
        }
        writeln!(
            writer,
            "cell human={} oracle={} pairs={pairs}",
            cell.get("human").and_then(Value::as_str).unwrap_or("none"),
            cell.get("oracle").and_then(Value::as_str).unwrap_or("none")
        )?;
    }
    for window in value
        .get("windows")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let field = |name: &str| {
            window
                .get(name)
                .map_or_else(|| String::from("none"), Value::to_string)
        };
        writeln!(
            writer,
            "window chart={} human={} oracle={} matched={} agreed={} disagreed={} human_only={} oracle_only={}",
            field("chart"),
            field("human"),
            field("oracle"),
            field("matched"),
            field("agreed"),
            field("disagreed"),
            field("human_only"),
            field("oracle_only")
        )?;
    }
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
    let thresholds = value.get("thresholds");
    for failure in value
        .get("failures")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        writeln!(writer, "failure: {}", failure_text(failure, thresholds))?;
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

/// Render the continuous series as a numbered candle table.
pub(crate) fn simulation_series(writer: &mut dyn Write, value: &Value) -> io::Result<()> {
    let field = |name: &str| text(value.get(name));
    writeln!(
        writer,
        "series: sim_id={} chart={} timeframe_secs={} window_bars={} context_bars={} marking={}..{} context={}..{}",
        field("sim_id"),
        field("chart"),
        field("timeframe_secs"),
        field("window_bars"),
        field("context_bars"),
        field("marking_start"),
        field("marking_end"),
        field("context_start"),
        field("context_end")
    )?;
    writeln!(
        writer,
        "bar absolute_bar time context markable open high low close volume ema_fast ema_mid ema_slow panel"
    )?;
    let panel = value
        .get("panel")
        .and_then(|panel| panel.get("values"))
        .and_then(Value::as_array);
    for (index, candle) in value
        .get("candles")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let bar = candle
            .get("window_bar")
            .filter(|bar| !bar.is_null())
            .map_or_else(|| text(candle.get("absolute_bar")), |bar| text(Some(bar)));
        writeln!(
            writer,
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            bar,
            text(candle.get("absolute_bar")),
            text(candle.get("time")),
            text(candle.get("context")),
            text(candle.get("markable")),
            text(candle.get("open")),
            text(candle.get("high")),
            text(candle.get("low")),
            text(candle.get("close")),
            text(candle.get("volume")),
            text(value.get("ema_fast").and_then(|rows| rows.get(index))),
            text(value.get("ema_mid").and_then(|rows| rows.get(index))),
            text(value.get("ema_slow").and_then(|rows| rows.get(index))),
            text(panel.and_then(|rows| rows.get(index)))
        )?;
    }
    Ok(())
}

/// Render the chart download receipt.
pub(crate) fn simulation_chart(writer: &mut dyn Write, value: &Value) -> io::Result<()> {
    for name in [
        "sim_id",
        "chart",
        "timeframe_secs",
        "marking_start",
        "marking_end",
        "context_start",
        "context_end",
        "path",
        "bytes",
    ] {
        writeln!(writer, "{name}: {}", text(value.get(name)))?;
    }
    Ok(())
}

/// Render the indicator-at-marks meta evaluation.
pub(crate) fn simulation_meta(writer: &mut dyn Write, value: &Value) -> io::Result<()> {
    let field = |name: &str| text(value.get(name));
    writeln!(
        writer,
        "meta: sim_id={} timeframe_secs={} horizon_bars={} min_cell={} origin={}",
        field("sim_id"),
        field("timeframe_secs"),
        field("horizon_bars"),
        field("min_cell"),
        field("origin")
    )?;
    let window = |name: &str| {
        let window = value.get(name);
        format!(
            "{}..{}",
            text(window.and_then(|window| window.get("from"))),
            text(window.and_then(|window| window.get("to")))
        )
    };
    writeln!(writer, "label_window: {}", window("label_window"))?;
    writeln!(writer, "check_window: {}", window("check_window"))?;
    writeln!(writer, "unmatched: {}", field("unmatched"))?;
    for row in value
        .get("rows")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        writeln!(
            writer,
            "row chart={} chart_index={} bar={} window_bar={} side={} quality={} return_50={} mfe_50={} mae_50={} ema_stack={} rsi_zone={} rsi={} atr_ratio={} adx={} atr_bucket={}",
            text(row.get("chart")),
            text(row.get("chart_index")),
            text(row.get("bar")),
            text(row.get("window_bar")),
            text(row.get("side")),
            text(row.get("quality")),
            text(row.get("return_50")),
            text(row.get("mfe_50")),
            text(row.get("mae_50")),
            code_label(row.get("ema_stack"), ema_stack_label),
            code_label(row.get("rsi_zone"), rsi_zone_label),
            text(row.get("rsi")),
            text(row.get("atr_ratio")),
            text(row.get("adx")),
            code_label(row.get("atr_bucket"), atr_bucket_label)
        )?;
    }
    for cell in value
        .get("cells")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        writeln!(
            writer,
            "cell side={} ema_stack={} atr_bucket={} n={} mean_return={} hit_rate={} mean_mfe={} mean_mae={}",
            text(cell.get("side")),
            code_label(cell.get("ema_stack"), ema_stack_label),
            code_label(cell.get("atr_bucket"), atr_bucket_label),
            text(cell.get("n")),
            text(cell.get("mean_return")),
            text(cell.get("hit_rate")),
            text(cell.get("mean_mfe")),
            text(cell.get("mean_mae"))
        )?;
    }
    match value
        .get("candidate")
        .filter(|candidate| !candidate.is_null())
    {
        Some(candidate) => writeln!(
            writer,
            "candidate: side={} ema_stack={} atr_bucket={} n={} mean_return={}",
            text(candidate.get("side")),
            code_label(candidate.get("ema_stack"), ema_stack_label),
            code_label(candidate.get("atr_bucket"), atr_bucket_label),
            text(candidate.get("n")),
            text(candidate.get("mean_return"))
        )?,
        None => writeln!(writer, "candidate: none")?,
    }
    match value.get("check").filter(|check| !check.is_null()) {
        Some(check) => {
            writeln!(
                writer,
                "check: verdict={} underpowered={} filtered_n={} control_n={}",
                text(check.get("verdict")),
                text(check.get("underpowered")),
                text(check.get("filtered").and_then(|stats| stats.get("n"))),
                text(check.get("control").and_then(|stats| stats.get("n")))
            )?;
        }
        None => writeln!(writer, "check: none")?,
    }
    writeln!(writer, "claim: {}", field("claim"))?;
    Ok(())
}

fn text(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::from("none"),
        Some(Value::String(text)) => text.clone(),
        Some(value) => value.to_string(),
    }
}

fn code_label(value: Option<&Value>, label: fn(i32) -> &'static str) -> String {
    match value {
        None | Some(Value::Null) => String::from("—"),
        Some(value) => value
            .as_i64()
            .and_then(|code| i32::try_from(code).ok())
            .map_or_else(
                || format!("unknown({value})"),
                |code| super::labels_generated::unknown_code_label(label(code), code),
            ),
    }
}

fn failure_text(failure: &Value, thresholds: Option<&Value>) -> String {
    let min_events = thresholds
        .and_then(|value| value.get("min_events"))
        .and_then(Value::as_u64)
        .unwrap_or(30);
    let min_half_years = thresholds
        .and_then(|value| value.get("min_positive_half_years"))
        .and_then(Value::as_u64)
        .unwrap_or(3);
    let code = failure.get("code").and_then(Value::as_str).unwrap_or("");
    let message = match code {
        "no_side_result" => String::from("the check produced no side result"),
        "too_few_events" => {
            format!("fewer than {min_events} non-overlapping events")
        }
        "mean_net_not_positive" => String::from("the filtered mean net is not positive"),
        "hit_rate_not_above_half" => String::from("the filtered hit rate is not above 50%"),
        "mean_net_not_above_control" => {
            String::from("the filtered set does not beat the control mean")
        }
        "hit_rate_not_above_control" => {
            String::from("the filtered set does not beat the control hit rate")
        }
        "direction_not_three_half_years" => {
            format!("the direction does not hold in {min_half_years} half-years")
        }
        other => format!("unknown({other})"),
    };
    match failure.get("side").and_then(Value::as_str) {
        Some(side) => format!("{side}: {message}"),
        None => message,
    }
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
            "failures": [{ "code": "too_few_events", "side": "long" }],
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
        assert!(
            text.contains("failure: long: fewer than 30 non-overlapping events"),
            "{text}"
        );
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
            if payload["failures"]
                .as_array()
                .is_some_and(|failures| !failures.is_empty())
            {
                assert!(
                    text.lines().any(|line| line.starts_with("failure: ")),
                    "a structured failure was not mapped: {text}"
                );
            }
        }
    }
}
