//! Strict client-surface parity.
//!
//! The surface fixture is the one contract that names every shell command, its
//! options, its output fields, the gateway routes it uses, and the browser
//! control that reaches it. This checker proves the contract is complete and
//! internally consistent. The shell and browser tests prove each client matches
//! it; a waiver names the sub-issue that removes a known gap.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

const SURFACE: &str = "tests/fixtures/client-parity/surface.json";
const CAPABILITIES: &str = "apps/web/src/lib/capabilities.ts";

/// Check the strict client-surface contract.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let path = root.join(SURFACE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(_) => {
            return vec![Diagnostic::path(
                "client-parity",
                &path,
                root,
                "the client-surface fixture is missing",
            )];
        }
    };
    let value: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            return vec![Diagnostic::path(
                "client-parity",
                &path,
                root,
                format!("the client-surface fixture is not JSON: {error}"),
            )];
        }
    };
    let mut diagnostics = Vec::new();
    validate(root, &value, &mut diagnostics);
    let capabilities_path = root.join(CAPABILITIES);
    match fs::read_to_string(&capabilities_path) {
        Ok(capabilities) => {
            let commands = surface_commands(&value);
            let browser = browser_commands(&capabilities);
            if commands != browser {
                diagnostics.push(Diagnostic::path(
                    "client-parity",
                    &path,
                    root,
                    "the surface commands and the browser command map differ",
                ));
            }
        }
        Err(_) => diagnostics.push(Diagnostic::path(
            "client-parity",
            &capabilities_path,
            root,
            "the browser command map is missing",
        )),
    }
    diagnostics
}

fn validate(root: &Path, value: &Value, diagnostics: &mut Vec<Diagnostic>) {
    let path = root.join(SURFACE);
    if value.get("schema").and_then(Value::as_str) != Some("quantrule.client-surface/v1") {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            &path,
            root,
            "the surface schema is not quantrule.client-surface/v1",
        ));
    }
    let Some(commands) = value.get("commands").and_then(Value::as_array) else {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            &path,
            root,
            "the surface has no commands array",
        ));
        return;
    };
    if commands.is_empty() {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            &path,
            root,
            "the surface has no commands",
        ));
    }
    let mut names = BTreeSet::new();
    for command in commands {
        let Some(name) = command.get("name").and_then(Value::as_str) else {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                &path,
                root,
                "a command has no name",
            ));
            continue;
        };
        if !names.insert(name.to_owned()) {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                &path,
                root,
                format!("command {name:?} is listed twice"),
            ));
        }
        for field in ["usage", "output"] {
            if command
                .get(field)
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
            {
                diagnostics.push(Diagnostic::path(
                    "client-parity",
                    &path,
                    root,
                    format!("command {name:?} has no {field}"),
                ));
            }
        }
        check_options(root, &path, name, command, diagnostics);
        check_routes(root, &path, name, command, diagnostics);
        check_browser(root, &path, name, command, diagnostics);
    }
    check_exceptions(root, &path, value, diagnostics);
    check_waivers(root, &path, value, diagnostics);
}

fn check_options(
    root: &Path,
    path: &Path,
    name: &str,
    command: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(options) = command.get("options").and_then(Value::as_array) else {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            path,
            root,
            format!("command {name:?} has no options array"),
        ));
        return;
    };
    for option in options {
        if option.as_str().is_none_or(str::is_empty) {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                path,
                root,
                format!("command {name:?} has an empty option"),
            ));
        }
    }
}

fn check_routes(
    root: &Path,
    path: &Path,
    name: &str,
    command: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(routes) = command.get("routes").and_then(Value::as_array) else {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            path,
            root,
            format!("command {name:?} has no routes array"),
        ));
        return;
    };
    if routes.is_empty() {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            path,
            root,
            format!("command {name:?} has no route"),
        ));
    }
    for route in routes {
        let Some(route) = route.as_str() else {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                path,
                root,
                format!("command {name:?} has a non-string route"),
            ));
            continue;
        };
        if route == "local" {
            if name != "help" {
                diagnostics.push(Diagnostic::path(
                    "client-parity",
                    path,
                    root,
                    format!("command {name:?} claims a local route"),
                ));
            }
            continue;
        }
        let Some((method, path_value)) = route.split_once(' ') else {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                path,
                root,
                format!("command {name:?} route {route:?} is not 'METHOD /path'"),
            ));
            continue;
        };
        if !matches!(method, "GET" | "POST" | "PUT" | "PATCH" | "DELETE")
            || !path_value.starts_with('/')
        {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                path,
                root,
                format!("command {name:?} route {route:?} is malformed"),
            ));
        }
    }
}

fn check_browser(
    root: &Path,
    path: &Path,
    name: &str,
    command: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(browser) = command.get("browser") else {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            path,
            root,
            format!("command {name:?} has no browser mapping"),
        ));
        return;
    };
    let component = browser
        .get("component")
        .and_then(Value::as_str)
        .unwrap_or("");
    let test_id = browser.get("test_id").and_then(Value::as_str).unwrap_or("");
    let section = browser.get("section").and_then(Value::as_str).unwrap_or("");
    for (field, value) in [
        ("section", section),
        ("component", component),
        ("test_id", test_id),
    ] {
        if value.is_empty() {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                path,
                root,
                format!("command {name:?} browser mapping has no {field}"),
            ));
        }
    }
    if component.is_empty() {
        return;
    }
    let component_path = root.join("apps/web/src/lib").join(component);
    match fs::read_to_string(&component_path) {
        Ok(source) => {
            if !test_id.is_empty() && !source.contains(&format!("data-testid=\"{test_id}\"")) {
                diagnostics.push(Diagnostic::path(
                    "client-parity",
                    &component_path,
                    root,
                    format!("command {name:?} control {test_id:?} has no data-testid"),
                ));
            }
        }
        Err(_) => diagnostics.push(Diagnostic::path(
            "client-parity",
            &component_path,
            root,
            format!("command {name:?} names missing component {component}"),
        )),
    }
}

