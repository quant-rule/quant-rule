//! Validation for the `quantrule.client-contract/v2` document.
//!
//! The rules here are deliberately independent of how an artifact is rendered:
//! the same validator runs for `contract generate`, `contract check`, and the
//! governance checker. A contract that cannot prove its bindings, views, errors,
//! actions, browser targets, and approved presentation-only set is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

/// The only accepted contract schema.
pub const SCHEMA: &str = "quantrule.client-contract/v2";

/// The two approved presentation-only identifiers.
pub const PRESENTATION_ONLY: [&str; 2] =
    ["simulation.chart.svg_export", "simulation.chart.gestures"];

const TOP_LEVEL: [&str; 8] = [
    "schema",
    "contract_version",
    "commands",
    "views",
    "errors",
    "actions",
    "help_topics",
    "presentation_only",
];

const HTTP_METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];
const OPTION_KINDS: [&str; 2] = ["value", "flag"];
const FIELD_TYPES: [&str; 10] = [
    "string", "text", "digest", "integer", "number", "boolean", "object", "array", "enum", "json",
];
const RESPONSE_KINDS: [&str; 2] = ["object", "array"];

/// Validate a contract value.
///
/// `expected` is the shell registry, name and usage in order, when the legacy
/// `help.rs` registry is still present. It makes a complete but invented command
/// a failure, not a new surface. `root` is used only for the optional browser
/// component existence check.
#[must_use]
pub fn validate(value: &Value, expected: Option<&[(String, String)]>, root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(object) = value.as_object() else {
        return vec![String::from("the contract is not a JSON object")];
    };
    check_top_level(object, &mut errors);
    if object.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
        errors.push(format!("the contract schema is not {SCHEMA}"));
    }
    let commands = match object.get("commands").and_then(Value::as_array) {
        Some(commands) if !commands.is_empty() => commands,
        _ => {
            errors.push(String::from("the contract has no commands array"));
            return errors;
        }
    };
    let views = match object.get("views").and_then(Value::as_object) {
        Some(views) if !views.is_empty() => views,
        _ => {
            errors.push(String::from("the contract has no views object"));
            return errors;
        }
    };
    let errors_by_code = error_codes(object, &mut errors);
    let action_set = action_ids(object, &mut errors);
    check_views(views, &mut errors);
    check_help_topics(object.get("help_topics"), &mut errors);
    check_presentation_only(object.get("presentation_only"), &mut errors);

    let mut command_ids = BTreeSet::new();
    let mut command_names = BTreeSet::new();
    let mut test_ids = BTreeSet::new();
    let mut seen_names = Vec::new();
    for command in commands {
        let Some(name) = command.get("name").and_then(Value::as_str) else {
            errors.push(String::from("a command has no name"));
            continue;
        };
        seen_names.push(name.to_owned());
        check_command(
            command,
            name,
            views,
            &errors_by_code,
            &action_set,
            &mut command_ids,
            &mut command_names,
            &mut test_ids,
            root,
            &mut errors,
        );
    }
    if let Some(expected) = expected {
        check_registry(expected, &seen_names, commands, &mut errors);
    }
    errors
}

fn check_top_level(object: &Map<String, Value>, errors: &mut Vec<String>) {
    for key in object.keys() {
        if !TOP_LEVEL.contains(&key.as_str()) {
            errors.push(format!(
                "the contract has an unsupported top-level field {key:?}; exceptions and waivers are not allowed"
            ));
        }
    }
    for required in TOP_LEVEL {
        if !object.contains_key(required) {
            errors.push(format!("the contract has no {required} field"));
        }
    }
    if let Some(version) = object.get("contract_version").and_then(Value::as_str) {
        if version.trim().is_empty() {
            errors.push(String::from("the contract version is empty"));
        }
    } else {
        errors.push(String::from("the contract version is not a string"));
    }
}

