//! Validate the four model-contract schemas, ownership, and claim relationships.
//!
//! The live `validation.json` history is an immutable v3 registry, so this
//! checker does not rewrite it. It verifies that every claim has exactly one
//! relationship record, that the relationship ownership agrees with the active
//! registry taxonomy, and that indicator, event, claim, and evidence contract
//! schemas keep their distinct responsibilities.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

const SCHEMAS: [(&str, &str); 6] = [
    (
        "docs/registry/indicator.schema.json",
        "indicator-contract/v1",
    ),
    ("docs/registry/event.schema.json", "event-contract/v1"),
    ("docs/registry/claim.schema.json", "claim-contract/v1"),
    ("docs/registry/evidence.schema.json", "evidence-contract/v1"),
    (
        "docs/registry/model-portfolio.schema.json",
        "model-portfolio/v1",
    ),
    (
        "docs/registry/computation-identity.schema.json",
        "computation-identity/v1",
    ),
];
const TAXONOMY_TO_MODEL: [(&str, &str); 15] = [
    ("trend", "trend"),
    ("momentum", "momentum"),
    ("volatility", "volatility"),
    ("risk", "risk"),
    ("volume", "volume"),
    ("participation", "participation"),
    ("flow", "flow"),
    ("liquidity", "liquidity"),
    ("price_action", "price-action"),
    ("structure", "structure"),
    ("progression", "progression"),
    ("path", "path"),
    ("cross_asset", "cross-asset"),
    ("session", "session"),
    ("calendar", "calendar"),
];
const RELATIONSHIP_KEYS: [&str; 9] = [
    "claim_id",
    "subject",
    "model_owner",
    "primitive_family",
    "related_claims",
    "computation_dependencies",
    "semantic_overlap",
    "evidence_dependence",
    "composition_policy",
];
const RELATIONSHIP_ALLOWED_EXTRA: [&str; 1] = ["source_indicators"];
const COMPOSITION_POLICIES: [&str; 2] = ["allowed", "explicit_evidence_required"];
const EVIDENCE_PARTITIONS: [&str; 7] = [
    "model_dev",
    "model_validation",
    "model_confirmation",
    "strategy_dev",
    "strategy_validation",
    "portfolio_dev",
    "portfolio_holdout",
];
const EVIDENCE_CONDITIONS: [&str; 8] = [
    "no_accepted_evidence_programme_closure_retired_or_untested",
    "development_screen_retired_no_edge",
    "development_screen_mechanical_outcome_retired_or_inconclusive",
    "human_approved_retired_claim_mismatch",
    "human_approved_retired_overlapping_evidence",
    "human_approved_retired_evaluator_stop",
    "accepted_baseline_model_validation",
    "superseded_claim_no_accepted_evidence",
];
const RUNTIME_ONLY_FORBIDDEN: [&str; 8] = [
    "grade",
    "trust_grade",
    "acceptance_status",
    "measured_results",
    "predictive_status",
    "validation_results",
    "sample_count",
    "confidence",
];
const FORMULA_KEYS: [&str; 6] = [
    "formula",
    "inputs",
    "parameters",
    "warmup",
    "numerical_behavior",
    "trigger",
];

/// Validate the contract schemas and the claim relationship registry.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    check_schemas(root, &mut diagnostics);
    let registry_path = root.join("docs/registry/indicators.json");
    let validation_path = root.join("docs/registry/validation.json");
    let relationships_path = root.join("docs/registry/claim-relationships.json");
    let (Ok(registry), Ok(validation), Ok(relationships)) = (
        load(&registry_path, root, "indicators.json"),
        load(&validation_path, root, "validation.json"),
        load(&relationships_path, root, "claim-relationships.json"),
    ) else {
        return diagnostics;
    };
    check_relationships(
        root,
        &relationships_path,
        &registry,
        &validation,
        &relationships,
        &mut diagnostics,
    );
    let contracts_path = root.join("docs/registry/contracts.json");
    if let Ok(contracts) = load(&contracts_path, root, "contracts.json") {
        check_contracts(
            root,
            &contracts_path,
            &contracts,
            &registry,
            &validation,
            &mut diagnostics,
        );
    } else {
        diagnostics.push(finding(
            &contracts_path,
            root,
            "cannot read docs/registry/contracts.json",
        ));
    }
    check_research_records(root, &mut diagnostics);
    diagnostics
}

