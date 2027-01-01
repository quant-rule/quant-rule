//! Check the release and status records that have drifted from the current
//! state.

use std::fs;
use std::path::Path;

use crate::report::Diagnostic;

const CHANGELOG: &str = "CHANGELOG.md";
const README: &str = "README.md";
const RELEASE_NOTE: &str = "docs/releases/2026-12-31/v2.6.0.md";
const RUN_CONTRACT: &str = "docs/workflows/run-contract.md";
const FULL_RUN: &str = "docs/workflows/full-run.md";
const IMPROVEMENT_WORKFLOW: &str = "docs/workflows/improvement-workflow.md";
const WORKFLOW_INDEX: &str = "docs/workflows/README.md";
const ROLE_MANUAL: &str = "docs/roles/2026-10-30/improvement-workflow-roles.md";
const ROLE_INDEX: &str = "docs/roles/README.md";
const READINESS_DOC: &str = "docs/config/2026-11-25/research-readiness.md";
const READINESS_JSON: &str = "docs/config/2026-11-25/research-readiness.json";

/// Check release/status statements and required current records.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    require_contains(
        root,
        README,
        &[
            "migrations `0043`–`0047`",
            "`0045`",
            "`0046`",
            "`0047`",
            "MODEL-2026-12-25-01",
        ],
        &mut diagnostics,
    );
    forbid_contains(
        root,
        README,
        &["migrations `0043`–`0045`", "unreleased tree adds `0045`"],
        &mut diagnostics,
    );
    require_contains(
        root,
        RELEASE_NOTE,
        &["`0043`–`0044`", "Dated addendum"],
        &mut diagnostics,
    );
    forbid_contains(root, RELEASE_NOTE, &["`0043`–`0045`"], &mut diagnostics);
    let mut run_required = vec!["MODEL-2026-12-25-01", "six rows"];
    require_contains(root, RUN_CONTRACT, &run_required, &mut diagnostics);
    forbid_contains(
        root,
        RUN_CONTRACT,
        &["#857", "no tiered run has used v3", "no tiered run yet"],
        &mut diagnostics,
    );
    run_required.clear();
    require_contains(
        root,
        FULL_RUN,
        &["six seeded model baselines", "MODEL-2026-12-25-01"],
        &mut diagnostics,
    );
    forbid_contains(
        root,
        FULL_RUN,
        &[
            "five seeded model baselines",
            "four seeded model baselines",
            "default profile's four",
            "three seeded model baselines",
        ],
        &mut diagnostics,
    );
    let stalled = [
        "no tiered run",
        "never used v3",
        "no tiered run has used v3 yet",
    ];
    for path in [
        IMPROVEMENT_WORKFLOW,
        WORKFLOW_INDEX,
        ROLE_MANUAL,
        ROLE_INDEX,
        READINESS_DOC,
        READINESS_JSON,
    ] {
        forbid_contains(root, path, &stalled, &mut diagnostics);
    }
    require_contains(root, READINESS_DOC, &["strategy_dev"], &mut diagnostics);
    require_contains(root, READINESS_JSON, &["strategy_dev"], &mut diagnostics);
    forbid_contains(
        root,
        ROLE_MANUAL,
        &[
            "data/improvement/<date>/<run-id>/",
            "index.json` and `index.md`",
        ],
        &mut diagnostics,
    );
    match fs::read_to_string(root.join(CHANGELOG)) {
        Ok(text) => {
            let unreleased = text
                .split("## [2.6.0]")
                .nth(1)
                .and_then(|rest| rest.split("\n## ").next())
                .unwrap_or("");
            let lower = unreleased.to_lowercase();
            if !lower.contains("passwordless") || !lower.contains("account hub") {
                diagnostics.push(Diagnostic::path(
                    "status-records",
                    &root.join(CHANGELOG),
                    root,
                    "the 2.6.0 section does not record passwordless sign-in and the Account hub",
                ));
            }
        }
        Err(_) => diagnostics.push(Diagnostic::path(
            "status-records",
            &root.join(CHANGELOG),
            root,
            "CHANGELOG.md is missing",
        )),
    }
    diagnostics
}

