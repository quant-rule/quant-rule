//! Check the model golden lock against the registry and model identity.
//!
//! A changed model golden fixture changes the computed digest; the lock names
//! the model identity and registry version frozen with those bytes. The
//! checker fails until the lock is updated and matches the current identity
//! and registry version.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::report::Diagnostic;

use crate::manifest;

const LOCK: &str = "docs/registry/model-golden-lock.json";
const FIXTURES: &str = "crates/quantrule-model/tests/fixtures";
const REGISTRY: &str = "docs/registry/indicators.json";
const MODEL_README: &str = "docs/model/README.md";
const MODEL_SOURCE: &str = "crates/quantrule-model/src/lib.rs";
const SIMULATION_CRITERIA: &str = "crates/quantrule-simulation-service/src/criteria.rs";

/// Check that the lock matches the current golden fixtures, identity, and
/// registry version.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let lock_path = root.join(LOCK);
    let Ok(text) = fs::read_to_string(&lock_path) else {
        return vec![Diagnostic::path(
            "model-identity",
            &lock_path,
            root,
            "the model golden lock is missing",
        )];
    };
    let Ok(lock) = serde_json::from_str::<Value>(&text) else {
        return vec![Diagnostic::path(
            "model-identity",
            &lock_path,
            root,
            "the model golden lock is not valid JSON",
        )];
    };
    let mut diagnostics = Vec::new();
    if lock.get("schema").and_then(Value::as_str) != Some("quantrule.model-golden-lock/v1") {
        diagnostics.push(Diagnostic::path(
            "model-identity",
            &lock_path,
            root,
            "schema must be quantrule.model-golden-lock/v1",
        ));
    }
    let Some(golden) = golden_digest(root, &mut diagnostics) else {
        return diagnostics;
    };
    let recorded = lock
        .get("golden_sha256")
        .and_then(Value::as_str)
        .unwrap_or("");
    if recorded != golden {
        diagnostics.push(Diagnostic::path(
            "model-identity",
            &lock_path,
            root,
            format!(
                "model golden fixtures changed: recorded {recorded}, computed {golden}; update the lock with the model identity and registry revision"
            ),
        ));
    }
    let model_id = lock.get("model_id").and_then(Value::as_str).unwrap_or("");
    match read_model_identity(root) {
        Some(current) if current == model_id => {}
        Some(current) => diagnostics.push(Diagnostic::path(
            "model-identity",
            &lock_path,
            root,
            format!("lock model_id is {model_id}, current model identity is {current}"),
        )),
        None => diagnostics.push(Diagnostic::path(
            "model-identity",
            &root.join(MODEL_README),
            root,
            "cannot read the current model identity",
        )),
    }
    match read_registry_version(root) {
        Some(current)
            if lock.get("registry_version").and_then(Value::as_str) == Some(current.as_str()) => {}
        Some(current) => diagnostics.push(Diagnostic::path(
            "model-identity",
            &lock_path,
            root,
            format!(
                "lock registry_version is {}, current registry version is {current}",
                lock.get("registry_version")
                    .and_then(Value::as_str)
                    .unwrap_or("")
            ),
        )),
        None => diagnostics.push(Diagnostic::path(
            "model-identity",
            &root.join(REGISTRY),
            root,
            "cannot read the current registry version",
        )),
    }
    if let Some(found) = model_source_version(root)
        && lock.get("registry_version").and_then(Value::as_str) != Some(found.as_str())
    {
        diagnostics.push(Diagnostic::path(
            "model-identity",
            &root.join(MODEL_SOURCE),
            root,
            format!(
                "model source registry version is {found}, lock names {}",
                lock.get("registry_version")
                    .and_then(Value::as_str)
                    .unwrap_or("")
            ),
        ));
    }
    if let Some(found) = criteria_model_version(root)
        && found != model_id
    {
        diagnostics.push(Diagnostic::path(
            "model-identity",
            &root.join(SIMULATION_CRITERIA),
            root,
            format!("simulation criteria names model {found}, lock names {model_id}"),
        ));
    }
    diagnostics
}

