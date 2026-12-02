//! Check that the product version is one value across the workspace, web
//! client, and client contract.
//!
//! The release tag, the shell binary, the browser bundle, and the generated
//! contract all name the same product version. A drift here is silent until a
//! release, so the gate checks it on every change.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

/// Check the Cargo workspace, the web package, and the contract version.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let cargo_path = root.join("Cargo.toml");
    let web_path = root.join("apps/web/package.json");
    let contract_path = root.join("contracts/client-surface.json");
    let mut diagnostics = Vec::new();
    let cargo = cargo_version(&cargo_path, root, &mut diagnostics);
    let web = json_string(&web_path, root, "version", &mut diagnostics);
    let contract = json_string(&contract_path, root, "contract_version", &mut diagnostics);
    let Some(cargo) = cargo else {
        return diagnostics;
    };
    if let Some(web) = web
        && web != cargo
    {
        diagnostics.push(Diagnostic::path(
            "version",
            &web_path,
            root,
            format!("web package version {web} differs from Cargo.toml {cargo}"),
        ));
    }
    if let Some(contract) = contract
        && contract != cargo
    {
        diagnostics.push(Diagnostic::path(
            "version",
            &contract_path,
            root,
            format!("contract version {contract} differs from Cargo.toml {cargo}"),
        ));
    }
    diagnostics
}

fn cargo_version(path: &Path, root: &Path, diagnostics: &mut Vec<Diagnostic>) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let mut in_workspace = false;
    for line in text.lines() {
        let line = line.trim();
        if line == "[workspace.package]" {
            in_workspace = true;
            continue;
        }
        if in_workspace && line.starts_with('[') {
            break;
        }
        if in_workspace && let Some(value) = line.strip_prefix("version = ") {
            let value = value.trim().trim_matches('"').trim_matches('\'');
            return Some(value.to_owned());
        }
    }
    diagnostics.push(Diagnostic::path(
        "version",
        path,
        root,
        "Cargo.toml has no [workspace.package] version",
    ));
    None
}

fn json_string(
    path: &Path,
    root: &Path,
    field: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let value: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            diagnostics.push(Diagnostic::path(
                "version",
                path,
                root,
                format!("not JSON: {error}"),
            ));
            return None;
        }
    };
    let found = value.get(field).and_then(Value::as_str);
    if found.is_none() {
        diagnostics.push(Diagnostic::path(
            "version",
            path,
            root,
            format!("has no {field}"),
        ));
    }
    found.map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("qr-version-{}-{tag}", std::process::id()))
    }

    fn write(root: &Path, web: &str) {
        let _ = fs::remove_dir_all(root);
        fs::create_dir_all(root.join("apps/web")).expect("tree");
        fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"1.8.0\"\n",
        )
        .expect("cargo");
        fs::write(
            root.join("apps/web/package.json"),
            format!("{{\"version\":\"{web}\"}}\n"),
        )
        .expect("web");
        fs::create_dir_all(root.join("contracts")).expect("contracts");
        fs::write(
            root.join("contracts/client-surface.json"),
            "{\"contract_version\":\"1.8.0\"}\n",
        )
        .expect("contract");
    }

    #[test]
    fn matching_versions_pass() {
        let root = root("match");
        write(&root, "1.8.0");
        assert!(check(&root).is_empty());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_web_version_drift_is_reported() {
        let root = root("drift");
        write(&root, "1.5.2");
        let found = check(&root);
        assert!(
            found
                .iter()
                .any(|diagnostic| diagnostic.message.contains("1.5.2"))
        );
        let _ = fs::remove_dir_all(root);
    }
}