fn error_codes(object: &Map<String, Value>, errors: &mut Vec<String>) -> BTreeSet<String> {
    let mut codes = BTreeSet::new();
    let Some(entries) = object.get("errors").and_then(Value::as_array) else {
        errors.push(String::from("the contract has no errors array"));
        return codes;
    };
    if entries.is_empty() {
        errors.push(String::from("the contract has no error specifications"));
    }
    for entry in entries {
        let code = entry.get("code").and_then(Value::as_str).unwrap_or("");
        if !valid_code(code) {
            errors.push(format!("the error code {code:?} is not a stable token"));
        }
        if !codes.insert(code.to_owned()) {
            errors.push(format!("the error code {code:?} is listed twice"));
        }
        match entry.get("status").and_then(Value::as_u64) {
            Some(status) if (400..=599).contains(&status) => {}
            _ => errors.push(format!("the error code {code:?} has no HTTP status")),
        }
        for field in ["message", "hint"] {
            if entry
                .get(field)
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
            {
                errors.push(format!("the error code {code:?} has no {field}"));
            }
        }
    }
    codes
}

fn action_ids(object: &Map<String, Value>, errors: &mut Vec<String>) -> BTreeSet<String> {
    let mut actions = BTreeSet::new();
    let Some(entries) = object.get("actions").and_then(Value::as_array) else {
        errors.push(String::from("the contract has no actions array"));
        return actions;
    };
    if entries.is_empty() {
        errors.push(String::from("the contract has no actions"));
    }
    for entry in entries {
        let Some(action) = entry.as_str() else {
            errors.push(String::from("an action is not a string"));
            continue;
        };
        if !valid_code(action) {
            errors.push(format!("the action {action:?} is not a stable token"));
        }
        if !actions.insert(action.to_owned()) {
            errors.push(format!("the action {action:?} is listed twice"));
        }
    }
    actions
}

fn check_views(views: &Map<String, Value>, errors: &mut Vec<String>) {
    for (name, view) in views {
        if view.get("name").and_then(Value::as_str) != Some(name) {
            errors.push(format!("the view {name:?} does not carry its own name"));
        }
        let Some(fields) = view.get("fields").and_then(Value::as_array) else {
            errors.push(format!("the view {name:?} has no fields"));
            continue;
        };
        if fields.is_empty() {
            errors.push(format!("the view {name:?} has no fields"));
        }
        let mut names = BTreeSet::new();
        for field in fields {
            check_field(name, field, views, &mut names, errors);
        }
    }
}

fn check_field(
    view: &str,
    field: &Value,
    views: &Map<String, Value>,
    names: &mut BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    let name = field.get("name").and_then(Value::as_str).unwrap_or("");
    if name.is_empty() {
        errors.push(format!("the view {view:?} has a field with no name"));
        return;
    }
    if !names.insert(name.to_owned()) {
        errors.push(format!("the view {view:?} lists field {name:?} twice"));
    }
    let field_type = field.get("type").and_then(Value::as_str).unwrap_or("");
    if !FIELD_TYPES.contains(&field_type) {
        errors.push(format!(
            "the field {view}.{name} has an unknown type {field_type:?}"
        ));
    }
    if field.get("nullable").and_then(Value::as_bool).is_none() {
        errors.push(format!("the field {view}.{name} has no nullable flag"));
    }
    if let Some(values) = field.get("values") {
        match values.as_array() {
            Some(values) if values.iter().all(Value::is_string) => {}
            _ => errors.push(format!("the field {view}.{name} has non-string values")),
        }
    } else {
        errors.push(format!("the field {view}.{name} has no values array"));
    }
    if let Some(format) = field.get("format")
        && !format.is_null()
        && !format.is_string()
    {
        errors.push(format!("the field {view}.{name} has a non-string format"));
    }
    for key in ["view", "item_view"] {
        let Some(reference) = field.get(key) else {
            errors.push(format!("the field {view}.{name} has no {key}"));
            continue;
        };
        if reference.is_null() {
            continue;
        }
        let Some(reference) = reference.as_str() else {
            errors.push(format!("the field {view}.{name} has a non-string {key}"));
            continue;
        };
        if !views.contains_key(reference) {
            errors.push(format!(
                "the field {view}.{name} names missing {key} {reference:?}"
            ));
        }
    }
}

