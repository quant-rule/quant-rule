//! Check the workflow index, document status, and required sections.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

const ALLOWED: [&str; 6] = [
    "Current",
    "Target",
    "Historical",
    "Deprecated",
    "Proposed",
    "Superseded",
];
const HISTORY_WORDS: [&str; 7] = [
    "historical",
    "retired",
    "superseded",
    "no longer",
    "not current",
    "history",
    "context",
];

/// Check every workflow document and the workflow index.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let workflows = root.join("docs/workflows");
    let index = workflows.join("README.md");
    let mut diagnostics = Vec::new();
    if !workflows.is_dir() {
        return vec![Diagnostic::path(
            "workflows",
            &workflows,
            root,
            "docs/workflows is missing",
        )];
    }
    if !index.is_file() {
        diagnostics.push(Diagnostic::path(
            "workflows",
            &index,
            root,
            "docs/workflows/README.md is missing",
        ));
    }
    if !root.join("docs/README.md").is_file() {
        diagnostics.push(Diagnostic::path(
            "workflows",
            &root.join("docs/README.md"),
            root,
            "docs/README.md is missing",
        ));
    }
    let index_text = fs::read_to_string(&index).unwrap_or_default();
    let mut files: Vec<PathBuf> = fs::read_dir(&workflows)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().is_some_and(|extension| extension == "md")
                && path.file_name().is_some_and(|name| name != "README.md")
        })
        .collect();
    files.sort();
    if files.is_empty() {
        diagnostics.push(Diagnostic::path(
            "workflows",
            &workflows,
            root,
            "no workflow documents found",
        ));
    }
    let mut statuses = BTreeMap::new();
    for path in &files {
        let text = fs::read_to_string(path).unwrap_or_default();
        let status = status_line(&text);
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_owned();
        if status.is_none() {
            diagnostics.push(Diagnostic::path(
                "workflows",
                path,
                root,
                "missing '- Status:' line",
            ));
        } else if !ALLOWED
            .iter()
            .any(|allowed| status.as_deref().is_some_and(|s| s.starts_with(allowed)))
        {
            diagnostics.push(Diagnostic::path(
                "workflows",
                path,
                root,
                "status must start with one of the allowed values",
            ));
        }
        if !has_heading(&text, "Purpose") {
            diagnostics.push(Diagnostic::path(
                "workflows",
                path,
                root,
                "missing a Purpose heading",
            ));
        }
        if !has_heading(&text, "Related documents") {
            diagnostics.push(Diagnostic::path(
                "workflows",
                path,
                root,
                "missing a Related documents heading",
            ));
        }
        if !index_text.contains(&name) {
            diagnostics.push(Diagnostic::path(
                "workflows",
                path,
                root,
                "not listed in docs/workflows/README.md",
            ));
        }
        statuses.insert(name, status);
    }
    for path in &files {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_owned();
        let Some(Some(status)) = statuses.get(&name) else {
            continue;
        };
        if !status.starts_with("Current") {
            continue;
        }
        let text = fs::read_to_string(path).unwrap_or_default();
        for (index, line) in text.lines().enumerate() {
            if HISTORY_WORDS
                .iter()
                .any(|word| line.to_lowercase().contains(word))
            {
                continue;
            }
            for target in link_targets(line) {
                if !target.ends_with(".md") {
                    continue;
                }
                let target_name = Path::new(target)
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("");
                if let Some(Some(target_status)) = statuses.get(target_name)
                    && (target_status.starts_with("Historical")
                        || target_status.starts_with("Deprecated")
                        || target_status.starts_with("Superseded"))
                {
                    diagnostics.push(Diagnostic::line(
                        "workflows",
                        path,
                        root,
                        index + 1,
                        format!("current workflow links historical workflow {target_name}"),
                    ));
                }
            }
        }
    }
    check_gate_docs(root, &mut diagnostics);
    let templates = workflows.join("templates");
    if let Ok(entries) = fs::read_dir(&templates) {
        let mut paths: Vec<_> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_file())
            .collect();
        paths.sort();
        let registry = simulation_registry_version(root);
        for path in paths {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
                .to_owned();
            if !index_text.contains(&name) {
                diagnostics.push(Diagnostic::path(
                    "workflows",
                    &path,
                    root,
                    format!("template {name} is not listed in docs/workflows/README.md"),
                ));
            }
            if path.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap_or_default();
            if !text.trim_start().starts_with("# ") {
                diagnostics.push(Diagnostic::path(
                    "workflows",
                    &path,
                    root,
                    "must start with a level-1 heading",
                ));
            }
            if name == "simulation-run.md" {
                match &registry {
                    Some(version) => match template_registry(&text) {
                        Some(value) if value == version.as_str() => {}
                        Some(value) => diagnostics.push(Diagnostic::path(
                            "workflows",
                            &path,
                            root,
                            format!(
                                "simulation template registry is {value}, service requires {version}"
                            ),
                        )),
                        None => diagnostics.push(Diagnostic::path(
                            "workflows",
                            &path,
                            root,
                            "simulation template is missing a '- Registry:' line",
                        )),
                    },
                    None => diagnostics.push(Diagnostic::path(
                        "workflows",
                        &root.join("crates/quantrule-simulation-service/src/criteria.rs"),
                        root,
                        "cannot read ENTRY_REGISTRY_VERSION for the simulation template check",
                    )),
                }
            }
        }
    }
    diagnostics
}

