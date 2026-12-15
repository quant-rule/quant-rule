//! Markdown rendering for a model-claim evaluation.

use serde_json::Value;

/// Render a deterministic Markdown summary of a claim evaluation.
#[must_use]
pub(super) fn markdown(document: &Value) -> String {
    let mut lines = vec![
        "# Model Claim Evaluation".to_owned(),
        String::new(),
        format!("- Claim: `{}`", document["claim_id"].as_str().unwrap_or("")),
        format!(
            "- Type: `{}`",
            document["claim_type"].as_str().unwrap_or("")
        ),
        format!("- Metric: `{}`", document["metric"].as_str().unwrap_or("")),
        format!(
            "- Partition: `{}`",
            document["partition"].as_str().unwrap_or("")
        ),
        format!(
            "- Horizon: {} bars",
            document["horizon_bars"].as_i64().unwrap_or(0)
        ),
        format!(
            "- Verdict: `{}`",
            document["verdict"].as_str().unwrap_or("")
        ),
        String::new(),
        "| Field | Value |".to_owned(),
        "|---|---:|".to_owned(),
    ];
    for key in [
        "n",
        "clusters",
        "effect",
        "effect_lcb",
        "effect_ratio",
        "lcb_method",
        "coverage",
        "rank_ic",
        "rank_ic_lcb",
        "top_bottom_ratio",
        "top_bottom_ratio_lcb",
        "monotonicity",
        "random_p",
    ] {
        lines.push(format!(
            "| `{key}` | {} |",
            document.get(key).map_or_else(|| "—".to_owned(), display)
        ));
    }
    lines.push(String::new());
    lines.push("## Limitations".to_owned());
    lines.push(String::new());
    if let Some(values) = document.get("limitations").and_then(Value::as_array) {
        for value in values.iter().filter_map(Value::as_str) {
            lines.push(format!("- {value}"));
        }
    }
    lines.push(String::new());
    lines.join("\n")
}

fn display(value: &Value) -> String {
    if let Some(value) = value.as_f64() {
        format!("{value:.6}")
    } else if let Some(value) = value.as_i64() {
        value.to_string()
    } else {
        value.as_str().unwrap_or("—").to_owned()
    }
}
