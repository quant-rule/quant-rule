//! Check the per-row verification manifest.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::checks::rust_tests;
use crate::report::Diagnostic;

const TOOLS: [&str; 3] = [
    "qr-governance check --checker registry",
    "qr-governance check --checker validation",
    "qr-governance check --checker event-emitters",
];
const CLASSES: [&str; 12] = [
    "formula",
    "causality",
    "determinism",
    "golden",
    "property",
    "edge",
    "availability",
    "no_double_count",
    "precedence",
    "math",
    "spec",
    "emitter",
];
const SCOPES: [&str; 5] = ["row", "family", "regression", "tool", "n/a"];
const REQUIRED: [&str; 7] = [
    "causality",
    "determinism",
    "golden",
    "property",
    "edge",
    "availability",
    "math",
];

/// Check the verification manifest against the active registry and Rust tests.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let registry_path = root.join("docs/registry/indicators.json");
    let manifest_path = root.join("docs/registry/verification.json");
    let Ok(registry) = load(&registry_path) else {
        return vec![Diagnostic::path(
            "verification",
            &registry_path,
            root,
            "cannot read the registry",
        )];
    };
    let Ok(manifest) = load(&manifest_path) else {
        return vec![Diagnostic::path(
            "verification",
            &manifest_path,
            root,
            "cannot read the verification manifest",
        )];
    };
    let mut diagnostics = Vec::new();
    if manifest.get("schema").and_then(Value::as_str) != Some("quantrule.verification/v1") {
        diagnostics.push(Diagnostic::path(
            "verification",
            &manifest_path,
            root,
            "manifest schema must be quantrule.verification/v1",
        ));
    }
    let rust_tests = rust_tests::TestIndex::load(root);
    let taxonomies: BTreeMap<String, String> = registry
        .get("indicators")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|indicator| {
            Some((
                indicator.get("id")?.as_str()?.to_owned(),
                indicator.get("taxonomy")?.as_str()?.to_owned(),
            ))
        })
        .collect();
    let event_targets: BTreeMap<String, (u64, String)> = registry
        .get("events")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|event| {
            Some((
                event.get("id")?.as_str()?.to_owned(),
                (
                    event.get("code")?.as_u64()?,
                    event.get("indicator")?.as_str()?.to_owned(),
                ),
            ))
        })
        .collect();
    for (kind, active) in [
        ("indicators", active_ids(&registry, "indicators")),
        ("events", active_ids(&registry, "events")),
    ] {
        let Some(entries) = manifest.get(kind).and_then(Value::as_array) else {
            diagnostics.push(Diagnostic::path(
                "verification",
                &manifest_path,
                root,
                format!("{kind} must be an array"),
            ));
            continue;
        };
        let mut seen = BTreeSet::new();
        for entry in entries {
            let Some(ident) = entry.get("id").and_then(Value::as_str) else {
                continue;
            };
            if !seen.insert(ident.to_owned()) {
                diagnostics.push(Diagnostic::path(
                    "verification",
                    &manifest_path,
                    root,
                    format!("{kind} duplicate entry: {ident}"),
                ));
            }
            let expected_kind = if kind == "indicators" {
                "indicator"
            } else {
                "event"
            };
            if entry.get("kind").and_then(Value::as_str) != Some(expected_kind) {
                diagnostics.push(Diagnostic::path(
                    "verification",
                    &manifest_path,
                    root,
                    format!("{ident}: kind must be {expected_kind}"),
                ));
            }
            let Some(evidence) = entry.get("evidence").and_then(Value::as_object) else {
                diagnostics.push(Diagnostic::path(
                    "verification",
                    &manifest_path,
                    root,
                    format!("{ident}: evidence must be an object"),
                ));
                continue;
            };
            for class in CLASSES {
                let Some(item) = evidence.get(class).and_then(Value::as_object) else {
                    diagnostics.push(Diagnostic::path(
                        "verification",
                        &manifest_path,
                        root,
                        format!("{ident}: missing evidence class {class}"),
                    ));
                    continue;
                };
                let scope = item.get("scope").and_then(Value::as_str).unwrap_or("");
                if !SCOPES.contains(&scope) {
                    diagnostics.push(Diagnostic::path(
                        "verification",
                        &manifest_path,
                        root,
                        format!("{ident}.{class}: invalid scope {scope:?}"),
                    ));
                    continue;
                }
                let Some(tests) = item.get("tests").and_then(Value::as_array) else {
                    diagnostics.push(Diagnostic::path(
                        "verification",
                        &manifest_path,
                        root,
                        format!("{ident}.{class}: tests must be an array"),
                    ));
                    continue;
                };
                let tests: Vec<&str> = tests.iter().filter_map(Value::as_str).collect();
                if scope == "n/a" {
                    if REQUIRED.contains(&class) {
                        diagnostics.push(Diagnostic::path(
                            "verification",
                            &manifest_path,
                            root,
                            format!("{ident}.{class}: {class} evidence cannot be n/a"),
                        ));
                    }
                    if !tests.is_empty() {
                        diagnostics.push(Diagnostic::path(
                            "verification",
                            &manifest_path,
                            root,
                            format!("{ident}.{class}: n/a must not carry tests"),
                        ));
                    }
                    continue;
                }
                if tests.is_empty() {
                    diagnostics.push(Diagnostic::path(
                        "verification",
                        &manifest_path,
                        root,
                        format!("{ident}.{class}: tests must be a non-empty string array"),
                    ));
                    continue;
                }
                if scope == "tool" {
                    for test in &tests {
                        if !TOOLS.contains(test) {
                            diagnostics.push(Diagnostic::path(
                                "verification",
                                &manifest_path,
                                root,
                                format!("{ident}.{class}: unknown tool gate {test:?}"),
                            ));
                        }
                    }
                    continue;
                }
                for test in &tests {
                    if !rust_tests.contains(test) {
                        diagnostics.push(Diagnostic::path(
                            "verification",
                            &manifest_path,
                            root,
                            format!("{ident}.{class}: missing Rust test {test:?}"),
                        ));
                    }
                }
                if scope == "row" {
                    let suffix = ident
                        .rsplit('.')
                        .next()
                        .unwrap_or(ident)
                        .replace('_', "")
                        .to_lowercase();
                    if !tests
                        .iter()
                        .any(|test| test.replace('_', "").to_lowercase().contains(&suffix))
                    {
                        diagnostics.push(Diagnostic::path(
                            "verification",
                            &manifest_path,
                            root,
                            format!("{ident}.{class}: row scope does not name the row"),
                        ));
                    }
                }
                if scope == "family" && matches!(class, "property" | "edge") {
                    let target = if kind == "events" {
                        event_targets.get(ident).and_then(|(code, indicator)| {
                            family_token(indicator, taxonomies.get(indicator).map(String::as_str))
                                .map(|token| (*code, token))
                        })
                    } else {
                        family_token(ident, taxonomies.get(ident).map(String::as_str))
                            .map(|token| (0, token))
                    };
                    if let Some((code, token)) = target {
                        let reaches = tests.iter().any(|citation| {
                            rust_tests.resolve(citation).iter().any(|test| {
                                (code != 0 && test.event_codes().contains(&code))
                                    || test.expanded_body().contains(token)
                            })
                        });
                        if !reaches {
                            diagnostics.push(Diagnostic::path(
                                "verification",
                                &manifest_path,
                                root,
                                format!(
                                    "{ident}.{class}: family evidence does not reach target family/event"
                                ),
                            ));
                        }
                    }
                }
                if kind == "events"
                    && matches!(class, "causality" | "determinism" | "golden")
                    && scope != "row"
                {
                    diagnostics.push(Diagnostic::path(
                        "verification",
                        &manifest_path,
                        root,
                        format!(
                            "{ident}.{class}: active event requires row-level evidence, found {scope:?}"
                        ),
                    ));
                }
                if kind == "events" && class == "edge" && scope != "tool" {
                    for test in &tests {
                        if !rust_tests.is_event_test(test) {
                            diagnostics.push(Diagnostic::path(
                                "verification",
                                &manifest_path,
                                root,
                                format!(
                                    "{ident}.{class}: edge evidence does not construct events {test:?}"
                                ),
                            ));
                        }
                    }
                }
            }
        }
        let missing: Vec<_> = active.difference(&seen).cloned().collect();
        let extra: Vec<_> = seen.difference(&active).cloned().collect();
        if !missing.is_empty() {
            diagnostics.push(Diagnostic::path(
                "verification",
                &manifest_path,
                root,
                format!(
                    "{kind} missing entries: {}",
                    missing
                        .iter()
                        .take(10)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
        if !extra.is_empty() {
            diagnostics.push(Diagnostic::path(
                "verification",
                &manifest_path,
                root,
                format!(
                    "{kind} unknown entries: {}",
                    extra
                        .iter()
                        .take(10)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
    }
    diagnostics
}

fn family_token<'a>(ident: &str, taxonomy: Option<&str>) -> Option<&'a str> {
    if ident == "anchored_price_activity" {
        return Some("LiquidationPressure");
    }
    match taxonomy {
        Some("cross_asset") => Some("Panel"),
        Some("session") => Some("Session"),
        _ => None,
    }
}

fn load(path: &Path) -> Result<Value, ()> {
    let text = fs::read_to_string(path).map_err(|_| ())?;
    serde_json::from_str(&text).map_err(|_| ())
}

fn active_ids(registry: &Value, key: &str) -> BTreeSet<String> {
    registry
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("status").and_then(Value::as_str) == Some("active"))
        .filter_map(|item| item.get("id")?.as_str().map(str::to_owned))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_schema_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-verification-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/registry")).expect("tree");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{"indicators":[],"events":[]}"#,
        )
        .expect("fixture");
        fs::write(
            root.join("docs/registry/verification.json"),
            r#"{"schema":"wrong","indicators":[],"events":[]}"#,
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|d| d.message.contains("schema")));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_indicator_without_availability_or_math_evidence_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-verification-required-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/registry")).expect("tree");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{"indicators":[{"id":"ema","status":"active"}],"events":[]}"#,
        )
        .expect("registry fixture");
        fs::write(
            root.join("docs/registry/verification.json"),
            r#"{
                "schema": "quantrule.verification/v1",
                "indicators": [{
                    "id": "ema",
                    "kind": "indicator",
                    "evidence": {
                        "availability": {"scope": "n/a", "tests": []},
                        "math": {"scope": "n/a", "tests": []}
                    }
                }],
                "events": []
            }"#,
        )
        .expect("manifest fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("availability") && d.message.contains("cannot be n/a")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("math") && d.message.contains("cannot be n/a")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_family_citation_that_never_reaches_the_target_family_is_reported() {
        let root =
            std::env::temp_dir().join(format!("qr-verification-family-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/registry")).expect("tree");
        fs::create_dir_all(root.join("crates/x/src")).expect("source tree");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{
                "indicators": [{"id": "leadership_rotation", "taxonomy": "cross_asset", "status": "active"}],
                "events": [{"id": "signal.leadership_rotation", "code": 177, "indicator": "leadership_rotation", "status": "active"}]
            }"#,
        )
        .expect("registry fixture");
        fs::write(
            root.join("crates/x/src/lib.rs"),
            r#"
                #[test]
                fn generic_event_test() {
                    let events: Vec<EventRecord> = Vec::new();
                    let _ = events.len();
                }
            "#,
        )
        .expect("source fixture");
        let mut evidence = serde_json::Map::new();
        for class in CLASSES {
            let (scope, tests) = match class {
                "math" | "emitter" => ("tool", serde_json::json!([TOOLS[0]])),
                "precedence" | "no_double_count" => ("n/a", serde_json::json!([])),
                "property" | "edge" => ("family", serde_json::json!(["generic_event_test"])),
                _ => ("row", serde_json::json!(["generic_event_test"])),
            };
            evidence.insert(
                class.to_owned(),
                serde_json::json!({"scope": scope, "tests": tests}),
            );
        }
        fs::write(
            root.join("docs/registry/verification.json"),
            serde_json::json!({
                "schema": "quantrule.verification/v1",
                "indicators": [],
                "events": [{
                    "id": "signal.leadership_rotation",
                    "kind": "event",
                    "evidence": evidence
                }]
            })
            .to_string(),
        )
        .expect("manifest fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|d| d.message.contains(
                "signal.leadership_rotation.property: family evidence does not reach target family/event"
            )),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics.iter().any(|d| d.message.contains(
                "signal.leadership_rotation.edge: family evidence does not reach target family/event"
            )),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_active_event_with_family_only_causality_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-verification-row-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/registry")).expect("tree");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{"indicators":[],"events":[{"id":"signal.alpha","status":"active"}]}"#,
        )
        .expect("registry fixture");
        let mut evidence = serde_json::Map::new();
        for class in CLASSES {
            let (scope, tests) = match class {
                "formula" | "determinism" | "golden" | "availability" => {
                    ("row", serde_json::json!(["signal_alpha_row_contract"]))
                }
                "causality" => ("family", serde_json::json!(["family_test"])),
                "math" | "emitter" => ("tool", serde_json::json!([TOOLS[0]])),
                "precedence" | "no_double_count" => ("n/a", serde_json::json!([])),
                _ => ("family", serde_json::json!(["family_test"])),
            };
            evidence.insert(
                class.to_owned(),
                serde_json::json!({"scope": scope, "tests": tests}),
            );
        }
        fs::write(
            root.join("docs/registry/verification.json"),
            serde_json::json!({
                "schema": "quantrule.verification/v1",
                "indicators": [],
                "events": [{"id": "signal.alpha", "kind": "event", "evidence": evidence}]
            })
            .to_string(),
        )
        .expect("manifest fixture");
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|d| d.message.contains("causality")
                && d.message.contains("requires row-level evidence")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
