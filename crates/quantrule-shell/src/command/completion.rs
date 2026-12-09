//! Shell completion generated from the command table.
//!
//! The script is derived from `generated::COMMANDS`; there is no second command
//! list. Each shell receives the same command names, leaves, and option names.

use std::collections::BTreeMap;
use std::io::Write;

use crate::command::generated;
use crate::error::RunError;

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

/// The first token and the remaining words of every command.
fn families() -> BTreeMap<&'static str, Vec<&'static str>> {
    let mut families: BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();
    for command in generated::COMMANDS {
        let mut parts = command.name.split(' ');
        let family = parts.next().unwrap_or(command.name);
        let leaf = parts.next();
        families.entry(family).or_default();
        if let Some(leaf) = leaf {
            families.entry(family).or_default().push(leaf);
        }
    }
    for leaves in families.values_mut() {
        leaves.sort_unstable();
        leaves.dedup();
    }
    families
}

fn command_list() -> String {
    generated::COMMANDS
        .iter()
        .map(|command| command.name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Every option name, sorted and without duplicates, with a `--` prefix.
fn all_options() -> Vec<String> {
    let mut names: Vec<&str> = generated::COMMANDS
        .iter()
        .flat_map(|command| command.options.iter().map(|option| option.name))
        .collect();
    names.sort_unstable();
    names.dedup();
    names.into_iter().map(|name| format!("--{name}")).collect()
}

/// Every option name and its kind, sorted by name.
fn all_option_kinds() -> Vec<(&'static str, &'static str)> {
    let mut options: BTreeMap<&'static str, &'static str> = BTreeMap::new();
    for command in generated::COMMANDS {
        for option in command.options {
            options.entry(option.name).or_insert(option.kind);
        }
    }
    options.into_iter().collect()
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
    out.push_str(&format!(
        "    COMPREPLY=( $(compgen -W \"{} --json --profile --token\" -- \"$cur\") )\n",
        top.join(" ")
    ));
    out.push_str("    return 0\n  fi\n");
    out.push_str("  family=\"${COMP_WORDS[1]}\"\n");
    out.push_str("  case \"$family\" in\n");
    let options = family_options();
    for (family, leaves) in families() {
        let mut words: Vec<String> = leaves.iter().map(|leaf| (*leaf).to_owned()).collect();
        words.extend(options.get(family).cloned().unwrap_or_default());
        words.extend(
            ["--json", "--profile", "--token"]
                .into_iter()
                .map(str::to_owned),
        );
        out.push_str(&format!(
            "    {family}) COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") );;\n",
            words.join(" ")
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
    for (family, leaves) in families() {
        if !leaves.is_empty() {
            out.push_str(&format!(
                "complete -c quantrule -f -n \"__fish_seen_subcommand_from {family}\" -a \"{}\"\n",
                leaves.join(" ")
            ));
        }
    }
    out.push_str("complete -c quantrule -l json -d 'Print gateway JSON'\n");
    out.push_str("complete -c quantrule -l profile -r -d 'Profile id'\n");
    out.push_str("complete -c quantrule -l token -r -d 'Bearer token'\n");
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
    out.push_str("    '--json', '--profile', '--token'\n");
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
    fn every_shell_script_lists_command_options() {
        for shell in ["bash", "zsh", "fish", "powershell"] {
            let text = script(shell).expect("a script");
            for option in ["limit", "status", "note"] {
                let present =
                    text.contains(&format!("--{option}")) || text.contains(&format!("-l {option}"));
                assert!(present, "{shell} completion misses {option}");
            }
        }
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
