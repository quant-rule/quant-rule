//! Check the structure of current execution plans.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::report::Diagnostic;

const BASELINE: &str = "2026-11-11";
const AI_LOG_FIELDS_FROM: &str = "2026-12-24";
const PROSPECTIVE_FIELDS_FROM: &str = "2027-01-02";
const EXEMPT: [&str; 1] = ["docs/execution-plans/2026-11-11/simulation-data-recovery.md"];
const LEGACY_2027_01_02_PLANS: [&str; 3] = [
    "docs/execution-plans/2027-01-02/course-teachings-integration.md",
    "docs/execution-plans/2027-01-02/course-teachings-gap-closure.md",
    "docs/execution-plans/2027-01-02/v2-7-0-release.md",
];
const LEGACY_2027_01_02_AI_LOGS: [&str; 3] = [
    "docs/ai-transparency-log/2027-01-02/course-teachings-integration.md",
    "docs/ai-transparency-log/2027-01-02/course-teachings-gap-closure.md",
    "docs/ai-transparency-log/2027-01-02/v2-7-0-release.md",
];
const PLAN_STATUSES: [&str; 6] = [
    "Proposed",
    "In Progress",
    "In Review",
    "Verified",
    "Superseded",
    "Approved",
];
const CLAIM_TYPES: [&str; 4] = [
    "Problem Claim",
    "Behaviour Claim",
    "Outcome Claim",
    "ADR (Architecture Decision)",
];
const COLUMNS: [&str; 10] = [
    "id",
    "plan item",
    "acceptance criterion",
    "evidence / command",
    "expected",
    "observed",
    "status",
    "reviewer",
    "date",
    "notes",
];
const ROW_STATUSES: [&str; 5] = ["Pass", "Fail", "Blocked", "Pending", "Accepted risk"];

