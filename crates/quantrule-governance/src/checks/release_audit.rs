//! Require the latest release note to name a verified audit status.

use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

/// Check the latest `docs/releases/*/v*.md` note.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let Some(note) = latest_note(root) else {
        return vec![Diagnostic::path(
            "release-audit",
            &root.join("docs/releases"),
            root,
            "no release note is present",
        )];
    };
    let Ok(text) = fs::read_to_string(&note) else {
        return vec![Diagnostic::path(
            "release-audit",
            &note,
            root,
            "cannot read the latest release note",
        )];
    };
    let statuses: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("- Audit status:").map(str::trim))
        .collect();
    if statuses.is_empty() {
        return vec![Diagnostic::path(
            "release-audit",
            &note,
            root,
            "missing '- Audit status:'",
        )];
    }
    let mut diagnostics = Vec::new();
    let residual = text.to_ascii_lowercase().contains("residual risk accepted");
    let prepared = text
        .lines()
        .find_map(|line| line.strip_prefix("- Status:").map(str::trim))
        .is_some_and(|status| !status.to_ascii_lowercase().contains("released"));
    let statuses_by_id = audit_statuses(root);
    check_finding_claims(&note, &text, root, &statuses_by_id, &mut diagnostics);
    for other in release_notes(root) {
        if other == note {
            continue;
        }
        if let Ok(other_text) = fs::read_to_string(&other) {
            check_finding_claims(&other, &other_text, root, &statuses_by_id, &mut diagnostics);
        }
    }
    for status in statuses {
        if audit_id(status).is_none() {
            diagnostics.push(Diagnostic::path(
                "release-audit",
                &note,
                root,
                "the audit status names no audit ID",
            ));
        }
        let lower = status.to_ascii_lowercase();
        let closed = lower.contains("verified")
            || lower.contains("won't fix")
            || lower.contains("residual risk accepted");
        if !closed {
            diagnostics.push(Diagnostic::path(
                "release-audit",
                &note,
                root,
                "the audit status is not Verified, Won't fix, or an accepted risk",
            ));
        }
        let severe = lower.contains("critical") || lower.contains("major");
        let open = lower.contains("fixed") || lower.contains("open");
        if severe && open && !residual && !prepared {
            diagnostics.push(Diagnostic::path(
                "release-audit",
                &note,
                root,
                "a Critical/Major finding is Fixed or Open without a residual-risk acceptance",
            ));
        }
    }
    diagnostics
}

fn latest_note(root: &Path) -> Option<PathBuf> {
    release_notes(root).pop()
}

fn release_notes(root: &Path) -> Vec<PathBuf> {
    let releases = root.join("docs/releases");
    let Ok(entries) = fs::read_dir(&releases) else {
        return Vec::new();
    };
    let mut notes = Vec::new();
    for entry in entries.flatten() {
        let directory = entry.path();
        if !directory.is_dir() {
            continue;
        }
        let Ok(files) = fs::read_dir(directory) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            let Some(name) = path.file_name().map(|name| name.to_string_lossy()) else {
                continue;
            };
            if name.starts_with('v') && name.ends_with(".md") {
                notes.push(path);
            }
        }
    }
    notes.sort_by_key(|left| note_key(left));
    notes
}