fn golden_digest(root: &Path, diagnostics: &mut Vec<Diagnostic>) -> Option<String> {
    let directory = root.join(FIXTURES);
    let mut files = Vec::new();
    collect(&directory, &mut files);
    files.sort();
    if files.is_empty() {
        diagnostics.push(Diagnostic::path(
            "model-identity",
            &directory,
            root,
            "no model golden fixtures found",
        ));
        return None;
    }
    let mut canonical = String::new();
    for path in files {
        let Ok(relative) = path.strip_prefix(&directory) else {
            continue;
        };
        let Ok(bytes) = fs::read(&path) else {
            diagnostics.push(Diagnostic::path(
                "model-identity",
                &path,
                root,
                "cannot read a model golden fixture",
            ));
            return None;
        };
        canonical.push_str(&relative.to_string_lossy().replace('\\', "/"));
        canonical.push('\t');
        canonical.push_str(&manifest::digest(&bytes));
        canonical.push('\n');
    }
    Some(manifest::digest(canonical.as_bytes()))
}

fn read_model_identity(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join(MODEL_README)).ok()?;
    text.lines().find_map(|line| {
        line.strip_prefix("- Model:")
            .map(|value| value.trim().trim_matches('`').to_owned())
    })
}

fn read_registry_version(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join(REGISTRY)).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    value
        .get("version")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn model_source_version(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join(MODEL_SOURCE)).ok()?;
    text.lines().find_map(|line| {
        line.contains("REGISTRY_VERSION")
            .then(|| line.split('"').nth(1).map(str::to_owned))
            .flatten()
    })
}

fn criteria_model_version(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join(SIMULATION_CRITERIA)).ok()?;
    text.lines().find_map(|line| {
        line.contains("ENTRY_MODEL_VERSION")
            .then(|| line.split('"').nth(1).map(str::to_owned))
            .flatten()
    })
}

fn collect(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path.is_file() {
            found.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("qr-model-identity-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(FIXTURES)).expect("tree");
        fs::create_dir_all(root.join("docs/registry")).expect("tree");
        fs::create_dir_all(root.join("docs/model")).expect("tree");
        fs::create_dir_all(root.join("crates/quantrule-model/src")).expect("tree");
        fs::create_dir_all(root.join("crates/quantrule-simulation-service/src")).expect("tree");
        fs::write(root.join(FIXTURES).join("fixture.csv"), "a,b\n1,2\n").expect("fixture");
        fs::write(
            root.join(MODEL_README),
            "- Model: `model:price-core@2026-12-13`\n",
        )
        .expect("model readme");
        fs::write(
            root.join(REGISTRY),
            r#"{"version":"2026-12-20.1","indicators":[],"events":[]}"#,
        )
        .expect("registry");
        fs::write(
            root.join(MODEL_SOURCE),
            "pub const REGISTRY_VERSION: &str = \"2026-12-20.1\";\n",
        )
        .expect("model source");
        fs::write(
            root.join(SIMULATION_CRITERIA),
            "pub const ENTRY_MODEL_VERSION: &str = \"model:price-core@2026-12-13\";\n",
        )
        .expect("criteria");
        let digest = golden_digest(&root, &mut Vec::new()).expect("digest");
        fs::write(
            root.join(LOCK),
            serde_json::json!({
                "schema": "quantrule.model-golden-lock/v1",
                "model_id": "model:price-core@2026-12-13",
                "registry_version": "2026-12-20.1",
                "golden_sha256": digest,
            })
            .to_string(),
        )
        .expect("lock");
        root
    }

    #[test]
    fn a_matching_lock_passes() {
        let root = fixture("clean");
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn changed_goldens_and_stale_identity_are_reported() {
        let root = fixture("drift");
        fs::write(root.join(FIXTURES).join("fixture.csv"), "a,b\n1,3\n").expect("golden change");
        fs::write(
            root.join(MODEL_README),
            "- Model: `model:price-core@2026-12-14`\n",
        )
        .expect("identity change");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("golden fixtures changed")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("current model identity")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
