//! Check that files embedded by the Rust build are present in the Docker build
//! context.
//!
//! A `cargo build` in the repository can read any file, so a missing Docker
//! `COPY` is invisible to the normal gate and fails only in a clean image
//! build. The checker resolves non-test `include_str!` and `include_bytes!`
//! paths and requires each one to be covered by a Dockerfile `COPY` source.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::report::Diagnostic;

/// The local secret and PKI trees that must never enter the build context.
const PRIVATE_CONTEXT_PATHS: [&str; 7] = [
    "secrets",
    "pki",
    "deploy/v3/secrets",
    "deploy/v3/pki",
    "deploy/multi-host/env",
    "deploy/multi-host/secrets.env",
    "deploy/multi-host/pki",
];

/// Check every embedded source path against the Dockerfile context, and check
/// that the ignore file excludes the local secret and PKI trees.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let root = &normalize(root);
    let dockerfile_path = root.join("Dockerfile");
    let Ok(dockerfile) = fs::read_to_string(&dockerfile_path) else {
        return vec![Diagnostic::path(
            "build-context",
            &dockerfile_path,
            root,
            "the Dockerfile is missing",
        )];
    };
    let ignore_path = root.join(".dockerignore");
    let ignore = fs::read_to_string(&ignore_path).unwrap_or_default();
    let mut diagnostics = Vec::new();
    for required in PRIVATE_CONTEXT_PATHS {
        if !ignore.lines().any(|line| {
            line.trim()
                .trim_start_matches('/')
                .trim_end_matches('/')
                .eq_ignore_ascii_case(required)
        }) {
            diagnostics.push(Diagnostic::path(
                "build-context",
                &ignore_path,
                root,
                format!("the build context does not exclude the private tree {required}"),
            ));
        }
    }
    let copies = copy_sources(&dockerfile);
    for source in rust_sources(root) {
        let Ok(text) = fs::read_to_string(&source) else {
            continue;
        };
        for (line, literal) in embedded_paths(&text) {
            let resolved = resolve(&source, &literal);
            let relative = match resolved.strip_prefix(root) {
                Ok(relative) => relative.to_path_buf(),
                Err(_) => {
                    diagnostics.push(Diagnostic::path(
                        "build-context",
                        &source,
                        root,
                        format!(
                            "line {line} embeds {literal}, which resolves outside the repository"
                        ),
                    ));
                    continue;
                }
            };
            if !resolved.is_file() {
                diagnostics.push(Diagnostic::path(
                    "build-context",
                    &source,
                    root,
                    format!("line {line} embeds {literal}, which does not exist"),
                ));
                continue;
            }
            // Test-only fixtures are compiled under `cargo test`, not into the
            // server binaries, and are outside the image build context.
            if relative.starts_with("tests") || relative.starts_with("data") {
                continue;
            }
            if !covered(&relative, &copies) {
                diagnostics.push(Diagnostic::path(
                    "build-context",
                    &source,
                    root,
                    format!(
                        "line {line} embeds {}, but the Dockerfile does not copy that path into the build context",
                        relative.display()
                    ),
                ));
            }
        }
    }
    diagnostics
}

/// One `COPY` source, relative to the build context.
fn copy_sources(dockerfile: &str) -> Vec<PathBuf> {
    let mut sources = Vec::new();
    for line in dockerfile.lines() {
        let line = line.trim();
        if !line.starts_with("COPY ") {
            continue;
        }
        let mut words = line.split_whitespace();
        let _ = words.next();
        let mut remaining: Vec<&str> = words.collect();
        while remaining.first().is_some_and(|word| word.starts_with("--")) {
            remaining.remove(0);
        }
        if remaining.len() < 2 {
            continue;
        }
        // The last token is the destination; every preceding token is a source.
        remaining.pop();
        for source in remaining {
            if source == "." || source.starts_with("--from") {
                continue;
            }
            sources.push(PathBuf::from(source.trim_end_matches('/')));
        }
    }
    sources
}

