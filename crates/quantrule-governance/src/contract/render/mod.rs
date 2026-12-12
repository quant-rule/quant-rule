//! Deterministic rendering for the client contract.
//!
//! Every artifact is rendered from the validated contract alone. No function
//! reads the clock, a random source, a terminal width, or the environment; the
//! docs renderer takes the existing prose as an input and replaces only the
//! marked table.

use std::collections::BTreeSet;

mod ts;

pub use ts::generated_ts;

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
    out.push_str("/// One command contract.\n#[derive(Debug, Clone, Copy)]\npub struct CommandSpec {\n    /// The stable command id.\n    pub id: &'static str,\n    /// The registered command name.\n    pub name: &'static str,\n    /// The command's primary effect: read, create, modify, or delete.\n    pub effect: &'static str,\n    /// The equivalent-command surface: none, form, or confirmation.\n    pub preview: &'static str,\n    /// The full usage line.\n    pub usage: &'static str,\n    /// One line describing the command.\n    pub summary: &'static str,\n    /// The shape of the command output.\n    pub output: &'static str,\n    /// The short contract notes: caps, errors, and boundaries.\n    pub notes: &'static [&'static str],\n    /// The command family shown in the README.\n    pub family: &'static str,\n    /// Related commands in the same family.\n    pub related: &'static [&'static str],\n    /// One worked example line.\n    pub example: &'static str,\n    /// The manual reference for this command.\n    pub docs: &'static str,\n    /// The command options, in usage order.\n    pub options: &'static [OptionSpec],\n    /// The command positionals, in usage order.\n    pub positionals: &'static [PositionalSpec],\n    /// The gateway operations the command reaches, in call order.\n    pub ops: &'static [OpSpec],\n    /// `object` or `array`.\n    pub response_kind: &'static str,\n    /// The response view name.\n    pub response: &'static str,\n    /// The rendered record view name.\n    pub view: &'static str,\n    /// The conditional actions the record may allow.\n    pub actions: &'static [&'static str],\n    /// The stable error codes the command can display.\n    pub errors: &'static [&'static str],\n    /// The browser control that reaches the command.\n    pub browser: BrowserSpec,\n}\n\n");
    out.push_str("/// One help entry, shaped like the shell's printed contract.\n#[derive(Debug, Clone, Copy)]\npub struct CommandHelp {\n    /// The command name.\n    pub name: &'static str,\n    /// The full usage line.\n    pub usage: &'static str,\n    /// One line describing the command.\n    pub summary: &'static str,\n    /// The shape of the command output.\n    pub output: &'static str,\n    /// The short contract notes.\n    pub notes: &'static [&'static str],\n}\n\n");
    out.push_str("/// One navigation screen.\n#[derive(Debug, Clone, Copy)]\npub struct NavigationScreen {\n    /// The screen id.\n    pub id: &'static str,\n    /// The label shown in the rail and breadcrumb.\n    pub label: &'static str,\n    /// The one-line hint.\n    pub hint: &'static str,\n    /// The navigation group.\n    pub group: &'static str,\n}\n\n");
    out.push_str("/// One panel guide entry.\n#[derive(Debug, Clone, Copy)]\npub struct PanelSpec {\n    /// The screen or record-tab id.\n    pub id: &'static str,\n    /// The navigation group.\n    pub group: &'static str,\n    /// The panel title.\n    pub title: &'static str,\n    /// What the panel is for.\n    pub purpose: &'static str,\n    /// How to read it.\n    pub reading: &'static str,\n    /// What its actions do.\n    pub actions: &'static str,\n    /// The evidence boundary.\n    pub evidence: &'static str,\n    /// The empty state shown when there are no rows.\n    pub empty_state: &'static str,\n    /// The error state shown on a failed read.\n    pub error_state: &'static str,\n    /// Related commands.\n    pub related: &'static [&'static str],\n    /// Stable test ids on the panel.\n    pub test_ids: &'static [&'static str],\n}\n\n");
    out.push_str("/// One metric dictionary entry.\n#[derive(Debug, Clone, Copy)]\npub struct MetricSpec {\n    /// The metric id published by the analysis.\n    pub id: &'static str,\n    /// The human label.\n    pub label: &'static str,\n    /// The section title.\n    pub section: &'static str,\n    /// The definition.\n    pub definition: &'static str,\n    /// The unit label.\n    pub unit: &'static str,\n    /// The formula or computation definition.\n    pub formula: &'static str,\n    /// `higher`, `lower`, or `neutral`.\n    pub direction: &'static str,\n    /// `published`, `derived`, or `linked`.\n    pub source: &'static str,\n    /// `conditional`, `unavailable`, or `not_applicable`.\n    pub availability: &'static str,\n}\n\n");
    out.push_str("/// One chart dictionary entry.\n#[derive(Debug, Clone, Copy)]\npub struct ChartSpec {\n    /// The chart id.\n    pub id: &'static str,\n    /// The human title.\n    pub title: &'static str,\n    /// The chart section.\n    pub section: &'static str,\n    /// The definition.\n    pub definition: &'static str,\n    /// How to read the chart.\n    pub how_to_read: &'static str,\n    /// The published source series.\n    pub source: &'static str,\n    /// The stable unavailable reason.\n    pub unavailable_reason: &'static str,\n    /// The semantic colour role.\n    pub color_role: &'static str,\n}\n\n");
    out.push_str("/// One semantic colour role.\n#[derive(Debug, Clone, Copy)]\npub struct ColorSpec {\n    /// The role token.\n    pub role: &'static str,\n    /// What the role means.\n    pub meaning: &'static str,\n    /// The palette name.\n    pub token: &'static str,\n    /// Where the role is used.\n    pub use_case: &'static str,\n    /// What the role must not mean.\n    pub avoid: &'static str,\n    /// The contrast requirement.\n    pub contrast: &'static str,\n}\n\n");
    out.push_str("/// One CLI layout rule.\n#[derive(Debug, Clone, Copy)]\npub struct LayoutSpec {\n    /// The layout element.\n    pub label: &'static str,\n    /// The rule or example.\n    pub value: &'static str,\n}\n\n");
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
        let related = strings(command, "related", &context)?;
        let example = text(command, "example", &context)?;
        let docs = text(command, "docs", &context)?;
        let browser = object(command, "browser", &context)?;
        out.push_str("    CommandSpec {\n");
        out.push_str(&format!(
            "        id: {},\n        name: {},\n        effect: {},\n        preview: {},\n        usage: {},\n        summary: {},\n        output: {},\n        notes: {},\n        family: {},\n        related: {},\n        example: {},\n        docs: {},\n",
            rust_string(text(command, "id", &context)?),
            rust_string(text(command, "name", &context)?),
            rust_string(text(command, "effect", &context)?),
            rust_string(text(command, "preview", &context)?),
            rust_string(text(command, "usage", &context)?),
            rust_string(text(command, "summary", &context)?),
            rust_string(text(command, "output", &context)?),
            rust_slice(&notes),
            rust_string(text(command, "family", &context)?),
            rust_slice(&related),
            rust_string(example),
            rust_string(docs),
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
    out.push_str("];\n\n");

    let navigation = Value::Object(object(&topics, "navigation", "the help topics")?.clone());
    out.push_str(
        "/// The navigation title.\n#[rustfmt::skip]\npub const NAVIGATION_TITLE: &str = ",
    );
    out.push_str(&rust_string(text(&navigation, "title", "the navigation")?));
    out.push_str(";\n\n/// The navigation groups, in rail order.\n#[rustfmt::skip]\npub const NAVIGATION_GROUPS: &[&str] = ");
    out.push_str(&rust_slice(&strings(
        &navigation,
        "groups",
        "the navigation",
    )?));
    out.push_str(";\n\n/// The navigation screens, in rail order.\n#[rustfmt::skip]\npub const NAVIGATION_SCREENS: &[NavigationScreen] = &[\n");
    for screen in array(&navigation, "screens", "the navigation")? {
        out.push_str(&format!(
            "    NavigationScreen {{ id: {}, label: {}, hint: {}, group: {} }},\n",
            rust_string(text(screen, "id", "a navigation screen")?),
            rust_string(text(screen, "label", "a navigation screen")?),
            rust_string(text(screen, "hint", "a navigation screen")?),
            rust_string(text(screen, "group", "a navigation screen")?)
        ));
    }
    out.push_str("];\n\n");

    let panels = Value::Object(object(&topics, "panels", "the help topics")?.clone());
    out.push_str("/// The panel-guide title.\n#[rustfmt::skip]\npub const PANEL_TITLE: &str = ");
    out.push_str(&rust_string(text(&panels, "title", "the panel guide")?));
    out.push_str(";\n\n/// The panel guide, in contract order.\n#[rustfmt::skip]\npub const PANELS: &[PanelSpec] = &[\n");
    for entry in array(&panels, "entries", "the panel guide")? {
        out.push_str(&format!(
            "    PanelSpec {{ id: {}, group: {}, title: {}, purpose: {}, reading: {}, actions: {}, evidence: {}, empty_state: {}, error_state: {}, related: {}, test_ids: {} }},\n",
            rust_string(text(entry, "id", "a panel entry")?),
            rust_string(text(entry, "group", "a panel entry")?),
            rust_string(text(entry, "title", "a panel entry")?),
            rust_string(text(entry, "purpose", "a panel entry")?),
            rust_string(text(entry, "reading", "a panel entry")?),
            rust_string(text(entry, "actions", "a panel entry")?),
            rust_string(text(entry, "evidence", "a panel entry")?),
            rust_string(text(entry, "empty_state", "a panel entry")?),
            rust_string(text(entry, "error_state", "a panel entry")?),
            rust_slice(&strings(entry, "related", "a panel entry")?),
            rust_slice(&strings(entry, "test_ids", "a panel entry")?)
        ));
    }
    out.push_str("];\n\n");

    let metrics = Value::Object(object(&topics, "metrics", "the help topics")?.clone());
    out.push_str(
        "/// The metric-dictionary title.\n#[rustfmt::skip]\npub const METRIC_TITLE: &str = ",
    );
    out.push_str(&rust_string(text(
        &metrics,
        "title",
        "the metric dictionary",
    )?));
    out.push_str(";\n\n/// The metric dictionary, in contract order.\n#[rustfmt::skip]\npub const METRICS: &[MetricSpec] = &[\n");
    for entry in array(&metrics, "entries", "the metric dictionary")? {
        out.push_str(&format!(
            "    MetricSpec {{ id: {}, label: {}, section: {}, definition: {}, unit: {}, formula: {}, direction: {}, source: {}, availability: {} }},\n",
            rust_string(text(entry, "id", "a metric entry")?),
            rust_string(text(entry, "label", "a metric entry")?),
            rust_string(text(entry, "section", "a metric entry")?),
            rust_string(text(entry, "definition", "a metric entry")?),
            rust_string(text(entry, "unit", "a metric entry")?),
            rust_string(text(entry, "formula", "a metric entry")?),
            rust_string(text(entry, "direction", "a metric entry")?),
            rust_string(text(entry, "source", "a metric entry")?),
            rust_string(text(entry, "availability", "a metric entry")?)
        ));
    }
    out.push_str("];\n\n");
    out.push_str("/// The dashboard headline metric ids, in display order.\n#[rustfmt::skip]\npub const METRIC_HEADLINE: &[&str] = ");
    out.push_str(&rust_slice(&strings(
        &metrics,
        "headline",
        "the metric dictionary",
    )?));
    out.push_str(";\n\n");

    let charts = Value::Object(object(&topics, "charts", "the help topics")?.clone());
    out.push_str(
        "/// The chart-dictionary title.\n#[rustfmt::skip]\npub const CHART_TITLE: &str = ",
    );
    out.push_str(&rust_string(text(
        &charts,
        "title",
        "the chart dictionary",
    )?));
    out.push_str(";\n\n/// The chart dictionary, in contract order.\n#[rustfmt::skip]\npub const CHARTS: &[ChartSpec] = &[\n");
    for entry in array(&charts, "entries", "the chart dictionary")? {
        out.push_str(&format!(
            "    ChartSpec {{ id: {}, title: {}, section: {}, definition: {}, how_to_read: {}, source: {}, unavailable_reason: {}, color_role: {} }},\n",
            rust_string(text(entry, "id", "a chart entry")?),
            rust_string(text(entry, "title", "a chart entry")?),
            rust_string(text(entry, "section", "a chart entry")?),
            rust_string(text(entry, "definition", "a chart entry")?),
            rust_string(text(entry, "how_to_read", "a chart entry")?),
            rust_string(text(entry, "source", "a chart entry")?),
            rust_string(text(entry, "unavailable_reason", "a chart entry")?),
            rust_string(text(entry, "color_role", "a chart entry")?)
        ));
    }
    out.push_str("];\n\n");

    let colors = Value::Object(object(&topics, "colors", "the help topics")?.clone());
    out.push_str("/// The colour-legend title.\n#[rustfmt::skip]\npub const COLOR_TITLE: &str = ");
    out.push_str(&rust_string(text(&colors, "title", "the colour legend")?));
    out.push_str(";\n\n/// The semantic colour roles, in contract order.\n#[rustfmt::skip]\npub const COLORS: &[ColorSpec] = &[\n");
    for entry in array(&colors, "entries", "the colour legend")? {
        out.push_str(&format!(
            "    ColorSpec {{ role: {}, meaning: {}, token: {}, use_case: {}, avoid: {}, contrast: {} }},\n",
            rust_string(text(entry, "role", "a colour entry")?),
            rust_string(text(entry, "meaning", "a colour entry")?),
            rust_string(text(entry, "token", "a colour entry")?),
            rust_string(text(entry, "use", "a colour entry")?),
            rust_string(text(entry, "avoid", "a colour entry")?),
            rust_string(text(entry, "contrast", "a colour entry")?)
        ));
    }
    out.push_str("];\n\n");

    let layout = Value::Object(object(&topics, "layout", "the help topics")?.clone());
    out.push_str("/// The CLI layout title.\n#[rustfmt::skip]\npub const LAYOUT_TITLE: &str = ");
    out.push_str(&rust_string(text(&layout, "title", "the CLI layout")?));
    out.push_str(
        ";\n\n/// The CLI layout introduction.\n#[rustfmt::skip]\npub const LAYOUT_INTRO: &str = ",
    );
    out.push_str(&rust_string(text(&layout, "intro", "the CLI layout")?));
    out.push_str(";\n\n/// The CLI layout note.\n#[rustfmt::skip]\npub const LAYOUT_NOTE: &str = ");
    out.push_str(&rust_string(text(&layout, "note", "the CLI layout")?));
    out.push_str(";\n\n/// The CLI layout rules, in contract order.\n#[rustfmt::skip]\npub const LAYOUT: &[LayoutSpec] = &[\n");
    for entry in array(&layout, "entries", "the CLI layout")? {
        out.push_str(&format!(
            "    LayoutSpec {{ label: {}, value: {} }},\n",
            rust_string(text(entry, "label", "a layout entry")?),
            rust_string(text(entry, "value", "a layout entry")?)
        ));
    }
    out.push_str("];\n");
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
