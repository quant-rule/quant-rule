//! Fail when a committed source, tooling, or CI file carries a live-looking secret.
//!
//! This is a deterministic pattern guard, not a substitute for secret scanning
//! in the hosting environment. Test fixtures with explicit placeholder words
//! and documentation examples are excluded; private keys are covered by the
//! `private-keys` checker.

use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

const SOURCE_ROOTS: [&str; 8] = [
    "crates", "apps", "docker", "tools", "deploy", ".github", "tests", "config",
];
const SOURCE_EXTENSIONS: [&str; 10] = [
    "rs", "sh", "ts", "js", "svelte", "css", "yml", "yaml", "json", "toml",
];
const SKIP: [&str; 8] = [
    "node_modules",
    "target",
    "__pycache__",
    ".venv",
    "venv",
    "dist",
    "test-results",
    ".git",
];

/// Scan the repository source/tooling/CI trees for live-looking secrets.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut files = Vec::new();
    for top in SOURCE_ROOTS {
        collect(&root.join(top), &mut files);
    }
    files.sort();
    files.dedup();
    let mut diagnostics = Vec::new();
    for path in files {
        if !is_source(&path) {
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if relative == "crates/quantrule-governance/src/checks/secret_scan.rs" {
            // The checker source carries the pattern definitions and fixtures.
            continue;
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.len() > 2 * 1024 * 1024 {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            if let Some(kind) = secret_pattern(line) {
                diagnostics.push(Diagnostic::line(
                    "secret-scan",
                    &path,
                    root,
                    index + 1,
                    format!("possible committed secret pattern: {kind}"),
                ));
            }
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
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if path.is_dir() {
            if !SKIP.contains(&name) {
                collect(&path, found);
            }
        } else {
            found.push(path);
        }
    }
}

fn is_source(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| SOURCE_EXTENSIONS.contains(&extension))
}

fn placeholder(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    [
        "fixture",
        "example",
        "sample",
        "placeholder",
        "redacted",
        "sentinel",
        "test",
    ]
    .iter()
    .any(|word| lower.contains(word))
}

fn followed_by(line: &str, marker: &str, minimum: usize, allowed: fn(char) -> bool) -> bool {
    let Some(index) = line.find(marker) else {
        return false;
    };
    let rest = &line[index + marker.len()..];
    let length = rest.chars().take_while(|ch| allowed(*ch)).count();
    length >= minimum
}

fn alnum_underscore(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-')
}

fn secret_pattern(line: &str) -> Option<&'static str> {
    if placeholder(line) {
        return None;
    }
    if followed_by(line, "AKIA", 16, |ch| {
        ch.is_ascii_uppercase() || ch.is_ascii_digit()
    }) {
        return Some("AWS access key id shape");
    }
    if followed_by(line, "ghp_", 30, alnum_underscore)
        || followed_by(line, "github_pat_", 20, alnum_underscore)
    {
        return Some("GitHub token shape");
    }
    if followed_by(line, "sk-", 24, alnum_underscore) {
        return Some("API key shape");
    }
    for prefix in ["qrl_", "qrs_", "qra_"] {
        if followed_by(line, prefix, 24, alnum_underscore) {
            return Some("QuantRule raw credential shape");
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_looking_tokens_are_reported_but_placeholders_are_not() {
        let root = std::env::temp_dir().join(format!("qr-secret-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("config")).expect("tree");
        fs::write(
            root.join("config/leak.json"),
            "{\"token\":\"qrs_abcdefghijklmnopqrstuvwxyz0123456789\"}\n",
        )
        .expect("leak");
        fs::write(
            root.join("config/safe.json"),
            "{\"token\":\"qrs_fixture_example_0123456789abcdef\"}\n",
        )
        .expect("safe");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with("leak.json")),
            "{diagnostics:?}"
        );
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with("safe.json")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn cloud_key_shapes_are_reported() {
        assert!(secret_pattern("aws_access_key_id = AKIA1234567890ABCDEF").is_some());
        assert!(secret_pattern("token: ghp_0123456789abcdefghijklmnopqrstuvwxyz").is_some());
        assert!(secret_pattern("token: qrl_abcdefghijklmnopqrstuvwxyz0123456789").is_some());
        assert!(secret_pattern("token: qrl_fixture_example_0123456789").is_none());
    }
}