fn rust_sources(root: &Path) -> Vec<PathBuf> {
    let mut sources = Vec::new();
    let crates = root.join("crates");
    let Ok(entries) = fs::read_dir(&crates) else {
        return sources;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        // These crates are developer tooling or clients; the server image does
        // not compile them, so their embedded files are outside its context.
        if matches!(
            name,
            "quantrule-governance" | "quantrule-deploy" | "quantrule-shell"
        ) {
            continue;
        }
        collect_rust(&path, &mut sources);
    }
    sources
}

fn collect_rust(directory: &Path, sources: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            // Integration tests and their fixtures are not compiled into the
            // release binaries and are not part of the image build context.
            if path.file_name().is_some_and(|name| name == "tests") {
                continue;
            }
            collect_rust(&path, sources);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            sources.push(path);
        }
    }
}

/// Return the line number and literal of every simple embedded path.
fn embedded_paths(text: &str) -> Vec<(usize, String)> {
    let mut paths = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for marker in ["include_str!", "include_bytes!"] {
            let Some(start) = line.find(marker) else {
                continue;
            };
            let rest = &line[start + marker.len()..];
            let Some(open) = rest.find('"') else {
                continue;
            };
            let after = &rest[open + 1..];
            let Some(close) = after.find('"') else {
                continue;
            };
            paths.push((index + 1, after[..close].to_owned()));
        }
    }
    paths
}

fn resolve(source: &Path, literal: &str) -> PathBuf {
    let parent = source.parent().unwrap_or_else(|| Path::new("."));
    normalize(&parent.join(literal))
}

fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                result.pop();
            }
            Component::CurDir => {}
            other => result.push(other),
        }
    }
    result
}

fn covered(relative: &Path, copies: &[PathBuf]) -> bool {
    copies.iter().any(|copy| {
        relative == copy
            || relative.starts_with(copy)
            || copy == Path::new(".")
            || copy == Path::new("./")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("qr-build-context-{}-{tag}", std::process::id()))
    }

    fn write(root: &Path, dockerfile: &str, embedded: &str) {
        let _ = fs::remove_dir_all(root);
        fs::create_dir_all(root.join("crates/demo/src")).expect("tree");
        fs::create_dir_all(root.join("contracts")).expect("contracts");
        fs::write(root.join("contracts/programme.json"), "{}").expect("contract");
        fs::write(root.join("Dockerfile"), dockerfile).expect("dockerfile");
        fs::write(
            root.join(".dockerignore"),
            "secrets\npki\ndeploy/v3/secrets\ndeploy/v3/pki\ndeploy/multi-host/env\ndeploy/multi-host/secrets.env\ndeploy/multi-host/pki\n",
        )
        .expect("dockerignore");
        fs::write(
            root.join("crates/demo/src/lib.rs"),
            format!("const X: &str = include_str!(\"{embedded}\");\n"),
        )
        .expect("source");
    }

    #[test]
    fn a_missing_docker_copy_is_reported() {
        let root = root("missing");
        write(
            &root,
            "FROM scratch\nCOPY crates ./crates\n",
            "../../../contracts/programme.json",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("does not copy"))
        );
    }

    #[test]
    fn a_copied_directory_is_accepted() {
        let root = root("copied");
        write(
            &root,
            "FROM scratch\nCOPY crates ./crates\nCOPY contracts ./contracts\n",
            "../../../contracts/programme.json",
        );
        assert!(check(&root).is_empty());
    }

    #[test]
    fn a_private_tree_missing_from_the_ignore_file_is_reported() {
        let root = root("private");
        write(
            &root,
            "FROM scratch\nCOPY crates ./crates\nCOPY contracts ./contracts\n",
            "../../../contracts/programme.json",
        );
        fs::write(root.join(".dockerignore"), "secrets\npki\n").expect("dockerignore");
        let diagnostics = check(&root);
        for required in [
            "deploy/v3/secrets",
            "deploy/v3/pki",
            "deploy/multi-host/env",
            "deploy/multi-host/secrets.env",
            "deploy/multi-host/pki",
        ] {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.message.contains(required)),
                "{required}: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn the_repository_dockerfile_covers_the_embedded_programme_record() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let diagnostics = check(&repo);
        assert!(
            diagnostics.is_empty(),
            "{}",
            diagnostics
                .iter()
                .map(|diagnostic| diagnostic.message.clone())
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}
