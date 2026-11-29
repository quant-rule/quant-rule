//! Check the permanent programme boundary.
//!
//! The boundary record names the living documents and the phrases that are no
//! longer allowed. A living document may discuss a permanent non-goal only to
//! say that it is not offered, not required, or historical. The checker is
//! deliberately conservative: a phrase in a negation, a "permanent non-goal",
//! or a historical/closure context is allowed; a bare promise is not.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

const MANIFEST: &str = "docs/governance/2026-11-29/programme-boundary.json";
const SCHEMA: &str = "quantrule.programme-boundary/v1";
const RELEASE: &str = "v1.6.3";
const REQUIRED_NON_GOALS: [&str; 7] = [
    "signed image",
    "Real HA",
    "second-machine client",
    "72-hour soak",
    "v3 production deployment",
    "v3 rolling-update continuity",
    "service-to-service HTTP mTLS",
];

/// Check the boundary manifest, the ADR, and every living document.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let path = root.join(MANIFEST);
    let Ok(text) = fs::read_to_string(&path) else {
        return vec![Diagnostic::path(
            "programme-boundary",
            &path,
            root,
            format!("{MANIFEST} is missing"),
        )];
    };
    let Ok(manifest) = serde_json::from_str::<Value>(&text) else {
        return vec![Diagnostic::path(
            "programme-boundary",
            &path,
            root,
            "the boundary manifest is not valid JSON",
        )];
    };
    let mut diagnostics = Vec::new();
    check_manifest(root, &path, &manifest, &mut diagnostics);
    diagnostics
}

fn check_manifest(root: &Path, path: &Path, manifest: &Value, diagnostics: &mut Vec<Diagnostic>) {
    if manifest.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
        diagnostics.push(Diagnostic::path(
            "programme-boundary",
            path,
            root,
            format!("schema must be {SCHEMA}"),
        ));
    }
    if manifest.get("release").and_then(Value::as_str) != Some(RELEASE) {
        diagnostics.push(Diagnostic::path(
            "programme-boundary",
            path,
            root,
            format!("release must be {RELEASE}"),
        ));
    }
    let Some(adr) = manifest.get("adr").and_then(Value::as_str) else {
        diagnostics.push(Diagnostic::path(
            "programme-boundary",
            path,
            root,
            "adr must name the boundary decision record",
        ));
        return;
    };
    let adr_path = root.join(adr);
    match fs::read_to_string(&adr_path) {
        Ok(adr_text) => {
            for phrase in REQUIRED_NON_GOALS {
                if !adr_text.contains(phrase) {
                    diagnostics.push(Diagnostic::path(
                        "programme-boundary",
                        &adr_path,
                        root,
                        format!("the ADR must name the permanent non-goal {phrase:?}"),
                    ));
                }
            }
        }
        Err(_) => diagnostics.push(Diagnostic::path(
            "programme-boundary",
            &adr_path,
            root,
            "the ADR is missing",
        )),
    }
    let Some(non_goals) = manifest
        .get("permanent_non_goals")
        .and_then(Value::as_array)
    else {
        diagnostics.push(Diagnostic::path(
            "programme-boundary",
            path,
            root,
            "permanent_non_goals must be a list",
        ));
        return;
    };
    let listed: Vec<&str> = non_goals.iter().filter_map(Value::as_str).collect();
    for required in REQUIRED_NON_GOALS {
        if !listed.contains(&required) {
            diagnostics.push(Diagnostic::path(
                "programme-boundary",
                path,
                root,
                format!("permanent_non_goals must list {required:?}"),
            ));
        }
    }
    let Some(docs) = manifest.get("living_docs").and_then(Value::as_array) else {
        diagnostics.push(Diagnostic::path(
            "programme-boundary",
            path,
            root,
            "living_docs must be a list",
        ));
        return;
    };
    let phrases: Vec<&str> = manifest
        .get("forbidden_phrases")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if phrases.is_empty() {
        diagnostics.push(Diagnostic::path(
            "programme-boundary",
            path,
            root,
            "forbidden_phrases must not be empty",
        ));
        return;
    }
    for entry in docs.iter().filter_map(Value::as_str) {
        let file = root.join(entry);
        let Ok(text) = fs::read_to_string(&file) else {
            diagnostics.push(Diagnostic::path(
                "programme-boundary",
                &file,
                root,
                "living document is missing",
            ));
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            for phrase in &phrases {
                if lower.contains(&phrase.to_ascii_lowercase()) && !allowed(&lower, phrase) {
                    diagnostics.push(Diagnostic::line(
                        "programme-boundary",
                        &file,
                        root,
                        index + 1,
                        format!("living document still presents {phrase:?} as current"),
                    ));
                }
            }
        }
    }
}

