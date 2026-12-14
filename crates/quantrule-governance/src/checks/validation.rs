//! Check that every active indicator and event has a validation claim.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::checks::rust_tests;
use crate::report::Diagnostic;

const CLAIM_KEYS: [&str; 21] = [
    "id",
    "kind",
    "construct_tests",
    "construct_status",
    "primary_outcome",
    "horizon_bars",
    "target_atr",
    "stop_atr",
    "baseline",
    "predictive_status",
    "claim_type",
    "metric",
    "calibration",
    "target_claim",
    "source_column",
    "state_column",
    "state_values",
    "state_min",
    "state_max",
    "min_effect",
    "notes",
];
const REQUIRED: [&str; 7] = [
    "id",
    "kind",
    "construct_tests",
    "construct_status",
    "primary_outcome",
    "predictive_status",
    "claim_type",
];
const KINDS: [&str; 2] = ["indicator", "event"];
const STATUSES: [&str; 6] = [
    "pending",
    "pass",
    "no_edge",
    "defect",
    "inconclusive",
    "not_applicable",
];
const OUTCOMES: [&str; 8] = [
    "path_directional",
    "structure",
    "reversal",
    "volatility",
    "participation",
    "progression",
    "trend_strength",
    "none",
];
const CLAIM_TYPES: [&str; 7] = [
    "direction",
    "magnitude",
    "risk",
    "context",
    "structure",
    "diagnostic",
    "legacy",
];
const DIRECTION_OUTCOMES: [&str; 5] = [
    "path_directional",
    "reversal",
    "structure",
    "progression",
    "trend_strength",
];
const DIRECTION_METRICS: [&str; 2] = ["barrier_net", "forward_net"];
const MAGNITUDE_METRICS: [&str; 5] = [
    "abs_return_atr",
    "range_atr",
    "mfe_atr",
    "mae_atr",
    "continuation_rate",
];
const RISK_METRICS: [&str; 7] = [
    "realized_range_atr",
    "downside_atr",
    "tail_loss_atr",
    "drawdown_atr",
    "abs_return_atr",
    "rank_ic",
    "risk_ratio",
];
const CONTEXT_METRICS: [&str; 3] = ["lift_delta", "mean_r_delta", "risk_ratio"];
const STRUCTURE_METRICS: [&str; 2] = ["path_reaction", "barrier_net"];

