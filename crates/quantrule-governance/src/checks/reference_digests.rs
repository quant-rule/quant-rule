//! Check that the end-to-end tutorial and full-run workflow agree on the
//! current reference canonical digest.

use std::fs;
use std::path::Path;

use crate::report::Diagnostic;

const TUTORIAL: &str = "docs/tutorials/2026-11-17/end-to-end-verification.md";
const FULL_RUN: &str = "docs/workflows/full-run.md";

/// Check the current reference digest and verification command in both docs.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let tutorial_path = root.join(TUTORIAL);
    let full_run_path = root.join(FULL_RUN);
    let (Ok(tutorial), Ok(full_run)) = (
        fs::read_to_string(&tutorial_path),
        fs::read_to_string(&full_run_path),
    ) else {
        return vec![Diagnostic::path(
            "reference-digests",
            &tutorial_path,
            root,
            "the end-to-end tutorial or full-run workflow is missing",
        )];
    };
    let mut diagnostics = Vec::new();
    let tutorial_digest = current_tutorial_digest(&tutorial);
    let full_run_digest = full_run_current_digest(&full_run);
    let Some(tutorial_digest) = tutorial_digest else {
        diagnostics.push(Diagnostic::path(
            "reference-digests",
            &tutorial_path,
            root,
            "the tutorial has no current canonical digest row",
        ));
        return diagnostics;
    };
    let Some(full_run_digest) = full_run_digest else {
        diagnostics.push(Diagnostic::path(
            "reference-digests",
            &full_run_path,
            root,
            "the full-run workflow has no v4 canonical digest row",
        ));
        return diagnostics;
    };
    if !is_full_digest(&tutorial_digest) {
        diagnostics.push(Diagnostic::path(
            "reference-digests",
            &tutorial_path,
            root,
            format!("the current tutorial digest is not 64 hex characters: {tutorial_digest}"),
        ));
    }
    let full_prefix = full_run_digest.strip_prefix("sha256:").unwrap_or("");
    if full_prefix.len() < 8 || !full_prefix.chars().all(|c| c.is_ascii_hexdigit()) {
        diagnostics.push(Diagnostic::path(
            "reference-digests",
            &full_run_path,
            root,
            format!("the v4 digest prefix is malformed: {full_run_digest}"),
        ));
    }
    if !tutorial_digest.starts_with(&full_run_digest) {
        diagnostics.push(Diagnostic::path(
            "reference-digests",
            &tutorial_path,
            root,
            format!(
                "the tutorial digest {tutorial_digest} does not match the full-run v4 prefix {full_run_digest}"
            ),
        ));
    }
    for marker in [
        format!("make verify EXPECTED={tutorial_digest}"),
        format!("verified {tutorial_digest}"),
    ] {
        if !tutorial.contains(&marker) {
            diagnostics.push(Diagnostic::path(
                "reference-digests",
                &tutorial_path,
                root,
                format!("the tutorial does not contain the current example {marker:?}"),
            ));
        }
    }
    let full_v5 = full_run_prefix(&full_run, "v5 canonical digest");
    match full_v5 {
        Some(v5) if v5 != full_run_digest => {}
        Some(v5) => diagnostics.push(Diagnostic::path(
            "reference-digests",
            &full_run_path,
            root,
            format!("the v4 and v5 reference prefixes are both {v5}"),
        )),
        None => diagnostics.push(Diagnostic::path(
            "reference-digests",
            &full_run_path,
            root,
            "the full-run workflow has no v5 canonical digest row",
        )),
    }
    diagnostics
}

fn current_tutorial_digest(text: &str) -> Option<String> {
    let start = text.find("The current reference digest")?;
    let rest = &text[start..];
    let end = rest
        .find("The earlier")
        .or_else(|| rest.find("The 2026-11-17 reference"))
        .unwrap_or(rest.len());
    let current = &rest[..end];
    let value = row_value(current, "Canonical digest")?;
    Some(digest_token(value)?.to_owned())
}

fn full_run_current_digest(text: &str) -> Option<String> {
    let start = text.find("## 7. Expected values")?;
    let rest = &text[start + 1..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    full_run_prefix(&rest[..end], "v4 canonical digest")
}

fn full_run_prefix(text: &str, label: &str) -> Option<String> {
    let value = row_value(text, label)?;
    digest_token(value).map(str::to_owned)
}

fn row_value<'a>(text: &'a str, label: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let rest = line.strip_prefix('|')?;
        let mut cells = rest.split('|');
        let name = cells.next()?.trim();
        if name != label {
            return None;
        }
        cells.next()
    })
}

fn digest_token(value: &str) -> Option<&str> {
    let start = value.find("sha256:")?;
    let rest = &value[start..];
    let after_prefix = &rest["sha256:".len()..];
    let end = after_prefix
        .find(|ch: char| !ch.is_ascii_hexdigit())
        .unwrap_or(after_prefix.len());
    Some(&rest[.."sha256:".len() + end])
}

fn is_full_digest(value: &str) -> bool {
    value
        .strip_prefix("sha256:")
        .is_some_and(|hex| hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str, tutorial_digest: &str, full_prefix: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "qr-reference-digests-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/tutorials/2026-11-17")).expect("tree");
        fs::create_dir_all(root.join("docs/workflows")).expect("tree");
        fs::write(
            root.join(TUTORIAL),
            format!(
                "The current reference digest:\n\n| Reference | Value |\n|---|---|\n| Canonical digest | `{tutorial_digest}` |\n\nThe 2026-11-17 reference is historical:\n\n```bash\nmake verify EXPECTED={tutorial_digest}\n```\n\n```text\nverified {tutorial_digest}\n```\n"
            ),
        )
        .expect("tutorial");
        fs::write(
            root.join(FULL_RUN),
            format!(
                "## 7. Expected values\n\n| Evidence | Expected |\n|---|---|\n| v4 canonical digest | `{full_prefix}…`, unchanged |\n| v5 canonical digest | `sha256:adfe547a…`, unchanged |\n\n## 8. Next\n"
            ),
        )
        .expect("full run");
        root
    }

    #[test]
    fn matching_references_pass() {
        let digest = "sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6";
        let root = fixture("match", digest, "sha256:91a7aee3");
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_mismatched_prefix_is_reported() {
        let digest = "sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6";
        let root = fixture("mismatch", digest, "sha256:deadbeef");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("does not match the full-run")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