fn schema_requirements(
    root: &Path,
    relative: &str,
) -> Option<(BTreeSet<String>, BTreeSet<String>)> {
    let schema = load(&root.join(relative), root, relative).ok()?;
    let object = schema.as_object()?;
    let required = object
        .get("required")?
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let properties = object
        .get("properties")?
        .as_object()?
        .keys()
        .cloned()
        .collect();
    Some((required, properties))
}

fn check_contracts(
    root: &Path,
    path: &Path,
    contracts: &Value,
    registry: &Value,
    validation: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if contracts.get("schema").and_then(Value::as_str) != Some("quantrule.contract-records/v1") {
        diagnostics.push(finding(
            path,
            root,
            "contracts schema must be quantrule.contract-records/v1",
        ));
    }
    let Some(indicator_schema) = schema_requirements(root, "docs/registry/indicator.schema.json")
    else {
        diagnostics.push(finding(path, root, "missing indicator schema requirements"));
        return;
    };
    let Some(event_schema) = schema_requirements(root, "docs/registry/event.schema.json") else {
        diagnostics.push(finding(path, root, "missing event schema requirements"));
        return;
    };
    let Some(claim_schema) = schema_requirements(root, "docs/registry/claim.schema.json") else {
        diagnostics.push(finding(path, root, "missing claim schema requirements"));
        return;
    };
    let active_indicators: BTreeSet<String> = registry
        .get("indicators")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| row.get("status").and_then(Value::as_str) == Some("active"))
                .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let active_events: BTreeSet<String> = registry
        .get("events")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| row.get("status").and_then(Value::as_str) == Some("active"))
                .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let all_claims: BTreeSet<String> = validation
        .get("claims")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    row.get("claim_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();
    let mut covered_indicators = BTreeSet::new();
    let mut covered_events = BTreeSet::new();
    let mut covered_claims = BTreeSet::new();
    let mut check_records = |key: &str,
                             id_field: &str,
                             required: &BTreeSet<String>,
                             properties: &BTreeSet<String>,
                             expected: &BTreeSet<String>,
                             covered: &mut BTreeSet<String>| {
        let Some(rows) = contracts.get(key).and_then(Value::as_array) else {
            diagnostics.push(finding(
                path,
                root,
                format!("contracts.{key} must be an array"),
            ));
            return;
        };
        for (index, row) in rows.iter().enumerate() {
            let label = format!("contracts.{key}[{index}]");
            let Some(object) = row.as_object() else {
                diagnostics.push(finding(path, root, format!("{label} must be an object")));
                continue;
            };
            for field in required {
                if !object.contains_key(field) {
                    diagnostics.push(finding(
                        path,
                        root,
                        format!("{label} missing required contract field {field}"),
                    ));
                }
            }
            for field in object.keys() {
                if !properties.contains(field) {
                    diagnostics.push(finding(
                        path,
                        root,
                        format!("{label} has field {field} forbidden by its contract schema"),
                    ));
                }
            }
            let id = object
                .get(id_field)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if !covered.insert(id.clone()) {
                diagnostics.push(finding(path, root, format!("{label} repeats {id}")));
            }
            if !expected.contains(&id) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{label} names an unknown or excluded record {id}"),
                ));
            }
        }
        for missing in expected.difference(covered) {
            diagnostics.push(finding(
                path,
                root,
                format!("{key} contract record missing for {missing}"),
            ));
        }
    };
    check_records(
        "indicators",
        "record_id",
        &indicator_schema.0,
        &indicator_schema.1,
        &active_indicators,
        &mut covered_indicators,
    );
    check_records(
        "events",
        "record_id",
        &event_schema.0,
        &event_schema.1,
        &active_events,
        &mut covered_events,
    );
    check_records(
        "claims",
        "claim_id",
        &claim_schema.0,
        &claim_schema.1,
        &all_claims,
        &mut covered_claims,
    );
}