/// Check the validation manifest against the active registry.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let registry_path = root.join("docs/registry/indicators.json");
    let validation_path = root.join("docs/registry/validation.json");
    let Ok(registry) = load(&registry_path) else {
        return vec![Diagnostic::path(
            "validation",
            &registry_path,
            root,
            "cannot read the registry",
        )];
    };
    let Ok(validation) = load(&validation_path) else {
        return vec![Diagnostic::path(
            "validation",
            &validation_path,
            root,
            "cannot read the validation manifest",
        )];
    };
    let mut diagnostics = Vec::new();
    if validation.get("schema").and_then(Value::as_str) != Some("quantrule.validation/v2") {
        diagnostics.push(Diagnostic::path(
            "validation",
            &validation_path,
            root,
            "validation schema must be quantrule.validation/v2",
        ));
    }
    let Some(claims) = validation.get("claims").and_then(Value::as_array) else {
        diagnostics.push(Diagnostic::path(
            "validation",
            &validation_path,
            root,
            "validation.claims must be an array",
        ));
        return diagnostics;
    };
    let active_indicators = active_ids(&registry, "indicators");
    let active_events = active_ids(&registry, "events");
    let event_roles = entry_roles(&registry, "events");
    let indicator_roles = entry_roles(&registry, "indicators");
    let reading_columns = output_columns(&registry);
    let claim_ids: BTreeSet<String> = claims
        .iter()
        .filter_map(|claim| claim.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let event_codes = active_event_codes(&registry);
    let event_references = rust_tests::event_code_references(root);
    let functions = rust_tests::function_names(root);
    let mut seen = BTreeSet::new();
    let mut claimed_indicators = BTreeSet::new();
    let mut claimed_events = BTreeSet::new();
    for (index, claim) in claims.iter().enumerate() {
        let label = format!("claims[{index}]");
        let Some(claim) = claim.as_object() else {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label} must be an object"),
            ));
            continue;
        };
        let keys: BTreeSet<&str> = claim.keys().map(String::as_str).collect();
        let missing: Vec<_> = REQUIRED
            .iter()
            .filter(|key| !keys.contains(**key))
            .collect();
        let extra: Vec<_> = keys
            .iter()
            .filter(|key| !CLAIM_KEYS.contains(key))
            .collect();
        if !missing.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label} missing keys: {missing:?}"),
            ));
        }
        if !extra.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label} unknown keys: {extra:?}"),
            ));
        }
        let Some(ident) = claim
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
        else {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label}.id must be a non-empty string"),
            ));
            continue;
        };
        if !seen.insert(ident.to_owned()) {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label}.id duplicate: {ident}"),
            ));
        }
        let Some(kind) = claim.get("kind").and_then(Value::as_str) else {
            continue;
        };
        if !KINDS.contains(&kind) {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label}.kind is invalid"),
            ));
            continue;
        }
        if kind == "indicator" {
            claimed_indicators.insert(ident.to_owned());
            if !active_indicators.contains(ident) {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    &validation_path,
                    root,
                    format!("{label} names an unknown or inactive indicator: {ident}"),
                ));
            }
        } else {
            claimed_events.insert(ident.to_owned());
            if !active_events.contains(ident) {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    &validation_path,
                    root,
                    format!("{label} names an unknown or inactive event: {ident}"),
                ));
            }
        }
        let tests = claim.get("construct_tests").and_then(Value::as_array);
        if tests.is_none_or(|tests| tests.is_empty()) {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label}.construct_tests must be a non-empty string array"),
            ));
        } else if let Some(tests) = tests {
            for test in tests.iter().filter_map(Value::as_str) {
                let name = test.rsplit("::").next().unwrap_or(test);
                if !functions.contains(name) {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.construct_tests names a missing function: {test}"),
                    ));
                }
            }
        }
        if kind == "event"
            && let (Some(code), Some(tests)) = (event_codes.get(ident), tests)
        {
            let reaches = tests.iter().filter_map(Value::as_str).any(|test| {
                let name = test.rsplit("::").next().unwrap_or(test);
                event_references
                    .get(name)
                    .is_some_and(|codes| codes.contains(code))
            });
            if !reaches {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    &validation_path,
                    root,
                    format!("{label}.construct_tests do not construct event {ident} (code {code})"),
                ));
            }
        }
        if claim.get("construct_status").and_then(Value::as_str) != Some("covered") {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label}.construct_status must be covered"),
            ));
        }
        let outcome = claim
            .get("primary_outcome")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !OUTCOMES.contains(&outcome) {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label}.primary_outcome is invalid"),
            ));
        }
        let status = claim
            .get("predictive_status")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !STATUSES.contains(&status) {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label}.predictive_status is invalid"),
            ));
        }
        let claim_type = claim
            .get("claim_type")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !CLAIM_TYPES.contains(&claim_type) {
            diagnostics.push(Diagnostic::path(
                "validation",
                &validation_path,
                root,
                format!("{label}.claim_type is invalid"),
            ));
        }
        let metric = claim.get("metric").and_then(Value::as_str).unwrap_or("");
        let notes = claim.get("notes").and_then(Value::as_str).unwrap_or("");
        let role = if kind == "event" {
            event_roles.get(ident).map(String::as_str).unwrap_or("")
        } else {
            indicator_roles.get(ident).map(String::as_str).unwrap_or("")
        };
        match claim_type {
            "direction" => {
                if kind != "event" || role != "signal" {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} direction claim must be a signal event"),
                    ));
                }
                if !DIRECTION_METRICS.contains(&metric) {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.metric is not a direction metric"),
                    ));
                }
                if !DIRECTION_OUTCOMES.contains(&outcome) && notes.trim().is_empty() {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!(
                            "{label} direction claim uses a non-directional primary_outcome without notes"
                        ),
                    ));
                }
                require_positive(
                    &mut diagnostics,
                    claim,
                    &label,
                    "horizon_bars",
                    &validation_path,
                    root,
                );
                require_positive(
                    &mut diagnostics,
                    claim,
                    &label,
                    "target_atr",
                    &validation_path,
                    root,
                );
                require_positive(
                    &mut diagnostics,
                    claim,
                    &label,
                    "stop_atr",
                    &validation_path,
                    root,
                );
                require_non_empty(
                    &mut diagnostics,
                    claim,
                    &label,
                    "baseline",
                    &validation_path,
                    root,
                );
            }
            "magnitude" => {
                if kind == "event" && role == "diagnostic" {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} is a diagnostic event and cannot carry a magnitude claim"),
                    ));
                }
                if !MAGNITUDE_METRICS.contains(&metric) {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.metric is not a magnitude metric"),
                    ));
                }
                require_positive(
                    &mut diagnostics,
                    claim,
                    &label,
                    "horizon_bars",
                    &validation_path,
                    root,
                );
                require_non_empty(
                    &mut diagnostics,
                    claim,
                    &label,
                    "baseline",
                    &validation_path,
                    root,
                );
                if kind == "indicator" {
                    require_non_empty(
                        &mut diagnostics,
                        claim,
                        &label,
                        "source_column",
                        &validation_path,
                        root,
                    );
                    if let Some(column) = claim.get("source_column").and_then(Value::as_str)
                        && !reading_columns.contains(column)
                    {
                        diagnostics.push(Diagnostic::path(
                            "validation",
                            &validation_path,
                            root,
                            format!("{label}.source_column is not a registered reading: {column}"),
                        ));
                    }
                }
            }
            "risk" => {
                if kind == "event" && role == "diagnostic" {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} is a diagnostic event and cannot carry a risk claim"),
                    ));
                }
                if !RISK_METRICS.contains(&metric) {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.metric is not a risk metric"),
                    ));
                }
                require_positive(
                    &mut diagnostics,
                    claim,
                    &label,
                    "horizon_bars",
                    &validation_path,
                    root,
                );
                require_non_empty(
                    &mut diagnostics,
                    claim,
                    &label,
                    "baseline",
                    &validation_path,
                    root,
                );
                if kind == "indicator" {
                    require_non_empty(
                        &mut diagnostics,
                        claim,
                        &label,
                        "source_column",
                        &validation_path,
                        root,
                    );
                    if let Some(column) = claim.get("source_column").and_then(Value::as_str)
                        && !reading_columns.contains(column)
                    {
                        diagnostics.push(Diagnostic::path(
                            "validation",
                            &validation_path,
                            root,
                            format!("{label}.source_column is not a registered reading: {column}"),
                        ));
                    }
                }
                let calibration = claim.get("calibration").and_then(Value::as_object);
                let has_calibration = calibration.is_some_and(|calibration| {
                    calibration
                        .get("target_coverage")
                        .and_then(Value::as_f64)
                        .is_some_and(|value| (0.0..=1.0).contains(&value))
                        || calibration
                            .get("min_rank_ic")
                            .and_then(Value::as_f64)
                            .is_some()
                        || calibration
                            .get("min_ratio")
                            .and_then(Value::as_f64)
                            .is_some()
                });
                if !has_calibration {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.calibration must name target_coverage, min_rank_ic, or min_ratio"),
                    ));
                }
            }
            "context" => {
                if role != "context" {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} context claim must name a context indicator or event"),
                    ));
                }
                if !CONTEXT_METRICS.contains(&metric) {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.metric is not a context metric"),
                    ));
                }
                require_positive(
                    &mut diagnostics,
                    claim,
                    &label,
                    "horizon_bars",
                    &validation_path,
                    root,
                );
                require_non_empty(
                    &mut diagnostics,
                    claim,
                    &label,
                    "target_claim",
                    &validation_path,
                    root,
                );
                require_non_empty(
                    &mut diagnostics,
                    claim,
                    &label,
                    "state_column",
                    &validation_path,
                    root,
                );
                require_positive(
                    &mut diagnostics,
                    claim,
                    &label,
                    "min_effect",
                    &validation_path,
                    root,
                );
                require_non_empty(
                    &mut diagnostics,
                    claim,
                    &label,
                    "baseline",
                    &validation_path,
                    root,
                );
                if let Some(target) = claim.get("target_claim").and_then(Value::as_str)
                    && !claim_ids.contains(target)
                {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.target_claim is not a registered claim: {target}"),
                    ));
                }
                if let Some(column) = claim.get("state_column").and_then(Value::as_str)
                    && !reading_columns.contains(column)
                {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.state_column is not a registered reading: {column}"),
                    ));
                }
                let values = claim.get("state_values").and_then(Value::as_array);
                let has_bound = claim.get("state_min").and_then(Value::as_f64).is_some()
                    || claim.get("state_max").and_then(Value::as_f64).is_some();
                if values.is_some_and(Vec::is_empty) && !has_bound {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} needs a non-empty state_values or a state bound"),
                    ));
                }
                if values.is_some() && has_bound {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} must not mix state_values with state_min/state_max"),
                    ));
                }
                if let (Some(minimum), Some(maximum)) = (
                    claim.get("state_min").and_then(Value::as_f64),
                    claim.get("state_max").and_then(Value::as_f64),
                ) && minimum > maximum
                {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.state_min must not exceed state_max"),
                    ));
                }
            }
            "structure" => {
                if kind != "event" {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} structure claim must be an event"),
                    ));
                }
                if !STRUCTURE_METRICS.contains(&metric) {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label}.metric is not a structure metric"),
                    ));
                }
                require_positive(
                    &mut diagnostics,
                    claim,
                    &label,
                    "horizon_bars",
                    &validation_path,
                    root,
                );
                require_non_empty(
                    &mut diagnostics,
                    claim,
                    &label,
                    "baseline",
                    &validation_path,
                    root,
                );
                if metric == "barrier_net" {
                    require_positive(
                        &mut diagnostics,
                        claim,
                        &label,
                        "target_atr",
                        &validation_path,
                        root,
                    );
                    require_positive(
                        &mut diagnostics,
                        claim,
                        &label,
                        "stop_atr",
                        &validation_path,
                        root,
                    );
                }
            }
            "diagnostic" => {
                if outcome != "none" {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} is diagnostic; primary_outcome must be none"),
                    ));
                }
                if status != "not_applicable" {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        &validation_path,
                        root,
                        format!("{label} is diagnostic; predictive_status must be not_applicable"),
                    ));
                }
            }
            "legacy" => {}
            _ => {}
        }
    }
    for ident in active_indicators.difference(&claimed_indicators) {
        diagnostics.push(Diagnostic::path(
            "validation",
            &validation_path,
            root,
            format!("active indicator has no validation claim: {ident}"),
        ));
    }
    for ident in active_events.difference(&claimed_events) {
        diagnostics.push(Diagnostic::path(
            "validation",
            &validation_path,
            root,
            format!("active event has no validation claim: {ident}"),
        ));
    }
    diagnostics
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