// The validator threads independent read-only tables and mutable accumulators;
// grouping them would add a wrapper type with no domain meaning.
#[allow(clippy::too_many_arguments)]
fn check_command(
    command: &Value,
    name: &str,
    views: &Map<String, Value>,
    errors_by_code: &BTreeSet<String>,
    action_set: &BTreeSet<String>,
    command_ids: &mut BTreeSet<String>,
    command_names: &mut BTreeSet<String>,
    test_ids: &mut BTreeSet<String>,
    root: &Path,
    errors: &mut Vec<String>,
) {
    let id = command.get("id").and_then(Value::as_str).unwrap_or("");
    if !valid_id(id) {
        errors.push(format!("the command {name:?} has an invalid id {id:?}"));
    }
    if !command_ids.insert(id.to_owned()) {
        errors.push(format!("the command id {id:?} is listed twice"));
    }
    if !command_names.insert(name.to_owned()) {
        errors.push(format!("the command name {name:?} is listed twice"));
    }
    for field in ["usage", "summary", "output", "family"] {
        if command
            .get(field)
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            errors.push(format!("the command {name:?} has no {field}"));
        }
    }
    match command.get("notes").and_then(Value::as_array) {
        Some(notes)
            if notes
                .iter()
                .all(|note| note.as_str().is_some_and(|n| !n.is_empty())) => {}
        _ => errors.push(format!("the command {name:?} has no notes array")),
    }
    let mut options = BTreeMap::new();
    check_options(command, name, &mut options, errors);
    let mut positionals = BTreeSet::new();
    check_positionals(command, name, &mut positionals, errors);
    let Some(ops) = command.get("ops").and_then(Value::as_array) else {
        errors.push(format!("the command {name:?} has no ops array"));
        return;
    };
    if ops.is_empty() && name != "help" {
        errors.push(format!("the command {name:?} has no operation"));
    }
    let mut referenced_options = BTreeSet::new();
    let mut referenced_positionals = BTreeSet::new();
    let mut op_ids = BTreeSet::new();
    let mut routes = BTreeSet::new();
    for op in ops {
        check_op(
            op,
            name,
            &options,
            &positionals,
            &mut referenced_options,
            &mut referenced_positionals,
            &mut op_ids,
            &mut routes,
            errors,
        );
    }
    if name != "help" {
        for option in options.keys() {
            if !referenced_options.contains(option) {
                errors.push(format!(
                    "the option {option:?} of command {name:?} is not bound to an operation"
                ));
            }
        }
        for positional in &positionals {
            if !referenced_positionals.contains(positional) {
                errors.push(format!(
                    "the positional {positional:?} of command {name:?} is not bound to an operation"
                ));
            }
        }
    }
    let response_kind = command
        .get("response_kind")
        .and_then(Value::as_str)
        .unwrap_or("object");
    if !RESPONSE_KINDS.contains(&response_kind) {
        errors.push(format!(
            "the command {name:?} has an unknown response kind {response_kind:?}"
        ));
    }
    for key in ["response", "view"] {
        let reference = command.get(key).and_then(Value::as_str).unwrap_or("");
        if !views.contains_key(reference) {
            errors.push(format!(
                "the command {name:?} names missing {key} {reference:?}"
            ));
        }
    }
    match command.get("actions").and_then(Value::as_array) {
        Some(actions) => {
            for action in actions {
                let Some(action) = action.as_str() else {
                    errors.push(format!("the command {name:?} has a non-string action"));
                    continue;
                };
                if !action_set.contains(action) {
                    errors.push(format!(
                        "the command {name:?} names missing action {action:?}"
                    ));
                }
            }
        }
        None => errors.push(format!("the command {name:?} has no actions array")),
    }
    match command.get("errors").and_then(Value::as_array) {
        Some(codes) => {
            for code in codes {
                let Some(code) = code.as_str() else {
                    errors.push(format!("the command {name:?} has a non-string error"));
                    continue;
                };
                if !errors_by_code.contains(code) {
                    errors.push(format!("the command {name:?} names missing error {code:?}"));
                }
            }
        }
        None => errors.push(format!("the command {name:?} has no errors array")),
    }
    check_browser(command, name, test_ids, root, errors);
}

