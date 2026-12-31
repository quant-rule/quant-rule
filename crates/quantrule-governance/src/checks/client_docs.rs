//! Check the client document and model index against the tree.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::checks::markdown;
use crate::report::Diagnostic;

const SCREEN_HEADER: &str = "| Screen | Component | Shows | Empty state |";
const STORE_HEADER: &str = "| Store | Holds | Polling |";

/// Check screens, stores, navigation labels, commands, and registry counts.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let client_path = root.join("docs/architecture/client.md");
    let client = fs::read_to_string(&client_path).unwrap_or_default();
    let library = root.join("apps/web/src/lib");
    let mut diagnostics = Vec::new();
    check_view_count(root, &mut diagnostics);
    let screens = markdown::rows(&client, SCREEN_HEADER);
    if screens.is_empty() {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &client_path,
            root,
            format!("no '{SCREEN_HEADER}' table"),
        ));
    }
    let mut screen_names = Vec::new();
    for row in &screens {
        let screen = row.first().cloned().unwrap_or_default();
        let component = row
            .get(1)
            .map(|cell| markdown::unquote(cell))
            .unwrap_or_default();
        screen_names.push(screen.clone());
        let path = if component.starts_with("apps/") {
            root.join(&component)
        } else {
            library.join(&component)
        };
        if component.is_empty() || !path.is_file() {
            diagnostics.push(Diagnostic::path(
                "client-docs",
                &client_path,
                root,
                format!("screen {screen:?} names missing component {component:?}"),
            ));
        }
    }
    let stores = markdown::rows(&client, STORE_HEADER);
    if stores.is_empty() {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &client_path,
            root,
            format!("no '{STORE_HEADER}' table"),
        ));
    }
    for row in &stores {
        let store = row
            .first()
            .map(|cell| markdown::unquote(cell))
            .unwrap_or_default();
        if !store.is_empty() && !library.join(&store).is_file() {
            diagnostics.push(Diagnostic::path(
                "client-docs",
                &client_path,
                root,
                format!("store {store:?} does not exist"),
            ));
        }
    }
    let capabilities_path = library.join("capabilities.ts");
    if !capabilities_path.is_file() {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &capabilities_path,
            root,
            "the browser command map is missing",
        ));
    } else {
        let text = fs::read_to_string(&capabilities_path).unwrap_or_default();
        if !text.contains("SECTIONS = NAVIGATION.screens") {
            diagnostics.push(Diagnostic::path(
                "client-docs",
                &capabilities_path,
                root,
                "the navigation is not read from the generated contract",
            ));
        }
        let labels = navigation_labels(root);
        if labels.is_empty() {
            diagnostics.push(Diagnostic::path(
                "client-docs",
                &capabilities_path,
                root,
                "the contract navigation has no screens",
            ));
        }
        for label in labels {
            if !screen_names.contains(&label) {
                diagnostics.push(Diagnostic::path(
                    "client-docs",
                    &client_path,
                    root,
                    format!("navigation label {label:?} has no screen row"),
                ));
            }
        }
        // The command entries are generated; contractBinding.test.ts checks
        // every command's component and test id against the contract.
    }
    let registry_path = root.join("docs/registry/indicators.json");
    let readme_path = root.join("docs/model/README.md");
    let Ok(registry_text) = fs::read_to_string(&registry_path) else {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &registry_path,
            root,
            "the registry is missing",
        ));
        return diagnostics;
    };
    let Ok(registry) = serde_json::from_str::<Value>(&registry_text) else {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &registry_path,
            root,
            "the registry is not valid JSON",
        ));
        return diagnostics;
    };
    let Ok(readme) = fs::read_to_string(&readme_path) else {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &readme_path,
            root,
            "the model index is missing",
        ));
        return diagnostics;
    };
    let indicators = registry
        .get("indicators")
        .and_then(Value::as_array)
        .map_or(0, |rows| active_count(rows));
    let events = registry
        .get("events")
        .and_then(Value::as_array)
        .map_or(0, |rows| active_count(rows));
    for (kind, expected) in [("indicator", indicators), ("event", events)] {
        let needle = format!("| {} verification matrix | Current; ", title_case(kind));
        let Some(line) = readme.lines().find(|line| line.starts_with(&needle)) else {
            diagnostics.push(Diagnostic::path(
                "client-docs",
                &readme_path,
                root,
                format!("the {kind} verification row is missing"),
            ));
            continue;
        };
        let observed = line
            .strip_prefix(&needle)
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|value| value.parse::<usize>().ok());
        if observed != Some(expected) {
            diagnostics.push(Diagnostic::path(
                "client-docs",
                &readme_path,
                root,
                format!(
                    "{} {kind} rows, registry has {expected}",
                    observed.map_or_else(|| "no".to_owned(), |value| value.to_string())
                ),
            ));
        }
    }
    diagnostics
}

