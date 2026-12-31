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
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(_) => {
                diagnostics.push(Diagnostic::path(
                    "current-release",
                    &path,
                    root,
                    "cannot read living document",
                ));
                continue;
            }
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
    let release_index = root.join("docs/releases/README.md");
    match current_release(root) {
        Ok(release) => check_release_surfaces(root, &release, &expected, &mut diagnostics),
        Err(message) => diagnostics.push(Diagnostic::path(
            "current-release",
            &release_index,
            root,
            message,
        )),
    }
    diagnostics
}

/// The tag, date, and description the release index declares as current.
struct CurrentRelease {
    version: String,
    date: String,
    description: String,
}

fn current_release(root: &Path) -> Result<CurrentRelease, String> {
    let text = fs::read_to_string(root.join("docs/releases/README.md"))
        .map_err(|_| "docs/releases/README.md is missing or unreadable".to_owned())?;
    let marker = "The current release is `v";
    let start = text
        .find(marker)
        .map(|index| index + marker.len())
        .ok_or_else(|| "docs/releases/README.md has no current release marker".to_owned())?;
    let rest = &text[start..];
    let version_end = rest
        .find('`')
        .ok_or_else(|| "docs/releases/README.md has an unterminated release tag".to_owned())?;
    let version = rest[..version_end].to_owned();
    let rest = &rest[version_end + 1..];
    let rest = rest
        .strip_prefix(" (")
        .ok_or_else(|| "docs/releases/README.md current release has no date".to_owned())?;
    let date_end = rest
        .find(')')
        .ok_or_else(|| "docs/releases/README.md current release date is unterminated".to_owned())?;
    let date = rest[..date_end].to_owned();
    let rest = rest[date_end + 1..]
        .strip_prefix(", the ")
        .ok_or_else(|| "docs/releases/README.md current release has no description".to_owned())?;
    let description = rest
        .split_once(" ([note]")
        .or_else(|| rest.split_once(" ("))
        .map_or(rest, |(description, _)| description)
        .trim()
        .to_owned();
    Ok(CurrentRelease {
        version,
        date,
        description,
    })
}

fn check_release_surfaces(
    root: &Path,
    release: &CurrentRelease,
    expected: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if release.version != expected {
        diagnostics.push(Diagnostic::path(
            "current-release",
            &root.join("docs/releases/README.md"),
            root,
            format!(
                "the release index names v{}, not the workspace version {expected}",
                release.version
            ),
        ));
        return;
    }
    let changelog = root.join("CHANGELOG.md");
    let changelog_text = fs::read_to_string(&changelog).unwrap_or_default();
    let tag = format!("The current tag is `v{}`", release.version);
    if !changelog_text.contains(&tag) {
        diagnostics.push(Diagnostic::path(
            "current-release",
            &changelog,
            root,
            format!("the changelog does not say {tag:?}"),
        ));
    }
    let heading = format!("## [{}] - {}", release.version, release.date);
    if !changelog_text.contains(&heading) {
        diagnostics.push(Diagnostic::path(
            "current-release",
            &changelog,
            root,
            format!("the changelog has no {heading:?} section"),
        ));
    }
    for (path, statement) in [
        (
            "README.md",
            format!(
                "current release tag is **v{}** ({}), the {}",
                release.version, release.date, release.description
            ),
        ),
        (
            "docs/architecture/README.md",
            format!(
                "`v{}` is the current release ({}), the {}",
                release.version, release.date, release.description
            ),
        ),
    ] {
        let full = root.join(path);
        let text = fs::read_to_string(&full).unwrap_or_default();
        if !squash(&text).contains(&squash(&statement)) {
            diagnostics.push(Diagnostic::path(
                "current-release",
                &full,
                root,
                format!("the current release statement is not {statement:?}"),
            ));
        }
    }
}

/// Collapse line wrapping and blockquote markers before a prose comparison.
fn squash(text: &str) -> String {
    text.lines()
        .map(|line| {
            let line = line.trim_start();
            line.strip_prefix('>').unwrap_or(line).trim_start()
        })
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn living_documents(root: &Path) -> Vec<PathBuf> {
    const LIVING: [&str; 8] = [
        "AGENTS.md",
        "CHANGELOG.md",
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
        fs::create_dir_all(root.join("docs/releases")).expect("releases tree");
        fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nversion = \"1.8.0\"\n",
        )
        .expect("cargo");
        fs::write(root.join("README.md"), text).expect("readme");
        fs::write(root.join("AGENTS.md"), "").expect("agents");
        fs::write(root.join("docs/config/README.md"), "").expect("config");
        fs::write(
            root.join("docs/releases/README.md"),
            "The current release is `v1.8.0` (2026-12-02), the audit closure ([note](2026-12-02/v1.8.0.md)).\n",
        )
        .expect("release index");
        fs::write(
            root.join("CHANGELOG.md"),
            "The current tag is `v1.8.0`.\n\n## [1.8.0] - 2026-12-02\n",
        )
        .expect("changelog");
        fs::write(
            root.join("docs/architecture/README.md"),
            "`v1.8.0` is the current release (2026-12-02), the audit closure;\n",
        )
        .expect("architecture");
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
        write(
            &root,
            "The current release tag is **v1.8.0** (2026-12-02), the audit closure.\n",
        );
        assert!(check(&root).is_empty(), "{:?}", check(&root));
    }

    #[test]
    fn a_missing_or_malformed_release_index_is_reported() {
        let root = std::env::temp_dir().join(format!(
            "qr-current-release-{}-missing-index",
            std::process::id()
        ));
        write(&root, "");
        fs::remove_file(root.join("docs/releases/README.md")).expect("remove release index");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic
                    .message
                    .contains("docs/releases/README.md is missing or unreadable")
            }),
            "{diagnostics:?}"
        );
        fs::write(
            root.join("docs/releases/README.md"),
            "# Releases\n\nNo current release line.\n",
        )
        .expect("malformed release index");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic
                    .message
                    .contains("docs/releases/README.md has no current release marker")
            }),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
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

    fn write_release(root: &Path, changelog: &str, readme: &str, architecture: &str) {
        write(root, readme);
        fs::create_dir_all(root.join("docs/releases")).expect("releases tree");
        fs::write(
            root.join("docs/releases/README.md"),
            "The current release is `v1.8.0` (2026-12-02), the audit closure ([note](2026-12-02/v1.8.0.md)).\n",
        )
        .expect("release index");
        fs::write(root.join("CHANGELOG.md"), changelog).expect("changelog");
        fs::write(root.join("docs/architecture/README.md"), architecture).expect("architecture");
    }

    #[test]
    fn a_stale_changelog_tag_is_reported() {
        let root = std::env::temp_dir().join(format!(
            "qr-current-release-{}-changelog",
            std::process::id()
        ));
        write_release(
            &root,
            "The current tag is `v1.7.0`.\n\n## [1.7.0] - 2026-12-02\n",
            "The current release tag is **v1.8.0** (2026-12-02), the audit closure.\n",
            "`v1.8.0` is the current release (2026-12-02), the audit closure;\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("changelog")),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn a_wrong_release_description_is_reported() {
        let root = std::env::temp_dir().join(format!(
            "qr-current-release-{}-description",
            std::process::id()
        ));
        write_release(
            &root,
            "The current tag is `v1.8.0`.\n\n## [1.8.0] - 2026-12-02\n",
            "The current release tag is **v1.8.0** (2026-12-02), the workstation patch.\n",
            "`v1.8.0` is the current release (2026-12-02), the audit closure;\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("current release statement")),
            "{diagnostics:?}"
        );
    }
}
