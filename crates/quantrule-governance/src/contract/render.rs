//! Deterministic rendering for the client contract.
//!
//! Every artifact is rendered from the validated contract alone. No function
//! reads the clock, a random source, a terminal width, or the environment; the
//! docs renderer takes the existing prose as an input and replaces only the
//! marked table.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

/// The marker that opens the generated command table in a document.
pub const BEGIN_MARKER: &str = "<!-- BEGIN GENERATED COMMAND TABLE -->";
/// The marker that closes the generated command table in a document.
pub const END_MARKER: &str = "<!-- END GENERATED COMMAND TABLE -->";

fn object<'a>(
    value: &'a Value,
    key: &str,
    context: &str,
) -> Result<&'a Map<String, Value>, String> {
    value
        .get(key)
        .and_then(Value::as_object)
        .ok_or_else(|| format!("{context} has no {key} object"))
}

fn array<'a>(value: &'a Value, key: &str, context: &str) -> Result<&'a [Value], String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("{context} has no {key} array"))
}

fn text<'a>(value: &'a Value, key: &str, context: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{context} has no {key} string"))
}

fn boolean(value: &Value, key: &str, context: &str) -> Result<bool, String> {
    value
        .get(key)
        .and_then(Value::as_bool)
        .ok_or_else(|| format!("{context} has no {key} flag"))
}

fn integer(value: &Value, key: &str, context: &str) -> Result<Option<i64>, String> {
    match value.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(number) => number
            .as_i64()
            .map(Some)
            .ok_or_else(|| format!("{context} has no integer {key}")),
    }
}

fn strings(value: &Value, key: &str, context: &str) -> Result<Vec<String>, String> {
    array(value, key, context)?
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{context} has a non-string {key} member"))
        })
        .collect()
}

fn rust_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn rust_slice(values: &[String]) -> String {
    if values.is_empty() {
        return String::from("&[]");
    }
    let joined = values
        .iter()
        .map(|value| rust_string(value))
        .collect::<Vec<_>>()
        .join(", ");
    format!("&[{joined}]")
}

fn option_default(option: &Value, context: &str) -> Result<Option<String>, String> {
    match option.get("default") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(format!("{context} has a non-string default")),
    }
}

fn lookup(value: &Value, context: &str) -> Result<Option<String>, String> {
    match value.get("lookup") {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("{context} has a non-string lookup"))
            .map(Some),
    }
}

fn optional_rust_string(value: Option<String>) -> String {
    match value {
        Some(value) => format!("Some({})", rust_string(&value)),
        None => String::from("None"),
    }
}

fn optional_rust_integer(value: Option<i64>) -> String {
    match value {
        Some(value) => format!("Some({value})"),
        None => String::from("None"),
    }
}

fn rust_binding(binding: &Value, context: &str) -> Result<String, String> {
    Ok(format!(
        "BindingSpec {{ name: {}, source: {} }},",
        rust_string(text(binding, "name", context)?),
        rust_string(text(binding, "source", context)?)
    ))
}

fn rust_when(condition: &Value, context: &str) -> Result<String, String> {
    Ok(format!(
        "WhenSpec {{ name: {}, equals: {} }},",
        rust_string(text(condition, "name", context)?),
        rust_string(text(condition, "equals", context)?)
    ))
}

