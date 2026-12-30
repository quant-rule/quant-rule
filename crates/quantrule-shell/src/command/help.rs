//! The shell command reference.
//!
//! `help`, `help <command>`, and `help all` render from the generated command
//! table, so the short map, one contract, and the complete reference cannot
//! drift. Every entry names one gateway operation; the shell has no local
//! stage. The static glossary and workflow topics stay in [`topics`].

mod topics;

use std::io::Write;

use topics::{
    render_charts, render_colors, render_glossary, render_layout, render_metrics, render_panels,
    render_user, render_workflows,
};

use super::generated::{self, CommandSpec};
use super::types::HelpTopic;
use crate::error::RunError;

/// Whether `name` names a documented command.
pub(crate) fn is_command(name: &str) -> bool {
    generated::command(name).is_some()
}

/// Every registered command name, for the command-layer tests.
#[cfg(test)]
pub(crate) fn names() -> impl Iterator<Item = &'static str> {
    generated::COMMANDS.iter().map(|command| command.name)
}

/// The usage line a command is registered with, if the registry has it.
///
/// The parser reads this instead of carrying a second copy, so a usage error
/// and `help` cannot disagree about a command's arguments.
pub(crate) fn usage(name: &str) -> Option<&'static str> {
    generated::command(name).map(|command| command.usage)
}

/// The generated usage line for one command family.
///
/// The parser uses this at the top of a family so a leaf added to the contract
/// cannot be missing from the usage error.
pub(crate) fn family_usage(prefix: &str) -> String {
    let mut leaves = Vec::new();
    for command in generated::COMMANDS {
        if command
            .name
            .strip_prefix(prefix)
            .and_then(|name| name.strip_prefix(' '))
            .is_none()
        {
            continue;
        }
        let usage = command
            .usage
            .strip_prefix(prefix)
            .and_then(|line| line.strip_prefix(' '))
            .unwrap_or(command.usage);
        leaves.push(usage.to_owned());
    }
    format!("usage: {prefix} {}", leaves.join("|"))
}

/// Renders the selected help topic.
///
/// # Errors
///
/// Returns [`RunError::Usage`] for an unknown command, and [`RunError::Output`]
/// when the writer fails.
pub(crate) fn run_help(
    topic: &HelpTopic,
    json: bool,
    writer: &mut impl Write,
) -> Result<(), RunError> {
    if json {
        return write_json_help(topic, writer);
    }
    render_text(topic, writer)
}

fn write_json_help(topic: &HelpTopic, writer: &mut impl Write) -> Result<(), RunError> {
    let value = match topic {
        HelpTopic::Command(name) => {
            let entry = generated::help_entries()
                .into_iter()
                .find(|entry| entry.name == name)
                .ok_or_else(|| RunError::Usage(format!("unknown command '{name}'")))?;
            serde_json::json!([command_help_json(&entry)])
        }
        HelpTopic::Short | HelpTopic::All => {
            let entries = generated::help_entries();
            serde_json::json!(
                entries
                    .iter()
                    .map(command_help_json)
                    .collect::<Vec<serde_json::Value>>()
            )
        }
        HelpTopic::Groups => {
            let mut buffer = Vec::new();
            write_groups(&mut buffer).map_err(RunError::Output)?;
            serde_json::json!({ "topic": "groups", "text": String::from_utf8_lossy(&buffer) })
        }
        HelpTopic::Glossary => {
            let mut buffer = Vec::new();
            topics::render_glossary(&mut buffer).map_err(RunError::Output)?;
            serde_json::json!({ "topic": "glossary", "text": String::from_utf8_lossy(&buffer) })
        }
        HelpTopic::Workflows => {
            let mut buffer = Vec::new();
            topics::render_workflows(&mut buffer).map_err(RunError::Output)?;
            serde_json::json!({ "topic": "workflows", "text": String::from_utf8_lossy(&buffer) })
        }
        other => {
            let mut buffer = Vec::new();
            render_text(other, &mut buffer)?;
            serde_json::json!({ "topic": "reference", "text": String::from_utf8_lossy(&buffer) })
        }
    };
    serde_json::to_writer(&mut *writer, &value)
        .map_err(|error| RunError::Output(std::io::Error::other(error)))?;
    writeln!(writer).map_err(RunError::Output)
}

fn command_help_json(entry: &generated::CommandHelp) -> serde_json::Value {
    serde_json::json!({
        "name": entry.name,
        "usage": entry.usage,
        "summary": entry.summary,
        "output": entry.output,
        "notes": entry.notes,
    })
}