/// Check every dated execution plan.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let plans = root.join("docs/execution-plans");
    if !plans.is_dir() {
        return vec![Diagnostic::path(
            "execution-plans",
            &plans,
            root,
            "docs/execution-plans is missing",
        )];
    }
    let mut paths = Vec::new();
    collect_markdown(&plans, &mut paths);
    paths.sort();
    let mut diagnostics = Vec::new();
    for path in paths {
        let Some(directory) = path.parent().and_then(|parent| parent.file_name()) else {
            continue;
        };
        let directory = directory.to_string_lossy();
        if !is_date(&directory) {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                "plan directory must be YYYY-MM-DD",
            ));
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if directory.as_ref() < BASELINE {
            continue;
        }
        if EXEMPT.contains(&relative.as_str()) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("");
        let log = ai_log_path(root, directory.as_ref(), stem, &text);
        if log.as_ref().is_none_or(|log| !log.is_file()) {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                "no same-name AI log and no existing '- AI log:' link",
            ));
        }
        if directory.as_ref() >= AI_LOG_FIELDS_FROM
            && let Some(log) = log.as_ref().filter(|log| log.is_file())
            && let Ok(log_text) = fs::read_to_string(log)
        {
            let log_relative = log
                .strip_prefix(root)
                .unwrap_or(log)
                .to_string_lossy()
                .replace('\\', "/");
            let legacy_log = LEGACY_2027_01_02_AI_LOGS.contains(&log_relative.as_str());
            let lower = log_text.to_lowercase();
            let required = [
                ("date", "date"),
                ("tool", "tool"),
                ("intent", "intent"),
                ("boundary", "boundary"),
                ("verification", "verification"),
                ("evidence", "evidence"),
                ("learning", "learning"),
            ];
            let missing: Vec<&str> = required
                .iter()
                .filter(|(keyword, _)| !lower.contains(keyword))
                .map(|(_, label)| *label)
                .collect();
            if !missing.is_empty() {
                diagnostics.push(Diagnostic::path(
                    "execution-plans",
                    log,
                    root,
                    format!(
                        "AI log is missing required record content: {}",
                        missing.join(", ")
                    ),
                ));
            }
            if directory.as_ref() >= PROSPECTIVE_FIELDS_FROM && !legacy_log {
                let extra = [
                    "task contract",
                    "outcome",
                    "context",
                    "permissions",
                    "oracle",
                    "rejected",
                    "limit",
                    "review",
                ];
                let missing_extra: Vec<&str> = extra
                    .iter()
                    .filter(|keyword| !lower.contains(**keyword))
                    .copied()
                    .collect();
                if !missing_extra.is_empty() {
                    diagnostics.push(Diagnostic::path(
                        "execution-plans",
                        log,
                        root,
                        format!(
                            "AI log is missing prospective contract content: {}",
                            missing_extra.join(", ")
                        ),
                    ));
                }
            }
        }
        let status = line_value(&text, "- Status:");
        let plan_status = match status {
            Some(status) => normalize_status(status),
            None => {
                diagnostics.push(Diagnostic::path(
                    "execution-plans",
                    &path,
                    root,
                    "missing '- Status:' line",
                ));
                None
            }
        };
        if status.is_some() && plan_status.is_none() {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                format!("unknown plan status {:?}", status.unwrap_or("")),
            ));
        }
        if directory.as_ref() >= PROSPECTIVE_FIELDS_FROM
            && plan_status.as_deref() != Some("Superseded")
            && !LEGACY_2027_01_02_PLANS.contains(&relative.as_str())
        {
            let lower = text.to_lowercase();
            let required_sections = [
                "claim, evidence, and limit",
                "abuse cases and security acceptance",
                "risk control matrix",
            ];
            let missing_sections: Vec<&str> = required_sections
                .iter()
                .filter(|heading| !has_heading(&lower, heading))
                .copied()
                .collect();
            if !missing_sections.is_empty() {
                diagnostics.push(Diagnostic::path(
                    "execution-plans",
                    &path,
                    root,
                    format!(
                        "new plan is missing required sections: {}",
                        missing_sections.join(", ")
                    ),
                ));
            }
            if has_heading(&lower, "risk control matrix") {
                for column in [
                    "risk",
                    "control",
                    "effort",
                    "residual risk",
                    "owner",
                    "review point",
                ] {
                    if !lower.contains(column) {
                        diagnostics.push(Diagnostic::path(
                            "execution-plans",
                            &path,
                            root,
                            format!("risk control matrix is missing column {column:?}"),
                        ));
                    }
                }
            }
        }
        let Some(claim) = line_value(&text, "- Claim type:") else {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                "missing '- Claim type:' line",
            ));
            continue;
        };
        if !CLAIM_TYPES
            .iter()
            .any(|claim_type| claim.contains(claim_type))
        {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                "claim type is not one of the four approved values",
            ));
        }
        let Some(section) = section_after_heading(&text, "verification table") else {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                "missing '## Verification table' section",
            ));
            continue;
        };
        let Some(header) = section.lines().find(|line| {
            line.to_lowercase().starts_with("| id |")
                && line.to_lowercase().contains("acceptance criterion")
        }) else {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                "verification table header is missing or incomplete",
            ));
            continue;
        };
        let lower = header.to_lowercase();
        let missing: Vec<_> = COLUMNS
            .iter()
            .filter(|column| !lower.contains(**column))
            .collect();
        if !missing.is_empty() {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                format!(
                    "verification table is missing columns {}",
                    missing
                        .iter()
                        .map(|column| **column)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        let rows: Vec<&str> = section
            .lines()
            .filter(|line| {
                line.starts_with('|') && !line.chars().all(|ch| matches!(ch, '|' | '-' | ' ' | ':'))
            })
            .collect();
        if rows.len() <= 1 {
            diagnostics.push(Diagnostic::path(
                "execution-plans",
                &path,
                root,
                "verification table has no data rows",
            ));
            continue;
        }
        let attribution_exception = text.contains("Attribution correction");
        let plan_date = line_value(&text, "- Date:")
            .and_then(|value| value.split_whitespace().next())
            .unwrap_or("");
        let enforce_attribution = plan_date >= "2026-12-02";
        let mut ids = BTreeSet::new();
        for row in rows.iter().skip(1) {
            let cells = row_cells(row);
            if cells.len() < COLUMNS.len() {
                diagnostics.push(Diagnostic::path(
                    "execution-plans",
                    &path,
                    root,
                    format!(
                        "verification row has fewer than {} cells: {}",
                        COLUMNS.len(),
                        row.trim()
                    ),
                ));
                continue;
            }
            let row_id = &cells[0];
            if row_id.is_empty() {
                diagnostics.push(Diagnostic::path(
                    "execution-plans",
                    &path,
                    root,
                    "verification row has no ID",
                ));
                continue;
            }
            if !ids.insert(row_id.clone()) {
                diagnostics.push(Diagnostic::path(
                    "execution-plans",
                    &path,
                    root,
                    format!("duplicate verification row ID {row_id:?}"),
                ));
            }
            for (index, label) in [
                (1, "Plan item"),
                (2, "Acceptance criterion"),
                (3, "Evidence / command"),
                (4, "Expected"),
            ] {
                if cells.get(index).is_none_or(String::is_empty) {
                    diagnostics.push(Diagnostic::path(
                        "execution-plans",
                        &path,
                        root,
                        format!("{row_id} has an empty {label}"),
                    ));
                }
            }
            let row_status = &cells[6];
            if !row_status.is_empty() && !ROW_STATUSES.contains(&row_status.as_str()) {
                diagnostics.push(Diagnostic::path(
                    "execution-plans",
                    &path,
                    root,
                    format!("{row_id} has unknown status {row_status:?}"),
                ));
            }
            if plan_status.as_deref() == Some("Verified")
                && row_status != "Pass"
                && row_status != "Accepted risk"
            {
                diagnostics.push(Diagnostic::path(
                    "execution-plans",
                    &path,
                    root,
                    format!(
                        "Verified plan row {row_id} is {}",
                        if row_status.is_empty() {
                            "empty"
                        } else {
                            row_status
                        }
                    ),
                ));
            }
            if plan_status.as_deref() == Some("Verified")
                && !attribution_exception
                && enforce_attribution
            {
                for (index, label) in [(7, "Reviewer"), (8, "Date")] {
                    if cells.get(index).is_none_or(String::is_empty) {
                        diagnostics.push(Diagnostic::path(
                            "execution-plans",
                            &path,
                            root,
                            format!("Verified plan row {row_id} has an empty {label}"),
                        ));
                    }
                }
            }
        }
    }
    diagnostics
}