fn check_research_records(root: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let program_dir = root.join("config/research/PROGRAM-2026-12-17-01");
    if !program_dir.is_dir() {
        return;
    }
    let ledger_path = program_dir.join("experiment-ledger.json");
    let ledger = load(&ledger_path, root, "experiment-ledger.json");
    let mut cell_ids = BTreeSet::new();
    if let Ok(ledger) = ledger {
        if ledger.get("schema").and_then(Value::as_str) != Some("quantrule.experiment-ledger/v1") {
            diagnostics.push(finding(
                &ledger_path,
                root,
                "ledger schema must be quantrule.experiment-ledger/v1",
            ));
        }
        if ledger
            .get("search_space")
            .and_then(Value::as_object)
            .is_none()
        {
            diagnostics.push(finding(
                &ledger_path,
                root,
                "ledger must record search_space",
            ));
        }
        let entries = ledger.get("entries").and_then(Value::as_array);
        if entries.is_none_or(Vec::is_empty) {
            diagnostics.push(finding(&ledger_path, root, "ledger must contain entries"));
        } else if let Some(entries) = entries {
            let mut seen = BTreeSet::new();
            for (index, entry) in entries.iter().enumerate() {
                let label = format!("ledger.entries[{index}]");
                for field in [
                    "schema",
                    "experiment_id",
                    "preregistered_at",
                    "config_hash",
                    "code_hash",
                    "partition",
                    "payload",
                ] {
                    if entry.get(field).is_none() {
                        diagnostics.push(finding(
                            &ledger_path,
                            root,
                            format!("{label} missing {field}"),
                        ));
                    }
                }
                if let Some(id) = entry.get("experiment_id").and_then(Value::as_str) {
                    if !seen.insert(id.to_owned()) {
                        diagnostics.push(finding(
                            &ledger_path,
                            root,
                            format!("{label} repeats experiment_id {id}"),
                        ));
                    }
                    if id.starts_with("EXP-PROGRAM-2026-12-17-01-") {
                        cell_ids.insert(
                            id.trim_start_matches("EXP-PROGRAM-2026-12-17-01-")
                                .to_owned(),
                        );
                    }
                }
                if let Some(result_ref) = entry.get("result_ref").and_then(Value::as_str)
                    && !root.join(result_ref).is_file()
                {
                    diagnostics.push(finding(
                        &ledger_path,
                        root,
                        format!("{label} result_ref does not exist: {result_ref}"),
                    ));
                }
            }
        }
    } else {
        diagnostics.push(finding(
            &ledger_path,
            root,
            "cannot read experiment-ledger.json",
        ));
    }
    let Ok(entries) = fs::read_dir(&program_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !name.ends_with("-protocol.json") {
            continue;
        }
        let Ok(protocol) = load(&path, root, name) else {
            continue;
        };
        for field in [
            "null_hypothesis",
            "evaluation_population",
            "minimum_evidence",
            "budget",
            "preregistered_at",
        ] {
            if protocol
                .get(field)
                .and_then(Value::as_str)
                .is_none_or(|value| value.trim().is_empty())
            {
                diagnostics.push(finding(
                    &path,
                    root,
                    format!("{name} missing charter field {field}"),
                ));
            }
        }
        if let Some(cells) = protocol.get("cells").and_then(Value::as_array) {
            for cell in cells {
                let premise = cell
                    .get("premise_id")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown");
                for field in [
                    "null_hypothesis",
                    "expected_direction",
                    "target_variable",
                    "evaluation_population",
                    "minimum_evidence",
                    "budget",
                ] {
                    if cell
                        .get(field)
                        .and_then(Value::as_str)
                        .is_none_or(|value| value.trim().is_empty())
                    {
                        diagnostics.push(finding(
                            &path,
                            root,
                            format!("{name} {premise} missing cell field {field}"),
                        ));
                    }
                }
                if cell
                    .get("minimum_meaningful_effect")
                    .and_then(Value::as_f64)
                    .is_none()
                {
                    diagnostics.push(finding(
                        &path,
                        root,
                        format!("{name} {premise} missing minimum_meaningful_effect"),
                    ));
                }
                if !cell_ids.is_empty() && !cell_ids.contains(premise) {
                    diagnostics.push(finding(
                        &path,
                        root,
                        format!("{name} {premise} has no experiment-ledger entry"),
                    ));
                }
            }
        }
    }
}