fn active_event_codes(registry: &Value) -> BTreeMap<String, u64> {
    registry
        .get("events")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("status").and_then(Value::as_str) == Some("active"))
        .filter_map(|item| {
            Some((
                item.get("id")?.as_str()?.to_owned(),
                item.get("code")?.as_u64()?,
            ))
        })
        .collect()
}

fn require_positive(
    diagnostics: &mut Vec<Diagnostic>,
    claim: &serde_json::Map<String, Value>,
    label: &str,
    field: &str,
    path: &Path,
    root: &Path,
) {
    if !claim
        .get(field)
        .and_then(Value::as_f64)
        .is_some_and(|value| value > 0.0)
    {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.{field} must be positive"),
        ));
    }
}

fn require_non_empty(
    diagnostics: &mut Vec<Diagnostic>,
    claim: &serde_json::Map<String, Value>,
    label: &str,
    field: &str,
    path: &Path,
    root: &Path,
) {
    if !claim
        .get(field)
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty())
    {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.{field} must be a non-empty string"),
        ));
    }
}

fn entry_roles(registry: &Value, key: &str) -> BTreeMap<String, String> {
    registry
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("status").and_then(Value::as_str) == Some("active"))
        .filter_map(|item| {
            Some((
                item.get("id")?.as_str()?.to_owned(),
                item.get("role")?.as_str()?.to_owned(),
            ))
        })
        .collect()
}