fn ai_log_path(root: &Path, date: &str, stem: &str, plan: &str) -> Option<std::path::PathBuf> {
    let same_name = root
        .join("docs/ai-transparency-log")
        .join(date)
        .join(format!("{stem}.md"));
    if same_name.is_file() {
        return Some(same_name);
    }
    let line = line_value(plan, "- AI log:")?;
    let start = line.find("ai-transparency-log/")?;
    let rest = &line[start..];
    let end = rest.find(".md")? + 3;
    Some(root.join("docs").join(&rest[..end]))
}

fn heading_title(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('#') {
        return None;
    }
    let title = trimmed.trim_start_matches('#').trim();
    let title = title.trim_start_matches(|character: char| {
        character.is_ascii_digit() || character == '.' || character == ' '
    });
    Some(title.to_ascii_lowercase())
}

fn has_heading(text: &str, expected: &str) -> bool {
    text.lines()
        .any(|line| heading_title(line).is_some_and(|title| title.starts_with(expected)))
}

fn section_after_heading<'a>(text: &'a str, expected: &str) -> Option<&'a str> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if heading_title(line).is_some_and(|title| title.starts_with(expected)) {
            let rest = &text[offset + line.len()..];
            return Some(rest.split("\n## ").next().unwrap_or(rest));
        }
        offset += line.len();
    }
    None
}

fn line_value<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(prefix).map(str::trim))
}

fn normalize_status(raw: &str) -> Option<String> {
    let text = raw
        .trim()
        .trim_matches(|ch| matches!(ch, '*' | '_' | '`'))
        .trim();
    for status in PLAN_STATUSES {
        if text == status {
            return Some(status.to_owned());
        }
        if text.starts_with(status)
            && text[status.len()..]
                .chars()
                .next()
                .is_some_and(|ch| !ch.is_alphanumeric())
        {
            return Some(status.to_owned());
        }
    }
    None
}

fn row_cells(line: &str) -> Vec<String> {
    let protected = line.replace("\\|", "\u{0}");
    let parts: Vec<&str> = protected.split('|').collect();
    if parts.len() < 2 {
        return Vec::new();
    }
    parts[1..parts.len() - 1]
        .iter()
        .map(|cell| cell.trim().replace('\u{0}', "|"))
        .collect()
}

