//! Shell completion generated from the command table.
//!
//! The script is derived from `generated::COMMANDS`; there is no second command
//! list. Each shell receives the same command names, nested leaves, and option
//! names, including the global flags the parser accepts.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use crate::command::generated;
use crate::error::RunError;

/// The global flags every command accepts, with their option kind.
const GLOBAL_FLAGS: [(&str, &str); 5] = [
    ("json", "flag"),
    ("profile", "value"),
    ("token", "value"),
    ("color", "flag"),
    ("plain", "flag"),
];

/// Print a completion script for one shell.
pub(crate) fn run_completion(
    shell: &str,
    json: bool,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let script = script(shell)?;
    if json {
        let value = serde_json::json!({ "shell": shell, "script": script });
        writeln!(
            stdout,
            "{}",
            serde_json::to_string(&value)
                .map_err(|error| RunError::decode("the local JSON view", error))?
        )
        .map_err(RunError::Output)?;
        return Ok(());
    }
    write!(stdout, "{script}").map_err(RunError::Output)
}

fn script(shell: &str) -> Result<String, RunError> {
    match shell {
        "bash" => Ok(bash()),
        "zsh" => Ok(zsh()),
        "fish" => Ok(fish()),
        "powershell" => Ok(powershell()),
        other => Err(RunError::Usage(format!(
            "completion expects bash, zsh, fish, or powershell, not '{other}'"
        ))),
    }
}

/// The tokens of every registered command name.
fn command_parts() -> Vec<Vec<&'static str>> {
    generated::COMMANDS
        .iter()
        .map(|command| command.name.split(' ').collect())
        .collect()
}

/// The next token after `prefix`, sorted and unique.
fn next_tokens(prefix: &[&str]) -> Vec<&'static str> {
    let mut tokens = BTreeSet::new();
    for parts in command_parts() {
        if parts.len() > prefix.len()
            && parts[..prefix.len()] == *prefix
            && let Some(token) = parts.get(prefix.len())
        {
            tokens.insert(*token);
        }
    }
    tokens.into_iter().collect()
}

/// Every prefix of length `depth` that has at least one child token.
fn prefixes(depth: usize) -> Vec<(String, Vec<&'static str>)> {
    let mut prefixes = BTreeSet::new();
    for parts in command_parts() {
        if parts.len() > depth {
            let key = parts[..depth].join(" ");
            prefixes.insert(key);
        }
    }
    let mut owned = Vec::new();
    for prefix in prefixes {
        let parts: Vec<&str> = prefix.split(' ').collect();
        let tokens = next_tokens(&parts);
        if !tokens.is_empty() {
            owned.push((prefix, tokens));
        }
    }
    owned
}

/// The union of option names used by one command family.
fn family_options() -> BTreeMap<&'static str, Vec<String>> {
    let mut options: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for command in generated::COMMANDS {
        let family = command.name.split(' ').next().unwrap_or(command.name);
        let entry = options.entry(family).or_default();
        entry.extend(
            command
                .options
                .iter()
                .map(|option| format!("--{}", option.name)),
        );
    }
    for entry in options.values_mut() {
        entry.sort_unstable();
        entry.dedup();
    }
    options
}

fn command_list() -> String {
    generated::COMMANDS
        .iter()
        .map(|command| command.name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Every option name and its kind, including the global flags, sorted by name.
fn all_option_kinds() -> Vec<(&'static str, &'static str)> {
    let mut options: BTreeMap<&'static str, &'static str> = GLOBAL_FLAGS.into_iter().collect();
    for command in generated::COMMANDS {
        for option in command.options {
            options.entry(option.name).or_insert(option.kind);
        }
    }
    options.into_iter().collect()
}

/// Every option name with a `--` prefix, including the global flags.
fn all_options() -> Vec<String> {
    all_option_kinds()
        .into_iter()
        .map(|(name, _)| format!("--{name}"))
        .collect()
}

fn global_words() -> Vec<String> {
    GLOBAL_FLAGS
        .iter()
        .map(|(name, _)| format!("--{name}"))
        .collect()
}

fn bash() -> String {
    let mut out = String::new();
    out.push_str("# bash completion for quantrule; generated from the command table.\n");
    out.push_str(&format!("# commands: {}\n", command_list()));
    out.push_str("_quantrule() {\n");
    out.push_str("  local cur family\n");
    out.push_str("  COMPREPLY=()\n");
    out.push_str("  cur=\"${COMP_WORDS[COMP_CWORD]}\"\n");
    out.push_str("  if [[ ${COMP_CWORD} -eq 1 ]]; then\n");
    let top: Vec<&str> = generated::COMMANDS
        .iter()
        .map(|command| command.name.split(' ').next().unwrap_or(command.name))
        .collect();
    let mut top = top;
    top.sort_unstable();
    top.dedup();
    let mut first: Vec<String> = top.iter().map(|token| (*token).to_owned()).collect();
    first.extend(global_words());
    out.push_str(&format!(
        "    COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") )\n",
        first.join(" ")
    ));
    out.push_str("    return 0\n  fi\n");
    out.push_str("  family=\"${COMP_WORDS[1]}\"\n");
    out.push_str("  if [[ ${COMP_CWORD} -eq 2 ]]; then\n");
    out.push_str("    case \"$family\" in\n");
    let options = family_options();
    let mut second_tokens: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for parts in command_parts() {
        if let Some(token) = parts.get(1) {
            second_tokens
                .entry(parts[0])
                .or_default()
                .push((*token).to_owned());
        }
    }
    for (family, tokens) in &mut second_tokens {
        tokens.sort_unstable();
        tokens.dedup();
        tokens.extend(options.get(family).cloned().unwrap_or_default());
        tokens.extend(global_words());
        out.push_str(&format!(
            "      {family}) COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") );;\n",
            tokens.join(" ")
        ));
    }
    out.push_str("    esac\n");
    out.push_str("    return 0\n  fi\n");
    out.push_str("  case \"${COMP_WORDS[1]} ${COMP_WORDS[2]}\" in\n");
    for (prefix, tokens) in prefixes(2) {
        out.push_str(&format!(
            "    \"{prefix}\") COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") );;\n",
            tokens.join(" ")
        ));
    }
    out.push_str("  esac\n");
    out.push_str("}\n");
    out.push_str("complete -F _quantrule quantrule\n");
    out
}

