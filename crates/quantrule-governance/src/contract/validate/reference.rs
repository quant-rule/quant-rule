//! Reference-topic, registry, and identifier validation.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use super::PRESENTATION_ONLY;

pub(super) fn check_help_topics(value: Option<&Value>, errors: &mut Vec<String>) {
    let Some(topics) = value.and_then(Value::as_object) else {
        errors.push(String::from("the contract has no help_topics object"));
        return;
    };
    check_glossary(topics.get("glossary"), errors);
    check_workflows(topics.get("workflows"), errors);
    let groups = check_navigation(topics.get("navigation"), errors);
    let panels = check_section(
        topics.get("panels"),
        "panel guide",
        "entries",
        &[
            "id",
            "group",
            "title",
            "purpose",
            "reading",
            "actions",
            "evidence",
            "empty_state",
            "error_state",
        ],
        errors,
    );
    check_section(
        topics.get("metrics"),
        "metric dictionary",
        "entries",
        &[
            "id",
            "label",
            "section",
            "definition",
            "unit",
            "formula",
            "direction",
            "source",
            "availability",
        ],
        errors,
    );
    check_section(
        topics.get("charts"),
        "chart dictionary",
        "entries",
        &[
            "id",
            "title",
            "section",
            "definition",
            "how_to_read",
            "source",
            "unavailable_reason",
            "color_role",
        ],
        errors,
    );
    check_section(
        topics.get("colors"),
        "colour legend",
        "entries",
        &["role", "meaning", "token", "use", "avoid", "contrast"],
        errors,
    );
    check_section(
        topics.get("layout"),
        "CLI layout",
        "entries",
        &["label", "value"],
        errors,
    );
    for panel in panels {
        let group = panel.get("group").and_then(Value::as_str).unwrap_or("");
        if !groups.contains(group) {
            errors.push(format!(
                "the panel {:?} names unknown navigation group {group:?}",
                panel.get("id").and_then(Value::as_str).unwrap_or("")
            ));
        }
        for field in ["related", "test_ids"] {
            match panel.get(field).and_then(Value::as_array) {
                Some(values) if !values.is_empty() => {
                    if values
                        .iter()
                        .any(|value| value.as_str().is_none_or(str::is_empty))
                    {
                        errors.push(format!("a panel entry has an empty {field} member"));
                    }
                }
                _ => errors.push(format!("a panel entry has no {field} list")),
            }
        }
    }
    let metrics = topics
        .get("metrics")
        .and_then(Value::as_object)
        .and_then(|metrics| metrics.get("headline"))
        .and_then(Value::as_array);
    match metrics {
        Some(entries) if !entries.is_empty() => {
            let ids: BTreeSet<&str> = topics
                .get("metrics")
                .and_then(|metrics| metrics.get("entries"))
                .and_then(Value::as_array)
                .map(|entries| {
                    entries
                        .iter()
                        .filter_map(|entry| entry.get("id").and_then(Value::as_str))
                        .collect()
                })
                .unwrap_or_default();
            for entry in entries {
                let id = entry.as_str().unwrap_or("");
                if !ids.contains(id) {
                    errors.push(format!("the metric headline names unknown metric {id:?}"));
                }
            }
        }
        _ => errors.push(String::from("the metric dictionary has no headline list")),
    }
}

