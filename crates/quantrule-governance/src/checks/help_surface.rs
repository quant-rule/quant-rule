//! Check that the generated help surface covers every published id.
//!
//! The contract is the one source of the panel, metric, chart, colour, layout,
//! and navigation tables. This checker proves the source of truth is complete:
//! every metric the analysis emits and every chart the evidence service renders
//! has an entry, the shell and browser read the generated tables instead of a
//! parallel copy, and the manual chapters name the same surface.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

const CONTRACT: &str = "contracts/client-surface.json";
const METRICS_DIR: &str = "crates/quantrule-research/src/analysis";
const CHARTS: &str = "crates/quantrule-evidence-service/src/routes/runs/charts.rs";
const SHELL_TOPICS: &str = "crates/quantrule-shell/src/command/help/topics.rs";
const WEB_DOCS: &str = "apps/web/src/lib/docs.ts";
const WEB_CAPABILITIES: &str = "apps/web/src/lib/capabilities.ts";
const WEB_HELP: &str = "apps/web/src/lib/HelpPanel.svelte";
const PANEL_MANUAL: &str = "docs/manual/20-panel-guide.md";
const METRIC_MANUAL: &str = "docs/manual/21-metric-dictionary.md";
const CLI_MANUAL: &str = "docs/manual/22-cli-visual-guide.md";

/// Check the generated help surface.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    match run(root) {
        Ok(diagnostics) => diagnostics,
        Err(message) => vec![Diagnostic::path(
            "help-surface",
            &root.join(CONTRACT),
            root,
            message,
        )],
    }
}