fn require_contains(
    root: &Path,
    relative: &str,
    needles: &[&str],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let path = root.join(relative);
    let Ok(text) = fs::read_to_string(&path) else {
        diagnostics.push(Diagnostic::path(
            "status-records",
            &path,
            root,
            format!("{relative} is missing"),
        ));
        return;
    };
    for needle in needles {
        if !text.contains(needle) {
            diagnostics.push(Diagnostic::path(
                "status-records",
                &path,
                root,
                format!("{relative} does not state {needle:?}"),
            ));
        }
    }
}

fn forbid_contains(
    root: &Path,
    relative: &str,
    needles: &[&str],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let path = root.join(relative);
    let Ok(text) = fs::read_to_string(&path) else {
        diagnostics.push(Diagnostic::path(
            "status-records",
            &path,
            root,
            format!("{relative} is missing"),
        ));
        return;
    };
    let lower = text.to_lowercase();
    for needle in needles {
        if lower.contains(&needle.to_lowercase()) {
            diagnostics.push(Diagnostic::path(
                "status-records",
                &path,
                root,
                format!("{relative} still states stale {needle:?}"),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(root: &Path) {
        for relative in [README, RELEASE_NOTE, RUN_CONTRACT, FULL_RUN] {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("tree");
            let text = match relative {
                README => {
                    "migrations `0043`–`0047` including `0045`, `0046`, `0047` (MODEL-2026-12-25-01)\n"
                }
                RELEASE_NOTE => {
                    "existing forward-only migrations `0043`–`0044` are additive\nDated addendum\n"
                }
                RUN_CONTRACT => "six rows including MODEL-2026-12-25-01\n",
                FULL_RUN => {
                    "six seeded model baselines including MODEL-2026-12-25-01 and MODEL-2026-12-24-01\n"
                }
                _ => "",
            };
            fs::write(path, text).expect("fixture");
        }
        for relative in [
            IMPROVEMENT_WORKFLOW,
            WORKFLOW_INDEX,
            ROLE_MANUAL,
            ROLE_INDEX,
            READINESS_DOC,
            READINESS_JSON,
        ] {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("tree");
            fs::write(path, "v3 strategy_dev\n").expect("fixture");
        }
        fs::write(
            root.join(CHANGELOG),
            "## [Unreleased]\n\n### Changed\n\n- Dated correction: entries moved to 2.6.0.\n\n## [2.6.0] - 2026-12-31\n\n### Added\n\n- Passwordless email sign-in and the Account hub.\n\n## [1.0.0] - 2026-01-01\n",
        )
        .expect("changelog");
    }

    #[test]
    fn clean_records_pass() {
        let root =
            std::env::temp_dir().join(format!("qr-status-records-clean-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        clean(&root);
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_forbidden_content_input_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-status-records-missing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        clean(&root);
        fs::remove_file(root.join(IMPROVEMENT_WORKFLOW)).expect("remove workflow");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic
                    .message
                    .contains("improvement-workflow.md is missing")
            }),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn stale_release_and_status_statements_are_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-status-records-stale-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        clean(&root);
        fs::write(
            root.join(README),
            "migrations `0043`–`0045` belong to the release\n",
        )
        .expect("readme");
        fs::write(
            root.join(RUN_CONTRACT),
            "no tiered run has used v3; five rows; MODEL-2026-12-24-01\n",
        )
        .expect("run contract");
        fs::write(
            root.join(CHANGELOG),
            "## [Unreleased]\n\n### Added\n\n- Nothing.\n",
        )
        .expect("changelog");
        let diagnostics = check(&root);
        for needle in [
            "does not state",
            "stale \"no tiered run has used v3\"",
            "passwordless",
        ] {
            assert!(
                diagnostics.iter().any(|d| d.message.contains(needle)),
                "missing {needle:?}: {diagnostics:?}"
            );
        }
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
