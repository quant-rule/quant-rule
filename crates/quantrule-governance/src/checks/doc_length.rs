//! Check the length caps for current living documents.
//!
//! The caps come from `AGENTS.md` section 5. A document is current when it lives
//! in a dated folder at or after the cutoff, when its header says `Current` and
//! names an update at or after the cutoff, or when its kind is a living
//! contract (`docs/design.md` and `docs/workflows`). A historical, deprecated,
//! superseded, or retired document is never checked.

use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

const INDEX_CAP: usize = 330;
const REFERENCE_CAP: usize = 330;
const DEFAULT_ARCHITECTURE: usize = 170;
const ADR_CAP: usize = 110;
const TUTORIAL_CAP: usize = 200;
const CURRENT_FROM: &str = "2026-11-12";

/// Documents that are still current but exceed the reference cap. Each entry is
/// a recorded exception under AUD-2026-12-12-104 option C.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "docs/config/2026-11-06/engine-artifacts.md",
        "one stage-by-stage artifact contract; splitting it would duplicate the shared input/output tables with the gateway and worker references",
    ),
    (
        "docs/registry/indicators.md",
        "one generated indicator, event, and parameter table; splitting it would break the one-row-per-entry generated index",
    ),
];

/// Check the living document set and every current reference document.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut targets = Vec::new();
    for (reference, cap) in [
        ("docs/README.md", INDEX_CAP),
        ("docs/releases/README.md", INDEX_CAP),
        ("docs/design.md", REFERENCE_CAP),
        ("docs/workflows/run-contract.md", REFERENCE_CAP),
        ("docs/registry/README.md", REFERENCE_CAP),
        ("docs/registry/history.md", REFERENCE_CAP),
        ("docs/registry/indicators.md", REFERENCE_CAP),
        ("docs/port-parity/README.md", REFERENCE_CAP),
        ("docs/improvement/README.md", REFERENCE_CAP),
        ("docs/improvement/baselines.md", REFERENCE_CAP),
        ("docs/improvement/INVALIDATIONS.md", REFERENCE_CAP),
        ("docs/improvement/programmes.md", REFERENCE_CAP),
        ("docs/audits/README.md", INDEX_CAP),
        ("docs/refactors/README.md", INDEX_CAP),
        ("docs/roles/README.md", INDEX_CAP),
        ("docs/model/README.md", INDEX_CAP),
        ("docs/config/README.md", INDEX_CAP),
        ("docs/assessments/README.md", INDEX_CAP),
        ("docs/adr/README.md", INDEX_CAP),
    ] {
        let path = root.join(reference);
        if path.is_file() {
            targets.push((path, cap));
        }
    }
    let architecture = root.join("docs/architecture");
    if let Ok(entries) = fs::read_dir(&architecture) {
        let mut paths: Vec<_> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
            .collect();
        paths.sort();
        for path in paths {
            targets.push((path, DEFAULT_ARCHITECTURE));
        }
    }
    for (kind, cap) in [("config", REFERENCE_CAP), ("model", REFERENCE_CAP)] {
        collect_current(root, kind, cap, false, &mut targets);
    }
    collect_current(root, "manual", INDEX_CAP, true, &mut targets);
    // The workflow contracts are living documents: the index requires every
    // entry to carry `Status: Current`, so the folder date is not the filter.
    collect_current(root, "workflows", REFERENCE_CAP, true, &mut targets);
    for (kind, cap) in [("adr", ADR_CAP), ("tutorials", TUTORIAL_CAP)] {
        collect_current(root, kind, cap, false, &mut targets);
    }
    targets.sort_by(|left, right| left.0.cmp(&right.0));
    targets.dedup_by(|left, right| left.0 == right.0);

    let mut diagnostics = Vec::new();
    for (path, cap) in targets {
        if EXCEPTIONS
            .iter()
            .any(|(exception, _)| path.ends_with(exception))
        {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            diagnostics.push(Diagnostic::path("doc-length", &path, root, "cannot read"));
            continue;
        };
        let lines = text.lines().count();
        if lines > cap {
            diagnostics.push(Diagnostic::path(
                "doc-length",
                &path,
                root,
                format!("{lines} lines, cap {cap}"),
            ));
        }
    }
    diagnostics
}