fn check_options<'a>(
    command: &'a Value,
    name: &str,
    options: &mut BTreeMap<String, &'a Value>,
    errors: &mut Vec<String>,
) {
    let Some(entries) = command.get("options").and_then(Value::as_array) else {
        errors.push(format!("the command {name:?} has no options array"));
        return;
    };
    for option in entries {
        let option_name = option.get("name").and_then(Value::as_str).unwrap_or("");
        if option_name.is_empty() {
            errors.push(format!("the command {name:?} has an empty option"));
            continue;
        }
        if options.insert(option_name.to_owned(), option).is_some() {
            errors.push(format!(
                "the command {name:?} lists option {option_name:?} twice"
            ));
        }
        let kind = option.get("kind").and_then(Value::as_str).unwrap_or("");
        if !OPTION_KINDS.contains(&kind) {
            errors.push(format!(
                "the option {option_name:?} of command {name:?} has an unknown kind"
            ));
        }
        if option
            .get("type")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            errors.push(format!(
                "the option {option_name:?} of command {name:?} has no type"
            ));
        }
        if option.get("required").and_then(Value::as_bool).is_none() {
            errors.push(format!(
                "the option {option_name:?} of command {name:?} has no required flag"
            ));
        }
        if let Some(default) = option.get("default")
            && !default.is_null()
            && !default.is_string()
        {
            errors.push(format!(
                "the option {option_name:?} of command {name:?} has a non-string default"
            ));
        }
        match option.get("values").and_then(Value::as_array) {
            Some(values) if values.iter().all(Value::is_string) => {}
            _ => errors.push(format!(
                "the option {option_name:?} of command {name:?} has no string values array"
            )),
        }
        for bound in ["min", "max"] {
            if let Some(value) = option.get(bound)
                && !value.is_null()
                && value.as_i64().is_none()
            {
                errors.push(format!(
                    "the option {option_name:?} of command {name:?} has a non-integer {bound}"
                ));
            }
        }
        if kind == "flag" && !option.get("default").is_none_or(Value::is_null) {
            errors.push(format!(
                "the flag {option_name:?} of command {name:?} has a default"
            ));
        }
    }
}