fn collect_markdown(directory: &Path, found: &mut Vec<std::path::PathBuf>) {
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

fn is_date(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes().get(4) == Some(&b'-')
        && value.as_bytes().get(7) == Some(&b'-')
        && value
            .bytes()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_current_plan_ai_log_without_required_content_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-plans-log-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/execution-plans/2026-12-24")).expect("tree");
        fs::create_dir_all(root.join("docs/ai-transparency-log/2026-12-24")).expect("logs");
        fs::write(
            root.join("docs/execution-plans/2026-12-24/test.md"),
            "# Test\n\n- Date: 2026-12-24\n- Status: In Review\n- Claim type: Behaviour Claim\n\n## Verification table\n\n| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |\n|---|---|---|---|---|---|---|---|---|---|\n| V01 | P | C | E | X | X | Pass | R | 2026-12-24 |  |\n",
        )
        .expect("fixture");
        fs::write(
            root.join("docs/ai-transparency-log/2026-12-24/test.md"),
            "# AI\n\n- Date: 2026-12-24\n- Tool: agent\n\n## Intent and boundary\n\nBoundary.\n",
        )
        .expect("log");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("missing required record content")
                    && d.message.contains("learning")),
            "{diagnostics:?}"
        );
        fs::write(
            root.join("docs/ai-transparency-log/2026-12-24/test.md"),
            "# AI\n\n- Date: 2026-12-24\n- Tool: agent\n\n## Intent and boundary\n\nBoundary.\n\n## Verification and evidence\n\nEvidence.\n\n## Learning\n\nLearned.\n",
        )
        .expect("complete log");
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_plan_with_a_broken_ai_log_link_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-plans-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/execution-plans/2026-12-24")).expect("tree");
        fs::write(
            root.join("docs/execution-plans/2026-12-24/test.md"),
            "# Test\n\n- Date: 2026-12-24\n- Status: In Review\n- Claim type: Behaviour Claim\n- AI log: docs/ai-transparency-log/2026-12-24/missing.md\n\n## Verification table\n\n| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |\n|---|---|---|---|---|---|---|---|---|---|\n| V01 | P | C | E | X | X | Pass | R | 2026-12-24 |  |\n",
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("no existing '- AI log:' link")),
            "{diagnostics:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prospective_plan_and_log_require_claim_abuse_and_risk_contract() {
        let root =
            std::env::temp_dir().join(format!("qr-plans-prospective-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/execution-plans/2027-01-03")).expect("tree");
        fs::create_dir_all(root.join("docs/ai-transparency-log/2027-01-03")).expect("logs");
        fs::write(
            root.join("docs/execution-plans/2027-01-03/test.md"),
            "# Test\n\n- Date: 2027-01-03\n- Status: In Progress\n- Claim type: Behaviour Claim\n\n## Verification table\n\n| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |\n|---|---|---|---|---|---|---|---|---|---|\n| V01 | P | C | E | X |  | Pass | R | 2027-01-03 |  |\n",
        )
        .expect("fixture");
        fs::write(
            root.join("docs/ai-transparency-log/2027-01-03/test.md"),
            "# AI\n\n- Date: 2027-01-03\n- Tool: agent\n\n## Intent and boundary\n\nBoundary.\n\n## Verification and evidence\n\nEvidence.\n\n## Learning\n\nLearned.\n",
        )
        .expect("log");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("missing required sections")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("prospective contract content")),
            "{diagnostics:?}"
        );
        fs::write(
            root.join("docs/execution-plans/2027-01-03/test.md"),
            "# Test\n\n- Date: 2027-01-03\n- Status: In Progress\n- Claim type: Behaviour Claim\n\n## Claim, evidence, and limit\n\nClaim. Evidence. Limit.\n\n## Abuse cases and security acceptance\n\nAbuse. Denied path.\n\n## Risk control matrix\n\n| Risk | Control | Effort | Residual risk | Owner | Review point |\n|---|---|---|---|---|---|\n| R | C | L | N | O | P |\n\n## Verification table\n\n| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |\n|---|---|---|---|---|---|---|---|---|---|\n| V01 | P | C | E | X |  | Pass | R | 2027-01-03 |  |\n",
        )
        .expect("complete plan");
        fs::write(
            root.join("docs/ai-transparency-log/2027-01-03/test.md"),
            "# AI\n\n- Date: 2027-01-03\n- Tool: agent\n\n## Task contract\n\nOutcome. Context. Boundary. Permissions. Evidence and oracle.\n\n## Intent and boundary\n\nIntent. Boundary.\n\n## Verification and evidence\n\nEvidence.\n\n## Review evidence\n\nReview.\n\n## Rejected or corrected\n\nRejected.\n\n## Limits\n\nLimit.\n\n## Learning\n\nLearned.\n",
        )
        .expect("complete log");
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn prospective_fields_apply_on_2027_01_02_except_named_legacy_records() {
        let root = std::env::temp_dir().join(format!("qr-plans-cutover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/execution-plans/2027-01-02")).expect("plans");
        fs::create_dir_all(root.join("docs/ai-transparency-log/2027-01-02")).expect("logs");
        let plan = "# Test\n\n- Date: 2027-01-02\n- Status: In Progress\n- Claim type: Behaviour Claim\n\n## Verification table\n\n| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |\n|---|---|---|---|---|---|---|---|---|---|\n| V01 | P | C | E | X |  | Pass | R | 2027-01-02 |  |\n";
        let log = "# AI\n\n- Date: 2027-01-02\n- Tool: agent\n\n## Intent and boundary\n\nBoundary.\n\n## Verification and evidence\n\nEvidence.\n\n## Learning\n\nLearned.\n";
        fs::write(
            root.join("docs/execution-plans/2027-01-02/course-teachings-gap-closure.md"),
            plan,
        )
        .expect("legacy plan");
        fs::write(
            root.join("docs/ai-transparency-log/2027-01-02/course-teachings-gap-closure.md"),
            log,
        )
        .expect("legacy log");
        let diagnostics = check(&root);
        assert!(
            diagnostics.is_empty(),
            "legacy records were not exempt: {diagnostics:?}"
        );

        fs::write(
            root.join("docs/execution-plans/2027-01-02/new-closure.md"),
            plan,
        )
        .expect("new plan");
        fs::write(
            root.join("docs/ai-transparency-log/2027-01-02/new-closure.md"),
            log,
        )
        .expect("new log");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("missing required sections")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("prospective contract content")),
            "{diagnostics:?}"
        );

        let complete_plan = "# Test\n\n- Date: 2027-01-02\n- Status: In Progress\n- Claim type: Behaviour Claim\n\n## 1. Claim, evidence, and limit\n\nClaim. Evidence. Limit.\n\n## 2. Abuse cases and security acceptance\n\nAbuse. Denied path.\n\n## 3. Risk control matrix\n\n| Risk | Control | Effort | Residual risk | Owner | Review point |\n|---|---|---|---|---|---|\n| R | C | L | N | O | P |\n\n## Verification table\n\n| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |\n|---|---|---|---|---|---|---|---|---|---|\n| V01 | P | C | E | X |  | Pass | R | 2027-01-02 |  |\n";
        let complete_log = "# AI\n\n- Date: 2027-01-02\n- Tool: agent\n\n## Task contract\n\nOutcome. Context. Boundary. Permissions. Evidence and oracle.\n\n## Intent and boundary\n\nIntent. Boundary.\n\n## Verification and evidence\n\nEvidence.\n\n## Review evidence\n\nReview.\n\n## Rejected or corrected\n\nRejected.\n\n## Limits\n\nLimit.\n\n## Learning\n\nLearned.\n";
        fs::write(
            root.join("docs/execution-plans/2027-01-02/new-closure.md"),
            complete_plan,
        )
        .expect("complete plan");
        fs::write(
            root.join("docs/ai-transparency-log/2027-01-02/new-closure.md"),
            complete_log,
        )
        .expect("complete log");
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_plan_without_status_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-plans-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/execution-plans/2026-11-21")).expect("tree");
        fs::write(
            root.join("docs/execution-plans/2026-11-21/test.md"),
            "# Test\n\n- Claim type: Behaviour Claim\n\n## Verification table\n\n| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |\n|---|---|---|---|---|---|---|---|---|---|\n| V01 | P | C | E | X |  | Pass |  |  |  |\n",
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|d| d.message.contains("Status")));
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
