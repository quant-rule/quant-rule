//! Check that every relative Markdown link resolves inside the repository.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::report::Diagnostic;

const EXCLUDED: [&str; 3] = [".git", "node_modules", "target"];

/// Check every Markdown file.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let committed_data = committed_data_paths(&root);
    let mut files = Vec::new();
    collect_markdown(&root, &root, committed_data.as_ref(), &mut files);
    files.sort();
    let mut diagnostics = Vec::new();
    for path in files {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let definitions = reference_definitions(&text);
        for target in definitions.values() {
            diagnose_target(&root, &path, 1, target, &mut diagnostics);
        }
        let mut fenced = false;
        for (index, line) in text.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                fenced = !fenced;
                continue;
            }
            if fenced || is_definition_line(line) {
                continue;
            }
            let cleaned = strip_inline_code(line);
            let mut targets: Vec<String> = link_targets(&cleaned)
                .into_iter()
                .map(str::to_owned)
                .collect();
            let mut missing_labels = Vec::new();
            reference_targets(&cleaned, &definitions, &mut targets, &mut missing_labels);
            for label in missing_labels {
                diagnostics.push(Diagnostic::line(
                    "links",
                    &path,
                    &root,
                    index + 1,
                    format!("undefined reference link label {label:?}"),
                ));
            }
            for target in targets {
                diagnose_target(&root, &path, index + 1, &target, &mut diagnostics);
            }
        }
    }
    diagnostics
}

fn diagnose_target(
    root: &Path,
    path: &Path,
    line: usize,
    target: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let resolved = if target.starts_with('#') {
        Some(path.to_path_buf())
    } else {
        resolve(root, path, target)
    };
    let Some(resolved) = resolved else {
        return;
    };
    let normalized = normalize_path(&resolved);
    if !normalized.starts_with(root) {
        diagnostics.push(Diagnostic::line(
            "links",
            path,
            root,
            line,
            format!("link {target:?} escapes the repository"),
        ));
        return;
    }
    if !normalized.exists() {
        diagnostics.push(Diagnostic::line(
            "links",
            path,
            root,
            line,
            format!("broken link {target:?} -> {}", relative(&normalized, root)),
        ));
        return;
    }
    let Some(fragment) = fragment(target) else {
        return;
    };
    if is_placeholder(fragment)
        || normalized
            .extension()
            .is_none_or(|extension| extension != "md")
    {
        return;
    }
    let Ok(text) = fs::read_to_string(&normalized) else {
        return;
    };
    let fragment = slug(&percent_decode(fragment));
    if !heading_slugs(&text).contains(&fragment) {
        diagnostics.push(Diagnostic::line(
            "links",
            path,
            root,
            line,
            format!(
                "broken fragment {target:?} -> {}",
                relative(&normalized, root)
            ),
        ));
    }
}

fn collect_markdown(
    root: &Path,
    directory: &Path,
    committed_data: Option<&BTreeSet<PathBuf>>,
    found: &mut Vec<PathBuf>,
) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            if !EXCLUDED.contains(&name) {
                collect_markdown(root, &path, committed_data, found);
            }
        } else if path.extension().is_some_and(|extension| extension == "md") {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            // The root `data/` tree is a local workspace: only committed
            // Markdown (the tracked README files) belongs to the repository
            // link check, while local generated reports stay unchecked.
            if let Some(committed) = committed_data
                && relative.starts_with("data")
                && !committed.contains(relative)
            {
                continue;
            }
            found.push(path);
        }
    }
}

/// The tracked paths under the root `data/` workspace, when this is a Git
/// checkout. A fixture root has no `.git` directory and returns `None`, so
/// every fixture Markdown file is checked.
fn committed_data_paths(root: &Path) -> Option<BTreeSet<PathBuf>> {
    if !root.join(".git").exists() {
        return None;
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--", "data"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let mut paths = BTreeSet::new();
    for entry in output.stdout.split(|byte| *byte == 0) {
        if entry.is_empty() {
            continue;
        }
        let text = String::from_utf8_lossy(entry);
        paths.insert(PathBuf::from(text.replace('\\', "/")));
    }
    Some(paths)
}

fn is_definition_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with('[') && trimmed.find("]:").is_some()
}

fn reference_definitions(text: &str) -> BTreeMap<String, String> {
    let mut definitions = BTreeMap::new();
    let mut fenced = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced || !is_definition_line(trimmed) {
            continue;
        }
        let Some(close) = trimmed.find("]:") else {
            continue;
        };
        let label = trimmed[1..close].trim().to_lowercase();
        let rest = trimmed[close + 2..].trim();
        let target = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches(|ch| ch == '<' || ch == '>');
        if !label.is_empty() && !target.is_empty() {
            definitions.insert(label, target.to_owned());
        }
    }
    definitions
}