fn check_gate_docs(root: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let script_path = root.join("tools/gate.sh");
    let script = match fs::read_to_string(&script_path) {
        Ok(script) => script,
        Err(_) => {
            diagnostics.push(Diagnostic::path(
                "workflows",
                &script_path,
                root,
                "tools/gate.sh is missing",
            ));
            return;
        }
    };
    let Some(start) = script.find("web_checks() {") else {
        diagnostics.push(Diagnostic::path(
            "workflows",
            &script_path,
            root,
            "tools/gate.sh has no web_checks() block",
        ));
        return;
    };
    let Some(end) = script[start..].find("\n}") else {
        diagnostics.push(Diagnostic::path(
            "workflows",
            &script_path,
            root,
            "tools/gate.sh web_checks() block is unterminated",
        ));
        return;
    };
    let body = &script[start..start + end];
    let commands: Vec<&str> = body
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("bun "))
        .collect();
    let path = root.join("docs/workflows/change-scope.md");
    let Ok(doc) = fs::read_to_string(&path) else {
        diagnostics.push(Diagnostic::path(
            "workflows",
            &path,
            root,
            "docs/workflows/change-scope.md is missing",
        ));
        return;
    };
    for command in commands {
        if !doc.contains(command) {
            diagnostics.push(Diagnostic::path(
                "workflows",
                &path,
                root,
                format!("change-scope.md does not name gate command {command:?}"),
            ));
        }
    }
    if doc.contains("not part of `tools/gate.sh`") {
        diagnostics.push(Diagnostic::path(
            "workflows",
            &path,
            root,
            "change-scope.md says browser checks are not part of tools/gate.sh while the script runs them",
        ));
    }
}

fn simulation_registry_version(root: &Path) -> Option<String> {
    let source =
        fs::read_to_string(root.join("crates/quantrule-simulation-service/src/criteria.rs"))
            .ok()?;
    source.lines().find_map(|line| {
        (line.contains("ENTRY_REGISTRY_VERSION") && line.contains("&str"))
            .then(|| line.split('"').nth(1).map(str::to_owned))
            .flatten()
    })
}

fn template_registry(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        line.strip_prefix("- Registry:")
            .map(|value| value.trim().trim_matches('`').to_owned())
    })
}

fn status_line(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        line.strip_prefix("- Status:")
            .map(|value| value.trim().to_owned())
    })
}

fn has_heading(text: &str, needle: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with('#')
            && trimmed
                .trim_start_matches('#')
                .trim_start()
                .to_lowercase()
                .contains(&needle.to_lowercase())
    })
}

