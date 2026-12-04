//! Require the latest release note to name a verified audit status.
//!
//! The closure rule applies to release notes dated on or after the 2026-12-03
//! correction. Earlier notes are historical: they are corrected by a dated
//! addendum rather than made to claim a verification that did not happen.

use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

/// The first release-note date that must satisfy the closure rule.
const CLOSURE_BASELINE: &str = "2026-12-03";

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
    let closure_required = note
        .parent()
        .and_then(|parent| parent.file_name())
        .and_then(|date| date.to_str())
        .is_some_and(|date| date >= CLOSURE_BASELINE);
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
    let findings = audit_findings(root);
    for status in statuses {
        let ids = audit_ids(status);
        if ids.is_empty() {
            diagnostics.push(Diagnostic::path(
                "release-audit",
                &note,
                root,
                "the audit status names no audit ID",
            ));
            continue;
        }
        for id in ids {
            let Some(prefix) = finding_prefix(&id) else {
                diagnostics.push(Diagnostic::path(
                    "release-audit",
                    &note,
                    root,
                    format!("{id} does not name an audit date"),
                ));
                continue;
            };
            let scoped: Vec<_> = findings
                .iter()
                .filter(|(finding, _)| finding.starts_with(&prefix))
                .collect();
            if scoped.is_empty() {
                diagnostics.push(Diagnostic::path(
                    "release-audit",
                    &note,
                    root,
                    format!("{id} has no findings in docs/audits"),
                ));
                continue;
            }
            let severe_unverified = scoped.iter().any(|(_, (severity, state))| {
                (severity.eq_ignore_ascii_case("critical")
                    || severity.eq_ignore_ascii_case("major"))
                    && !is_closed(state)
            });
            if closure_required && !prepared && severe_unverified {
                diagnostics.push(Diagnostic::path(
                    "release-audit",
                    &note,
                    root,
                    format!(
                        "{id} has a Critical/Major finding that is not Verified or a dated human Won't fix"
                    ),
                ));
            }
        }
    }
    diagnostics
}

fn is_closed(status: &str) -> bool {
    let lower = status.to_ascii_lowercase();
    if lower == "verified" {
        return true;
    }
    // A `Won't fix` is a residual-risk decision, not an agent state. Require
    // the record to carry a date and the human decision in the same status
    // cell, so a bare string cannot satisfy the release gate.
    (lower.starts_with("won't fix") || lower.starts_with("wont fix"))
        && lower.contains("human")
        && has_date(status)
}

fn has_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    (0..bytes.len().saturating_sub(9)).any(|start| {
        let candidate = &bytes[start..start + 10];
        candidate[4] == b'-'
            && candidate[7] == b'-'
            && (0..4)
                .chain(5..7)
                .chain(8..10)
                .all(|index| candidate[index].is_ascii_digit())
    })
}

fn finding_prefix(audit: &str) -> Option<String> {
    let rest = audit.strip_prefix("AUDIT-")?;
    let date = rest.get(..10)?;
    let bytes = date.as_bytes();
    if bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || !(0..4)
            .chain(5..7)
            .chain(8..10)
            .all(|index| bytes[index].is_ascii_digit())
    {
        return None;
    }
    Some(format!("AUD-{date}-"))
}

fn audit_ids(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(index) = rest.find("AUDIT-") {
        let after = &rest[index..];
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

fn audit_findings(root: &Path) -> std::collections::BTreeMap<String, (String, String)> {
    let mut findings = std::collections::BTreeMap::new();
    let audits = root.join("docs/audits");
    let Ok(entries) = fs::read_dir(&audits) else {
        return findings;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_audit_findings(&path, &mut findings);
        }
    }
    findings
}

fn collect_audit_findings(
    directory: &Path,
    findings: &mut std::collections::BTreeMap<String, (String, String)>,
) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_audit_findings(&path, findings);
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
                let severity = cells.get(1).copied().unwrap_or("");
                let status = cells
                    .get(cells.len().saturating_sub(2))
                    .copied()
                    .unwrap_or("");
                findings.insert(
                    cells[0].to_owned(),
                    (severity.to_owned(), status.to_owned()),
                );
            }
        }
    }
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

    fn audit_fixture(
        name: &str,
        date: &str,
        version: &str,
        severity: &str,
        status: &str,
        note: &str,
    ) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("qr-audit-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(format!("docs/releases/{date}"))).expect("tree");
        fs::create_dir_all(root.join("docs/audits/2026-11-30")).expect("audit tree");
        fs::write(
            root.join(format!("docs/releases/{date}/{version}.md")),
            note,
        )
        .expect("note");
        fs::write(
            root.join("docs/audits/2026-11-30/whole-project-audit.md"),
            format!(
                "# Audit\n\n- Status: Published\n\n| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |\n|---|---|---|---|---|---|---|---|---|---|---|\n| AUD-2026-11-30-01 | {severity} | area | finding | e | i | o | r | v | {status} | - |\n"
            ),
        )
        .expect("audit");
        root
    }

    fn policy_fixture(name: &str, severity: &str, status: &str, note: &str) -> std::path::PathBuf {
        audit_fixture(name, "2026-12-04", "v1.9.0", severity, status, note)
    }

    #[test]
    fn a_fixed_critical_finding_is_rejected_in_a_released_note() {
        let root = policy_fixture(
            "fixed",
            "Critical",
            "Fixed",
            "- Status: Released (2026-12-04)\n- Audit status: AUDIT-2026-11-30-whole-project; 43 Fixed, 0 Open.\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("not Verified")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_verified_critical_finding_passes_in_a_released_note() {
        let root = policy_fixture(
            "verified",
            "Critical",
            "Verified",
            "- Status: Released (2026-12-04)\n- Audit status: AUDIT-2026-11-30-whole-project; 1 Verified.\n",
        );
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_dated_human_wont_fix_passes_in_a_released_note() {
        let root = policy_fixture(
            "wont-fix",
            "Critical",
            "Won't fix (2026-12-04, human)",
            "- Status: Released (2026-12-04)\n- Audit status: AUDIT-2026-11-30-whole-project; 1 Won't fix.\n",
        );
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_bare_wont_fix_critical_finding_is_rejected_in_a_released_note() {
        let root = policy_fixture(
            "wont-fix-bare",
            "Critical",
            "Won't fix",
            "- Status: Released (2026-12-04)\n- Audit status: AUDIT-2026-11-30-whole-project; 1 Won't fix.\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("not Verified")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_historical_release_with_a_fixed_finding_passes() {
        let root = audit_fixture(
            "historical-fixed",
            "2026-12-02",
            "v1.8.0",
            "Critical",
            "Fixed",
            "- Status: Released (2026-12-02)\n- Audit status: AUDIT-2026-11-30-whole-project; 43 Fixed.\n",
        );
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_triaged_major_finding_is_rejected_in_a_released_note() {
        let root = policy_fixture(
            "triaged",
            "Major",
            "Triaged",
            "- Status: Released (2026-12-04)\n- Audit status: AUDIT-2026-11-30-whole-project; 1 Triaged.\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("Critical/Major")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_prepared_note_may_defer_a_triaged_major_finding() {
        let root = policy_fixture(
            "prepared",
            "Major",
            "Triaged",
            "- Status: Prepared; fix pending\n- Audit status: AUDIT-2026-11-30-whole-project; 1 Triaged.\n",
        );
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
