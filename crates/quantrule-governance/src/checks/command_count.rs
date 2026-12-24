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
    prose_count(
        root,
        "apps/web/README.md",
        "-command contract",
        expected,
        &mut diagnostics,
    );
    root_prose_counts(root, expected, &mut diagnostics);
    diagnostics
}

fn root_prose_counts(root: &Path, expected: usize, diagnostics: &mut Vec<Diagnostic>) {
    for path in ["README.md", "AGENTS.md"] {
        let full = root.join(path);
        let Ok(text) = fs::read_to_string(&full) else {
            diagnostics.push(Diagnostic::path(
                "command-count",
                &full,
                root,
                "the root prose file is missing",
            ));
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            for number in hyphenated_counts(line) {
                if number != expected {
                    diagnostics.push(Diagnostic::line(
                        "command-count",
                        &full,
                        root,
                        index + 1,
                        format!("prose says {number}-command, contract has {expected}"),
                    ));
                }
            }
        }
    }
}

fn hyphenated_counts(line: &str) -> Vec<usize> {
    let mut counts = Vec::new();
    let mut offset = 0;
    while let Some(relative) = line[offset..].find("-command") {
        let end = offset + relative;
        let bytes = line.as_bytes();
        let start = (0..end)
            .rev()
            .find(|index| !bytes[*index].is_ascii_digit())
            .map_or(0, |index| index + 1);
        if start < end {
            let digits = &line[start..end];
            if digits.bytes().all(|byte| byte.is_ascii_digit())
                && let Ok(number) = digits.parse::<usize>()
            {
                counts.push(number);
            }
        }
        offset = end + "-command".len();
    }
    counts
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

    #[test]
    fn a_hyphenated_prose_count_is_checked() {
        let root = std::env::temp_dir().join(format!(
            "qr-governance-command-count-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("apps/web")).expect("tree");
        fs::write(
            root.join("apps/web/README.md"),
            "The 98-command contract and the command palette\n",
        )
        .expect("fixture");
        let mut diagnostics = Vec::new();
        prose_count(
            &root,
            "apps/web/README.md",
            "-command contract",
            106,
            &mut diagnostics,
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("98-command contract")),
            "{diagnostics:?}"
        );
        fs::write(
            root.join("apps/web/README.md"),
            "The 106-command contract and the command palette\n",
        )
        .expect("fixture");
        let mut diagnostics = Vec::new();
        prose_count(
            &root,
            "apps/web/README.md",
            "-command contract",
            106,
            &mut diagnostics,
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_stale_root_prose_count_fails_the_checker() {
        let root = std::env::temp_dir().join(format!(
            "qr-governance-command-count-root-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        for path in ["apps/web", "docs/architecture", "docs/manual", "contracts"] {
            fs::create_dir_all(root.join(path)).expect("tree");
        }
        fs::write(
            root.join("contracts/client-surface.json"),
            r#"{"commands":[{}, {}, {}]}"#,
        )
        .expect("contract");
        let table = "<!-- BEGIN GENERATED COMMAND TABLE -->\n| `a` | x |\n| `b` | y |\n| `c` | z |\n<!-- END GENERATED COMMAND TABLE -->\n";
        fs::write(
            root.join("README.md"),
            format!("The 2-command client surface.\n{table}"),
        )
        .expect("readme");
        fs::write(root.join("AGENTS.md"), "The 3-command gateway surface.\n").expect("agents");
        fs::write(root.join("docs/architecture/command-surface.md"), table).expect("surface");
        fs::write(root.join("docs/manual/09-command-reference.md"), table).expect("manual table");
        fs::write(
            root.join("docs/architecture/README.md"),
            "3 implemented commands\n",
        )
        .expect("architecture");
        fs::write(root.join("docs/manual/README.md"), "3 command rows\n").expect("manual");
        fs::write(
            root.join("docs/manual/10-gui-reference.md"),
            "`3 commands` badge\n",
        )
        .expect("gui");
        fs::write(root.join("apps/web/README.md"), "The 3-command contract\n").expect("web");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("prose says 2-command")),
            "{diagnostics:?}"
        );
        fs::write(
            root.join("README.md"),
            format!("The 3-command client surface.\n{table}"),
        )
        .expect("readme fixed");
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