fn rust_array(items: &[String], field_indent: &str) -> String {
    if items.is_empty() {
        return String::from("&[]");
    }
    let mut out = String::from("&[\n");
    for item in items {
        for line in item.lines() {
            out.push_str(field_indent);
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str(field_indent);
    out.push(']');
    out
}

fn rust_option(option: &Value, context: &str) -> Result<String, String> {
    let values = strings(option, "values", context)?;
    Ok(format!(
        "OptionSpec {{\n    name: {},\n    kind: {},\n    value_type: {},\n    required: {},\n    default: {},\n    values: {},\n    min: {},\n    max: {},\n    lookup: {},\n}},",
        rust_string(text(option, "name", context)?),
        rust_string(text(option, "kind", context)?),
        rust_string(text(option, "type", context)?),
        boolean(option, "required", context)?,
        optional_rust_string(option_default(option, context)?),
        rust_slice(&values),
        optional_rust_integer(integer(option, "min", context)?),
        optional_rust_integer(integer(option, "max", context)?),
        optional_rust_string(lookup(option, context)?),
    ))
}

fn rust_positional(positional: &Value, context: &str) -> Result<String, String> {
    Ok(format!(
        "PositionalSpec {{\n    name: {},\n    value_type: {},\n    required: {},\n    values: {},\n    lookup: {},\n}},",
        rust_string(text(positional, "name", context)?),
        rust_string(text(positional, "type", context)?),
        boolean(positional, "required", context)?,
        rust_slice(&strings(positional, "values", context)?),
        optional_rust_string(lookup(positional, context)?),
    ))
}

fn rust_op(op: &Value, context: &str) -> Result<String, String> {
    let query = array(op, "query", context)?
        .iter()
        .map(|binding| rust_binding(binding, context))
        .collect::<Result<Vec<_>, _>>()?;
    let body = array(op, "body", context)?
        .iter()
        .map(|binding| rust_binding(binding, context))
        .collect::<Result<Vec<_>, _>>()?;
    let local = strings(op, "local", context)?;
    let path_bindings = array(op, "path_bindings", context)?
        .iter()
        .map(|binding| rust_binding(binding, context))
        .collect::<Result<Vec<_>, _>>()?;
    let conditions = array(op, "when", context)?
        .iter()
        .map(|condition| rust_when(condition, context))
        .collect::<Result<Vec<_>, _>>()?;
    let select = match op.get("select") {
        Some(Value::String(value)) => optional_rust_string(Some(value.clone())),
        _ => String::from("None"),
    };
    Ok(format!(
        "OpSpec {{\n    id: {},\n    method: {},\n    path: {},\n    query: {},\n    body: {},\n    local: {},\n    path_bindings: {},\n    when: {},\n    select: {},\n}},",
        rust_string(text(op, "id", context)?),
        rust_string(text(op, "method", context)?),
        rust_string(text(op, "path", context)?),
        rust_array(&query, "    "),
        rust_array(&body, "    "),
        rust_slice(&local),
        rust_array(&path_bindings, "    "),
        rust_array(&conditions, "    "),
        select,
    ))
}

fn rust_browser(browser: &Value, context: &str) -> Result<String, String> {
    Ok(format!(
        "BrowserSpec {{\n            section: {},\n            component: {},\n            control: {},\n            test_id: {},\n        }},",
        rust_string(text(browser, "section", context)?),
        rust_string(text(browser, "component", context)?),
        rust_string(text(browser, "control", context)?),
        rust_string(text(browser, "test_id", context)?),
    ))
}

/// Render `crates/quantrule-shell/src/command/generated.rs`.
///
/// # Errors
///
/// Returns a message when a field the validated contract should carry is absent.
pub fn generated_rust(value: &Value, hash: &str) -> Result<String, String> {
    let commands = array(value, "commands", "the contract")?;
    let mut out = String::new();
    out.push_str(
        "//! Generated by qr-governance contract generate from contracts/client-surface.json.\n",
    );
    out.push_str("// Do not edit by hand; run `qr-governance contract generate --write`.\n\n");
    out.push_str(
        "/// The SHA-256 of the canonical client contract.\n#[rustfmt::skip]\npub const CONTRACT_HASH: &str = ",
    );
    out.push_str(&rust_string(hash));
    out.push_str(";\n\n");
    out.push_str("/// One command option.\n#[derive(Debug, Clone, Copy)]\npub struct OptionSpec {\n    /// The option name without the leading `--`.\n    pub name: &'static str,\n    /// `value` or `flag`.\n    pub kind: &'static str,\n    /// The value type the parser and form share.\n    pub value_type: &'static str,\n    /// Whether the option must be supplied.\n    pub required: bool,\n    /// The effective default, when one exists.\n    pub default: Option<&'static str>,\n    /// The accepted enum values, empty for a free value.\n    pub values: &'static [&'static str],\n    /// The inclusive minimum for an integer option.\n    pub min: Option<i64>,\n    /// The inclusive maximum for an integer option.\n    pub max: Option<i64>,\n    /// The reference lookup source, when the field names one.\n    pub lookup: Option<&'static str>,\n}\n\n");
    out.push_str("/// One positional argument.\n#[derive(Debug, Clone, Copy)]\npub struct PositionalSpec {\n    /// The positional name shown in usage.\n    pub name: &'static str,\n    /// The value type the parser and form share.\n    pub value_type: &'static str,\n    /// Whether the positional must be supplied.\n    pub required: bool,\n    /// The accepted enum values, empty for a free value.\n    pub values: &'static [&'static str],\n    /// The reference lookup source, when the field names one.\n    pub lookup: Option<&'static str>,\n}\n\n");
    out.push_str("/// One request field bound to an option, positional, constant, or response value.\n#[derive(Debug, Clone, Copy)]\npub struct BindingSpec {\n    /// The wire field or path placeholder name.\n    pub name: &'static str,\n    /// The source, such as `option:status` or `positional:run_id`.\n    pub source: &'static str,\n}\n\n");
    out.push_str("/// One route-selection or request condition.\n#[derive(Debug, Clone, Copy)]\npub struct WhenSpec {\n    /// The option or positional the condition reads.\n    pub name: &'static str,\n    /// The value the condition requires.\n    pub equals: &'static str,\n}\n\n");
    out.push_str("/// One gateway operation a command reaches.\n#[derive(Debug, Clone, Copy)]\npub struct OpSpec {\n    /// The operation id within the command.\n    pub id: &'static str,\n    /// The HTTP method, or `LOCAL` for a client-only step.\n    pub method: &'static str,\n    /// The path template, empty for a local step.\n    pub path: &'static str,\n    /// The query bindings.\n    pub query: &'static [BindingSpec],\n    /// The body bindings.\n    pub body: &'static [BindingSpec],\n    /// The values bound on the client side.\n    pub local: &'static [&'static str],\n    /// The path placeholder bindings that are not same-named positionals.\n    pub path_bindings: &'static [BindingSpec],\n    /// The conditions that select this operation.\n    pub when: &'static [WhenSpec],\n    /// A response field the operation selects on the client, when any.\n    pub select: Option<&'static str>,\n}\n\n");
    out.push_str("/// The browser control that reaches a command.\n#[derive(Debug, Clone, Copy)]\npub struct BrowserSpec {\n    /// The browser screen id.\n    pub section: &'static str,\n    /// The Svelte component that owns the control.\n    pub component: &'static str,\n    /// The human control label.\n    pub control: &'static str,\n    /// The stable test id on the control.\n    pub test_id: &'static str,\n}\n\n");
    out.push_str("/// One command contract.\n#[derive(Debug, Clone, Copy)]\npub struct CommandSpec {\n    /// The stable command id.\n    pub id: &'static str,\n    /// The registered command name.\n    pub name: &'static str,\n    /// The full usage line.\n    pub usage: &'static str,\n    /// One line describing the command.\n    pub summary: &'static str,\n    /// The shape of the command output.\n    pub output: &'static str,\n    /// The short contract notes: caps, errors, and boundaries.\n    pub notes: &'static [&'static str],\n    /// The command family shown in the README.\n    pub family: &'static str,\n    /// The command options, in usage order.\n    pub options: &'static [OptionSpec],\n    /// The command positionals, in usage order.\n    pub positionals: &'static [PositionalSpec],\n    /// The gateway operations the command reaches, in call order.\n    pub ops: &'static [OpSpec],\n    /// `object` or `array`.\n    pub response_kind: &'static str,\n    /// The response view name.\n    pub response: &'static str,\n    /// The rendered record view name.\n    pub view: &'static str,\n    /// The conditional actions the record may allow.\n    pub actions: &'static [&'static str],\n    /// The stable error codes the command can display.\n    pub errors: &'static [&'static str],\n    /// The browser control that reaches the command.\n    pub browser: BrowserSpec,\n}\n\n");
    out.push_str("/// One help entry, shaped like the shell's printed contract.\n#[derive(Debug, Clone, Copy)]\npub struct CommandHelp {\n    /// The command name.\n    pub name: &'static str,\n    /// The full usage line.\n    pub usage: &'static str,\n    /// One line describing the command.\n    pub summary: &'static str,\n    /// The shape of the command output.\n    pub output: &'static str,\n    /// The short contract notes.\n    pub notes: &'static [&'static str],\n}\n\n");
    out.push_str("/// Every command, in the order the shell lists it.\n#[rustfmt::skip]\npub const COMMANDS: &[CommandSpec] = &[\n");
    for command in commands {
        let context = format!(
            "the command {:?}",
            command.get("name").and_then(Value::as_str).unwrap_or("")
        );
        let options = array(command, "options", &context)?
            .iter()
            .map(|option| rust_option(option, &context))
            .collect::<Result<Vec<_>, _>>()?;
        let positionals = array(command, "positionals", &context)?
            .iter()
            .map(|positional| rust_positional(positional, &context))
            .collect::<Result<Vec<_>, _>>()?;
        let ops = array(command, "ops", &context)?
            .iter()
            .map(|operation| rust_op(operation, &context))
            .collect::<Result<Vec<_>, _>>()?;
        let notes = strings(command, "notes", &context)?;
        let actions = strings(command, "actions", &context)?;
        let errors = strings(command, "errors", &context)?;
        let browser = object(command, "browser", &context)?;
        out.push_str("    CommandSpec {\n");
        out.push_str(&format!(
            "        id: {},\n        name: {},\n        usage: {},\n        summary: {},\n        output: {},\n        notes: {},\n        family: {},\n",
            rust_string(text(command, "id", &context)?),
            rust_string(text(command, "name", &context)?),
            rust_string(text(command, "usage", &context)?),
            rust_string(text(command, "summary", &context)?),
            rust_string(text(command, "output", &context)?),
            rust_slice(&notes),
            rust_string(text(command, "family", &context)?),
        ));
        out.push_str(&format!(
            "        options: {},\n",
            rust_array(&options, "        ")
        ));
        out.push_str(&format!(
            "        positionals: {},\n",
            rust_array(&positionals, "        ")
        ));
        out.push_str(&format!("        ops: {},\n", rust_array(&ops, "        ")));
        out.push_str(&format!(
            "        response_kind: {},\n        response: {},\n        view: {},\n        actions: {},\n        errors: {},\n",
            rust_string(text(command, "response_kind", &context)?),
            rust_string(text(command, "response", &context)?),
            rust_string(text(command, "view", &context)?),
            rust_slice(&actions),
            rust_slice(&errors),
        ));
        out.push_str("        browser: ");
        out.push_str(&rust_browser(&Value::Object(browser.clone()), &context)?);
        out.push_str("\n    },\n");
    }
    out.push_str("];\n\n");
    out.push_str("/// Find one command by its registered name.\n#[must_use]\npub fn command(name: &str) -> Option<&'static CommandSpec> {\n    COMMANDS.iter().find(|command| command.name == name)\n}\n\n");
    out.push_str("/// The value options of one command, in usage order.\n#[must_use]\n#[rustfmt::skip]\npub fn option_names(name: &str) -> &'static [&'static str] {\n    match name {\n");
    for command in commands {
        let names = array(command, "options", "the contract")?
            .iter()
            .filter(|option| option.get("kind").and_then(Value::as_str) == Some("value"))
            .map(|option| text(option, "name", "the contract").map(str::to_owned))
            .collect::<Result<Vec<_>, _>>()?;
        out.push_str(&format!(
            "        {} => {},\n",
            rust_string(text(command, "name", "the contract")?),
            rust_slice(&names)
        ));
    }
    out.push_str("        _ => &[],\n    }\n}\n\n");
    out.push_str("/// The boolean flags of one command, in usage order.\n#[must_use]\n#[rustfmt::skip]\npub fn flag_names(name: &str) -> &'static [&'static str] {\n    match name {\n");
    for command in commands {
        let names = array(command, "options", "the contract")?
            .iter()
            .filter(|option| option.get("kind").and_then(Value::as_str) == Some("flag"))
            .map(|option| text(option, "name", "the contract").map(str::to_owned))
            .collect::<Result<Vec<_>, _>>()?;
        out.push_str(&format!(
            "        {} => {},\n",
            rust_string(text(command, "name", "the contract")?),
            rust_slice(&names)
        ));
    }
    out.push_str("        _ => &[],\n    }\n}\n\n");
    out.push_str("/// The help entries the shell prints.\n#[must_use]\npub fn help_entries() -> Vec<CommandHelp> {\n    COMMANDS\n        .iter()\n        .map(|command| CommandHelp {\n            name: command.name,\n            usage: command.usage,\n            summary: command.summary,\n            output: command.output,\n            notes: command.notes,\n        })\n        .collect()\n}\n");
    let topics = Value::Object(object(value, "help_topics", "the contract")?.clone());
    let glossary = Value::Object(object(&topics, "glossary", "the help topics")?.clone());
    let workflows = Value::Object(object(&topics, "workflows", "the help topics")?.clone());
    out.push_str("/// The glossary title the shell prints.\n#[rustfmt::skip]\npub const GLOSSARY_TITLE: &str = ");
    out.push_str(&rust_string(text(&glossary, "title", "the glossary")?));
    out.push_str(";\n\n/// The glossary rows, in contract order.\n#[rustfmt::skip]\npub const GLOSSARY: &[(&str, &str)] = &[\n");
    for entry in array(&glossary, "entries", "the glossary")? {
        out.push_str(&format!(
            "    ({}, {}),\n",
            rust_string(text(entry, "term", "a glossary entry")?),
            rust_string(text(entry, "definition", "a glossary entry")?)
        ));
    }
    out.push_str("];\n\n");
    out.push_str("/// The workflow-selection title the shell prints.\n#[rustfmt::skip]\npub const WORKFLOW_TITLE: &str = ");
    out.push_str(&rust_string(text(&workflows, "title", "the workflows")?));
    out.push_str(";\n\n/// The workflow-selection introduction.\n#[rustfmt::skip]\npub const WORKFLOW_INTRO: &str = ");
    out.push_str(&rust_string(text(&workflows, "intro", "the workflows")?));
    out.push_str(";\n\n/// The workflow-selection rows, in contract order.\n#[rustfmt::skip]\npub const WORKFLOWS: &[(&str, &str, &str)] = &[\n");
    for row in array(&workflows, "rows", "the workflows")? {
        out.push_str(&format!(
            "    ({}, {}, {}),\n",
            rust_string(text(row, "intention", "a workflow row")?),
            rust_string(text(row, "workflow", "a workflow row")?),
            rust_string(text(row, "start", "a workflow row")?)
        ));
    }
    out.push_str("];\n");
    Ok(out)
}

fn ts_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| String::from("\"\""))
}

