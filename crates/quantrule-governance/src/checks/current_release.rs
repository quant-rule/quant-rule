//! Check that living documents name the current release.
//!
//! Historical records are append-only and are not scanned. A current marker
//! such as `current in v1.8.0`, `Current for v1.6.3`, `product 1.8.0`, or a
//! `make up` example must equal the workspace version.

use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

/// Check the living release markers against `Cargo.toml`.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let Some(expected) = cargo_version(root) else {
        return vec![Diagnostic::path(
            "current-release",
            &root.join("Cargo.toml"),
            root,
            "cannot read the workspace version",
        )];
    };
    let mut diagnostics = Vec::new();
    for path in living_documents(root) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for (marker, suffix) in [
            ("current in v", ""),
            ("Current in v", ""),
            ("Current for v", ""),
            ("current release is v", ""),
            ("product ", ","),
            ("current tag `v", "`"),
            ("current release tag is **v", "**"),
            ("release is **v", "**"),
            ("Unsupported in v", ""),
            ("unsupported in v", ""),
            ("QuantRule v", " ready"),
        ] {
            check_marker(
                &text,
                marker,
                suffix,
                &expected,
                &path,
                root,
                &mut diagnostics,
            );
        }
    }
    diagnostics
}

fn living_documents(root: &Path) -> Vec<PathBuf> {
    const LIVING: [&str; 7] = [
        "AGENTS.md",
        "README.md",
        "docs/config",
        "docs/architecture",
        "docs/manual",
        "docs/tutorials",
        "docs/workflows",
    ];
    let mut paths = Vec::new();
    for entry in LIVING {
        let path = root.join(entry);
        if path.is_file() {
            paths.push(path);
        } else if path.is_dir() {
            collect_markdown(&path, &mut paths);
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

fn collect_markdown(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_markdown(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            found.push(path);
        }
    }
}

fn cargo_version(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join("Cargo.toml")).ok()?;
    let mut in_workspace = false;
    for line in text.lines() {
        let line = line.trim();
        if line == "[workspace.package]" {
            in_workspace = true;
            continue;
        }
        if in_workspace && line.starts_with('[') {
            break;
        }
        if in_workspace && let Some(value) = line.strip_prefix("version = ") {
            return Some(value.trim().trim_matches('"').to_owned());
        }
    }
    None
}

fn check_marker(
    text: &str,
    marker: &str,
    suffix: &str,
    expected: &str,
    path: &Path,
    root: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut rest = text;
    while let Some(index) = rest.find(marker) {
        let after = &rest[index + marker.len()..];
        let value: String = after
            .chars()
            .take_while(|character| {
                character.is_ascii_digit() || *character == '.' || *character == '-'
            })
            .collect();
        let value = value.trim_end_matches(['.', '-']);
        if !value.is_empty() && value != expected {
            diagnostics.push(Diagnostic::path(
                "current-release",
                path,
                root,
                format!("{marker}{value}{suffix} is not the workspace version {expected}"),
            ));
        }
        rest = after;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, text: &str) {
        let _ = fs::remove_dir_all(root);
        fs::create_dir_all(root.join("docs/architecture")).expect("tree");
        fs::create_dir_all(root.join("docs/manual")).expect("tree");
        fs::create_dir_all(root.join("docs/config")).expect("tree");
        fs::create_dir_all(root.join("docs/tutorials")).expect("tree");
        fs::create_dir_all(root.join("docs/workflows")).expect("tree");
        fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nversion = \"1.8.0\"\n",
        )
        .expect("cargo");
        fs::write(root.join("README.md"), text).expect("readme");
        fs::write(root.join("AGENTS.md"), "").expect("agents");
        fs::write(root.join("docs/config/README.md"), "").expect("config");
    }

    #[test]
    fn a_stale_current_marker_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-current-release-{}-stale", std::process::id()));
        write(&root, "The current release tag is **v1.7.0**.\n");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("1.8.0"))
        );
    }

    #[test]
    fn the_current_marker_passes() {
        let root =
            std::env::temp_dir().join(format!("qr-current-release-{}-current", std::process::id()));
        write(&root, "The current release tag is **v1.8.0**.\n");
        assert!(check(&root).is_empty());
    }

    #[test]
    fn a_stale_agents_marker_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-current-release-{}-agents", std::process::id()));
        write(&root, "");
        fs::write(root.join("AGENTS.md"), "The current release is v1.7.0.\n").expect("agents");
        assert!(
            check(&root)
                .iter()
                .any(|diagnostic| diagnostic.message.contains("1.8.0"))
        );
    }

    #[test]
    fn a_stale_nested_config_marker_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-current-release-{}-nested", std::process::id()));
        write(&root, "");
        fs::create_dir_all(root.join("docs/config/2026-01-01")).expect("tree");
        fs::write(
            root.join("docs/config/2026-01-01/accounts.md"),
            "- Status: Current in v1.7.0\n",
        )
        .expect("config");
        assert!(
            check(&root)
                .iter()
                .any(|diagnostic| diagnostic.message.contains("1.8.0"))
        );
    }
}
