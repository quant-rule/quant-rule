//! Check release notes, their current-tag map, and changelog alignment.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::report::Diagnostic;

mod changelog;
mod supply_chain;
mod tags;
#[cfg(test)]
mod tests;

use self::changelog::changelog_releases;
use self::supply_chain::check_supply_chain;
use self::tags::current_tags;
use self::tags::{find_tag, is_date, is_tag, living_tag_claims, relative, release_notes};

const BASELINE: &str = "2026-11-07";
const COMMIT_BASELINE: &str = "2026-11-26";
const SUPPLY_CHAIN_BASELINE: &str = "1.5.10";

/// Check release notes, the current-tag map, and changelog alignment.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let tags = current_tags(root, &mut diagnostics);
    if tags.is_empty() {
        // The map function already reported the reason.
    } else {
        living_tag_claims(root, &tags, &mut diagnostics);
    }
    let changelog = changelog_releases(root);
    let mut seen = BTreeSet::new();
    for path in release_notes(root) {
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let Some(directory) = path.parent().and_then(|parent| parent.file_name()) else {
            continue;
        };
        let directory = directory.to_string_lossy();
        if !is_date(&directory) {
            diagnostics.push(Diagnostic::path(
                "releases",
                &path,
                root,
                "release directory must be YYYY-MM-DD",
            ));
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if !is_tag(stem) {
            diagnostics.push(Diagnostic::path(
                "releases",
                &path,
                root,
                "release file must be vMAJOR.MINOR.PATCH.md",
            ));
            continue;
        }
        if !seen.insert(stem.to_owned()) {
            diagnostics.push(Diagnostic::path(
                "releases",
                &path,
                root,
                format!("release {stem} appears twice"),
            ));
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let tag_line = text
            .lines()
            .find_map(|line| line.strip_prefix("- Tag:").map(str::trim));
        match tag_line {
            None => diagnostics.push(Diagnostic::path(
                "releases",
                &path,
                root,
                "missing '- Tag:' line",
            )),
            Some(value) => match find_tag(value) {
                None => diagnostics.push(Diagnostic::path(
                    "releases",
                    &path,
                    root,
                    "'- Tag:' must name a vMAJOR.MINOR.PATCH tag",
                )),
                Some(found) if found != stem => diagnostics.push(Diagnostic::path(
                    "releases",
                    &path,
                    root,
                    format!("'- Tag:' names {found}, expected {stem}"),
                )),
                Some(_) => {}
            },
        }
        let date_line = text
            .lines()
            .find_map(|line| line.strip_prefix("- Date:").map(str::trim))
            .and_then(|value| value.split_whitespace().next());
        let Some(note_date) = date_line else {
            diagnostics.push(Diagnostic::path(
                "releases",
                &path,
                root,
                "missing '- Date: YYYY-MM-DD' line",
            ));
            continue;
        };
        if note_date != directory.as_ref() {
            diagnostics.push(Diagnostic::path(
                "releases",
                &path,
                root,
                format!(
                    "'- Date:' {note_date} does not match the directory {}",
                    directory
                ),
            ));
        }
        let final_note = text
            .lines()
            .find_map(|line| line.strip_prefix("- Status:").map(str::trim))
            .is_none_or(|status| status.to_ascii_lowercase().contains("released"));
        let commit = text
            .lines()
            .find_map(|line| line.strip_prefix("- Commit:").map(str::trim));
        if note_date >= COMMIT_BASELINE {
            match commit {
                None => diagnostics.push(Diagnostic::path(
                    "releases",
                    &path,
                    root,
                    "missing '- Commit:' line",
                )),
                Some(value) => {
                    let value = value
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .trim_matches('`');
                    if value == "pending" && !final_note {
                        // A prepared note names the commit when the release
                        // branch is cut; it is not a release yet.
                    } else if !is_commit(value) {
                        diagnostics.push(Diagnostic::path(
                            "releases",
                            &path,
                            root,
                            "'- Commit:' must be a SHA-1 hex prefix",
                        ));
                    } else if let Some(expected) = tag_commit(root, stem)
                        && !expected.starts_with(value)
                    {
                        diagnostics.push(Diagnostic::path(
                            "releases",
                            &path,
                            root,
                            format!("'- Commit:' {value} does not match the tag commit"),
                        ));
                    }
                }
            }
        }
        let version = &stem[1..];
        if note_date >= BASELINE {
            match changelog.get(version) {
                None => diagnostics.push(Diagnostic::path(
                    "releases",
                    &path,
                    root,
                    format!(
                        "release {stem} has no changelog section '## [{version}] - {note_date}'"
                    ),
                )),
                Some(date) if date != note_date => diagnostics.push(Diagnostic::path(
                    "releases",
                    &path,
                    root,
                    format!("changelog date {date} does not match release date {note_date}"),
                )),
                Some(_) => {}
            }
        }
        if version_at_least(version, SUPPLY_CHAIN_BASELINE) {
            check_supply_chain(&path, root, &text, stem, &mut diagnostics);
        }
        let _ = relative;
    }
    for (version, date) in &changelog {
        if date.as_str() < BASELINE {
            continue;
        }
        let tag = format!("v{version}");
        let expected = root
            .join("docs/releases")
            .join(date)
            .join(format!("{tag}.md"));
        if !expected.is_file() {
            diagnostics.push(Diagnostic::path(
                "releases",
                &expected,
                root,
                format!(
                    "CHANGELOG.md: release {tag} has no release note at {}",
                    relative(&expected, root)
                ),
            ));
        }
    }
    diagnostics
}

/// Whether a commit value is a 7-40 character lowercase hex SHA-1 prefix.
fn is_commit(value: &str) -> bool {
    (7..=40).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The commit a tag resolves to, when the repository can resolve it.
fn tag_commit(root: &Path, tag: &str) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("rev-parse")
        .arg(format!("{tag}^{{commit}}"))
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let commit = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!commit.is_empty()).then_some(commit)
}

/// Resolve a current tag to its release note.
///
/// # Errors
///
/// Returns the map or missing-note reason.
pub fn resolve(root: &Path, tag: &str) -> Result<PathBuf, String> {
    let mut diagnostics = Vec::new();
    let tags = current_tags(root, &mut diagnostics);
    if !diagnostics.is_empty() {
        return Err(diagnostics
            .iter()
            .map(|diagnostic| diagnostic.message.clone())
            .collect::<Vec<_>>()
            .join("; "));
    }
    let relative = tags
        .get(tag)
        .ok_or_else(|| format!("{tag} is not in the current-tag map"))?;
    let note = root.join("docs/releases").join(relative);
    if !note.is_file() {
        return Err(format!("{tag} resolves to missing note {relative}"));
    }
    Ok(note)
}

pub(super) fn tag_at_or_after(tag: &str, baseline: &str) -> bool {
    version_at_least(
        tag.trim_start_matches('v'),
        baseline.trim_start_matches('v'),
    )
}

fn version_at_least(value: &str, baseline: &str) -> bool {
    version_parts(value)
        .zip(version_parts(baseline))
        .is_some_and(|(actual, expected)| actual >= expected)
}

fn version_parts(value: &str) -> Option<(u64, u64, u64)> {
    let mut parts = value.split('.').map(|part| part.parse::<u64>().ok());
    Some((parts.next()??, parts.next()??, parts.next()??))
}
