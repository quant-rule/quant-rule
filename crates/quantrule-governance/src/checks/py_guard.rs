//! Fail when the repository code, tooling, or CI carries Python.

use std::fs;
use std::path::{Path, PathBuf};

use crate::report::Diagnostic;

const SOURCE_ROOTS: [&str; 8] = [
    "crates", "apps", "docker", "tools", "deploy", ".github", "tests", "config",
];
const SOURCE_EXTENSIONS: [&str; 10] = [
    "rs", "sh", "ts", "js", "svelte", "css", "yml", "yaml", "json", "toml",
];
const ROOT_FILES: [&str; 3] = ["Dockerfile", "Dockerfile.release", "Makefile"];
const SKIP: [&str; 10] = [
    "node_modules",
    "target",
    "__pycache__",
    ".venv",
    "venv",
    "dist",
    "test-results",
    "playwright-report",
    "blob-report",
    ".git",
];
/// Check the repository source, tooling, and CI trees for `.py` files and
/// interpreter references. Documentation is excluded by extension, and only
/// the specific no-Python guard lines are line-exempt.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut python_files = Vec::new();
    collect_python(root, &mut python_files);
    python_files.sort();
    for path in python_files {
        diagnostics.push(Diagnostic::path(
            "py-guard",
            &path,
            root,
            "Python file in the repository tree",
        ));
    }
    let mut r_files = Vec::new();
    collect_r_files(root, &mut r_files);
    r_files.sort();
    for path in r_files {
        diagnostics.push(Diagnostic::path(
            "py-guard",
            &path,
            root,
            "R script in the repository tree",
        ));
    }
    let mut source_files = Vec::new();
    for top in SOURCE_ROOTS {
        collect_files(&root.join(top), &mut source_files);
    }
    for name in ROOT_FILES {
        let path = root.join(name);
        if path.is_file() {
            source_files.push(path);
        }
    }
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            if path.is_file()
                && name.starts_with("compose.")
                && path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| matches!(extension, "yml" | "yaml"))
            {
                source_files.push(path);
            }
        }
    }
    source_files.retain(|path| is_source(path));
    source_files.sort();
    source_files.dedup();
    for path in source_files {
        let name = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.len() > 2 * 1024 * 1024 {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        if bytes[..bytes.len().min(4096)].contains(&0) {
            continue;
        }
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            if let Some(found) = interpreter_reference(line) {
                if line_exception(&name, line) {
                    continue;
                }
                diagnostics.push(Diagnostic::line(
                    "py-guard",
                    &path,
                    root,
                    index + 1,
                    format!("Python interpreter reference {found:?}"),
                ));
            }
            if name != "crates/quantrule-governance/src/checks/py_guard.rs"
                && rscript_reference(line)
            {
                diagnostics.push(Diagnostic::line(
                    "py-guard",
                    &path,
                    root,
                    index + 1,
                    "Rscript interpreter reference",
                ));
            }
        }
    }
    diagnostics
}

/// Only exact guard statements in the no-Python image checks are exempt.
/// Any new interpreter invocation in those files is reported.
fn line_exception(path: &str, line: &str) -> bool {
    let runtime = ["py", "thon"].concat();
    let runtime3 = format!("{runtime}3");
    match path {
        "docker/check-no-python.sh" => {
            line.trim_start().starts_with('#')
                || line.contains(&format!("for name in {runtime} {runtime3}; do"))
                || line.contains(&format!("-name '{runtime}*'"))
                || line.contains(&format!("image {runtime} gate ok"))
        }
        ".github/workflows/release.yml" => {
            line.trim()
                == format!(
                    "if docker run --rm \"$REF\" sh -c 'command -v {runtime3} || command -v bun'; then"
                )
        }
        _ => false,
    }
}

fn collect_python(directory: &Path, found: &mut Vec<PathBuf>) {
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
                collect_python(&path, found);
            }
        } else if name.ends_with(".py") {
            found.push(path);
        }
    }
}

fn collect_r_files(directory: &Path, found: &mut Vec<PathBuf>) {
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
                collect_r_files(&path, found);
            }
        } else if name.ends_with(".R") || name.ends_with(".Rmd") {
            found.push(path);
        }
    }
}