fn collect_current(
    root: &Path,
    kind: &str,
    cap: usize,
    living: bool,
    targets: &mut Vec<(PathBuf, usize)>,
) {
    let base = root.join("docs").join(kind);
    let mut paths = Vec::new();
    collect_markdown(&base, &mut paths);
    paths.sort();
    for path in paths {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        if living || current_document(&path, &text, root) {
            targets.push((path, cap));
        }
    }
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

/// Whether a document is current by folder date, or by a current header update.
fn current_document(path: &Path, text: &str, root: &Path) -> bool {
    let header: String = text
        .lines()
        .take(10)
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if ["historical", "deprecated", "superseded", "retired"]
        .iter()
        .any(|status| header.contains(&format!("status: {status}")))
    {
        return false;
    }
    if current_since(path, root) {
        return true;
    }
    header.contains("status: current")
        && dates(&header)
            .into_iter()
            .any(|date| date.as_str() >= CURRENT_FROM)
}

fn dates(header: &str) -> Vec<String> {
    let bytes = header.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index + 10 <= bytes.len() {
        let date = &bytes[index..index + 10];
        if date[4] == b'-'
            && date[7] == b'-'
            && date
                .iter()
                .enumerate()
                .all(|(position, byte)| matches!(position, 4 | 7) || byte.is_ascii_digit())
        {
            found.push(String::from_utf8_lossy(date).into_owned());
            index += 10;
        } else {
            index += 1;
        }
    }
    found
}

fn current_since(path: &Path, root: &Path) -> bool {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .any(|part| {
            part.len() == 10
                && part.as_bytes().get(4) == Some(&b'-')
                && part.as_bytes().get(7) == Some(&b'-')
                && part >= CURRENT_FROM
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "qr-governance-doc-length-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("tree");
        root
    }

    #[test]
    fn an_architecture_file_over_the_cap_is_reported() {
        let root = root("architecture");
        fs::create_dir_all(root.join("docs/architecture")).expect("tree");
        fs::write(
            root.join("docs/architecture/long.md"),
            "line\n".repeat(DEFAULT_ARCHITECTURE + 1),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("cap 170"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn the_former_reference_overrides_no_longer_apply_to_architecture_docs() {
        for name in ["http-api.md", "command-surface.md"] {
            let root = root(&format!("override-{name}"));
            fs::create_dir_all(root.join("docs/architecture")).expect("tree");
            fs::write(
                root.join("docs/architecture").join(name),
                "line\n".repeat(DEFAULT_ARCHITECTURE + 1),
            )
            .expect("fixture");
            let diagnostics = check(&root);
            assert_eq!(diagnostics.len(), 1, "{name}: {diagnostics:?}");
            assert!(diagnostics[0].message.contains("cap 170"), "{name}");
            fs::remove_dir_all(&root).expect("cleanup");
        }
    }

    #[test]
    fn a_manual_chapter_over_the_reference_cap_is_reported() {
        let root = root("manual");
        fs::create_dir_all(root.join("docs/manual")).expect("tree");
        fs::write(
            root.join("docs/manual/long.md"),
            "line\n".repeat(INDEX_CAP + 1),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("cap 330"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_current_config_document_over_the_cap_is_reported() {
        let root = root("config");
        fs::create_dir_all(root.join("docs/config/2026-12-01")).expect("tree");
        fs::write(
            root.join("docs/config/2026-12-01/long.md"),
            "line\n".repeat(REFERENCE_CAP + 1),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("cap 330"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_old_folder_with_a_current_header_update_is_checked() {
        let root = root("updated");
        fs::create_dir_all(root.join("docs/config/2026-11-01")).expect("tree");
        fs::write(
            root.join("docs/config/2026-11-01/long.md"),
            format!(
                "- Status: Current; updated 2026-11-16\n{}",
                "line\n".repeat(REFERENCE_CAP + 1)
            ),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("cap 330"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_historical_config_document_is_exempt() {
        let root = root("historical");
        fs::create_dir_all(root.join("docs/config/2026-11-01")).expect("tree");
        fs::write(
            root.join("docs/config/2026-11-01/old.md"),
            format!(
                "- Status: Historical\n{}",
                "line\n".repeat(REFERENCE_CAP + 1)
            ),
        )
        .expect("fixture");
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_living_reference_document_over_the_cap_is_reported() {
        let root = root("living");
        fs::create_dir_all(root.join("docs/port-parity")).expect("tree");
        fs::write(
            root.join("docs/port-parity/README.md"),
            "line\n".repeat(REFERENCE_CAP + 1),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert!(diagnostics[0].message.contains("cap 330"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn the_generated_registry_table_has_a_recorded_exception() {
        let root = root("registry-table");
        fs::create_dir_all(root.join("docs/registry")).expect("tree");
        fs::write(
            root.join("docs/registry/indicators.md"),
            "line\n".repeat(REFERENCE_CAP + 1),
        )
        .expect("fixture");
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_historical_adr_is_exempt() {
        let root = root("adr");
        fs::create_dir_all(root.join("docs/adr/2026-01-01")).expect("tree");
        fs::write(
            root.join("docs/adr/2026-01-01/old.md"),
            "line\n".repeat(ADR_CAP + 1),
        )
        .expect("fixture");
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