fn load(path: &Path, root: &Path, label: &str) -> Result<Value, Diagnostic> {
    let text = fs::read_to_string(path).map_err(|_| {
        Diagnostic::path(
            "model-contracts",
            path,
            root,
            format!("cannot read {label}"),
        )
    })?;
    serde_json::from_str(&text).map_err(|_| {
        Diagnostic::path(
            "model-contracts",
            path,
            root,
            format!("{label} is not valid JSON"),
        )
    })
}

fn check_schemas(root: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for (relative, expected_id) in SCHEMAS {
        let path = root.join(relative);
        let Ok(schema) = load(&path, root, relative) else {
            diagnostics.push(Diagnostic::path(
                "model-contracts",
                &path,
                root,
                format!("cannot read schema {relative}"),
            ));
            continue;
        };
        let Some(object) = schema.as_object() else {
            diagnostics.push(finding(&path, root, "schema must be an object"));
            continue;
        };
        let actual_id = object.get("$id").and_then(Value::as_str).unwrap_or("");
        if !actual_id.contains(expected_id) {
            diagnostics.push(finding(
                &path,
                root,
                format!("$id must contain {expected_id}"),
            ));
        }
        if object.get("additionalProperties").and_then(Value::as_bool) != Some(false) {
            diagnostics.push(finding(&path, root, "additionalProperties must be false"));
        }
        let Some(required) = object.get("required").and_then(Value::as_array) else {
            diagnostics.push(finding(&path, root, "required must be an array"));
            continue;
        };
        if required.is_empty() {
            diagnostics.push(finding(&path, root, "required must not be empty"));
        }
        let Some(properties) = object.get("properties").and_then(Value::as_object) else {
            diagnostics.push(finding(&path, root, "properties must be an object"));
            continue;
        };
        if relative.contains("evidence") {
            for key in FORMULA_KEYS {
                if properties.contains_key(key) {
                    diagnostics.push(finding(
                        &path,
                        root,
                        format!("evidence contract must not carry formula key {key}"),
                    ));
                }
            }
        } else {
            for key in RUNTIME_ONLY_FORBIDDEN {
                if properties.contains_key(key) {
                    diagnostics.push(finding(
                        &path,
                        root,
                        format!("runtime contract must not carry evidence key {key}"),
                    ));
                }
            }
        }
    }
}