fn run(root: &Path) -> Result<Vec<Diagnostic>, String> {
    let contract_path = root.join(CONTRACT);
    let text = fs::read_to_string(&contract_path)
        .map_err(|error| format!("cannot read the contract: {error}"))?;
    let contract: Value = serde_json::from_str(&text)
        .map_err(|error| format!("the contract is not JSON: {error}"))?;
    let topics = contract
        .get("help_topics")
        .ok_or_else(|| String::from("the contract has no help_topics"))?;
    let mut diagnostics = Vec::new();

    let panels = entries(topics, "panels", "entries");
    let metrics = entries(topics, "metrics", "entries");
    let charts = entries(topics, "charts", "entries");
    let colors = entries(topics, "colors", "entries");
    let layout = entries(topics, "layout", "entries");
    let screens = topics
        .get("navigation")
        .and_then(|navigation| navigation.get("screens"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    if panels.is_empty() {
        diagnostics.push(finding(root, &contract_path, "the panel guide is empty"));
    }
    if metrics.is_empty() {
        diagnostics.push(finding(
            root,
            &contract_path,
            "the metric dictionary is empty",
        ));
    }
    if charts.is_empty() {
        diagnostics.push(finding(
            root,
            &contract_path,
            "the chart dictionary is empty",
        ));
    }
    if colors.is_empty() {
        diagnostics.push(finding(root, &contract_path, "the colour legend is empty"));
    }
    if layout.is_empty() {
        diagnostics.push(finding(root, &contract_path, "the CLI layout is empty"));
    }
    if screens.is_empty() {
        diagnostics.push(finding(root, &contract_path, "the navigation is empty"));
    }

    let panel_ids: BTreeSet<String> = ids(panels, "id");
    for screen in screens {
        let id = screen.get("id").and_then(Value::as_str).unwrap_or("");
        if !panel_ids.contains(id) {
            diagnostics.push(finding(
                root,
                &contract_path,
                &format!("the navigation screen {id:?} has no panel guide entry"),
            ));
        }
    }

    let emitted_metrics = emitted_metrics(root)?;
    let documented_metrics: BTreeSet<String> = ids(metrics, "id");
    for id in &emitted_metrics {
        if !documented_metrics.contains(id) {
            diagnostics.push(finding(
                root,
                &contract_path,
                &format!("the metric {id:?} is emitted but has no dictionary entry"),
            ));
        }
    }
    for id in &documented_metrics {
        if !emitted_metrics.contains(id) {
            diagnostics.push(finding(
                root,
                &contract_path,
                &format!("the metric {id:?} is documented but is never emitted"),
            ));
        }
    }

    let chart_ids = emitted_charts(root)?;
    let documented_charts: BTreeSet<String> = ids(charts, "id");
    for id in &chart_ids {
        if !documented_charts.contains(id) {
            diagnostics.push(finding(
                root,
                &contract_path,
                &format!("the chart {id:?} is rendered but has no dictionary entry"),
            ));
        }
    }
    for id in &documented_charts {
        if !chart_ids.contains(id) {
            diagnostics.push(finding(
                root,
                &contract_path,
                &format!("the chart {id:?} is documented but is never rendered"),
            ));
        }
    }

    check_source(
        root,
        &mut diagnostics,
        SHELL_TOPICS,
        &[
            "generated::PANELS",
            "generated::METRICS",
            "generated::CHARTS",
            "generated::COLORS",
            "generated::LAYOUT",
        ],
    );
    check_source(root, &mut diagnostics, WEB_DOCS, &["HELP_TOPICS"]);
    check_source(root, &mut diagnostics, WEB_CAPABILITIES, &["NAVIGATION"]);
    check_source(
        root,
        &mut diagnostics,
        WEB_HELP,
        &[
            "HELP_TOPICS.panels",
            "HELP_TOPICS.metrics",
            "HELP_TOPICS.charts",
            "HELP_TOPICS.colors",
            "HELP_TOPICS.layout",
        ],
    );

    let panel_manual = fs::read_to_string(root.join(PANEL_MANUAL)).unwrap_or_default();
    for panel in panels {
        let title = panel.get("title").and_then(Value::as_str).unwrap_or("");
        if !panel_manual.contains(title) {
            diagnostics.push(finding(
                root,
                &root.join(PANEL_MANUAL),
                &format!("the panel guide does not name {title:?}"),
            ));
        }
    }
    let metric_manual = fs::read_to_string(root.join(METRIC_MANUAL)).unwrap_or_default();
    let expected = format!("{} metric ids", documented_metrics.len());
    if !metric_manual.contains(&expected) {
        diagnostics.push(finding(
            root,
            &root.join(METRIC_MANUAL),
            &format!("the metric dictionary does not state the generated count ({expected})"),
        ));
    }
    let cli_manual = fs::read_to_string(root.join(CLI_MANUAL)).unwrap_or_default();
    for id in &chart_ids {
        if !cli_manual.contains(id) {
            diagnostics.push(finding(
                root,
                &root.join(CLI_MANUAL),
                &format!("the CLI guide does not name chart {id:?}"),
            ));
        }
    }
    for color in colors {
        let role = color.get("role").and_then(Value::as_str).unwrap_or("");
        if !cli_manual.contains(role) {
            diagnostics.push(finding(
                root,
                &root.join(CLI_MANUAL),
                &format!("the CLI guide does not name colour role {role:?}"),
            ));
        }
    }

    Ok(diagnostics)
}

fn entries<'a>(topics: &'a Value, section: &str, key: &str) -> &'a [Value] {
    topics
        .get(section)
        .and_then(|value| value.get(key))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn ids(entries: &[Value], key: &str) -> BTreeSet<String> {
    entries
        .iter()
        .filter_map(|entry| entry.get(key).and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

fn emitted_metrics(root: &Path) -> Result<BTreeSet<String>, String> {
    let directory = root.join(METRICS_DIR);
    let mut found = BTreeSet::new();
    let entries = fs::read_dir(&directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("metrics_") || !name.ends_with(".rs") {
            continue;
        }
        let text = fs::read_to_string(entry.path())
            .map_err(|error| format!("cannot read {name}: {error}"))?;
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if !line.contains("builder.add(") {
                continue;
            }
            let mut candidate = line;
            loop {
                if let Some(id) = first_quoted(candidate) {
                    // A dynamic id is a variable; its values are the quoted
                    // match arms below, collected separately.
                    if id != "regime" {
                        found.insert(id.to_owned());
                    }
                    break;
                }
                let Some(next) = lines.next() else {
                    break;
                };
                candidate = next;
            }
        }
        for line in text.lines() {
            if !line.contains("regime_") {
                continue;
            }
            let mut rest = line;
            while let Some(start) = rest.find('"') {
                let after = &rest[start + 1..];
                let Some(end) = after.find('"') else {
                    break;
                };
                let id = &after[..end];
                if id.starts_with("regime_") {
                    found.insert(id.to_owned());
                }
                rest = &after[end + 1..];
            }
        }
    }
    Ok(found)
}

fn emitted_charts(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join(CHARTS);
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut found = BTreeSet::new();
    let mut inside = false;
    for line in text.lines() {
        if line.contains("const CHART_IDS") {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if line.contains("];") {
            break;
        }
        if let Some(id) = first_quoted(line) {
            found.insert(id.to_owned());
        }
    }
    Ok(found)
}

fn first_quoted(line: &str) -> Option<&str> {
    let start = line.find('"')? + 1;
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn check_source(root: &Path, diagnostics: &mut Vec<Diagnostic>, path: &str, needles: &[&str]) {
    let full = root.join(path);
    let text = fs::read_to_string(&full).unwrap_or_default();
    for needle in needles {
        if !text.contains(needle) {
            diagnostics.push(finding(
                root,
                &full,
                &format!("the generated help surface is not read here (missing {needle:?})"),
            ));
        }
    }
}

fn finding(root: &Path, path: &Path, message: &str) -> Diagnostic {
    Diagnostic::path("help-surface", path, root, message)
}