fn ts_array(values: &[String]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| ts_string(value))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn ts_optional_string(value: Option<String>) -> String {
    value
        .as_ref()
        .map_or_else(|| String::from("null"), |value| ts_string(value))
}

fn ts_optional_integer(value: Option<i64>) -> String {
    value.map_or_else(|| String::from("null"), |value| value.to_string())
}

fn ts_binding(binding: &Value, context: &str) -> Result<String, String> {
    Ok(format!(
        "{{ name: {}, source: {} }}",
        ts_string(text(binding, "name", context)?),
        ts_string(text(binding, "source", context)?)
    ))
}

fn ts_when(condition: &Value, context: &str) -> Result<String, String> {
    Ok(format!(
        "{{ name: {}, equals: {} }}",
        ts_string(text(condition, "name", context)?),
        ts_string(text(condition, "equals", context)?)
    ))
}

fn ts_array_of(items: &[String]) -> String {
    if items.is_empty() {
        return String::from("[]");
    }
    let cleaned = items
        .iter()
        .map(|item| item.trim_end().trim_end_matches(',').to_owned())
        .collect::<Vec<_>>();
    format!("[\n      {},\n    ]", cleaned.join(",\n      "))
}

fn ts_field(field: &Value, context: &str) -> Result<String, String> {
    let item_view = match field.get("item_view") {
        Some(Value::String(value)) => ts_string(value),
        _ => String::from("null"),
    };
    let view = match field.get("view") {
        Some(Value::String(value)) => ts_string(value),
        _ => String::from("null"),
    };
    let format = match field.get("format") {
        Some(Value::String(value)) => ts_string(value),
        _ => String::from("null"),
    };
    let direction = match field.get("direction") {
        Some(Value::String(value)) => ts_string(value),
        _ => String::from("null"),
    };
    Ok(format!(
        "{{ name: {}, type: {}, nullable: {}, values: {}, format: {}, direction: {}, item_view: {}, view: {} }},",
        ts_string(text(field, "name", context)?),
        ts_string(text(field, "type", context)?),
        boolean(field, "nullable", context)?,
        ts_array(&strings(field, "values", context)?),
        format,
        direction,
        item_view,
        view,
    ))
}