fn check_relationships(
    root: &Path,
    path: &Path,
    registry: &Value,
    validation: &Value,
    relationships: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut indicator_owners: BTreeMap<String, String> = BTreeMap::new();
    if let Some(indicators) = registry.get("indicators").and_then(Value::as_array) {
        for indicator in indicators {
            if indicator.get("status").and_then(Value::as_str) != Some("active") {
                continue;
            }
            let id = indicator.get("id").and_then(Value::as_str).unwrap_or("");
            let taxonomy = indicator
                .get("taxonomy")
                .and_then(Value::as_str)
                .unwrap_or("");
            let Some(owner) = TAXONOMY_TO_MODEL
                .iter()
                .find(|(name, _)| *name == taxonomy)
                .map(|(_, owner)| *owner)
            else {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("indicator {id} has unknown taxonomy {taxonomy}"),
                ));
                continue;
            };
            if indicator_owners
                .insert(id.to_owned(), owner.to_owned())
                .is_some()
            {
                diagnostics.push(finding(path, root, format!("duplicate indicator {id}")));
            }
        }
    }
    let mut event_owners: BTreeMap<String, String> = BTreeMap::new();
    if let Some(events) = registry.get("events").and_then(Value::as_array) {
        for event in events {
            if event.get("status").and_then(Value::as_str) != Some("active") {
                continue;
            }
            let id = event.get("id").and_then(Value::as_str).unwrap_or("");
            let indicator = event.get("indicator").and_then(Value::as_str).unwrap_or("");
            let Some(owner) = indicator_owners.get(indicator) else {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("event {id} names an indicator without an owner: {indicator}"),
                ));
                continue;
            };
            event_owners.insert(id.to_owned(), owner.clone());
        }
    }
    let mut claim_subjects: BTreeMap<String, (String, String)> = BTreeMap::new();
    if let Some(claims) = validation.get("claims").and_then(Value::as_array) {
        for claim in claims {
            let claim_id = claim.get("claim_id").and_then(Value::as_str).unwrap_or("");
            let subject = claim.get("subject").and_then(Value::as_str).unwrap_or("");
            let kind = claim.get("kind").and_then(Value::as_str).unwrap_or("");
            let owner = match kind {
                "indicator" => indicator_owners.get(subject),
                "event" => event_owners.get(subject),
                _ => None,
            };
            let Some(owner) = owner else {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("claim {claim_id} subject {subject} has no owning model"),
                ));
                continue;
            };
            if claim_subjects
                .insert(claim_id.to_owned(), (subject.to_owned(), owner.clone()))
                .is_some()
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("duplicate validation claim {claim_id}"),
                ));
            }
        }
    }
    if relationships.get("schema").and_then(Value::as_str)
        != Some("quantrule.claim-relationships/v1")
    {
        diagnostics.push(finding(
            path,
            root,
            "relationship schema must be quantrule.claim-relationships/v1",
        ));
    }
    let Some(entries) = relationships.get("entries").and_then(Value::as_array) else {
        diagnostics.push(finding(path, root, "entries must be an array"));
        return;
    };
    let mut seen_claims = BTreeSet::new();
    for (index, entry) in entries.iter().enumerate() {
        let label = format!("entries[{index}]");
        let Some(object) = entry.as_object() else {
            diagnostics.push(finding(path, root, format!("{label} must be an object")));
            continue;
        };
        for key in RELATIONSHIP_KEYS {
            if !object.contains_key(key) {
                diagnostics.push(finding(path, root, format!("{label} missing key {key}")));
            }
        }
        for key in object.keys() {
            if !RELATIONSHIP_KEYS.contains(&key.as_str())
                && !RELATIONSHIP_ALLOWED_EXTRA.contains(&key.as_str())
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{label} has unknown key {key}"),
                ));
            }
        }
        let claim_id = object.get("claim_id").and_then(Value::as_str).unwrap_or("");
        if !seen_claims.insert(claim_id.to_owned()) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} repeats claim {claim_id}"),
            ));
        }
        let Some((subject, owner)) = claim_subjects.get(claim_id) else {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} names an unknown claim {claim_id}"),
            ));
            continue;
        };
        if object.get("subject").and_then(Value::as_str) != Some(subject.as_str()) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} subject disagrees with claim {claim_id}"),
            ));
        }
        if object.get("model_owner").and_then(Value::as_str) != Some(owner.as_str()) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} model_owner disagrees with claim {claim_id} owner {owner}"),
            ));
        }
        for key in ["primitive_family", "composition_policy"] {
            if object
                .get(key)
                .and_then(Value::as_str)
                .is_none_or(|value| value.trim().is_empty())
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{label}.{key} must be a non-empty string"),
                ));
            }
        }
        if !COMPOSITION_POLICIES.contains(
            &object
                .get("composition_policy")
                .and_then(Value::as_str)
                .unwrap_or(""),
        ) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label}.composition_policy is invalid"),
            ));
        }
        let sources = object.get("source_indicators").and_then(Value::as_array);
        if sources.is_none_or(|values| values.is_empty()) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label}.source_indicators must be non-empty"),
            ));
        }
        for key in [
            "related_claims",
            "computation_dependencies",
            "semantic_overlap",
            "evidence_dependence",
        ] {
            let Some(values) = object.get(key).and_then(Value::as_array) else {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{label}.{key} must be an array"),
                ));
                continue;
            };
            if values.iter().any(|value| !value.is_string()) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{label}.{key} elements must be strings"),
                ));
            }
            if key == "evidence_dependence" {
                if values.is_empty() {
                    diagnostics.push(finding(
                        path,
                        root,
                        format!("{label}.evidence_dependence must record an evidence scope"),
                    ));
                }
                for value in values.iter().filter_map(Value::as_str) {
                    if let Some(message) = evidence_entry_error(value, root) {
                        diagnostics.push(finding(
                            path,
                            root,
                            format!("{label}.evidence_dependence entry {message}: {value}"),
                        ));
                    }
                }
            }
            if key == "related_claims" {
                for related in values.iter().filter_map(Value::as_str) {
                    if related == claim_id {
                        diagnostics.push(finding(
                            path,
                            root,
                            format!("{label}.related_claims includes itself"),
                        ));
                    } else if !claim_subjects.contains_key(related) {
                        diagnostics.push(finding(
                            path,
                            root,
                            format!("{label}.related_claims names unknown claim {related}"),
                        ));
                    }
                }
            }
        }
    }
    for claim_id in claim_subjects.keys() {
        if !seen_claims.contains(claim_id) {
            diagnostics.push(finding(
                path,
                root,
                format!("claim {claim_id} has no relationship record"),
            ));
        }
    }
}

