//! The TypeScript client-contract renderer.
//!
//! The table is rendered from the validated contract alone; the Rust and
//! documentation renderers share the same source and the same helpers.

use serde_json::Value;

use super::{array, boolean, integer, lookup, object, option_default, strings, text};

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
        "  {{\n    id: {},\n    name: {},\n    effect: {},\n    preview: {},\n    usage: {},\n    summary: {},\n    output: {},\n    notes: {},\n    family: {},\n    related: {},\n    example: {},\n    docs: {},\n    options: {},\n    positionals: {},\n    ops: {},\n    response_kind: {},\n    response: {},\n    view: {},\n    actions: {},\n    errors: {},\n    browser: {{ section: {}, component: {}, control: {}, test_id: {} }},\n  }},",
        ts_string(text(command, "id", context)?),
        ts_string(text(command, "name", context)?),
        ts_string(text(command, "effect", context)?),
        ts_string(text(command, "preview", context)?),
        ts_string(text(command, "usage", context)?),
        ts_string(text(command, "summary", context)?),
        ts_string(text(command, "output", context)?),
        ts_array(&strings(command, "notes", context)?),
        ts_string(text(command, "family", context)?),
        ts_array(&strings(command, "related", context)?),
        ts_string(text(command, "example", context)?),
        ts_string(text(command, "docs", context)?),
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
    out.push_str("export interface CommandSpec {\n  readonly id: CommandId;\n  readonly name: string;\n  readonly effect: \"read\" | \"create\" | \"modify\" | \"delete\";\n  readonly preview: \"none\" | \"form\" | \"confirmation\";\n  readonly usage: string;\n  readonly summary: string;\n  readonly output: string;\n  readonly notes: readonly string[];\n  readonly family: string;\n  readonly related: readonly string[];\n  readonly example: string;\n  readonly docs: string;\n  readonly options: readonly OptionSpec[];\n  readonly positionals: readonly PositionalSpec[];\n  readonly ops: readonly OpSpec[];\n  readonly response_kind: \"object\" | \"array\";\n  readonly response: string;\n  readonly view: string;\n  readonly actions: readonly string[];\n  readonly errors: readonly string[];\n  readonly browser: BrowserSpec;\n}\n\n");
    out.push_str("export interface FieldSpec {\n  readonly name: string;\n  readonly type: string;\n  readonly nullable: boolean;\n  readonly values: readonly string[];\n  readonly format: string | null;\n  readonly direction: string | null;\n  readonly item_view: string | null;\n  readonly view: string | null;\n}\n\n");
    out.push_str("export interface ViewSpec {\n  readonly name: string;\n  readonly fields: readonly FieldSpec[];\n}\n\n");
    out.push_str("export interface ErrorSpec {\n  readonly code: string;\n  readonly status: number;\n  readonly message: string;\n  readonly hint: string;\n}\n\n");
    out.push_str("export interface HelpTopicEntry {\n  readonly term: string;\n  readonly definition: string;\n}\n\n");
    out.push_str("export interface WorkflowRow {\n  readonly intention: string;\n  readonly workflow: string;\n  readonly start: string;\n}\n\n");
    out.push_str("export interface NavigationScreen {\n  readonly id: string;\n  readonly label: string;\n  readonly hint: string;\n  readonly group: string;\n}\n\n");
    out.push_str("export interface Navigation {\n  readonly title: string;\n  readonly groups: readonly string[];\n  readonly screens: readonly NavigationScreen[];\n}\n\n");
    out.push_str("export interface PanelSpec {\n  readonly id: string;\n  readonly group: string;\n  readonly title: string;\n  readonly purpose: string;\n  readonly reading: string;\n  readonly actions: string;\n  readonly evidence: string;\n  readonly empty_state: string;\n  readonly error_state: string;\n  readonly related: readonly string[];\n  readonly test_ids: readonly string[];\n}\n\n");
    out.push_str("export interface MetricSpec {\n  readonly id: string;\n  readonly label: string;\n  readonly section: string;\n  readonly definition: string;\n  readonly unit: string;\n  readonly formula: string;\n  readonly direction: string;\n  readonly source: string;\n  readonly availability: string;\n}\n\n");
    out.push_str("export interface ChartSpec {\n  readonly id: string;\n  readonly title: string;\n  readonly section: string;\n  readonly definition: string;\n  readonly how_to_read: string;\n  readonly source: string;\n  readonly unavailable_reason: string;\n  readonly color_role: string;\n}\n\n");
    out.push_str("export interface ColorSpec {\n  readonly role: string;\n  readonly meaning: string;\n  readonly token: string;\n  readonly use_case: string;\n  readonly avoid: string;\n  readonly contrast: string;\n}\n\n");
    out.push_str("export interface LayoutSpec {\n  readonly label: string;\n  readonly value: string;\n}\n\n");
    out.push_str("export interface HelpTopics {\n  readonly glossary: { readonly title: string; readonly entries: readonly HelpTopicEntry[] };\n  readonly workflows: { readonly title: string; readonly intro: string; readonly rows: readonly WorkflowRow[] };\n  readonly navigation: Navigation;\n  readonly panels: { readonly title: string; readonly entries: readonly PanelSpec[] };\n  readonly metrics: { readonly title: string; readonly headline: readonly string[]; readonly entries: readonly MetricSpec[] };\n  readonly charts: { readonly title: string; readonly entries: readonly ChartSpec[] };\n  readonly colors: { readonly title: string; readonly entries: readonly ColorSpec[] };\n  readonly layout: { readonly title: string; readonly intro: string; readonly note: string; readonly entries: readonly LayoutSpec[] };\n}\n\n");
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
    let navigation = object(&topics, "navigation", "the help topics")?;
    let navigation = Value::Object(navigation.clone());
    let panels = object(&topics, "panels", "the help topics")?;
    let panels = Value::Object(panels.clone());
    let metrics = object(&topics, "metrics", "the help topics")?;
    let metrics = Value::Object(metrics.clone());
    let charts = object(&topics, "charts", "the help topics")?;
    let charts = Value::Object(charts.clone());
    let colors = object(&topics, "colors", "the help topics")?;
    let colors = Value::Object(colors.clone());
    let layout = object(&topics, "layout", "the help topics")?;
    let layout = Value::Object(layout.clone());

    out.push_str("export const NAVIGATION = {\n  title: ");
    out.push_str(&ts_string(text(&navigation, "title", "the navigation")?));
    out.push_str(",\n  groups: ");
    out.push_str(&ts_array(&strings(
        &navigation,
        "groups",
        "the navigation",
    )?));
    out.push_str(",\n  screens: [\n");
    for screen in array(&navigation, "screens", "the navigation")? {
        out.push_str(&format!(
            "    {{ id: {}, label: {}, hint: {}, group: {} }},\n",
            ts_string(text(screen, "id", "a navigation screen")?),
            ts_string(text(screen, "label", "a navigation screen")?),
            ts_string(text(screen, "hint", "a navigation screen")?),
            ts_string(text(screen, "group", "a navigation screen")?),
        ));
    }
    out.push_str("  ],\n} as const;\n\n");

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
    out.push_str("    ],\n  },\n  navigation: NAVIGATION,\n  panels: {\n    title: ");
    out.push_str(&ts_string(text(&panels, "title", "the panel guide")?));
    out.push_str(",\n    entries: [\n");
    for entry in array(&panels, "entries", "the panel guide")? {
        out.push_str(&format!(
            "      {{ id: {}, group: {}, title: {}, purpose: {}, reading: {}, actions: {}, evidence: {}, empty_state: {}, error_state: {}, related: {}, test_ids: {} }},\n",
            ts_string(text(entry, "id", "a panel entry")?),
            ts_string(text(entry, "group", "a panel entry")?),
            ts_string(text(entry, "title", "a panel entry")?),
            ts_string(text(entry, "purpose", "a panel entry")?),
            ts_string(text(entry, "reading", "a panel entry")?),
            ts_string(text(entry, "actions", "a panel entry")?),
            ts_string(text(entry, "evidence", "a panel entry")?),
            ts_string(text(entry, "empty_state", "a panel entry")?),
            ts_string(text(entry, "error_state", "a panel entry")?),
            ts_array(&strings(entry, "related", "a panel entry")?),
            ts_array(&strings(entry, "test_ids", "a panel entry")?),
        ));
    }
    out.push_str("    ],\n  },\n  metrics: {\n    title: ");
    out.push_str(&ts_string(text(
        &metrics,
        "title",
        "the metric dictionary",
    )?));
    out.push_str(",\n    headline: ");
    out.push_str(&ts_array(&strings(
        &metrics,
        "headline",
        "the metric dictionary",
    )?));
    out.push_str(",\n    entries: [\n");
    for entry in array(&metrics, "entries", "the metric dictionary")? {
        out.push_str(&format!(
            "      {{ id: {}, label: {}, section: {}, definition: {}, unit: {}, formula: {}, direction: {}, source: {}, availability: {} }},\n",
            ts_string(text(entry, "id", "a metric entry")?),
            ts_string(text(entry, "label", "a metric entry")?),
            ts_string(text(entry, "section", "a metric entry")?),
            ts_string(text(entry, "definition", "a metric entry")?),
            ts_string(text(entry, "unit", "a metric entry")?),
            ts_string(text(entry, "formula", "a metric entry")?),
            ts_string(text(entry, "direction", "a metric entry")?),
            ts_string(text(entry, "source", "a metric entry")?),
            ts_string(text(entry, "availability", "a metric entry")?),
        ));
    }
    out.push_str("    ],\n  },\n  charts: {\n    title: ");
    out.push_str(&ts_string(text(&charts, "title", "the chart dictionary")?));
    out.push_str(",\n    entries: [\n");
    for entry in array(&charts, "entries", "the chart dictionary")? {
        out.push_str(&format!(
            "      {{ id: {}, title: {}, section: {}, definition: {}, how_to_read: {}, source: {}, unavailable_reason: {}, color_role: {} }},\n",
            ts_string(text(entry, "id", "a chart entry")?),
            ts_string(text(entry, "title", "a chart entry")?),
            ts_string(text(entry, "section", "a chart entry")?),
            ts_string(text(entry, "definition", "a chart entry")?),
            ts_string(text(entry, "how_to_read", "a chart entry")?),
            ts_string(text(entry, "source", "a chart entry")?),
            ts_string(text(entry, "unavailable_reason", "a chart entry")?),
            ts_string(text(entry, "color_role", "a chart entry")?),
        ));
    }
    out.push_str("    ],\n  },\n  colors: {\n    title: ");
    out.push_str(&ts_string(text(&colors, "title", "the colour legend")?));
    out.push_str(",\n    entries: [\n");
    for entry in array(&colors, "entries", "the colour legend")? {
        out.push_str(&format!(
            "      {{ role: {}, meaning: {}, token: {}, use_case: {}, avoid: {}, contrast: {} }},\n",
            ts_string(text(entry, "role", "a colour entry")?),
            ts_string(text(entry, "meaning", "a colour entry")?),
            ts_string(text(entry, "token", "a colour entry")?),
            ts_string(text(entry, "use", "a colour entry")?),
            ts_string(text(entry, "avoid", "a colour entry")?),
            ts_string(text(entry, "contrast", "a colour entry")?),
        ));
    }
    out.push_str("    ],\n  },\n  layout: {\n    title: ");
    out.push_str(&ts_string(text(&layout, "title", "the CLI layout")?));
    out.push_str(",\n    intro: ");
    out.push_str(&ts_string(text(&layout, "intro", "the CLI layout")?));
    out.push_str(",\n    note: ");
    out.push_str(&ts_string(text(&layout, "note", "the CLI layout")?));
    out.push_str(",\n    entries: [\n");
    for entry in array(&layout, "entries", "the CLI layout")? {
        out.push_str(&format!(
            "      {{ label: {}, value: {} }},\n",
            ts_string(text(entry, "label", "a layout entry")?),
            ts_string(text(entry, "value", "a layout entry")?),
        ));
    }
    out.push_str("    ],\n  },\n};\n\n");
    out.push_str("export const CONTRACT_HASH = ");
    out.push_str(&ts_string(hash));
    out.push_str(";\n\n");
    out.push_str("export function commandById(id: CommandId): CommandSpec | undefined {\n  return COMMANDS.find((command) => command.id === id);\n}\n");
    Ok(out)
}