fn note_key(path: &Path) -> (String, (u64, u64, u64)) {
    let date = path
        .parent()
        .and_then(|parent| parent.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let version = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(parse_version)
        .unwrap_or((0, 0, 0));
    (date, version)
}

fn parse_version(stem: &str) -> Option<(u64, u64, u64)> {
    let rest = stem.strip_prefix('v')?;
    let mut parts = rest.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn check_finding_claims(
    note: &Path,
    text: &str,
    root: &Path,
    statuses_by_id: &std::collections::BTreeMap<String, String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for finding in finding_ids(text) {
        let Some(after) = text
            .find(&finding)
            .map(|start| &text[start + finding.len()..])
        else {
            continue;
        };
        let line = after.lines().next().unwrap_or(after);
        if !line.to_ascii_lowercase().contains("is verified") {
            continue;
        }
        if statuses_by_id
            .get(&finding)
            .is_some_and(|status| status != "Verified")
        {
            diagnostics.push(Diagnostic::path(
                "release-audit",
                note,
                root,
                format!(
                    "{finding} is claimed Verified, but the audit status is {}",
                    statuses_by_id
                        .get(&finding)
                        .map(String::as_str)
                        .unwrap_or("missing")
                ),
            ));
        }
    }
}

fn finding_ids(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(index) = rest.find("AUD-") {
        let start = index;
        let after = &rest[start..];
        let end = after
            .char_indices()
            .find(|(_, ch)| {
                !(ch.is_ascii_digit()
                    || *ch == '-'
                    || *ch == '_'
                    || ch.is_ascii_lowercase()
                    || ch.is_ascii_uppercase())
            })
            .map_or(after.len(), |(index, _)| index)
            .max(1);
        let candidate = &after[..end];
        if candidate.matches('-').count() >= 4 {
            found.push(candidate.to_owned());
        }
        rest = &after[end..];
    }
    found
}

fn audit_statuses(root: &Path) -> std::collections::BTreeMap<String, String> {
    let mut statuses = std::collections::BTreeMap::new();
    let audits = root.join("docs/audits");
    let Ok(entries) = fs::read_dir(&audits) else {
        return statuses;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_audit_statuses(&path, &mut statuses);
        }
    }
    statuses
}

fn collect_audit_statuses(
    directory: &Path,
    statuses: &mut std::collections::BTreeMap<String, String>,
) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_audit_statuses(&path, statuses);
            continue;
        }
        if path.extension().is_none_or(|extension| extension != "md") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for line in text.lines() {
            let cells: Vec<_> = line
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            if cells.len() >= 3 && cells[0].starts_with("AUD-") {
                let status = cells
                    .get(cells.len().saturating_sub(2))
                    .copied()
                    .unwrap_or("");
                statuses.insert(cells[0].to_owned(), status.to_owned());
            }
        }
    }
}

fn audit_id(text: &str) -> Option<&str> {
    let start = text.find("AUDIT-")?;
    let rest = &text[start..];
    let bytes = rest.as_bytes();
    if bytes.get(5) != Some(&b'-')
        || bytes.get(10) != Some(&b'-')
        || bytes.get(13) != Some(&b'-')
        || bytes.get(16) != Some(&b'-')
    {
        return None;
    }
    if !(6..10)
        .chain(11..13)
        .chain(14..16)
        .all(|index| bytes.get(index).is_some_and(u8::is_ascii_digit))
    {
        return None;
    }
    let slug = rest.get(17..)?;
    let end = slug
        .char_indices()
        .find(|(_, ch)| !(ch.is_ascii_lowercase() || ch.is_ascii_digit() || *ch == '-'))
        .map_or(slug.len(), |(index, _)| index);
    if end == 0 {
        return None;
    }
    Some(&rest[..17 + end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_latest_note_is_selected_by_semantic_version() {
        let root = std::env::temp_dir().join(format!("qr-audit-latest-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let directory = root.join("docs/releases/2026-11-29");
        fs::create_dir_all(&directory).expect("tree");
        fs::write(directory.join("v1.9.0.md"), "older\n").expect("older");
        fs::write(directory.join("v1.10.0.md"), "newer\n").expect("newer");
        let latest = latest_note(&root).expect("latest");
        assert_eq!(
            latest.file_name().and_then(|name| name.to_str()),
            Some("v1.10.0.md")
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_historical_note_cannot_claim_an_unverified_finding() {
        let root = std::env::temp_dir().join(format!("qr-audit-claim-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/releases/2026-12-01")).expect("tree");
        fs::create_dir_all(root.join("docs/audits/2026-11-29")).expect("audit tree");
        fs::write(
            root.join("docs/releases/2026-12-01/v1.7.0.md"),
            "- Audit status: AUDIT-2026-11-29-whole-project; AUD-2026-11-29-48 is Verified by the suite.\n",
        )
        .expect("note");
        fs::write(
            root.join("docs/audits/2026-11-29/whole-project-audit.md"),
            "| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |\n|---|---|---|---|---|---|---|---|---|---|---|\n| AUD-2026-11-29-48 | Major | browser | finding | e | i | o | r | v | Triaged | - |\n",
        )
        .expect("audit");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("claimed Verified")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_status_without_an_audit_id_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-audit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/releases/2026-01-01")).expect("tree");
        fs::write(
            root.join("docs/releases/2026-01-01/v1.0.0.md"),
            "- Audit status: Verified\n",
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|d| d.message.contains("audit ID")));
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