fn evidence_entry_error(value: &str, root: &Path) -> Option<String> {
    if value.starts_with("pending:") {
        return Some("must not be a pending placeholder".to_owned());
    }
    let mut fields = BTreeMap::new();
    for part in value.split(';') {
        let Some((key, field_value)) = part.split_once('=') else {
            return Some("must use semicolon-separated key=value fields".to_owned());
        };
        if !matches!(key, "scope" | "condition" | "evidence") {
            return Some(format!("has unknown field {key:?}"));
        }
        if field_value.trim().is_empty() {
            return Some(format!("field {key:?} must be non-empty"));
        }
        if fields.insert(key, field_value.trim()).is_some() {
            return Some(format!("repeats field {key:?}"));
        }
    }
    for required in ["scope", "condition", "evidence"] {
        if !fields.contains_key(required) {
            return Some(format!("missing field {required:?}"));
        }
    }
    let mut scopes = BTreeSet::new();
    for partition in fields["scope"].split('+') {
        if partition.is_empty()
            || !EVIDENCE_PARTITIONS.contains(&partition)
            || !scopes.insert(partition)
        {
            return Some(format!(
                "scope {:?} must be unique declared partitions joined by '+'",
                fields["scope"]
            ));
        }
    }
    if !EVIDENCE_CONDITIONS.contains(&fields["condition"]) {
        return Some(format!(
            "condition {:?} is not a documented evidence disposition",
            fields["condition"]
        ));
    }
    let evidence = fields["evidence"];
    let path = Path::new(evidence);
    if path.is_absolute()
        || !evidence.starts_with("docs/")
        || path.components().any(|component| {
            matches!(
                component,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
    {
        return Some("must be a repo-relative path inside docs/ without traversal".to_owned());
    }
    let Ok(root) = root.canonicalize() else {
        return Some("the repository root cannot be resolved".to_owned());
    };
    let Ok(docs) = root.join("docs").canonicalize() else {
        return Some("the repository docs/ root cannot be resolved".to_owned());
    };
    let Ok(resolved) = root.join(path).canonicalize() else {
        return Some(format!("evidence path does not exist: {evidence}"));
    };
    if !resolved.starts_with(&docs) {
        return Some("must resolve inside docs/ without a symlink escape".to_owned());
    }
    if !resolved.is_file() {
        return Some(format!("evidence path does not exist: {evidence}"));
    }
    None
}

fn finding(path: &Path, root: &Path, message: impl Into<String>) -> Diagnostic {
    Diagnostic::path("model-contracts", path, root, message)
}

#[cfg(test)]
mod tests {
    use super::check;
    use std::path::PathBuf;

    #[test]
    fn the_repository_contracts_and_relationships_pass() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("workspace root");
        let diagnostics = check(&root);
        assert!(
            diagnostics.is_empty(),
            "model contract diagnostics: {diagnostics:?}"
        );
    }

    #[test]
    fn evidence_entries_require_structured_scope_condition_and_existing_evidence() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("workspace root");
        assert!(super::evidence_entry_error(
            "scope=model_dev;condition=development_screen_mechanical_outcome_retired_or_inconclusive;evidence=docs/reports/2026-12-18/model-premise-remaining-waves.md",
            &root
        )
        .is_none());
        assert!(
            super::evidence_entry_error("pending:no-accepted-evidence-recorded:CLM-0001", &root)
                .is_some_and(|message| message.contains("pending"))
        );
        assert!(super::evidence_entry_error(
            "scope=model_dev;condition=development_screen_mechanical_outcome_retired_or_inconclusive;evidence=docs/reports/2026-12-18/missing.md",
            &root
        )
        .is_some_and(|message| message.contains("does not exist")));
        assert!(
            super::evidence_entry_error(
                "scope=model_dev;evidence=docs/reports/2026-12-18/model-premise-remaining-waves.md",
                &root
            )
            .is_some_and(|message| message.contains("missing field"))
        );
        assert!(
            super::evidence_entry_error(
                "scope=model_dev;condition=accepted_baseline_model_validation;evidence=/etc/passwd",
                &root
            )
            .is_some_and(|message| message.contains("repo-relative"))
        );
        assert!(
            super::evidence_entry_error(
                "scope=model_dev;condition=accepted_baseline_model_validation;evidence=docs/../Cargo.toml",
                &root
            )
            .is_some_and(|message| message.contains("repo-relative"))
        );
        assert!(super::evidence_entry_error(
            "scope=unknown;condition=accepted_baseline_model_validation;evidence=docs/reports/2026-12-15/model-hundred-premise-validation.md",
            &root
        )
        .is_some_and(|message| message.contains("scope")));
        assert!(super::evidence_entry_error(
            "scope=model_dev;condition=unknown_condition;evidence=docs/reports/2026-12-15/model-hundred-premise-validation.md",
            &root
        )
        .is_some_and(|message| message.contains("condition")));
    }

    #[cfg(unix)]
    #[test]
    fn evidence_paths_cannot_escape_docs_through_a_symlink() {
        use std::os::unix::fs::symlink;

        let root =
            std::env::temp_dir().join(format!("qr-model-contracts-symlink-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("docs")).expect("docs dir");
        std::fs::write(root.join("outside.md"), "outside").expect("outside file");
        symlink(root.join("outside.md"), root.join("docs/link.md")).expect("symlink");
        let error = super::evidence_entry_error(
            "scope=model_dev;condition=accepted_baseline_model_validation;evidence=docs/link.md",
            &root,
        )
        .expect("symlink escape rejected");
        assert!(error.contains("inside docs/"), "{error}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
