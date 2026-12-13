//! Strict client-contract parity.
//!
//! The contract is the one source that names every shell command, its options,
//! its output fields, the gateway operations it uses, and the browser control
//! that reaches it. This checker proves the contract is complete and that each
//! browser binding names a real component and test id. The shell and browser
//! tests prove each client matches it.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

const CONTRACT: &str = "contracts/client-surface.json";
const EFFECTS: [&str; 4] = ["read", "create", "modify", "delete"];
const PREVIEWS: [&str; 3] = ["none", "form", "confirmation"];
const OPTION_KINDS: [&str; 2] = ["value", "flag"];
const RESPONSE_KINDS: [&str; 2] = ["object", "array"];
const METHODS: [&str; 6] = ["GET", "POST", "PUT", "PATCH", "DELETE", "LOCAL"];

/// Check the client contract and its browser bindings.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let path = root.join(CONTRACT);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(_) => {
            return vec![Diagnostic::path(
                "client-parity",
                &path,
                root,
                "the client contract is missing",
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
                format!("the client contract is not JSON: {error}"),
            )];
        }
    };
    let mut diagnostics = Vec::new();
    validate(root, &path, &value, &mut diagnostics);
    diagnostics
}

fn validate(root: &Path, path: &Path, value: &Value, diagnostics: &mut Vec<Diagnostic>) {
    if value.get("schema").and_then(Value::as_str) != Some("quantrule.client-contract/v2") {
        diagnostics.push(finding(
            root,
            path,
            "the contract schema is not quantrule.client-contract/v2",
        ));
    }
    let views = value
        .get("views")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let Some(commands) = value.get("commands").and_then(Value::as_array) else {
        diagnostics.push(finding(root, path, "the contract has no commands array"));
        return;
    };
    if commands.is_empty() {
        diagnostics.push(finding(root, path, "the contract has no commands"));
    }
    let mut names = BTreeSet::new();
    for command in commands {
        let Some(name) = command.get("name").and_then(Value::as_str) else {
            diagnostics.push(finding(root, path, "a command has no name"));
            continue;
        };
        if !names.insert(name.to_owned()) {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} is listed twice"),
            ));
        }
        for field in ["usage", "summary", "output", "family"] {
            if command
                .get(field)
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
            {
                diagnostics.push(finding(
                    root,
                    path,
                    &format!("command {name:?} has no {field}"),
                ));
            }
        }
        if !command
            .get("effect")
            .and_then(Value::as_str)
            .is_some_and(|effect| EFFECTS.contains(&effect))
        {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} has an invalid effect"),
            ));
        }
        if !command
            .get("preview")
            .and_then(Value::as_str)
            .is_some_and(|preview| PREVIEWS.contains(&preview))
        {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} has an invalid preview"),
            ));
        }
        if !command
            .get("response_kind")
            .and_then(Value::as_str)
            .is_some_and(|kind| RESPONSE_KINDS.contains(&kind))
        {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} has an invalid response kind"),
            ));
        }
        if let Some(view) = command.get("view").and_then(Value::as_str)
            && !views.contains_key(view)
        {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} names missing view {view:?}"),
            ));
        }
        check_options(root, path, name, command, diagnostics);
        check_ops(root, path, name, command, diagnostics);
        check_browser(root, path, name, command, diagnostics);
    }
}

fn check_options(
    root: &Path,
    path: &Path,
    name: &str,
    command: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(options) = command.get("options").and_then(Value::as_array) else {
        diagnostics.push(finding(
            root,
            path,
            &format!("command {name:?} has no options array"),
        ));
        return;
    };
    let mut seen = BTreeSet::new();
    for option in options {
        let Some(option_name) = option.get("name").and_then(Value::as_str) else {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} has an option with no name"),
            ));
            continue;
        };
        if option_name.is_empty() {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} has an empty option"),
            ));
        }
        if !seen.insert(option_name.to_owned()) {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} lists option {option_name:?} twice"),
            ));
        }
        if !option
            .get("kind")
            .and_then(Value::as_str)
            .is_some_and(|kind| OPTION_KINDS.contains(&kind))
        {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} option {option_name:?} has an invalid kind"),
            ));
        }
        if option
            .get("type")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} option {option_name:?} has no type"),
            ));
        }
    }
}

