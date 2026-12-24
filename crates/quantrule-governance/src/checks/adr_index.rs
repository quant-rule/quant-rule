//! Check that every architecture decision record is listed in the index.
//!
//! The index is the human lookup surface; a record that is not listed is
//! invisible even though the file exists.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

const INDEX: &str = "docs/adr/README.md";
const ROOT: &str = "docs/adr";

/// Check the ADR index against the dated decision files.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let index_path = root.join(INDEX);
    let Ok(text) = fs::read_to_string(&index_path) else {
        return vec![Diagnostic::path(
            "adr-index",
            &index_path,
            root,
            "docs/adr/README.md is missing",
        )];
    };
    let mut diagnostics = Vec::new();
    let mut files = Vec::new();
    collect(&root.join(ROOT), &mut files);
    files.sort();
    let files: BTreeSet<String> = files
        .iter()
        .filter_map(|path| path.strip_prefix(root).ok())
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .filter(|path| path.ends_with(".md"))
        .collect();
    let mut listed: BTreeMap<String, usize> = BTreeMap::new();
    for (number, line) in text.lines().enumerate() {
        let Some(rest) = line.strip_prefix('|') else {
            continue;
        };
        for cell in rest.split('|') {
            let trimmed = cell.trim().trim_matches('`');
            if trimmed.starts_with("docs/adr/") && trimmed.ends_with(".md") {
                *listed.entry(trimmed.to_owned()).or_default() += 1;
                let _ = number;
            }
        }
    }
    for path in &files {
        if !listed.contains_key(path) {
            diagnostics.push(Diagnostic::path(
                "adr-index",
                &index_path,
                root,
                format!("ADR {path} is not listed in the index"),
            ));
        }
    }
    for (path, count) in &listed {
        if !files.contains(path) {
            diagnostics.push(Diagnostic::path(
                "adr-index",
                &index_path,
                root,
                format!("the index lists missing ADR {path}"),
            ));
        }
        if *count > 1 {
            diagnostics.push(Diagnostic::path(
                "adr-index",
                &index_path,
                root,
                format!("the index lists {path} {count} times"),
            ));
        }
    }
    diagnostics
}

fn collect(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            let name = path.file_name().and_then(|name| name.to_str());
            if name != Some("README.md") {
                found.push(path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("qr-adr-index-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/adr/2026-12-01")).expect("tree");
        fs::write(root.join("docs/adr/2026-12-01/first.md"), "# First\n").expect("adr");
        root
    }

    #[test]
    fn a_complete_index_passes() {
        let root = fixture("complete");
        fs::write(
            root.join("docs/adr/README.md"),
            "| Decision | Status | Path |\n|---|---|---|\n| First | Accepted | `docs/adr/2026-12-01/first.md` |\n",
        )
        .expect("index");
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn missing_and_stale_rows_are_reported() {
        let root = fixture("drift");
        fs::write(
            root.join("docs/adr/README.md"),
            "| Decision | Status | Path |\n|---|---|---|\n| Old | Accepted | `docs/adr/2026-12-01/old.md` |\n",
        )
        .expect("index");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("is not listed in the index")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("missing ADR")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