fn check_positionals(
    command: &Value,
    name: &str,
    positionals: &mut BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    let Some(entries) = command.get("positionals").and_then(Value::as_array) else {
        errors.push(format!("the command {name:?} has no positionals array"));
        return;
    };
    for positional in entries {
        let positional_name = positional.get("name").and_then(Value::as_str).unwrap_or("");
        if positional_name.is_empty() {
            errors.push(format!("the command {name:?} has an empty positional"));
            continue;
        }
        if !positionals.insert(positional_name.to_owned()) {
            errors.push(format!(
                "the command {name:?} lists positional {positional_name:?} twice"
            ));
        }
        if positional
            .get("type")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            errors.push(format!(
                "the positional {positional_name:?} of command {name:?} has no type"
            ));
        }
        if positional
            .get("required")
            .and_then(Value::as_bool)
            .is_none()
        {
            errors.push(format!(
                "the positional {positional_name:?} of command {name:?} has no required flag"
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn check_op(
    op: &Value,
    command: &str,
    options: &BTreeMap<String, &Value>,
    positionals: &BTreeSet<String>,
    referenced_options: &mut BTreeSet<String>,
    referenced_positionals: &mut BTreeSet<String>,
    op_ids: &mut BTreeSet<String>,
    routes: &mut BTreeSet<(String, String)>,
    errors: &mut Vec<String>,
) {
    let id = op.get("id").and_then(Value::as_str).unwrap_or("");
    if id.is_empty() {
        errors.push(format!("an operation of command {command:?} has no id"));
    }
    if !op_ids.insert(id.to_owned()) {
        errors.push(format!(
            "the operation id {id:?} of command {command:?} is listed twice"
        ));
    }
    let method = op.get("method").and_then(Value::as_str).unwrap_or("");
    let path = op.get("path").and_then(Value::as_str).unwrap_or("");
    if method == "LOCAL" {
        if !path.is_empty() {
            errors.push(format!(
                "the local operation {id:?} of command {command:?} has a path"
            ));
        }
    } else if !HTTP_METHODS.contains(&method) {
        errors.push(format!(
            "the operation {id:?} of command {command:?} has an unknown method {method:?}"
        ));
    } else if !path.starts_with('/') || path.contains('?') {
        errors.push(format!(
            "the operation {id:?} of command {command:?} has a malformed path {path:?}"
        ));
    } else if !routes.insert((method.to_owned(), path.to_owned())) {
        errors.push(format!(
            "the operation {id:?} of command {command:?} repeats route {method} {path}"
        ));
    }

    let placeholders = placeholders(path);
    let mut path_bindings = BTreeSet::new();
    if let Some(bindings) = op.get("path_bindings").and_then(Value::as_array) {
        for binding in bindings {
            let Some(binding_name) = binding.get("name").and_then(Value::as_str) else {
                errors.push(format!(
                    "an operation of command {command:?} has a path binding with no name"
                ));
                continue;
            };
            if !placeholders.contains(binding_name) {
                errors.push(format!(
                    "the path binding {binding_name:?} of command {command:?} is not a placeholder"
                ));
            }
            path_bindings.insert(binding_name.to_owned());
            check_source(
                binding.get("source").and_then(Value::as_str).unwrap_or(""),
                command,
                options,
                positionals,
                referenced_options,
                referenced_positionals,
                errors,
            );
        }
    } else {
        errors.push(format!(
            "an operation of command {command:?} has no path_bindings array"
        ));
    }
    for placeholder in &placeholders {
        if positionals.contains(placeholder) {
            referenced_positionals.insert(placeholder.clone());
        } else if path_bindings.contains(placeholder) {
            continue;
        } else if options.contains_key(placeholder) {
            referenced_options.insert(placeholder.clone());
        } else {
            errors.push(format!(
                "the path placeholder {placeholder:?} of command {command:?} has no positional or binding"
            ));
        }
    }

    for key in ["query", "body"] {
        let Some(bindings) = op.get(key).and_then(Value::as_array) else {
            errors.push(format!(
                "the operation {id:?} of command {command:?} has no {key} array"
            ));
            continue;
        };
        for binding in bindings {
            let Some(binding_name) = binding.get("name").and_then(Value::as_str) else {
                errors.push(format!(
                    "an operation of command {command:?} has a {key} binding with no name"
                ));
                continue;
            };
            if binding_name.is_empty() {
                errors.push(format!(
                    "an operation of command {command:?} has an empty {key} binding"
                ));
            }
            check_source(
                binding.get("source").and_then(Value::as_str).unwrap_or(""),
                command,
                options,
                positionals,
                referenced_options,
                referenced_positionals,
                errors,
            );
        }
    }

    match op.get("local").and_then(Value::as_array) {
        Some(locals) => {
            for local in locals {
                let Some(local) = local.as_str() else {
                    errors.push(format!(
                        "the operation {id:?} of command {command:?} has a non-string local binding"
                    ));
                    continue;
                };
                if options.contains_key(local) {
                    referenced_options.insert(local.to_owned());
                } else if positionals.contains(local) {
                    referenced_positionals.insert(local.to_owned());
                } else {
                    errors.push(format!(
                        "the local binding {local:?} of command {command:?} is unknown"
                    ));
                }
            }
        }
        None => errors.push(format!(
            "the operation {id:?} of command {command:?} has no local array"
        )),
    }

    match op.get("when").and_then(Value::as_array) {
        Some(conditions) => {
            for condition in conditions {
                let Some(condition_name) = condition.get("name").and_then(Value::as_str) else {
                    errors.push(format!(
                        "the operation {id:?} of command {command:?} has a condition with no name"
                    ));
                    continue;
                };
                if options.contains_key(condition_name) {
                    referenced_options.insert(condition_name.to_owned());
                } else if positionals.contains(condition_name) {
                    referenced_positionals.insert(condition_name.to_owned());
                } else {
                    errors.push(format!(
                        "the condition {condition_name:?} of command {command:?} is unknown"
                    ));
                }
                if condition.get("equals").and_then(Value::as_str).is_none() {
                    errors.push(format!(
                        "the condition {condition_name:?} of command {command:?} has no equals value"
                    ));
                }
            }
        }
        None => errors.push(format!(
            "the operation {id:?} of command {command:?} has no when array"
        )),
    }

    match op.get("select") {
        Some(Value::Null) => {}
        Some(select) => {
            let Some(select) = select.as_str() else {
                errors.push(format!(
                    "the operation {id:?} of command {command:?} has a non-string select"
                ));
                return;
            };
            if options.contains_key(select) {
                referenced_options.insert(select.to_owned());
            } else if positionals.contains(select) {
                referenced_positionals.insert(select.to_owned());
            } else {
                errors.push(format!(
                    "the select {select:?} of command {command:?} is unknown"
                ));
            }
        }
        None => errors.push(format!(
            "the operation {id:?} of command {command:?} has no select field"
        )),
    }
}

fn check_source(
    source: &str,
    command: &str,
    options: &BTreeMap<String, &Value>,
    positionals: &BTreeSet<String>,
    referenced_options: &mut BTreeSet<String>,
    referenced_positionals: &mut BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    let Some((kind, name)) = source.split_once(':') else {
        errors.push(format!(
            "the binding {source:?} of command {command:?} is not a source"
        ));
        return;
    };
    match kind {
        "option" => {
            if !options.contains_key(name) {
                errors.push(format!(
                    "the binding {source:?} of command {command:?} names an unknown option"
                ));
            } else {
                referenced_options.insert(name.to_owned());
            }
        }
        "positional" => {
            if !positionals.contains(name) {
                errors.push(format!(
                    "the binding {source:?} of command {command:?} names an unknown positional"
                ));
            } else {
                referenced_positionals.insert(name.to_owned());
            }
        }
        "const" | "response" | "derived" => {
            if name.is_empty() {
                errors.push(format!(
                    "the binding {source:?} of command {command:?} has an empty value"
                ));
            }
        }
        _ => errors.push(format!(
            "the binding {source:?} of command {command:?} has an unknown source kind"
        )),
    }
}

fn check_browser(
    command: &Value,
    name: &str,
    test_ids: &mut BTreeSet<String>,
    root: &Path,
    errors: &mut Vec<String>,
) {
    let Some(browser) = command.get("browser").and_then(Value::as_object) else {
        errors.push(format!("the command {name:?} has no browser binding"));
        return;
    };
    for field in ["section", "component", "control", "test_id"] {
        if browser
            .get(field)
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            errors.push(format!(
                "the browser binding of command {name:?} has no {field}"
            ));
        }
    }
    if let Some(test_id) = browser.get("test_id").and_then(Value::as_str)
        && !test_ids.insert(test_id.to_owned())
    {
        errors.push(format!("the browser test id {test_id:?} is listed twice"));
    }
    if let Some(component) = browser.get("component").and_then(Value::as_str) {
        let directory = root.join("apps/web/src/lib");
        if directory.join("capabilities.ts").is_file() && !directory.join(component).is_file() {
            errors.push(format!(
                "the browser binding of command {name:?} names missing component {component}"
            ));
        }
    }
}

fn check_help_topics(value: Option<&Value>, errors: &mut Vec<String>) {
    let Some(topics) = value.and_then(Value::as_object) else {
        errors.push(String::from("the contract has no help_topics object"));
        return;
    };
    let Some(glossary) = topics.get("glossary").and_then(Value::as_object) else {
        errors.push(String::from("the help topics have no glossary"));
        return;
    };
    if glossary
        .get("title")
        .and_then(Value::as_str)
        .is_none_or(str::is_empty)
    {
        errors.push(String::from("the glossary has no title"));
    }
    match glossary.get("entries").and_then(Value::as_array) {
        Some(entries) if !entries.is_empty() => {
            for entry in entries {
                for field in ["term", "definition"] {
                    if entry
                        .get(field)
                        .and_then(Value::as_str)
                        .is_none_or(str::is_empty)
                    {
                        errors.push(format!("a glossary entry has no {field}"));
                    }
                }
            }
        }
        _ => errors.push(String::from("the glossary has no entries")),
    }
    let Some(workflows) = topics.get("workflows").and_then(Value::as_object) else {
        errors.push(String::from("the help topics have no workflows"));
        return;
    };
    if workflows
        .get("intro")
        .and_then(Value::as_str)
        .is_none_or(str::is_empty)
    {
        errors.push(String::from("the workflow help has no intro"));
    }
    match workflows.get("rows").and_then(Value::as_array) {
        Some(rows) if !rows.is_empty() => {
            for row in rows {
                for field in ["intention", "workflow", "start"] {
                    if row
                        .get(field)
                        .and_then(Value::as_str)
                        .is_none_or(str::is_empty)
                    {
                        errors.push(format!("a workflow row has no {field}"));
                    }
                }
            }
        }
        _ => errors.push(String::from("the workflow help has no rows")),
    }
}

fn check_presentation_only(value: Option<&Value>, errors: &mut Vec<String>) {
    let Some(entries) = value.and_then(Value::as_array) else {
        errors.push(String::from("the contract has no presentation_only array"));
        return;
    };
    let mut ids = BTreeSet::new();
    for entry in entries {
        let id = entry.get("id").and_then(Value::as_str).unwrap_or("");
        if !PRESENTATION_ONLY.contains(&id) {
            errors.push(format!(
                "the presentation-only entry {id:?} is not approved"
            ));
        }
        if !ids.insert(id.to_owned()) {
            errors.push(format!(
                "the presentation-only entry {id:?} is listed twice"
            ));
        }
        for field in ["reason", "approver", "date"] {
            if entry
                .get(field)
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
            {
                errors.push(format!("the presentation-only entry {id:?} has no {field}"));
            }
        }
        if entry.get("date").and_then(Value::as_str) != Some("2026-12-01") {
            errors.push(format!(
                "the presentation-only entry {id:?} does not carry the approved date"
            ));
        }
        if entry.get("approver").and_then(Value::as_str) != Some("Human") {
            errors.push(format!(
                "the presentation-only entry {id:?} is not approved by the human"
            ));
        }
    }
    for approved in PRESENTATION_ONLY {
        if !ids.contains(approved) {
            errors.push(format!(
                "the approved presentation-only entry {approved:?} is missing"
            ));
        }
    }
}

fn check_registry(
    expected: &[(String, String)],
    seen_names: &[String],
    commands: &[Value],
    errors: &mut Vec<String>,
) {
    for (name, _) in expected {
        if !seen_names.contains(name) {
            errors.push(format!("the contract is missing command {name:?}"));
        }
    }
    for name in seen_names {
        if !expected.iter().any(|(expected, _)| expected == name) {
            errors.push(format!(
                "the contract lists command {name:?}, which the shell registry does not implement"
            ));
        }
    }
    if expected.len() != seen_names.len() {
        errors.push(format!(
            "the contract has {} commands; the shell registry has {}",
            seen_names.len(),
            expected.len()
        ));
    }
    for (index, (name, usage)) in expected.iter().enumerate() {
        let Some(command) = commands.get(index) else {
            break;
        };
        if command.get("name").and_then(Value::as_str) != Some(name) {
            errors.push(format!(
                "the contract command order differs at position {}; expected {name:?}",
                index + 1
            ));
            continue;
        }
        if command.get("usage").and_then(Value::as_str) != Some(usage) {
            errors.push(format!(
                "the contract usage for {name:?} differs from help.rs"
            ));
        }
    }
}

/// Read the shell's `CommandHelp` registry, in order, while it still exists.
///
/// The legacy registry is the coverage baseline for this slice. Once the shell
/// consumes the generated table, the file is absent and the check is skipped
/// rather than treating the contract as its own reference.
///
/// # Errors
///
/// Returns a message when the registry exists but cannot be read or parsed.
pub fn shell_registry(root: &Path) -> Result<Option<Vec<(String, String)>>, String> {
    let path = root.join("crates/quantrule-shell/src/command/help.rs");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read help.rs: {error}")),
    };
    let start = text
        .find("const COMMANDS")
        .ok_or_else(|| String::from("help.rs has no COMMANDS registry"))?;
    let end = text[start..]
        .find("];")
        .map(|offset| start + offset)
        .ok_or_else(|| String::from("help.rs has an unterminated COMMANDS registry"))?;
    let block = &text[start..end];
    let mut commands = Vec::new();
    for entry in block.split("CommandHelp").skip(1) {
        let entry = entry.trim_start();
        if !entry.starts_with('{') {
            continue;
        }
        let name = quoted_field(entry, "name")
            .ok_or_else(|| String::from("a CommandHelp entry has no name"))?;
        let usage = quoted_field(entry, "usage")
            .ok_or_else(|| String::from("a CommandHelp entry has no usage"))?;
        commands.push((name, usage));
    }
    if commands.is_empty() {
        return Err(String::from("help.rs documents no commands"));
    }
    Ok(Some(commands))
}

fn quoted_field(entry: &str, field: &str) -> Option<String> {
    let start = entry.find(&format!("{field}:"))? + field.len() + 1;
    let rest = entry[start..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut value = String::new();
    let mut escaped = false;
    for character in rest.chars() {
        if escaped {
            value.push(match character {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                other => other,
            });
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else if character == '"' {
            return Some(value);
        } else {
            value.push(character);
        }
    }
    None
}

fn placeholders(path: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            break;
        };
        names.insert(after[..end].to_owned());
        rest = &after[end + 1..];
    }
    names
}

fn valid_code(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '.' | '_' | '-')
        })
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.split('.').all(|part| {
            !part.is_empty()
                && part.chars().all(|character| {
                    character.is_ascii_lowercase()
                        || character.is_ascii_digit()
                        || matches!(character, '-' | '_')
                })
        })
}
