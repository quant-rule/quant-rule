//! Check living documentation against implemented literals and contracts.
//!
//! These are the drift-prone literals that already have an implementation
//! source: the packs create wording, the model roster routes, the simulation
//! registry identity, and the multi-host firewall and backup runbook.

use std::fs;
use std::path::Path;

use crate::report::Diagnostic;

const SIMULATION_CRITERIA: &str = "crates/quantrule-simulation-service/src/criteria.rs";
const SIMULATION_DOCS: [&str; 3] = [
    "docs/architecture/http-api.md",
    "docs/workflows/simulation-research.md",
    "docs/architecture/identity-and-naming.md",
];
const STALE_REGISTRY: &str = "2026-12-17.2";

/// Check the living documentation files for stale surface literals.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for path in [
        "docs/architecture/client.md",
        "docs/manual/10-gui-reference.md",
    ] {
        match read(root, path, &mut diagnostics) {
            Some(text) if text.contains("v2 create gap") => {
                diagnostics.push(finding(
                    root,
                    path,
                    "names a v2 create gap; pack create is implemented",
                ));
            }
            _ => {}
        }
    }

    if let Some(text) = read(root, "docs/architecture/http-api.md", &mut diagnostics) {
        for route in ["`/models`", "`/models/selection/{config_id}`"] {
            if !text.contains(route) {
                diagnostics.push(finding(
                    root,
                    "docs/architecture/http-api.md",
                    &format!("the HTTP API reference does not name {route}"),
                ));
            }
        }
    }

    match fs::read_to_string(root.join(SIMULATION_CRITERIA)) {
        Ok(source) => match entry_registry_version(&source) {
            Some(version) => {
                for path in SIMULATION_DOCS {
                    if let Some(text) = read(root, path, &mut diagnostics) {
                        if !text.contains(&version) {
                            diagnostics.push(finding(
                                root,
                                path,
                                &format!("does not name the simulation registry version {version}"),
                            ));
                        }
                        if text.contains(STALE_REGISTRY) {
                            diagnostics.push(finding(
                                root,
                                path,
                                &format!(
                                    "names the stale simulation registry version {STALE_REGISTRY}"
                                ),
                            ));
                        }
                    }
                }
            }
            None => diagnostics.push(finding(
                root,
                SIMULATION_CRITERIA,
                "cannot read ENTRY_REGISTRY_VERSION",
            )),
        },
        Err(_) => diagnostics.push(finding(
            root,
            SIMULATION_CRITERIA,
            "the simulation criteria source is missing",
        )),
    }

    let readme = "deploy/multi-host/README.md";
    if let Some(text) = read(root, readme, &mut diagnostics) {
        if text.contains("5672") {
            diagnostics.push(finding(
                root,
                readme,
                "firewall references plaintext AMQP port 5672; the broker publishes 5671 only",
            ));
        }
        if !text.contains("5671") {
            diagnostics.push(finding(
                root,
                readme,
                "the firewall table does not name the TLS queue port 5671",
            ));
        }
        let heading = "## 11. Backup and restore";
        match section(&text, heading) {
            Some(backup) => {
                for required in [
                    "tools/backup.sh",
                    "tools/restore.sh",
                    "four-database",
                    "tools/queue-definitions.sh",
                    "tools/queue-rebuild.sh",
                ] {
                    if !backup.contains(required) {
                        diagnostics.push(finding(
                            root,
                            readme,
                            &format!("the backup runbook does not name {required}"),
                        ));
                    }
                }
                for stale in [
                    "dump one database",
                    "rabbitmqctl export_definitions",
                    "import_definitions",
                ] {
                    if backup.contains(stale) {
                        diagnostics.push(finding(
                            root,
                            readme,
                            &format!("the backup runbook still contains {stale:?}"),
                        ));
                    }
                }
            }
            None => diagnostics.push(finding(
                root,
                readme,
                "the backup and restore section is missing",
            )),
        }
    }

    diagnostics
}

fn read(root: &Path, path: &str, diagnostics: &mut Vec<Diagnostic>) -> Option<String> {
    match fs::read_to_string(root.join(path)) {
        Ok(text) => Some(text),
        Err(_) => {
            diagnostics.push(finding(root, path, "the living document is missing"));
            None
        }
    }
}

fn finding(root: &Path, path: &str, message: &str) -> Diagnostic {
    Diagnostic::path("living-docs", &root.join(path), root, message)
}

fn entry_registry_version(source: &str) -> Option<String> {
    source.lines().find_map(|line| {
        (line.contains("ENTRY_REGISTRY_VERSION") && line.contains("&str"))
            .then(|| line.split('"').nth(1).map(str::to_owned))
            .flatten()
    })
}

fn section<'a>(text: &'a str, heading: &str) -> Option<&'a str> {
    let start = text.find(heading)?;
    let rest = &text[start + heading.len()..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    Some(&rest[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(label: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "qr-governance-living-docs-{label}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write_docs(root: &Path, stale: bool) {
        for directory in [
            "docs/architecture",
            "docs/manual",
            "docs/workflows",
            "crates/quantrule-simulation-service/src",
            "deploy/multi-host",
        ] {
            fs::create_dir_all(root.join(directory)).expect("tree");
        }
        fs::write(
            root.join("docs/architecture/client.md"),
            if stale {
                "Packs and the v2 create gap\n"
            } else {
                "Packs and Signals tabs\n"
            },
        )
        .expect("client doc");
        fs::write(
            root.join("docs/manual/10-gui-reference.md"),
            if stale {
                "a v2 create gap is stated\n"
            } else {
                "packs and signals\n"
            },
        )
        .expect("manual doc");
        fs::write(
            root.join("crates/quantrule-simulation-service/src/criteria.rs"),
            "pub const ENTRY_REGISTRY_VERSION: &str = \"2026-12-20.1\";\n",
        )
        .expect("criteria source");
        fs::write(
            root.join("docs/architecture/identity-and-naming.md"),
            "`2026-12-20.1`\n",
        )
        .expect("identity doc");
        fs::write(
            root.join("docs/architecture/http-api.md"),
            if stale {
                "2026-12-20.1\n2026-12-17.2\n"
            } else {
                "| GET | `/models`, `/models/selection/{config_id}` | profile | roster |\n2026-12-20.1\n"
            },
        )
        .expect("http api doc");
        fs::write(
            root.join("docs/workflows/simulation-research.md"),
            if stale {
                "registry is `2026-12-17.2`\n"
            } else {
                "registry is `2026-12-20.1`\n"
            },
        )
        .expect("simulation workflow");
        fs::write(
            root.join("deploy/multi-host/README.md"),
            if stale {
                "port `5672`\n## 11. Backup and restore\n\ndump one database\nrabbitmqctl export_definitions\n"
            } else {
                "port `5671`\n## 11. Backup and restore\n\n`tools/backup.sh`, `tools/restore.sh`, four-database set, `tools/queue-definitions.sh`, `tools/queue-rebuild.sh`\n"
            },
        )
        .expect("multi-host readme");
    }

    #[test]
    fn current_living_docs_pass() {
        let root = temp_root("clean");
        write_docs(&root, false);
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn stale_living_docs_are_reported() {
        let root = temp_root("stale");
        write_docs(&root, true);
        let diagnostics = check(&root);
        for needle in [
            "v2 create gap",
            "does not name `/models`",
            "stale simulation registry version",
            "5672",
            "does not name tools/backup.sh",
            "still contains \"dump one database\"",
            "still contains \"rabbitmqctl export_definitions\"",
        ] {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.message.contains(needle)),
                "missing {needle:?}: {diagnostics:?}"
            );
        }
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