fn check_ops(
    root: &Path,
    path: &Path,
    name: &str,
    command: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(ops) = command.get("ops").and_then(Value::as_array) else {
        diagnostics.push(finding(
            root,
            path,
            &format!("command {name:?} has no ops array"),
        ));
        return;
    };
    if ops.is_empty() && name != "help" {
        diagnostics.push(finding(
            root,
            path,
            &format!("command {name:?} has no operation"),
        ));
    }
    let mut op_ids = BTreeSet::new();
    let mut routes = BTreeSet::new();
    for op in ops {
        let Some(id) = op
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
        else {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} has an operation with no id"),
            ));
            continue;
        };
        if !op_ids.insert(id.to_owned()) {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} lists operation {id:?} twice"),
            ));
        }
        let method = op.get("method").and_then(Value::as_str).unwrap_or("");
        if !METHODS.contains(&method) {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} operation {id:?} has an invalid method"),
            ));
            continue;
        }
        let route = op.get("path").and_then(Value::as_str).unwrap_or("");
        if method == "LOCAL" {
            if !route.is_empty() {
                diagnostics.push(finding(
                    root,
                    path,
                    &format!("command {name:?} local operation {id:?} has a path"),
                ));
            }
        } else if !route.starts_with('/') {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} operation {id:?} has no absolute path"),
            ));
        } else if !routes.insert(format!("{method} {route}")) {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} repeats route {method} {route}"),
            ));
        }
        for field in ["query", "body", "local", "path_bindings", "when"] {
            if !op.get(field).is_some_and(Value::is_array) {
                diagnostics.push(finding(
                    root,
                    path,
                    &format!("command {name:?} operation {id:?} has no {field} array"),
                ));
            }
        }
        if !op
            .get("select")
            .is_some_and(|value| value.is_null() || value.is_string())
        {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} operation {id:?} has an invalid select"),
            ));
        }
        for field in ["query", "body"] {
            for binding in op
                .get(field)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let binding_name = binding.get("name").and_then(Value::as_str).unwrap_or("");
                let source = binding.get("source").and_then(Value::as_str).unwrap_or("");
                if binding_name.is_empty() || !source.contains(':') {
                    diagnostics.push(finding(
                        root,
                        path,
                        &format!(
                            "command {name:?} operation {id:?} has an invalid {field} binding"
                        ),
                    ));
                }
            }
        }
        for local in op
            .get("local")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if local.as_str().is_none_or(str::is_empty) {
                diagnostics.push(finding(
                    root,
                    path,
                    &format!("command {name:?} operation {id:?} has an invalid local binding"),
                ));
            }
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
        diagnostics.push(finding(
            root,
            path,
            &format!("command {name:?} has no browser mapping"),
        ));
        return;
    };
    let component = browser
        .get("component")
        .and_then(Value::as_str)
        .unwrap_or("");
    let test_id = browser.get("test_id").and_then(Value::as_str).unwrap_or("");
    let section = browser.get("section").and_then(Value::as_str).unwrap_or("");
    let control = browser.get("control").and_then(Value::as_str).unwrap_or("");
    for (field, value) in [
        ("section", section),
        ("component", component),
        ("control", control),
        ("test_id", test_id),
    ] {
        if value.is_empty() {
            diagnostics.push(finding(
                root,
                path,
                &format!("command {name:?} browser mapping has no {field}"),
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

fn finding(root: &Path, path: &Path, message: &str) -> Diagnostic {
    Diagnostic::path("client-parity", path, root, message)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn base() -> Value {
        serde_json::json!({
            "schema": "quantrule.client-contract/v2",
            "views": {"Health": {"name": "Health", "fields": []}},
            "commands": [{
                "name": "health",
                "usage": "health",
                "summary": "Read the gateway health.",
                "output": "api version",
                "family": "Shell",
                "effect": "read",
                "preview": "none",
                "options": [],
                "positionals": [],
                "ops": [{
                    "id": "health",
                    "method": "GET",
                    "path": "/health",
                    "query": [],
                    "body": [],
                    "local": [],
                    "path_bindings": [],
                    "when": [],
                    "select": null
                }],
                "response_kind": "object",
                "response": "Health",
                "view": "Health",
                "browser": {
                    "section": "connection",
                    "component": "ConnectionPanel.svelte",
                    "control": "Health",
                    "test_id": "health-report"
                }
            }]
        })
    }

    fn errors(value: &Value) -> Vec<String> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "qr-parity-unit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(
            root.join("apps/web/src/lib/ConnectionPanel.svelte")
                .parent()
                .expect("parent"),
        )
        .expect("tree");
        fs::write(
            root.join("apps/web/src/lib/ConnectionPanel.svelte"),
            "<section data-testid=\"health-report\"></section>",
        )
        .expect("component");
        let path = root.join(CONTRACT);
        fs::create_dir_all(path.parent().expect("parent")).expect("contract tree");
        let _ = fs::write(&path, value.to_string());
        let mut diagnostics = Vec::new();
        validate(&root, &path, value, &mut diagnostics);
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
    fn an_empty_option_name_is_reported() {
        let mut value = base();
        value["commands"][0]["options"] = serde_json::json!([{ "name": "" }]);
        let found = errors(&value);
        assert!(found.iter().any(|message| message.contains("empty option")));
    }

    #[test]
    fn a_missing_browser_component_is_reported() {
        let mut value = base();
        value["commands"][0]["browser"]["component"] = serde_json::json!("Missing.svelte");
        let found = errors(&value);
        assert!(
            found
                .iter()
                .any(|message| message.contains("missing component"))
        );
    }

    #[test]
    fn a_malformed_operation_is_reported() {
        let mut value = base();
        value["commands"][0]["ops"][0]["method"] = serde_json::json!("FETCH");
        let found = errors(&value);
        assert!(
            found
                .iter()
                .any(|message| message.contains("invalid method"))
        );
    }

    #[test]
    fn a_valid_contract_has_no_diagnostics() {
        let found = errors(&base());
        assert!(found.is_empty(), "{found:?}");
    }
}

#[cfg(test)]
mod contract_reads {
    use super::*;

    #[test]
    fn the_contract_declares_the_shell_only_reads() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = fs::read_to_string(root.join(CONTRACT)).expect("contract");
        let value: Value = serde_json::from_str(&text).expect("contract JSON");
        let commands = value["commands"].as_array().expect("commands");
        for (name, method, path) in [
            ("auth whoami", "GET", "/auth/status"),
            (
                "simulation chart",
                "GET",
                "/simulation/runs/{sim_id}/windows/{chart}/series",
            ),
        ] {
            let command = commands
                .iter()
                .find(|command| command["name"].as_str() == Some(name))
                .unwrap_or_else(|| panic!("{name}"));
            assert!(
                command["ops"].as_array().expect("ops").iter().any(|op| {
                    op["method"].as_str() == Some(method) && op["path"].as_str() == Some(path)
                }),
                "{name} does not declare {method} {path}"
            );
        }
    }
}