fn check_exceptions(root: &Path, path: &Path, value: &Value, diagnostics: &mut Vec<Diagnostic>) {
    let Some(exceptions) = value.get("exceptions").and_then(Value::as_array) else {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            path,
            root,
            "the surface has no exceptions array",
        ));
        return;
    };
    for exception in exceptions {
        let id = exception.get("id").and_then(Value::as_str).unwrap_or("");
        let reason = exception
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("");
        if id.is_empty() || reason.is_empty() {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                path,
                root,
                "an exception has no id or reason",
            ));
        }
    }
}

fn check_waivers(root: &Path, path: &Path, value: &Value, diagnostics: &mut Vec<Diagnostic>) {
    let Some(waivers) = value.get("waivers").and_then(Value::as_array) else {
        diagnostics.push(Diagnostic::path(
            "client-parity",
            path,
            root,
            "the surface has no waivers array",
        ));
        return;
    };
    for waiver in waivers {
        let issue = waiver.get("issue").and_then(Value::as_str).unwrap_or("");
        let gap = waiver.get("gap").and_then(Value::as_str).unwrap_or("");
        if issue.is_empty() || gap.is_empty() {
            diagnostics.push(Diagnostic::path(
                "client-parity",
                path,
                root,
                "a waiver has no issue or gap",
            ));
        }
    }
}

fn surface_commands(value: &Value) -> Vec<String> {
    value
        .get("commands")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|command| command.get("name")?.as_str().map(str::to_owned))
        .collect()
}

fn browser_commands(text: &str) -> Vec<String> {
    let Some(start) = text.find("export const COMMANDS") else {
        return Vec::new();
    };
    let end = text[start..]
        .find("];")
        .map_or(text.len(), |offset| start + offset);
    let mut commands = Vec::new();
    for line in text[start..end].lines() {
        if !line.contains("command:") {
            continue;
        }
        if let Some(index) = line.find("command:")
            && let Some(value) = quoted(&line[index + "command:".len()..])
        {
            commands.push(value);
        }
    }
    commands
}

fn quoted(text: &str) -> Option<String> {
    let start = text.find('"')? + 1;
    let end = text[start..].find('"')? + start;
    Some(text[start..end].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Value {
        serde_json::json!({
            "schema": "quantrule.client-surface/v1",
            "commands": [{
                "name": "health",
                "usage": "health",
                "options": [],
                "output": "api version",
                "routes": ["GET /health"],
                "browser": {
                    "section": "connection",
                    "component": "ConnectionPanel.svelte",
                    "test_id": "health-report"
                },
                "exceptions": []
            }],
            "exceptions": [{"id": "terminal-format", "reason": "presentation"}],
            "waivers": [{"issue": "A", "gap": "fixture"}]
        })
    }

    fn errors(value: &Value) -> Vec<String> {
        let root = std::env::temp_dir().join(format!("qr-parity-unit-{}", std::process::id()));
        let path = root.join(SURFACE);
        let _ = fs::create_dir_all(path.parent().expect("parent"));
        let _ = fs::write(&path, value.to_string());
        let mut diagnostics = Vec::new();
        validate(&root, value, &mut diagnostics);
        let _ = fs::remove_dir_all(&root);
        diagnostics.into_iter().map(|d| d.message).collect()
    }

    #[test]
    fn an_empty_command_list_is_reported() {
        let mut value = base();
        value["commands"] = serde_json::json!([]);
        let found = errors(&value);
        assert!(found.iter().any(|message| message.contains("no commands")));
    }

    #[test]
    fn a_duplicate_command_is_reported() {
        let mut value = base();
        let command = value["commands"][0].clone();
        value["commands"] = serde_json::json!([command.clone(), command]);
        let found = errors(&value);
        assert!(found.iter().any(|message| message.contains("listed twice")));
    }

    #[test]
    fn a_bad_route_is_reported() {
        let mut value = base();
        value["commands"][0]["routes"] = serde_json::json!(["GET health"]);
        let found = errors(&value);
        assert!(found.iter().any(|message| message.contains("malformed")));
    }

    #[test]
    fn an_empty_waiver_is_reported() {
        let mut value = base();
        value["waivers"] = serde_json::json!([{ "issue": "", "gap": "" }]);
        let found = errors(&value);
        assert!(found.iter().any(|message| message.contains("waiver")));
    }

    #[test]
    fn an_empty_option_is_reported() {
        let mut value = base();
        value["commands"][0]["options"] = serde_json::json!([""]);
        let found = errors(&value);
        assert!(found.iter().any(|message| message.contains("empty option")));
    }

    #[test]
    fn a_missing_output_is_reported() {
        let mut value = base();
        value["commands"][0]["output"] = serde_json::json!("");
        let found = errors(&value);
        assert!(found.iter().any(|message| message.contains("no output")));
    }

    #[test]
    fn a_missing_test_id_is_reported() {
        let mut value = base();
        value["commands"][0]["browser"]["test_id"] = serde_json::json!("");
        let found = errors(&value);
        assert!(found.iter().any(|message| message.contains("test_id")));
    }
}