fn allowed(line: &str, phrase: &str) -> bool {
    let negated = [
        " no ",
        " not ",
        "never",
        "without",
        "non-goal",
        "historical",
        "closed",
        "does not",
        "do not",
        "permanent boundary",
    ]
    .iter()
    .any(|token| line.contains(token));
    if negated {
        return true;
    }
    match phrase {
        "signed image" => line.contains("unsigned"),
        "mTLS" => line.contains("etcd") || line.contains("patroni"),
        "72-hour" | "72-hour soak" => line.contains("48") || line.contains("replaced"),
        "rolling update" => line.contains("maintenance-window") || line.contains("best-effort"),
        "second machine" | "second-machine client" => line.contains("single-host"),
        "Real HA" => line.contains("simulated ha") && line.contains("maximum"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn fixture(name: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "qr-boundary-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/governance/2026-11-29")).expect("governance");
        fs::create_dir_all(root.join("docs/adr/2026-11-29")).expect("adr");
        fs::create_dir_all(root.join("docs/architecture")).expect("architecture");
        root
    }

    fn manifest() -> Value {
        json!({
            "schema": SCHEMA,
            "recorded_on": "2026-11-29",
            "adr": "docs/adr/2026-11-29/1230-programme-boundary.md",
            "release": RELEASE,
            "boundary": {
                "mode": "research-only",
                "trading": false,
                "image": "unsigned",
                "ha": "Simulated HA",
                "soak_hours": 48,
                "client": "single-host",
                "v3": "lab-reference",
                "rolling_upgrade": "not-offered",
                "mtls": "not-offered"
            },
            "permanent_non_goals": REQUIRED_NON_GOALS,
            "living_docs": ["docs/architecture/ha.md"],
            "forbidden_phrases": ["Real HA", "signed image", "signature is pending"]
        })
    }

    fn write_fixture(root: &Path, document: &str) {
        fs::write(
            root.join("docs/adr/2026-11-29/1230-programme-boundary.md"),
            REQUIRED_NON_GOALS.join("\n"),
        )
        .expect("adr");
        fs::write(root.join("docs/architecture/ha.md"), document).expect("doc");
        fs::write(
            root.join("docs/governance/2026-11-29/programme-boundary.json"),
            serde_json::to_string(&manifest()).expect("json"),
        )
        .expect("manifest");
    }

    #[test]
    fn a_boundary_document_passes() {
        let root = fixture("ok");
        write_fixture(
            &root,
            "The program has no Real HA and the image is unsigned. Signature is not pending.\n",
        );
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_current_promise_is_reported() {
        let root = fixture("promise");
        write_fixture(&root, "Real HA is the next milestone.\n");
        assert!(check(&root).iter().any(|d| d.message.contains("Real HA")));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_non_goal_is_reported() {
        let root = fixture("non-goal");
        write_fixture(&root, "The image is unsigned.\n");
        let mut value = manifest();
        value["permanent_non_goals"] = json!(["signed image"]);
        fs::write(
            root.join("docs/governance/2026-11-29/programme-boundary.json"),
            serde_json::to_string(&value).expect("json"),
        )
        .expect("manifest");
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("permanent_non_goals"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