fn active_count(rows: &[Value]) -> usize {
    rows.iter()
        .filter(|row| row.get("status").and_then(Value::as_str) == Some("active"))
        .count()
}

fn check_view_count(root: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let contract_path = root.join("contracts/client-surface.json");
    let Ok(contract) = fs::read_to_string(&contract_path) else {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &contract_path,
            root,
            "the client contract is missing",
        ));
        return;
    };
    let Ok(value) = serde_json::from_str::<Value>(&contract) else {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &contract_path,
            root,
            "the client contract is not JSON",
        ));
        return;
    };
    let Some(views) = value.get("views").and_then(Value::as_object) else {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &contract_path,
            root,
            "the client contract has no views array",
        ));
        return;
    };
    let doc_path = PathBuf::from("docs/architecture/client-conformance.md");
    let full = root.join(&doc_path);
    let Ok(doc) = fs::read_to_string(&full) else {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &full,
            root,
            "the client conformance page is missing",
        ));
        return;
    };
    let needle = format!("{} `ViewSpec` entries", views.len());
    if !doc.contains(&needle) {
        diagnostics.push(Diagnostic::path(
            "client-docs",
            &full,
            root,
            format!(
                "the conformance page does not name {needle}; the contract has {}",
                views.len()
            ),
        ));
    }
}

fn navigation_labels(root: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(root.join("contracts/client-surface.json")) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    value
        .pointer("/help_topics/navigation/screens")
        .and_then(Value::as_array)
        .map(|screens| {
            screens
                .iter()
                .filter_map(|screen| screen.get("label").and_then(Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn title_case(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_normative_run_record_is_v3() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = fs::read_to_string(root.join("AGENTS.md")).expect("AGENTS.md");
        assert!(text.contains("research.improvement_runs"));
        assert!(text.contains("historical v2"));
        assert!(!text.contains("An improvement run is one dated folder under"));
        assert!(!text.contains("the run store records under `data/improvement/"));
    }

    #[test]
    fn a_stale_view_count_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-client-docs-views-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("contracts")).expect("contract tree");
        fs::create_dir_all(root.join("docs/architecture")).expect("docs tree");
        fs::write(
            root.join("contracts/client-surface.json"),
            r#"{"views":{"a":{},"b":{}}}"#,
        )
        .expect("contract");
        let doc = root.join("docs/architecture/client-conformance.md");
        fs::write(&doc, "1 `ViewSpec` entries\n").expect("doc");
        let mut diagnostics = Vec::new();
        check_view_count(&root, &mut diagnostics);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("2 `ViewSpec` entries"))
        );
        fs::write(&doc, "2 `ViewSpec` entries\n").expect("doc");
        let mut diagnostics = Vec::new();
        check_view_count(&root, &mut diagnostics);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_screen_component_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-client-docs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/architecture")).expect("tree");
        fs::write(
            root.join("docs/architecture/client.md"),
            "| Screen | Component | Shows | Empty state |\n|---|---|---|---|\n| Missing | `Nope.svelte` | x | y |\n",
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("missing component"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_malformed_registry_fails_closed() {
        let root = std::env::temp_dir().join(format!(
            "qr-client-docs-malformed-registry-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/architecture")).expect("tree");
        fs::create_dir_all(root.join("docs/registry")).expect("registry tree");
        fs::write(
            root.join("docs/architecture/client.md"),
            "| Screen | Component | Shows | Empty state |\n|---|---|---|---|\n| Workspace | `WorkbenchPanel.svelte` | x | y |\n",
        )
        .expect("client");
        fs::write(root.join("docs/registry/indicators.json"), "{not json")
            .expect("malformed registry");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("registry is not valid JSON")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