fn link_targets(line: &str) -> Vec<&str> {
    let mut targets = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("](") {
        let after = &rest[start + 2..];
        let Some(end) = after.find(')') else {
            break;
        };
        let target = after[..end].split_whitespace().next().unwrap_or("").trim();
        if !target.is_empty() {
            targets.push(target);
        }
        rest = &after[end + 1..];
    }
    targets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_workflow_without_status_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-workflows-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/workflows/templates")).expect("tree");
        fs::write(root.join("docs/README.md"), "# Docs\n").expect("fixture");
        fs::write(root.join("docs/workflows/README.md"), "| a.md |\n").expect("fixture");
        fs::write(
            root.join("docs/workflows/a.md"),
            "# A\n\n## Purpose\n\n## Related documents\n",
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|d| d.message.contains("Status")));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_or_malformed_gate_script_is_reported() {
        let root = template_root("missing-gate");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("tools/gate.sh is missing")),
            "{diagnostics:?}"
        );
        fs::create_dir_all(root.join("tools")).expect("tools");
        fs::write(root.join("tools/gate.sh"), "#!/usr/bin/env bash\n").expect("gate script");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic
                    .message
                    .contains("tools/gate.sh has no web_checks() block")
            }),
            "{diagnostics:?}"
        );
        fs::write(root.join("tools/gate.sh"), "web_checks() {\n  bun test\n").expect("gate script");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic
                    .message
                    .contains("tools/gate.sh web_checks() block is unterminated")
            }),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    fn template_root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("qr-workflows-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/workflows/templates")).expect("tree");
        fs::create_dir_all(root.join("crates/quantrule-simulation-service/src")).expect("tree");
        fs::write(root.join("docs/README.md"), "# Docs\n").expect("fixture");
        fs::write(
            root.join("docs/workflows/README.md"),
            "| templates/workflow-template.md |\n| templates/simulation-run.md |\n",
        )
        .expect("fixture");
        fs::write(
            root.join("docs/workflows/a.md"),
            "# A\n\n- Status: Current\n\n## Purpose\n\n## Related documents\n",
        )
        .expect("fixture");
        fs::write(
            root.join("crates/quantrule-simulation-service/src/criteria.rs"),
            "pub const ENTRY_REGISTRY_VERSION: &str = \"2026-12-20.1\";\n",
        )
        .expect("criteria");
        root
    }

    #[test]
    fn gate_commands_must_be_documented_in_change_scope() {
        let root = template_root("gate-docs");
        fs::create_dir_all(root.join("tools")).expect("tools");
        fs::write(
            root.join("tools/gate.sh"),
            "web_checks() {\n  (\n    cd apps/web\n    bun install --frozen-lockfile\n    bun test\n  )\n}\n",
        )
        .expect("gate script");
        fs::write(
            root.join("docs/workflows/change-scope.md"),
            "the browser suite is not part of `tools/gate.sh`\n",
        )
        .expect("gate doc");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("does not name gate command")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("not part of tools/gate.sh")),
            "{diagnostics:?}"
        );
        fs::write(
            root.join("docs/workflows/change-scope.md"),
            "runs `bun install --frozen-lockfile` and `bun test`\n",
        )
        .expect("updated gate doc");
        let diagnostics = check(&root);
        assert!(
            !diagnostics
                .iter()
                .any(|d| d.message.contains("change-scope.md")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_unindexed_template_is_reported() {
        let root = template_root("unindexed");
        for name in ["workflow-template.md", "extra.md"] {
            fs::write(
                root.join("docs/workflows/templates").join(name),
                "# Template\n",
            )
            .expect("template");
        }
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic
                    .message
                    .contains("template extra.md is not listed")
            }),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_stale_simulation_template_registry_is_reported() {
        let root = template_root("registry");
        for name in ["workflow-template.md", "simulation-run.md"] {
            fs::write(
                root.join("docs/workflows/templates").join(name),
                "# Template\n\n- Registry: `2026-12-17.2`\n",
            )
            .expect("template");
        }
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic
                    .message
                    .contains("simulation template registry is 2026-12-17.2")
                    && diagnostic.message.contains("2026-12-20.1")
            }),
            "{diagnostics:?}"
        );
        fs::write(
            root.join("docs/workflows/templates/simulation-run.md"),
            "# Template\n\n- Registry: `2026-12-20.1`\n",
        )
        .expect("updated template");
        let diagnostics = check(&root);
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("simulation template registry")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