fn zsh() -> String {
    let mut out = String::new();
    out.push_str("#compdef quantrule\n");
    out.push_str("# zsh completion for quantrule; generated from the command table.\n");
    out.push_str(&format!("# commands: {}\n", command_list()));
    out.push_str("_quantrule() {\n");
    out.push_str("  local -a commands\n");
    out.push_str("  commands=(\n");
    for command in generated::COMMANDS {
        out.push_str(&format!(
            "    '{}:{}'\n",
            command.name,
            command.summary.replace('\'', "'\\''")
        ));
    }
    out.push_str("  )\n");
    out.push_str("  _describe 'command' commands\n");
    out.push_str("  local -a options\n");
    out.push_str("  options=(\n");
    for option in all_options() {
        out.push_str(&format!("    '{option}:command option'\n"));
    }
    out.push_str("  )\n");
    out.push_str("  _describe 'option' options\n");
    out.push_str("}\n");
    out.push_str("compdef _quantrule quantrule\n");
    out
}

fn fish() -> String {
    let mut out = String::new();
    out.push_str("# fish completion for quantrule; generated from the command table.\n");
    out.push_str(&format!("# commands: {}\n", command_list()));
    out.push_str(&format!("# options: {}\n", all_options().join(" ")));
    let mut top: Vec<&str> = generated::COMMANDS
        .iter()
        .map(|command| command.name.split(' ').next().unwrap_or(command.name))
        .collect();
    top.sort_unstable();
    top.dedup();
    out.push_str(&format!(
        "complete -c quantrule -f -n \"__fish_use_subcommand\" -a \"{}\"\n",
        top.join(" ")
    ));
    for (prefix, tokens) in prefixes(1) {
        out.push_str(&format!(
            "complete -c quantrule -f -n \"__fish_seen_subcommand_from {prefix}\" -a \"{}\"\n",
            tokens.join(" ")
        ));
    }
    for (prefix, tokens) in prefixes(2) {
        out.push_str(&format!(
            "complete -c quantrule -f -n \"__fish_seen_subcommand_from {prefix}\" -a \"{}\"\n",
            tokens.join(" ")
        ));
    }
    for (name, kind) in all_option_kinds() {
        let requires = if kind == "value" { " -r" } else { "" };
        out.push_str(&format!(
            "complete -c quantrule -l {name}{requires} -d 'Command option'\n"
        ));
    }
    out
}

fn powershell() -> String {
    let mut out = String::new();
    out.push_str("# PowerShell completion for quantrule; generated from the command table.\n");
    out.push_str(&format!("# commands: {}\n", command_list()));
    out.push_str("Register-ArgumentCompleter -Native -CommandName quantrule -ScriptBlock {\n");
    out.push_str("  param($wordToComplete, $commandAst, $cursorPosition)\n");
    out.push_str("  $values = @(\n");
    for command in generated::COMMANDS {
        out.push_str(&format!("    '{}'\n", command.name.replace('\'', "''")));
    }
    for option in all_options() {
        out.push_str(&format!("    '{option}'\n"));
    }
    out.push_str("  )\n");
    out.push_str("  $values | Where-Object { $_ -like \"$wordToComplete*\" } | ForEach-Object {\n");
    out.push_str(
        "    [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)\n",
    );
    out.push_str("  }\n");
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::script;

    #[test]
    fn every_shell_script_covers_every_command() {
        for shell in ["bash", "zsh", "fish", "powershell"] {
            let text = script(shell).expect("a script");
            for command in super::generated::COMMANDS {
                assert!(
                    text.contains(command.name),
                    "{shell} completion misses {}",
                    command.name
                );
            }
        }
    }

    #[test]
    fn every_shell_script_lists_command_options_and_global_flags() {
        for shell in ["bash", "zsh", "fish", "powershell"] {
            let text = script(shell).expect("a script");
            for option in ["limit", "status", "note"] {
                let present =
                    text.contains(&format!("--{option}")) || text.contains(&format!("-l {option}"));
                assert!(present, "{shell} completion misses {option}");
            }
            for flag in ["--json", "--profile", "--token", "--color", "--plain"] {
                assert!(text.contains(flag), "{shell} completion misses {flag}");
            }
        }
    }

    #[test]
    fn the_nested_leaves_are_completed_at_their_depth() {
        assert_eq!(
            super::next_tokens(&["stage", "run"]),
            vec!["model", "portfolio", "strategy"]
        );
        assert_eq!(super::next_tokens(&["simulation", "check"]), vec!["show"]);
        assert!(super::next_tokens(&["run", "status"]).is_empty());
        let text = script("bash").expect("a script");
        assert!(text.contains("\"stage run\")"), "{text}");
        assert!(text.contains("\"simulation check\")"), "{text}");
    }

    #[test]
    fn no_completion_advertises_help() {
        for shell in ["bash", "zsh", "fish", "powershell"] {
            let text = script(shell).expect("a script");
            assert!(
                !text.contains("--help"),
                "{shell} completion advertises an option the parser rejects"
            );
        }
    }

    #[test]
    fn an_unknown_shell_is_refused() {
        assert!(script("tcsh").is_err());
    }
}
