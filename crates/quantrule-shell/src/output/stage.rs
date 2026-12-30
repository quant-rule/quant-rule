//! Diagnostic stage rendering.

use std::io::{self, Write};

use quantrule_api::{StageRunDetail, StageRunSummary, StageStatus};
use serde_json::Value;

use super::StageEventsView;
use super::json::value_text;

/// Render a stage submission.
pub(crate) fn stage_submitted(
    writer: &mut dyn Write,
    stage_run_id: &str,
    state: &str,
    created: bool,
) -> io::Result<()> {
    writeln!(writer, "stage_run_id: {stage_run_id}")?;
    writeln!(writer, "state: {state}")?;
    writeln!(writer, "created: {created}")
}

/// Render the stage table.
pub(crate) fn stage_list(writer: &mut dyn Write, stages: &[StageRunSummary]) -> io::Result<()> {
    let mut rows = stages.to_vec();
    rows.sort_by(|left, right| {
        right
            .submitted_at
            .cmp(&left.submitted_at)
            .then_with(|| left.stage_run_id.cmp(&right.stage_run_id))
    });
    writeln!(writer, "stages: {}", rows.len())?;
    for stage in rows {
        writeln!(
            writer,
            "{} kind={} state={} config={} submitted={} artifact={} cited={}",
            stage.stage_run_id,
            stage.kind.as_str(),
            stage.state.as_str(),
            stage.config_id,
            stage.submitted_at,
            stage
                .artifact_id
                .as_ref()
                .map_or_else(|| String::from("none"), ToString::to_string),
            stage.cited
        )?;
    }
    Ok(())
}

/// Render one stage detail.
pub(crate) fn stage_detail(writer: &mut dyn Write, detail: &StageRunDetail) -> io::Result<()> {
    writeln!(writer, "stage_run_id: {}", detail.stage_run_id)?;
    writeln!(writer, "kind: {}", detail.kind.as_str())?;
    writeln!(writer, "state: {}", detail.state.as_str())?;
    writeln!(writer, "owner: {}", detail.owner)?;
    writeln!(writer, "config_id: {}", detail.config_id)?;
    writeln!(
        writer,
        "input: {} {}",
        detail.input.label(),
        detail.input.digest()
    )?;
    writeln!(writer, "data_version: {}", detail.provenance.data_version)?;
    writeln!(writer, "config_hash: {}", detail.provenance.config_hash)?;
    writeln!(writer, "model_version: {}", detail.provenance.model_version)?;
    writeln!(writer, "image_digest: {}", detail.provenance.image_digest)?;
    writeln!(writer, "attempts: {}", detail.attempts)?;
    writeln!(
        writer,
        "error: {}",
        detail.error.as_deref().unwrap_or("none")
    )?;
    match &detail.artifact {
        Some(artifact) => {
            writeln!(writer, "artifact_id: {}", artifact.artifact_id)?;
            writeln!(writer, "artifacts: {}", artifact.files.len())?;
            for file in &artifact.files {
                writeln!(
                    writer,
                    "artifact {}: bytes={} sha256={}",
                    file.name, file.bytes, file.sha256
                )?;
            }
        }
        None => {
            writeln!(writer, "artifact_id: none")?;
            writeln!(writer, "artifacts: 0")?;
        }
    }
    writeln!(writer, "evidence: {}", detail.evidence)?;
    writeln!(writer, "cited: {}", detail.cited)
}

/// Render a downloaded stage artifact set.
pub(crate) fn stage_fetched(
    writer: &mut dyn Write,
    stage_run_id: &str,
    directory: &str,
    artifacts: &[(String, u64, String, String)],
) -> io::Result<()> {
    writeln!(writer, "stage_run_id: {stage_run_id}")?;
    writeln!(writer, "directory: {directory}")?;
    for (name, bytes, digest, path) in artifacts {
        writeln!(
            writer,
            "artifact {name}: bytes={bytes} sha256={digest} written={path}"
        )?;
    }
    Ok(())
}

/// Render the deleted stage identity.
pub(crate) fn stage_deleted(writer: &mut dyn Write, stage_run_id: &str) -> io::Result<()> {
    writeln!(writer, "deleted: {stage_run_id}")
}

/// Render one published strategy decision without recomputing it.
pub(crate) fn stage_explain(
    writer: &mut dyn Write,
    stage_run_id: &str,
    bar: usize,
    record: &Value,
) -> io::Result<()> {
    writeln!(writer, "stage_run_id: {stage_run_id}")?;
    writeln!(writer, "bar_index: {bar}")?;
    for field in [
        "decision",
        "side",
        "reason",
        "position_before",
        "position_after",
    ] {
        writeln!(writer, "{field}: {}", value_text(&record[field]))?;
    }
    if let Some(object) = record.as_object() {
        let shown = [
            "schema",
            "bar_index",
            "decision",
            "side",
            "reason",
            "position_before",
            "position_after",
        ];
        for (key, value) in object {
            if shown.contains(&key.as_str()) {
                continue;
            }
            if key == "evidence" {
                writeln!(writer, "evidence: {}", evidence_text(value))?;
            } else {
                writeln!(writer, "{key}: {}", value_text(value))?;
            }
        }
    }
    Ok(())
}