fn render_text(topic: &HelpTopic, writer: &mut impl Write) -> Result<(), RunError> {
    match topic {
        HelpTopic::Short => write_short(writer),
        HelpTopic::All => write_all(writer),
        HelpTopic::Glossary => render_glossary(writer),
        HelpTopic::Workflows => render_workflows(writer),
        HelpTopic::Groups => write_groups(writer),
        HelpTopic::Panels => render_panels(writer),
        HelpTopic::Metrics => render_metrics(writer),
        HelpTopic::Charts => render_charts(writer),
        HelpTopic::Colors => render_colors(writer),
        HelpTopic::Layout => render_layout(writer),
        HelpTopic::User => render_user(writer),
        HelpTopic::Command(name) => {
            let command = generated::command(name)
                .ok_or_else(|| RunError::Usage(format!("unknown command '{name}'")))?;
            write_command(command, writer)
        }
    }
    .map_err(RunError::Output)?;
    writer.flush().map_err(RunError::Output)
}

fn write_short(writer: &mut impl Write) -> std::io::Result<()> {
    writeln!(writer, "QuantRule shell commands")?;
    writeln!(writer)?;
    let mut families: std::collections::BTreeMap<&str, Vec<&CommandSpec>> =
        std::collections::BTreeMap::new();
    for command in generated::COMMANDS {
        families.entry(command.family).or_default().push(command);
    }
    for (family, commands) in families {
        writeln!(writer, "{family}")?;
        for command in &commands {
            writeln!(writer, "  {:<72} {}", command.usage, command.summary)?;
        }
        if let Some(first) = commands.first() {
            writeln!(writer, "  example: {}", first.example)?;
        }
        writeln!(writer)?;
    }
    writeln!(writer, "Global flags, accepted by every command:")?;
    writeln!(
        writer,
        "  --profile <id>  Select the profile header (default: QUANTRULE_PROFILE, stored value, then default)."
    )?;
    writeln!(
        writer,
        "  --token <token>  Send Authorization: Bearer (default: QUANTRULE_TOKEN or QUANTRULE_TOKEN_FILE)."
    )?;
    writeln!(
        writer,
        "  --json          Print the gateway JSON instead of the human rendering."
    )?;
    writeln!(
        writer,
        "  --color         Emit ANSI semantic colour; the default is plain text."
    )?;
    writeln!(
        writer,
        "  --plain         Force plain text without ANSI colour."
    )?;
    writeln!(writer)?;
    writeln!(writer, "Environment:")?;
    writeln!(
        writer,
        "  QUANTRULE_TOKEN or QUANTRULE_TOKEN_FILE, QUANTRULE_PROFILE, QUANTRULE_API_URL, QUANTRULE_HOME, QUANTRULE_CA_CERT"
    )?;
    Ok(())
}

fn write_groups(writer: &mut impl Write) -> std::io::Result<()> {
    topics::render_groups(writer)
}

fn write_all(writer: &mut impl Write) -> std::io::Result<()> {
    for (index, command) in generated::COMMANDS.iter().enumerate() {
        if index > 0 {
            writeln!(writer)?;
        }
        write_command(command, writer)?;
    }
    Ok(())
}