fn reference_targets(
    line: &str,
    definitions: &BTreeMap<String, String>,
    targets: &mut Vec<String>,
    missing: &mut Vec<String>,
) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'[' {
            index += 1;
            continue;
        }
        let Some(close) = line[index + 1..].find(']').map(|offset| index + 1 + offset) else {
            break;
        };
        if line.as_bytes().get(close + 1) == Some(&b'(') {
            index = close + 1;
            continue;
        }
        let label_start = close + 1;
        let mut reference = None;
        let mut next = label_start;
        if line.as_bytes().get(label_start) == Some(&b'[')
            && let Some(second) = line[label_start + 1..]
                .find(']')
                .map(|offset| label_start + 1 + offset)
        {
            let raw = line[label_start + 1..second].trim().to_lowercase();
            let label = if raw.is_empty() {
                line[index + 1..close].trim().to_lowercase()
            } else {
                raw
            };
            reference = Some(label);
            next = second + 1;
        } else if line.as_bytes().get(label_start) != Some(&b'(') {
            let label = line[index + 1..close].trim().to_lowercase();
            if !label.is_empty() && definitions.contains_key(&label) {
                reference = Some(label);
                next = close + 1;
            }
        }
        if let Some(label) = reference {
            match definitions.get(&label) {
                Some(target) => targets.push(target.clone()),
                None => missing.push(label),
            }
            index = next;
            continue;
        }
        index = close + 1;
    }
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            std::path::Component::CurDir => {}
            other => normalized.push(other),
        }
    }
    normalized
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

fn link_targets(line: &str) -> Vec<&str> {
    let mut targets = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("](") {
        let after = &rest[start + 2..];
        let Some(end) = after.find(')') else {
            break;
        };
        let target = after[..end].split_whitespace().next().unwrap_or("").trim();
        if !target.is_empty() {
            targets.push(target);
        }
        rest = &after[end + 1..];
    }
    targets
}

fn fragment(target: &str) -> Option<&str> {
    let (_, fragment) = target.split_once('#')?;
    let fragment = fragment.split('?').next().unwrap_or(fragment);
    (!fragment.is_empty()).then_some(fragment)
}

fn is_placeholder(fragment: &str) -> bool {
    fragment.contains('<') || fragment.contains('>')
}

fn heading_slugs(text: &str) -> BTreeSet<String> {
    let mut slugs = BTreeSet::new();
    let mut fenced = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
        if !(1..=6).contains(&hashes) {
            continue;
        }
        let Some(heading) = trimmed[hashes..].strip_prefix(' ') else {
            continue;
        };
        slugs.insert(slug(heading));
    }
    slugs
}

fn slug(heading: &str) -> String {
    let heading = heading.trim().trim_end_matches('#').trim_end();
    let mut out = String::with_capacity(heading.len());
    for ch in heading.chars() {
        if ch.is_alphanumeric() || ch == ' ' || ch == '-' || ch == '_' {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        }
    }
    out.replace(' ', "-")
}

fn resolve(root: &Path, source: &Path, target: &str) -> Option<PathBuf> {
    let target = target.split(['#', '?']).next().unwrap_or("");
    if target.is_empty()
        || target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
        || target.starts_with("tel:")
    {
        return None;
    }
    let target = percent_decode(target);
    if target.starts_with('/') {
        Some(root.join(target.trim_start_matches('/')))
    } else {
        Some(source.parent().unwrap_or(root).join(target))
    }
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2]))
        {
            out.push(high * 16 + low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "qr-links-{name}-{}-{}",
            std::process::id(),
            files.len()
        ));
        let _ = fs::remove_dir_all(&root);
        for (path, body) in files {
            let full = root.join(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("tree");
            }
            fs::write(full, body).expect("fixture");
        }
        root
    }

    #[test]
    fn a_broken_relative_link_is_reported() {
        let root = fixture("relative", &[("a.md", "[missing](missing.md)\n")]);
        let diagnostics = check(&root);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("missing.md"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_broken_fragment_is_reported() {
        let root = fixture(
            "fragment",
            &[("a.md", "[bad](b.md#missing)\n"), ("b.md", "# Present\n")],
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("broken fragment")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_valid_fragment_and_a_placeholder_pass() {
        let root = fixture(
            "valid",
            &[
                (
                    "a.md",
                    "## Local\n\n[ok](b.md#180---2026-12-02) [same](#local) [placeholder](b.md#<version>)\n",
                ),
                ("b.md", "# [1.8.0] - 2026-12-02\n"),
            ],
        );
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn root_data_markdown_is_checked() {
        let root = fixture(
            "data",
            &[
                ("data/sources/README.md", "[missing](../missing.md)\n"),
                ("data/README.md", "[sources](sources/README.md)\n"),
            ],
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.message.contains("broken link \"../missing.md\"") }),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn untracked_root_data_markdown_is_skipped_in_a_git_checkout() {
        let root = fixture(
            "data-git",
            &[
                ("data/sources/README.md", "[missing](../missing.md)\n"),
                ("data/reports/generated.md", "[missing](../missing.md)\n"),
            ],
        );
        let init = Command::new("git")
            .args(["-C", root.to_str().expect("path"), "init", "-q"])
            .status()
            .expect("git init");
        assert!(init.success());
        let add = Command::new("git")
            .args([
                "-C",
                root.to_str().expect("path"),
                "add",
                "data/sources/README.md",
            ])
            .status()
            .expect("git add");
        assert!(add.success());
        let diagnostics = check(&root);
        assert_eq!(
            diagnostics.len(),
            1,
            "only the tracked data README should be checked: {diagnostics:?}"
        );
        assert!(diagnostics[0].message.contains("broken link"));
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