fn ts_command(command: &Value, context: &str) -> Result<String, String> {
    let options = array(command, "options", context)?
        .iter()
        .map(|option| {
            Ok(format!(
                "      {{ name: {}, kind: {}, type: {}, required: {}, default: {}, values: {}, min: {}, max: {}, lookup: {} }},",
                ts_string(text(option, "name", context)?),
                ts_string(text(option, "kind", context)?),
                ts_string(text(option, "type", context)?),
                boolean(option, "required", context)?,
                ts_optional_string(option_default(option, context)?),
                ts_array(&strings(option, "values", context)?),
                ts_optional_integer(integer(option, "min", context)?),
                ts_optional_integer(integer(option, "max", context)?),
                ts_optional_string(lookup(option, context)?),
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let positionals = array(command, "positionals", context)?
        .iter()
        .map(|positional| {
            Ok(format!(
                "      {{ name: {}, type: {}, required: {}, values: {}, lookup: {} }},",
                ts_string(text(positional, "name", context)?),
                ts_string(text(positional, "type", context)?),
                boolean(positional, "required", context)?,
                ts_array(&strings(positional, "values", context)?),
                ts_optional_string(lookup(positional, context)?),
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let ops = array(command, "ops", context)?
        .iter()
        .map(|operation| {
            let query = array(operation, "query", context)?
                .iter()
                .map(|binding| ts_binding(binding, context))
                .collect::<Result<Vec<_>, _>>()?;
            let body = array(operation, "body", context)?
                .iter()
                .map(|binding| ts_binding(binding, context))
                .collect::<Result<Vec<_>, _>>()?;
            let path_bindings = array(operation, "path_bindings", context)?
                .iter()
                .map(|binding| ts_binding(binding, context))
                .collect::<Result<Vec<_>, _>>()?;
            let conditions = array(operation, "when", context)?
                .iter()
                .map(|condition| ts_when(condition, context))
                .collect::<Result<Vec<_>, _>>()?;
            let select = match operation.get("select") {
                Some(Value::String(value)) => ts_string(value),
                _ => String::from("null"),
            };
            Ok(format!(
                "      {{\n        id: {},\n        method: {},\n        path: {},\n        query: {},\n        body: {},\n        local: {},\n        path_bindings: {},\n        when: {},\n        select: {},\n      }},",
                ts_string(text(operation, "id", context)?),
                ts_string(text(operation, "method", context)?),
                ts_string(text(operation, "path", context)?),
                ts_array_of(&query),
                ts_array_of(&body),
                ts_array(&strings(operation, "local", context)?),
                ts_array_of(&path_bindings),
                ts_array_of(&conditions),
                select,
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let browser = object(command, "browser", context)?;
    let browser = Value::Object(browser.clone());
    Ok(format!(
        "  {{\n    id: {},\n    name: {},\n    usage: {},\n    summary: {},\n    output: {},\n    notes: {},\n    family: {},\n    options: {},\n    positionals: {},\n    ops: {},\n    response_kind: {},\n    response: {},\n    view: {},\n    actions: {},\n    errors: {},\n    browser: {{ section: {}, component: {}, control: {}, test_id: {} }},\n  }},",
        ts_string(text(command, "id", context)?),
        ts_string(text(command, "name", context)?),
        ts_string(text(command, "usage", context)?),
        ts_string(text(command, "summary", context)?),
        ts_string(text(command, "output", context)?),
        ts_array(&strings(command, "notes", context)?),
        ts_string(text(command, "family", context)?),
        ts_array_of(&options),
        ts_array_of(&positionals),
        ts_array_of(&ops),
        ts_string(text(command, "response_kind", context)?),
        ts_string(text(command, "response", context)?),
        ts_string(text(command, "view", context)?),
        ts_array(&strings(command, "actions", context)?),
        ts_array(&strings(command, "errors", context)?),
        ts_string(text(&browser, "section", context)?),
        ts_string(text(&browser, "component", context)?),
        ts_string(text(&browser, "control", context)?),
        ts_string(text(&browser, "test_id", context)?),
    ))
}

/// Render `apps/web/src/lib/generated/contract.ts`.
///
/// # Errors
///
/// Returns a message when a validated field is absent.
pub fn generated_ts(value: &Value, hash: &str) -> Result<String, String> {
    let commands = array(value, "commands", "the contract")?;
    let ids = commands
        .iter()
        .map(|command| text(command, "id", "a command").map(ts_string))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = String::new();
    out.push_str(
        "// Generated by qr-governance contract generate from contracts/client-surface.json.\n",
    );
    out.push_str("// Do not edit by hand; run `qr-governance contract generate --write`.\n\n");
    out.push_str("export type CommandId =\n  ");
    out.push_str(&ids.join("\n  | "));
    out.push_str(";\n\n");
    out.push_str("export interface OptionSpec {\n  readonly name: string;\n  readonly kind: \"value\" | \"flag\";\n  readonly type: string;\n  readonly required: boolean;\n  readonly default: string | null;\n  readonly values: readonly string[];\n  readonly min: number | null;\n  readonly max: number | null;\n  readonly lookup: string | null;\n}\n\n");
    out.push_str("export interface PositionalSpec {\n  readonly name: string;\n  readonly type: string;\n  readonly required: boolean;\n  readonly values: readonly string[];\n  readonly lookup: string | null;\n}\n\n");
    out.push_str("export interface BindingSpec {\n  readonly name: string;\n  readonly source: string;\n}\n\n");
    out.push_str(
        "export interface WhenSpec {\n  readonly name: string;\n  readonly equals: string;\n}\n\n",
    );
    out.push_str("export interface OpSpec {\n  readonly id: string;\n  readonly method: string;\n  readonly path: string;\n  readonly query: readonly BindingSpec[];\n  readonly body: readonly BindingSpec[];\n  readonly local: readonly string[];\n  readonly path_bindings: readonly BindingSpec[];\n  readonly when: readonly WhenSpec[];\n  readonly select: string | null;\n}\n\n");
    out.push_str("export interface BrowserSpec {\n  readonly section: string;\n  readonly component: string;\n  readonly control: string;\n  readonly test_id: string;\n}\n\n");
    out.push_str("export interface CommandSpec {\n  readonly id: CommandId;\n  readonly name: string;\n  readonly usage: string;\n  readonly summary: string;\n  readonly output: string;\n  readonly notes: readonly string[];\n  readonly family: string;\n  readonly options: readonly OptionSpec[];\n  readonly positionals: readonly PositionalSpec[];\n  readonly ops: readonly OpSpec[];\n  readonly response_kind: \"object\" | \"array\";\n  readonly response: string;\n  readonly view: string;\n  readonly actions: readonly string[];\n  readonly errors: readonly string[];\n  readonly browser: BrowserSpec;\n}\n\n");
    out.push_str("export interface FieldSpec {\n  readonly name: string;\n  readonly type: string;\n  readonly nullable: boolean;\n  readonly values: readonly string[];\n  readonly format: string | null;\n  readonly direction: string | null;\n  readonly item_view: string | null;\n  readonly view: string | null;\n}\n\n");
    out.push_str("export interface ViewSpec {\n  readonly name: string;\n  readonly fields: readonly FieldSpec[];\n}\n\n");
    out.push_str("export interface ErrorSpec {\n  readonly code: string;\n  readonly status: number;\n  readonly message: string;\n  readonly hint: string;\n}\n\n");
    out.push_str("export interface HelpTopicEntry {\n  readonly term: string;\n  readonly definition: string;\n}\n\n");
    out.push_str("export interface WorkflowRow {\n  readonly intention: string;\n  readonly workflow: string;\n  readonly start: string;\n}\n\n");
    out.push_str("export interface HelpTopics {\n  readonly glossary: { readonly title: string; readonly entries: readonly HelpTopicEntry[] };\n  readonly workflows: { readonly title: string; readonly intro: string; readonly rows: readonly WorkflowRow[] };\n}\n\n");
    out.push_str("export const COMMANDS: readonly CommandSpec[] = [\n");
    for command in commands {
        out.push_str(&ts_command(command, "a command")?);
        out.push('\n');
    }
    out.push_str("];\n\n");
    out.push_str("export const VIEWS: Readonly<Record<string, ViewSpec>> = {\n");
    for (name, view) in object(value, "views", "the contract")? {
        let fields = array(view, "fields", "a view")?
            .iter()
            .map(|field| ts_field(field, "a field"))
            .collect::<Result<Vec<_>, _>>()?;
        out.push_str(&format!(
            "  {}: {{\n    name: {},\n    fields: {},\n  }},\n",
            ts_string(name),
            ts_string(text(view, "name", "a view")?),
            ts_array_of(&fields)
        ));
    }
    out.push_str("};\n\n");
    out.push_str("export const ERRORS: Readonly<Record<string, ErrorSpec>> = {\n");
    for error in array(value, "errors", "the contract")? {
        out.push_str(&format!(
            "  {}: {{ code: {}, status: {}, message: {}, hint: {} }},\n",
            ts_string(text(error, "code", "an error")?),
            ts_string(text(error, "code", "an error")?),
            error.get("status").and_then(Value::as_u64).unwrap_or(0),
            ts_string(text(error, "message", "an error")?),
            ts_string(text(error, "hint", "an error")?),
        ));
    }
    out.push_str("};\n\n");
    out.push_str("export const ACTIONS: readonly string[] = ");
    out.push_str(&ts_array(&strings(value, "actions", "the contract")?));
    out.push_str(";\n\n");
    let topics = object(value, "help_topics", "the contract")?;
    let topics = Value::Object(topics.clone());
    let glossary = object(&topics, "glossary", "the help topics")?;
    let glossary = Value::Object(glossary.clone());
    let workflows = object(&topics, "workflows", "the help topics")?;
    let workflows = Value::Object(workflows.clone());
    out.push_str("export const HELP_TOPICS: HelpTopics = {\n  glossary: {\n    title: ");
    out.push_str(&ts_string(text(&glossary, "title", "the glossary")?));
    out.push_str(",\n    entries: [\n");
    for entry in array(&glossary, "entries", "the glossary")? {
        out.push_str(&format!(
            "      {{ term: {}, definition: {} }},\n",
            ts_string(text(entry, "term", "a glossary entry")?),
            ts_string(text(entry, "definition", "a glossary entry")?),
        ));
    }
    out.push_str("    ],\n  },\n  workflows: {\n    title: ");
    out.push_str(&ts_string(text(&workflows, "title", "the workflow help")?));
    out.push_str(",\n    intro: ");
    out.push_str(&ts_string(text(&workflows, "intro", "the workflow help")?));
    out.push_str(",\n    rows: [\n");
    for row in array(&workflows, "rows", "the workflow help")? {
        out.push_str(&format!(
            "      {{ intention: {}, workflow: {}, start: {} }},\n",
            ts_string(text(row, "intention", "a workflow row")?),
            ts_string(text(row, "workflow", "a workflow row")?),
            ts_string(text(row, "start", "a workflow row")?),
        ));
    }
    out.push_str("    ],\n  },\n};\n\n");
    out.push_str("export const CONTRACT_HASH = ");
    out.push_str(&ts_string(hash));
    out.push_str(";\n\n");
    out.push_str("export function commandById(id: CommandId): CommandSpec | undefined {\n  return COMMANDS.find((command) => command.id === id);\n}\n");
    Ok(out)
}

/// Render the legacy `quantrule.client-surface/v1` fixture.
///
/// # Errors
///
/// Returns a message when a validated field is absent.
pub fn legacy_surface(value: &Value) -> Result<String, String> {
    let mut commands = Vec::new();
    for command in array(value, "commands", "the contract")? {
        let name = text(command, "name", "a command")?;
        let mut routes = Vec::new();
        let mut seen = BTreeSet::new();
        for operation in array(command, "ops", "a command")? {
            let method = text(operation, "method", "an operation")?;
            if method == "LOCAL" {
                continue;
            }
            let route = format!("{method} {}", text(operation, "path", "an operation")?);
            if seen.insert(route.clone()) {
                routes.push(Value::String(route));
            }
        }
        if matches!(name, "help" | "completion") && routes.is_empty() {
            routes.push(Value::String(String::from("local")));
        }
        let options = array(command, "options", "a command")?
            .iter()
            .map(|option| text(option, "name", "an option").map(str::to_owned))
            .collect::<Result<Vec<_>, _>>()?;
        let browser = object(command, "browser", "a command")?;
        let browser = Value::Object(browser.clone());
        let test_id = text(&browser, "test_id", "a browser binding")?;
        commands.push(json!({
            "name": name,
            "usage": text(command, "usage", "a command")?,
            "options": options,
            "output": text(command, "output", "a command")?,
            "routes": routes,
            "browser": {
                "section": text(&browser, "section", "a browser binding")?,
                "control": text(&browser, "control", "a browser binding")?,
                "component": text(&browser, "component", "a browser binding")?,
                "test_id": test_id,
            },
            "exceptions": [],
        }));
    }
    let surface = json!({
        "schema": "quantrule.client-surface/v1",
        "commands": commands,
        "exceptions": [],
        "waivers": [],
    });
    serde_json::to_string_pretty(&surface)
        .map(|text| format!("{text}\n"))
        .map_err(|error| error.to_string())
}

/// Render `crates/quantrule-api/src/client_contract_hash.rs`.
#[must_use]
pub fn client_contract_hash(hash: &str) -> String {
    format!(
        "//! The client contract hash embedded in the API crate.\n//!\n//! Generated by `qr-governance contract generate --write`; do not edit by hand.\n\n/// The SHA-256 of the canonical client contract and its schema line.\npub const CLIENT_CONTRACT_HASH: &str =\n    {};\n",
        rust_string(hash)
    )
}

fn cell(value: &str) -> String {
    value.replace('|', "\\|").replace('\n', " ")
}

fn option_usage(option: &Value) -> Result<String, String> {
    let name = text(option, "name", "an option")?;
    let kind = text(option, "kind", "an option")?;
    if kind == "flag" {
        Ok(format!("`--{name}`"))
    } else {
        Ok(format!(
            "`--{name} <{}>`",
            text(option, "type", "an option")?
        ))
    }
}

fn inputs(command: &Value) -> Result<(String, String), String> {
    let mut required = Vec::new();
    let mut optional = Vec::new();
    for positional in array(command, "positionals", "a command")? {
        let entry = format!("`{}`", cell(text(positional, "name", "a positional")?));
        if boolean(positional, "required", "a positional")? {
            required.push(entry);
        } else {
            optional.push(entry);
        }
    }
    for option in array(command, "options", "a command")? {
        let entry = option_usage(option)?;
        if boolean(option, "required", "an option")? {
            required.push(entry);
        } else {
            optional.push(entry);
        }
    }
    Ok((
        if required.is_empty() {
            String::from("—")
        } else {
            required.join(", ")
        },
        if optional.is_empty() {
            String::from("—")
        } else {
            optional.join(", ")
        },
    ))
}

fn browser_label(browser: &Value) -> Result<String, String> {
    Ok(format!(
        "{} → {}",
        text(browser, "section", "a browser binding")?,
        text(browser, "control", "a browser binding")?
    ))
}

/// Render the README command table.
///
/// # Errors
///
/// Returns a message when a validated field is absent.
pub fn readme_table(value: &Value) -> Result<String, String> {
    let mut out = String::from("| Command | Family | Purpose |\n|---|---|---|\n");
    for command in array(value, "commands", "the contract")? {
        out.push_str(&format!(
            "| `{}` | {} | {} |\n",
            cell(text(command, "name", "a command")?),
            cell(text(command, "family", "a command")?),
            cell(text(command, "summary", "a command")?),
        ));
    }
    Ok(out.trim_end().to_owned())
}

/// Render the architecture registry table.
///
/// # Errors
///
/// Returns a message when a validated field is absent.
pub fn registry_table(value: &Value) -> Result<String, String> {
    let mut out = String::from("| Command | Status | Input | Output |\n|---|---|---|---|\n");
    for command in array(value, "commands", "the contract")? {
        let (required, optional) = inputs(command)?;
        let input = if optional == "—" {
            required
        } else if required == "—" {
            optional
        } else {
            format!("{required}; optional {optional}")
        };
        out.push_str(&format!(
            "| `{}` | Implemented | {} | {} |\n",
            cell(text(command, "name", "a command")?),
            cell(&input),
            cell(text(command, "output", "a command")?),
        ));
    }
    Ok(out.trim_end().to_owned())
}

/// Render the manual command table.
///
/// # Errors
///
/// Returns a message when a validated field is absent.
pub fn manual_table(value: &Value) -> Result<String, String> {
    let mut out = String::from(
        "| Command | Usage | Required | Optional | Output | Stable errors | Browser | Example |\n|---|---|---|---|---|---|---|---|\n",
    );
    for command in array(value, "commands", "the contract")? {
        let (required, optional) = inputs(command)?;
        let errors = strings(command, "errors", "a command")?
            .into_iter()
            .map(|code| format!("`{code}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let browser = object(command, "browser", "a command")?;
        out.push_str(&format!(
            "| `{}` | `{}` | {} | {} | {} | {} | {} | `quantrule {}` |\n",
            cell(text(command, "name", "a command")?),
            cell(text(command, "usage", "a command")?),
            required,
            optional,
            cell(text(command, "output", "a command")?),
            cell(&if errors.is_empty() {
                String::from("—")
            } else {
                errors
            }),
            cell(&browser_label(&Value::Object(browser.clone()))?),
            cell(text(command, "usage", "a command")?),
        ));
    }
    Ok(out.trim_end().to_owned())
}

/// Replace the marked table in a document, or append one when no marker exists.
#[must_use]
pub fn replace_table(document: &str, table: &str) -> String {
    if let Some(begin) = document.find(BEGIN_MARKER) {
        let after_begin = begin + BEGIN_MARKER.len();
        if let Some(relative) = document[after_begin..].find(END_MARKER) {
            let end = after_begin + relative;
            let mut out = String::with_capacity(document.len() + table.len());
            out.push_str(&document[..after_begin]);
            out.push('\n');
            out.push_str(table);
            out.push('\n');
            out.push_str(&document[end..]);
            return out;
        }
    }
    let mut out = document.to_owned();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
    out.push_str(BEGIN_MARKER);
    out.push('\n');
    out.push_str(table);
    out.push('\n');
    out.push_str(END_MARKER);
    out.push('\n');
    out
}