fn check_glossary(value: Option<&Value>, errors: &mut Vec<String>) {
    let Some(glossary) = value.and_then(Value::as_object) else {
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
}

fn check_workflows(value: Option<&Value>, errors: &mut Vec<String>) {
    let Some(workflows) = value.and_then(Value::as_object) else {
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

/// Validate the navigation groups and screens, returning the group names.
fn check_navigation(value: Option<&Value>, errors: &mut Vec<String>) -> BTreeSet<String> {
    let Some(navigation) = value.and_then(Value::as_object) else {
        errors.push(String::from("the help topics have no navigation"));
        return BTreeSet::new();
    };
    if navigation
        .get("title")
        .and_then(Value::as_str)
        .is_none_or(str::is_empty)
    {
        errors.push(String::from("the navigation has no title"));
    }
    let mut groups = BTreeSet::new();
    match navigation.get("groups").and_then(Value::as_array) {
        Some(values) if !values.is_empty() => {
            for value in values {
                match value.as_str() {
                    Some(group) if !group.is_empty() => {
                        if !groups.insert(group.to_owned()) {
                            errors.push(format!("the navigation group {group:?} is listed twice"));
                        }
                    }
                    _ => errors.push(String::from("a navigation group is empty")),
                }
            }
        }
        _ => errors.push(String::from("the navigation has no groups")),
    }
    let mut ids = BTreeSet::new();
    match navigation.get("screens").and_then(Value::as_array) {
        Some(screens) if !screens.is_empty() => {
            for screen in screens {
                for field in ["id", "label", "hint", "group"] {
                    if screen
                        .get(field)
                        .and_then(Value::as_str)
                        .is_none_or(str::is_empty)
                    {
                        errors.push(format!("a navigation screen has no {field}"));
                    }
                }
                let id = screen.get("id").and_then(Value::as_str).unwrap_or("");
                if !ids.insert(id.to_owned()) {
                    errors.push(format!("the navigation screen {id:?} is listed twice"));
                }
                let group = screen.get("group").and_then(Value::as_str).unwrap_or("");
                if !groups.contains(group) {
                    errors.push(format!(
                        "the navigation screen {id:?} names unknown group {group:?}"
                    ));
                }
            }
        }
        _ => errors.push(String::from("the navigation has no screens")),
    }
    groups
}

/// Validate one titled help section and return its entries.
fn check_section<'a>(
    value: Option<&'a Value>,
    name: &str,
    entries_key: &str,
    fields: &[&str],
    errors: &mut Vec<String>,
) -> &'a [Value] {
    let Some(section) = value.and_then(Value::as_object) else {
        errors.push(format!("the help topics have no {name}"));
        return &[];
    };
    if section
        .get("title")
        .and_then(Value::as_str)
        .is_none_or(str::is_empty)
    {
        errors.push(format!("the {name} has no title"));
    }
    if name == "CLI layout"
        && section
            .get("intro")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        errors.push(String::from("the CLI layout has no intro"));
    }
    let Some(entries) = section.get(entries_key).and_then(Value::as_array) else {
        errors.push(format!("the {name} has no {entries_key}"));
        return &[];
    };
    if entries.is_empty() {
        errors.push(format!("the {name} has no entries"));
    }
    let mut ids = BTreeSet::new();
    for entry in entries {
        for field in fields {
            if entry
                .get(field)
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
            {
                errors.push(format!("a {name} entry has no {field}"));
            }
        }
        let id = entry
            .get("id")
            .or_else(|| entry.get("role"))
            .or_else(|| entry.get("label"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !ids.insert(id.to_owned()) {
            errors.push(format!("the {name} entry {id:?} is listed twice"));
        }
    }
    entries
}

pub(super) fn check_presentation_only(value: Option<&Value>, errors: &mut Vec<String>) {
    let Some(entries) = value.and_then(Value::as_array) else {
        errors.push(String::from("the contract has no presentation_only array"));
        return;
    };
    let mut ids = BTreeSet::new();
    for entry in entries {
        let id = entry.get("id").and_then(Value::as_str).unwrap_or("");
        let approved = PRESENTATION_ONLY
            .iter()
            .find(|(approved, _)| *approved == id);
        if approved.is_none() {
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
        if let Some((_, date)) = approved
            && entry.get("date").and_then(Value::as_str) != Some(*date)
        {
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
    for (approved, _) in PRESENTATION_ONLY {
        if !ids.contains(approved) {
            errors.push(format!(
                "the approved presentation-only entry {approved:?} is missing"
            ));
        }
    }
}

pub(super) fn check_registry(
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
                "the contract usage for {name:?} differs from generated.rs"
            ));
        }
    }
}

/// Read the shell's `CommandSpec` registry, in order, while it still exists.
///
/// The legacy registry is the coverage baseline for this slice. Once the shell
/// consumes the generated table, the file is absent and the check is skipped
/// rather than treating the contract as its own reference.
///
/// # Errors
///
/// Returns a message when the registry exists but cannot be read or parsed.
pub fn shell_registry(root: &Path) -> Result<Option<Vec<(String, String)>>, String> {
    let path = root.join("crates/quantrule-shell/src/command/generated.rs");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read generated.rs: {error}")),
    };
    let start = text
        .find("const COMMANDS")
        .ok_or_else(|| String::from("generated.rs has no COMMANDS registry"))?;
    let end = text[start..]
        .find("];")
        .map(|offset| start + offset)
        .ok_or_else(|| String::from("generated.rs has an unterminated COMMANDS registry"))?;
    let block = &text[start..end];
    let mut commands = Vec::new();
    for entry in block.split("CommandSpec").skip(1) {
        let entry = entry.trim_start();
        if !entry.starts_with('{') {
            continue;
        }
        let name = quoted_field(entry, "name")
            .ok_or_else(|| String::from("a CommandSpec entry has no name"))?;
        let usage = quoted_field(entry, "usage")
            .ok_or_else(|| String::from("a CommandSpec entry has no usage"))?;
        commands.push((name, usage));
    }
    if commands.is_empty() {
        return Err(String::from("generated.rs documents no commands"));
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

pub(super) fn placeholders(path: &str) -> BTreeSet<String> {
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

pub(super) fn valid_code(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '.' | '_' | '-')
        })
}

pub(super) fn valid_id(value: &str) -> bool {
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
