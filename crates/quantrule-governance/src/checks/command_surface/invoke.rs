//! Find documented command invocations.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::collect;
use super::lines::fenced_blocks;

pub(super) fn invocations(
    root: &Path,
    commands: &BTreeSet<String>,
) -> BTreeMap<String, Vec<PathBuf>> {
    let mut found: BTreeMap<String, Vec<PathBuf>> = commands
        .iter()
        .map(|name| (name.clone(), Vec::new()))
        .collect();
    let directory = root.join("docs/tutorials");
    if !directory.is_dir() {
        return found;
    }
    let mut files = Vec::new();
    collect(&directory, "md", &mut files);
    files.sort();
    for path in files {
        let Ok(blocks) = fenced_blocks(root, &path) else {
            continue;
        };
        for block in blocks {
            for command in commands {
                if contains_invocation(&block, command) {
                    found.entry(command.clone()).or_default().push(path.clone());
                }
            }
        }
    }
    found
}

pub(super) fn contains_invocation(block: &str, command: &str) -> bool {
    let expected: Vec<&str> = command.split_whitespace().collect();
    block.lines().filter_map(command_tail).any(|tail| {
        let stripped = strip_leading_globals(&tail);
        let words: Vec<&str> = stripped.split_whitespace().collect();
        words.starts_with(&expected)
    })
}

pub(super) fn invocations_text(block: &str) -> Vec<String> {
    block
        .lines()
        .filter_map(command_tail)
        .map(|tail| strip_leading_globals(&tail))
        .filter(|tail| !tail.is_empty())
        .collect()
}

pub(super) fn strip_leading_globals(tail: &str) -> String {
    let words: Vec<&str> = tail.split_whitespace().collect();
    let mut cursor = 0;
    while cursor < words.len() {
        let word = words[cursor];
        if matches!(word, "--profile" | "--token") {
            cursor += 2;
        } else if word.starts_with("--profile=")
            || word.starts_with("--token=")
            || matches!(word, "--json" | "--color" | "--plain")
        {
            cursor += 1;
        } else {
            break;
        }
    }
    words[cursor.min(words.len())..].join(" ")
}

/// The command tail after a standalone `quantrule` (or `quantrule.exe`) token.
pub(super) fn command_tail(line: &str) -> Option<String> {
    let needle = "quantrule";
    let mut search = 0;
    while let Some(index) = line[search..].find(needle) {
        let absolute = search + index;
        let before = line[..absolute].chars().next_back();
        let boundary =
            before.is_none_or(|ch| ch.is_whitespace() || matches!(ch, '/' | '\\' | '$' | '>'));
        if !boundary {
            search = absolute + needle.len();
            continue;
        }
        let mut end = absolute + needle.len();
        if line[end..].starts_with(".exe") {
            end += 4;
        }
        let rest = &line[end..];
        let Some(trimmed) = strip_whitespace(rest) else {
            search = end;
            continue;
        };
        if trimmed.len() == rest.len() {
            search = end;
            continue;
        }
        let value = trimmed.trim_end();
        if !value.is_empty() {
            return Some(value.to_owned());
        }
        search = end;
    }
    None
}

fn strip_whitespace(text: &str) -> Option<&str> {
    let trimmed = text.trim_start();
    (trimmed.len() != text.len()).then_some(trimmed)
}
