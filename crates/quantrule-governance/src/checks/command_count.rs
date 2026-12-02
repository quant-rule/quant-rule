//! Check that every human-maintained command count matches the contract.
//!
//! The generated tables are checked by the contract checker; this checker
//! catches prose counts such as "62 command rows" and "74 implemented
//! commands" that drift silently.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

/// Check generated tables, prose counts, and the GUI badge.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let contract_path = root.join("contracts/client-surface.json");
    let Ok(contract_text) = fs::read_to_string(&contract_path) else {
        return vec![Diagnostic::path(
            "command-count",
            &contract_path,
            root,
            "the client contract is missing",
        )];
    };
    let expected = match serde_json::from_str::<Value>(&contract_text)
        .ok()
        .and_then(|value| {
            value
                .get("commands")
                .and_then(Value::as_array)
                .map(Vec::len)
        }) {
        Some(count) => count,
        None => {
            return vec![Diagnostic::path(
                "command-count",
                &contract_path,
                root,
                "the contract has no commands array",
            )];
        }
    };
    let mut diagnostics = Vec::new();
    for path in [
        "README.md",
        "docs/architecture/command-surface.md",
        "docs/manual/09-command-reference.md",
    ] {
        let full = root.join(path);
        let Ok(text) = fs::read_to_string(&full) else {
            diagnostics.push(Diagnostic::path(
                "command-count",
                &full,
                root,
                "the command table file is missing",
            ));
            continue;
        };
        let count = generated_rows(&text);
        if count != expected {
            diagnostics.push(Diagnostic::path(
                "command-count",
                &full,
                root,
                format!("generated command table has {count} rows, contract has {expected}"),
            ));
        }
    }
    prose_count(
        root,
        "docs/architecture/README.md",
        " implemented commands",
        expected,
        &mut diagnostics,
    );
    prose_count(
        root,
        "docs/manual/README.md",
        " command rows",
        expected,
        &mut diagnostics,
    );
    prose_count(
        root,
        "docs/manual/10-gui-reference.md",
        " commands` badge",
        expected,
        &mut diagnostics,
    );
    diagnostics
}

fn generated_rows(text: &str) -> usize {
    let Some(start) = text.find("<!-- BEGIN GENERATED COMMAND TABLE -->") else {
        return 0;
    };
    let Some(end) = text[start..].find("<!-- END GENERATED COMMAND TABLE -->") else {
        return 0;
    };
    text[start..start + end]
        .lines()
        .filter(|line| line.starts_with("| `"))
        .count()
}

fn prose_count(
    root: &Path,
    path: &str,
    suffix: &str,
    expected: usize,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let full = root.join(path);
    let Ok(text) = fs::read_to_string(&full) else {
        diagnostics.push(Diagnostic::path(
            "command-count",
            &full,
            root,
            "the prose count file is missing",
        ));
        return;
    };
    let Some(position) = text.find(suffix) else {
        diagnostics.push(Diagnostic::path(
            "command-count",
            &full,
            root,
            format!("no command count followed by '{suffix}'"),
        ));
        return;
    };
    let before = &text[..position];
    let Some(number) = before
        .split_whitespace()
        .last()
        .and_then(|word| word.trim_matches('`').parse::<usize>().ok())
    else {
        diagnostics.push(Diagnostic::path(
            "command-count",
            &full,
            root,
            format!("no number before '{suffix}'"),
        ));
        return;
    };
    if number != expected {
        diagnostics.push(Diagnostic::path(
            "command-count",
            &full,
            root,
            format!("prose says {number}{suffix}, contract has {expected}"),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_generated_table_is_counted() {
        let text = "<!-- BEGIN GENERATED COMMAND TABLE -->\n| `a` | x |\n| `b` | y |\n<!-- END GENERATED COMMAND TABLE -->";
        assert_eq!(generated_rows(text), 2);
    }

    #[test]
    fn a_missing_table_counts_zero() {
        assert_eq!(generated_rows("no table"), 0);
    }
}