fn output_columns(registry: &Value) -> BTreeSet<String> {
    registry
        .get("indicators")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("status").and_then(Value::as_str) == Some("active"))
        .flat_map(|item| {
            item.get("outputs")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn reachability_fixture(test_name: &str, body: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "qr-validation-reachability-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/registry")).expect("registry tree");
        fs::create_dir_all(root.join("crates/quantrule-model/src/events")).expect("codes tree");
        fs::create_dir_all(root.join("crates/quantrule-model/tests")).expect("test tree");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{"indicators":[],"events":[{"id":"level.gap_test","status":"active","role":"context","code":83}]}"#,
        )
        .expect("registry");
        fs::write(
            root.join("docs/registry/validation.json"),
            format!(
                r#"{{"schema":"quantrule.validation/v2","claims":[{{"id":"level.gap_test","kind":"event","claim_type":"legacy","construct_tests":["reachability::{test_name}"],"construct_status":"covered","primary_outcome":"none","predictive_status":"pending"}}]}}"#
            ),
        )
        .expect("validation");
        fs::write(
            root.join("crates/quantrule-model/src/events/codes.rs"),
            "pub const LEVEL_GAP_TEST: u64 = 83;\n",
        )
        .expect("codes");
        fs::write(
            root.join("crates/quantrule-model/tests/reachability.rs"),
            format!("#[test]\nfn {test_name}() {{\n{body}\n}}\n"),
        )
        .expect("test");
        root
    }

    #[test]
    fn an_unreachable_construct_test_is_reported() {
        let root = reachability_fixture("does_not_construct", "    let _ = 1;");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("do not construct event"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_test_that_names_the_event_code_is_reachable() {
        let root = reachability_fixture("constructs", "    let _ = codes::LEVEL_GAP_TEST;");
        let diagnostics = check(&root);
        assert!(
            !diagnostics
                .iter()
                .any(|d| d.message.contains("do not construct event"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_wrong_schema_is_reported() {
        let root = std::env::temp_dir().join(format!("qr-validation-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/registry")).expect("tree");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{"indicators":[],"events":[]}"#,
        )
        .expect("fixture");
        fs::write(
            root.join("docs/registry/validation.json"),
            r#"{"schema":"wrong","claims":[]}"#,
        )
        .expect("fixture");
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|d| d.message.contains("schema")));
        fs::remove_dir_all(&root).expect("cleanup");
    }
}

#[cfg(test)]
mod typed_claim_tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn fixture(claim: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "qr-validation-claim-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/registry")).expect("registry tree");
        fs::create_dir_all(root.join("crates/quantrule-model/tests")).expect("test tree");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{"indicators":[{"id":"atr","status":"active","role":"context","outputs":["atr"]}],"events":[]}"#,
        )
        .expect("registry");
        fs::write(
            root.join("docs/registry/validation.json"),
            format!(r#"{{"schema":"quantrule.validation/v2","claims":[{claim}]}}"#),
        )
        .expect("validation");
        fs::write(
            root.join("crates/quantrule-model/tests/claim.rs"),
            "#[test]\nfn claim_construct() {\n    let _ = 1;\n}\n",
        )
        .expect("test");
        root
    }

    const RISK: &str = r#"{"id":"atr","kind":"indicator","claim_type":"risk","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"volatility","predictive_status":"pending","metric":"realized_range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"atr","calibration":{"min_rank_ic":0.05}}"#;

    #[test]
    fn a_risk_indicator_claim_passes() {
        let root = fixture(RISK);
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_direction_claim_on_an_indicator_is_rejected() {
        let claim = RISK.replace(r#""claim_type":"risk""#, r#""claim_type":"direction""#);
        let root = fixture(&claim);
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("direction claim must be a signal event")
        }));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_context_claim_with_a_missing_target_is_rejected() {
        let claim = r#"{"id":"atr","kind":"indicator","claim_type":"context","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"participation","predictive_status":"pending","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"missing","state_column":"atr","state_min":1.0,"min_effect":0.01}"#;
        let root = fixture(claim);
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("target_claim is not a registered claim")
        }));
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