fn rscript_reference(line: &str) -> bool {
    for (index, _) in line.match_indices("Rscript") {
        let before = line[..index].chars().next_back();
        let after = line[index + "Rscript".len()..].chars().next();
        let boundary = |ch: Option<char>| {
            ch.is_none_or(|value| {
                !(value.is_ascii_alphanumeric() || matches!(value, '_' | '.' | '-'))
            })
        };
        if boundary(before) && boundary(after) {
            return true;
        }
    }
    false
}

fn is_source(path: &Path) -> bool {
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| SOURCE_EXTENSIONS.contains(&extension))
    {
        return true;
    }
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| ROOT_FILES.contains(&name))
}

fn collect_files(directory: &Path, found: &mut Vec<PathBuf>) {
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
                collect_files(&path, found);
            }
        } else {
            found.push(path);
        }
    }
}

fn interpreter_reference(line: &str) -> Option<String> {
    let needle = ["py", "thon"].concat();
    let mut start = 0;
    while let Some(index) = line[start..].find(&needle) {
        let absolute = start + index;
        let before = line[..absolute].chars().next_back();
        if before.is_some_and(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-')) {
            start = absolute + 6;
            continue;
        }
        let mut end = absolute + 6;
        if line[end..].starts_with('3') {
            end += 1;
        }
        if line[end..].starts_with('.') {
            let digits_end = line[end + 1..]
                .find(|ch: char| !ch.is_ascii_digit())
                .map_or(line.len(), |offset| end + 1 + offset);
            if digits_end > end + 1 {
                end = digits_end;
            }
        }
        let after = line[end..].chars().next();
        if after.is_none_or(|ch| !(ch.is_ascii_alphanumeric() || ch == '_')) {
            return Some(line[absolute..end].to_owned());
        }
        start = absolute + 6;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_python_file_in_the_product_tree_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-py-guard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/demo")).expect("tree");
        fs::write(root.join("crates/demo/bad.py"), "print('x')\n").expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("Python file"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_python_file_under_tools_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-py-guard-ok-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools")).expect("tree");
        fs::write(root.join("tools/check.py"), "print('x')\n").expect("fixture");
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("Python file"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_tooling_interpreter_reference_is_reported() {
        let runtime = ["py", "thon"].concat();
        let runtime3 = format!("{runtime}3");
        let root =
            std::env::temp_dir().join(format!("qr-py-guard-tools-ref-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools")).expect("tree");
        std::fs::write(
            root.join("tools/check.sh"),
            format!("#!/bin/sh\n{runtime3} tools/check.py\n"),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.path.ends_with("tools/check.sh") && d.message.contains(&runtime3)),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_ci_interpreter_reference_is_reported() {
        let runtime = ["py", "thon"].concat();
        let runtime3 = format!("{runtime}3");
        let root = std::env::temp_dir().join(format!("qr-py-guard-ci-ref-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".github/workflows")).expect("tree");
        std::fs::write(
            root.join(".github/workflows/ci.yml"),
            format!("run: {runtime3} check\n"),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|d| {
                d.path.ends_with(".github/workflows/ci.yml") && d.message.contains(&runtime3)
            }),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn documentation_and_line_scoped_guards_are_not_reported() {
        let runtime = ["py", "thon"].concat();
        let runtime3 = format!("{runtime}3");
        let root = std::env::temp_dir().join(format!("qr-py-guard-allow-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs")).expect("docs tree");
        fs::create_dir_all(root.join("tools")).expect("tools tree");
        fs::create_dir_all(root.join(".github/workflows")).expect("ci tree");
        fs::create_dir_all(root.join("docker")).expect("docker tree");
        std::fs::write(
            root.join("docs/guide.md"),
            format!("{runtime3} tools/run.py\n"),
        )
        .expect("docs fixture");
        std::fs::write(
            root.join("tools/README.md"),
            format!("qr-governance guard {runtime}\n"),
        )
        .expect("readme fixture");
        let release_guard = format!(
            "if docker run --rm \"$REF\" sh -c 'command -v {runtime3} || command -v bun'; then\n"
        );
        let script_guard = format!("for name in {runtime} {runtime3}; do\n");
        std::fs::write(root.join(".github/workflows/release.yml"), &release_guard)
            .expect("ci fixture");
        std::fs::write(root.join("docker/check-no-python.sh"), &script_guard)
            .expect("guard fixture");
        assert!(check(&root).is_empty());

        std::fs::write(
            root.join(".github/workflows/release.yml"),
            format!("{release_guard}run: {runtime3} tools/run.py\n"),
        )
        .expect("ci regression");
        std::fs::write(
            root.join("docker/check-no-python.sh"),
            format!("{script_guard}{runtime3} tools/run.py\n"),
        )
        .expect("script regression");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic
                .path
                .ends_with(".github/workflows/release.yml")
                && diagnostic.message.contains(&runtime3)),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics.iter().any(|diagnostic| diagnostic
                .path
                .ends_with("docker/check-no-python.sh")
                && diagnostic.message.contains(&runtime3)),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_python_invocation_in_a_root_compose_file_is_reported() {
        let runtime = ["py", "thon"].concat();
        let runtime3 = format!("{runtime}3");
        let root = std::env::temp_dir().join(format!("qr-py-guard-compose-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("tree");
        std::fs::write(
            root.join("compose.yaml"),
            format!("services:\n  demo:\n    command: {runtime3} tools/run.py\n"),
        )
        .expect("compose fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with("compose.yaml")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn root_tests_and_config_interpreter_references_are_reported() {
        let runtime = ["py", "thon"].concat();
        let runtime3 = format!("{runtime}3");
        let root = std::env::temp_dir().join(format!("qr-py-guard-root-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tests")).expect("tests tree");
        fs::create_dir_all(root.join("config")).expect("config tree");
        fs::write(
            root.join("tests/run.sh"),
            format!("{runtime3} tests/run.py\n"),
        )
        .expect("test fixture");
        fs::write(
            root.join("config/run.json"),
            format!("{{\"command\": \"{runtime3}\"}}\n"),
        )
        .expect("config fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with("tests/run.sh")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with("config/run.json")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_absolute_interpreter_path_is_reported() {
        let runtime = ["py", "thon"].concat();
        let runtime3 = format!("{runtime}3");
        assert!(
            interpreter_reference(&format!("/usr/bin/{runtime3} tools/run.py")).is_some(),
            "an absolute interpreter path was not detected"
        );
        let root = std::env::temp_dir().join(format!("qr-py-guard-abs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools")).expect("tree");
        fs::write(
            root.join("tools/abs.sh"),
            format!("#!/bin/sh\n/usr/bin/{runtime3} tools/run.py\n"),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with("tools/abs.sh")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_release_guard_line_with_another_invocation_is_not_exempt() {
        let runtime = ["py", "thon"].concat();
        let runtime3 = format!("{runtime}3");
        let guard = format!(
            "if docker run --rm \"$REF\" sh -c 'command -v {runtime3} || command -v bun'; then"
        );
        assert!(line_exception(".github/workflows/release.yml", &guard));
        let mixed = format!("{guard} {runtime3} tools/run.py");
        assert!(!line_exception(".github/workflows/release.yml", &mixed));
        let root = std::env::temp_dir().join(format!("qr-py-guard-mixed-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".github/workflows")).expect("tree");
        fs::write(
            root.join(".github/workflows/release.yml"),
            format!("{mixed}\n"),
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with(".github/workflows/release.yml")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_python_file_under_data_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-py-guard-data-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("data/scratch")).expect("tree");
        std::fs::write(root.join("data/scratch/bad.py"), "print('x')\n").expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with("bad.py")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn r_files_and_rscript_references_are_reported() {
        let root = std::env::temp_dir().join(format!("qr-py-guard-r-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools")).expect("tree");
        fs::write(root.join("tools/analysis.R"), "print(1)\n").expect("fixture");
        fs::write(root.join("tools/run.sh"), "Rscript tools/analysis.R\n").expect("fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.path.ends_with("analysis.R")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("Rscript")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