/// Render a decision's published evidence, mapping state codes to words.
fn evidence_text(value: &Value) -> String {
    let Some(items) = value.as_array() else {
        return value_text(value);
    };
    if items.is_empty() {
        return "none".to_owned();
    }
    items
        .iter()
        .map(|item| {
            let Some(record) = item.as_object() else {
                return value_text(item);
            };
            if record.get("kind").and_then(Value::as_str) != Some("state") {
                return value_text(item);
            }
            let field = record
                .get("field")
                .and_then(Value::as_str)
                .unwrap_or("state");
            let code = record.get("value").and_then(Value::as_i64);
            let word =
                code.map_or_else(|| "none".to_owned(), |code| state_word(field, code as i32));
            let mut parts = vec![format!("{field} = {word}")];
            if let Some(timeframe) = record.get("timeframe_secs") {
                parts.push(format!("timeframe_secs={}", value_text(timeframe)));
            }
            if let Some(bar) = record.get("bar_index") {
                parts.push(format!("bar={}", value_text(bar)));
            }
            format!("state: {}", parts.join(", "))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn state_word(field: &str, code: i32) -> String {
    use super::labels_generated::{
        adx_regime_label, adx_slope_label, di_state_label, ema_stack_label, leg_direction_label,
        macd_histogram_state_label, macd_state_label, rsi_zone_label, rvol_regime_label,
        structure_state_label, unknown_code_label, vol_regime_label,
    };
    let label = match field {
        "ema_stack" => ema_stack_label(code),
        "rsi_zone" => rsi_zone_label(code),
        "macd_state" => macd_state_label(code),
        "macd_histogram_state" => macd_histogram_state_label(code),
        "adx_regime" => adx_regime_label(code),
        "adx_slope" => adx_slope_label(code),
        "di_state" => di_state_label(code),
        "rvol_regime" => rvol_regime_label(code),
        "vol_regime" => vol_regime_label(code),
        "structure_state" => structure_state_label(code),
        "progression_leg_direction" => leg_direction_label(code),
        _ => "unknown",
    };
    unknown_code_label(label, code)
}

/// Render one model-stage event batch and its report coverage.
pub(crate) fn stage_events(writer: &mut dyn Write, view: &StageEventsView) -> io::Result<()> {
    writeln!(writer, "stage_run_id: {}", view.stage_run_id)?;
    writeln!(writer, "timeframe: {}", view.timeframe)?;
    writeln!(writer, "events: {}", view.events.len())?;
    writeln!(writer, "{}", view.columns.join(","))?;
    for event in &view.events {
        let row: Vec<&str> = view
            .columns
            .iter()
            .map(|column| event.get(column).map_or("", String::as_str))
            .collect();
        writeln!(writer, "{}", row.join(","))?;
    }
    writeln!(writer, "coverage: {}", view.coverage.len())?;
    for entry in &view.coverage {
        writeln!(
            writer,
            "timeframe_secs={} bars={} expected_bars={} coverage_share={}",
            value_text(&entry["timeframe_secs"]),
            value_text(&entry["bars"]),
            value_text(&entry["expected_bars"]),
            value_text(&entry["coverage_share"])
        )?;
    }
    Ok(())
}
pub(super) fn stage_status(status: StageStatus) -> &'static str {
    status.as_str()
}

#[cfg(test)]
mod tests {
    use super::stage_explain;
    use serde_json::json;

    #[test]
    fn strategy_evidence_maps_state_codes_to_words() {
        let record = json!({
            "decision": "enter",
            "side": "long",
            "reason": "entry",
            "position_before": "flat",
            "position_after": "long",
            "evidence": [
                {"kind": "state", "field": "macd_state", "value": 1, "timeframe_secs": 300, "bar_index": 4},
                {"kind": "state", "field": "vol_regime", "value": 9, "timeframe_secs": 300, "bar_index": 4}
            ]
        });
        let mut output = Vec::new();
        stage_explain(&mut output, "stage-1", 4, &record).expect("render");
        let text = String::from_utf8(output).expect("utf8");
        assert!(text.contains("macd_state = bullish"), "{text}");
        assert!(text.contains("vol_regime = unknown(9)"), "{text}");
        assert!(!text.contains("macd_state = 1"), "{text}");
    }
}