fn write_command(command: &CommandSpec, writer: &mut impl Write) -> std::io::Result<()> {
    writeln!(writer, "{}", command.name)?;
    writeln!(writer, "  usage:  {}", command.usage)?;
    writeln!(writer, "  effect: {}", command.effect)?;
    writeln!(writer, "  does:   {}", command.summary)?;
    writeln!(writer, "  output: {}", command.output)?;
    for note in command.notes {
        writeln!(writer, "  note:   {note}")?;
    }
    for option in command.options {
        if let Some(lookup) = option.lookup {
            writeln!(writer, "  lookup: --{} -> {lookup}", option.name)?;
        }
    }
    for positional in command.positionals {
        if let Some(lookup) = positional.lookup {
            writeln!(writer, "  lookup: <{}> -> {lookup}", positional.name)?;
        }
    }
    writeln!(writer, "  example: {}", command.example)?;
    writeln!(writer, "  docs:    {}", command.docs)?;
    if !command.related.is_empty() {
        writeln!(writer, "  related: {}", command.related.join(", "))?;
    }
    writeln!(
        writer,
        "  browser: {} / {} / {} ({})",
        command.browser.section,
        command.browser.component,
        command.browser.control,
        command.browser.test_id
    )?;
    if !command.errors.is_empty() {
        writeln!(writer, "  errors:  {}", command.errors.join(", "))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{family_usage, generated, is_command, names, run_help, usage};
    use crate::command::types::HelpTopic;

    fn render(topic: &HelpTopic) -> String {
        let mut buffer = Vec::new();
        run_help(topic, false, &mut buffer).expect("help renders");
        String::from_utf8(buffer).expect("help is UTF-8")
    }

    #[test]
    fn the_generated_table_is_the_command_set() {
        assert!(!generated::COMMANDS.is_empty());
        let mut seen = std::collections::BTreeSet::new();
        for command in generated::COMMANDS {
            assert!(!command.name.is_empty(), "a command has no name");
            assert!(
                seen.insert(command.name),
                "{} is registered twice",
                command.name
            );
            assert!(
                is_command(command.name),
                "{} is not a command",
                command.name
            );
            assert!(!command.usage.is_empty(), "{} has no usage", command.name);
            assert!(
                !command.summary.is_empty(),
                "{} has no summary",
                command.name
            );
            assert!(!command.output.is_empty(), "{} has no output", command.name);
        }
    }

    #[test]
    fn the_help_registry_reads_the_generated_table() {
        let expected: Vec<&str> = generated::COMMANDS.iter().map(|entry| entry.name).collect();
        assert_eq!(names().collect::<Vec<_>>(), expected);
        for entry in generated::COMMANDS {
            assert_eq!(
                usage(entry.name),
                Some(entry.usage),
                "{} has a second usage line",
                entry.name
            );
            let text = render(&HelpTopic::Command(entry.name.to_owned()));
            assert!(text.starts_with(entry.name), "{}: {text}", entry.name);
            assert!(text.contains(entry.usage), "{}: {text}", entry.name);
            assert!(
                text.contains(&format!("  effect: {}", entry.effect)),
                "{}: {text}",
                entry.name
            );
            assert!(text.contains(entry.summary), "{}: {text}", entry.name);
            assert!(text.contains(entry.output), "{}: {text}", entry.name);
            for note in entry.notes {
                assert!(text.contains(note), "{}: {text}", entry.name);
            }
        }
    }

    #[test]
    fn the_command_help_json_matches_the_declared_view() {
        let mut buffer = Vec::new();
        run_help(
            &HelpTopic::Command(String::from("run submit")),
            true,
            &mut buffer,
        )
        .expect("help JSON renders");
        let value: serde_json::Value = serde_json::from_slice(&buffer).expect("help JSON parses");
        let rows = value.as_array().expect("help JSON is an array");
        assert_eq!(rows.len(), 1);
        let entry = rows[0].as_object().expect("one CommandHelp");
        assert_eq!(
            entry.get("name").and_then(|v| v.as_str()),
            Some("run submit")
        );
        assert!(entry.get("notes").and_then(|v| v.as_array()).is_some());
        assert!(!entry.contains_key("effect"));
    }

    #[test]
    fn family_usage_names_every_contract_leaf() {
        for prefix in [
            "run",
            "research",
            "baseline",
            "invalidation",
            "simulation",
            "auth",
            "auth session",
            "auth token",
            "pack",
            "stage",
            "config",
            "dataset",
            "inspect",
            "profile",
            "history",
            "signal",
        ] {
            let text = family_usage(prefix);
            for command in generated::COMMANDS {
                if !command.name.starts_with(&format!("{prefix} ")) {
                    continue;
                }
                let leaf = command
                    .usage
                    .strip_prefix(prefix)
                    .map(str::trim_start)
                    .unwrap_or(command.usage);
                assert!(
                    text.contains(leaf),
                    "{prefix} usage is missing {leaf}: {text}"
                );
            }
        }
    }

    #[test]
    fn help_all_json_names_every_command_with_notes() {
        let mut buffer = Vec::new();
        run_help(&HelpTopic::All, true, &mut buffer).expect("help JSON renders");
        let value: serde_json::Value = serde_json::from_slice(&buffer).expect("help JSON parses");
        let rows = value.as_array().expect("help JSON is an array");
        assert_eq!(rows.len(), generated::COMMANDS.len());
        for (row, command) in rows.iter().zip(generated::COMMANDS) {
            assert_eq!(row["name"].as_str(), Some(command.name));
            assert!(row.get("notes").and_then(|v| v.as_array()).is_some());
        }
    }

    #[test]
    fn help_all_lists_every_generated_command() {
        let text = render(&HelpTopic::All);
        assert_eq!(
            text.matches("  usage:  ").count(),
            generated::COMMANDS.len(),
            "help all does not list every generated command"
        );
        for command in generated::COMMANDS {
            assert!(
                text.contains(&format!("{}\n  usage:", command.name)),
                "{} is missing from help all",
                command.name
            );
        }
    }

    #[test]
    fn the_help_names_the_token_file_and_private_ca() {
        let text = render(&HelpTopic::Short);
        assert!(text.contains("QUANTRULE_TOKEN_FILE"), "{text}");
        assert!(text.contains("QUANTRULE_CA_CERT"), "{text}");
        assert!(
            text.contains("QUANTRULE_TOKEN or QUANTRULE_TOKEN_FILE"),
            "{text}"
        );
    }

    #[test]
    fn the_help_source_holds_no_second_command_table() {
        // The generated table is the only command-name source. This guard fails
        // when a hand-written registry is reintroduced beside it.
        let source = include_str!("help.rs");
        assert!(
            !source.contains(concat!("const ", "COMMANDS")),
            "help.rs carries a hand-written command table"
        );
        assert!(
            !source.contains(concat!("Command", "Help {")),
            "help.rs carries a hand-written help entry"
        );
    }

    #[test]
    fn the_help_registry_matches_the_client_contract() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../contracts/client-surface.json");
        let text = std::fs::read_to_string(&path).expect("the client contract");
        let value: serde_json::Value = serde_json::from_str(&text).expect("contract JSON");
        let rows = value["commands"].as_array().expect("surface commands");
        let names: Vec<&str> = rows.iter().filter_map(|row| row["name"].as_str()).collect();
        let expected: Vec<&str> = generated::COMMANDS
            .iter()
            .map(|command| command.name)
            .collect();
        assert_eq!(names, expected);
        for (row, command) in rows.iter().zip(generated::COMMANDS) {
            assert_eq!(row["usage"].as_str(), Some(command.usage));
            assert_eq!(row["output"].as_str(), Some(command.output));
            let mut options: Vec<String> = Vec::new();
            let mut rest = command.usage;
            while let Some(index) = rest.find("--") {
                let after = &rest[index + 2..];
                let end = after
                    .find(|character: char| !(character.is_ascii_lowercase() || character == '-'))
                    .unwrap_or(after.len());
                let option = &after[..end];
                if option.is_empty() {
                    break;
                }
                if !options.iter().any(|value| value == option) {
                    options.push(option.to_owned());
                }
                rest = &after[end..];
            }
            let surface: Vec<&str> = row["options"]
                .as_array()
                .expect("contract options")
                .iter()
                .filter_map(|value| value["name"].as_str())
                .collect();
            assert_eq!(surface, options);
        }
    }

    #[test]
    fn a_retired_stage_command_is_not_documented() {
        for name in [
            "candles",
            "candles-tolerant",
            "timeframes",
            "events",
            "report model",
            "run check",
            "strategy explain",
            "strategy run",
            "execution run",
            "portfolio replay",
            "backtest run",
            "qualify",
            "analytics evaluate",
            "fetch",
            "memory",
        ] {
            assert!(!is_command(name), "{name} must not be documented");
        }
    }

    #[test]
    fn the_reference_topics_publish_the_generated_counts_and_fields() {
        let cases: [(&str, HelpTopic, &str); 4] = [
            ("18 panels", HelpTopic::Panels, "empty:"),
            ("131 metric ids", HelpTopic::Metrics, "formula:"),
            ("15 charts", HelpTopic::Charts, "read:"),
            ("7 colours", HelpTopic::Colors, "contrast:"),
        ];
        for (count, topic, field) in cases {
            let text = render(&topic);
            assert!(text.contains(count), "{count} missing from {text}");
            assert!(text.contains(field), "{field} missing from {text}");
        }
    }

    #[test]
    fn a_command_row_names_related_commands_an_example_docs_and_the_browser_control() {
        let text = render(&HelpTopic::Command("run analysis".to_owned()));
        for field in ["example:", "docs:", "related:", "browser:"] {
            assert!(text.contains(field), "{field} missing from {text}");
        }
        assert!(text.contains("run charts"), "{text}");
    }
}
