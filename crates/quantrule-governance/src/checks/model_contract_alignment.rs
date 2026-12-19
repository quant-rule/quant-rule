//! Cross-file alignment checks for model contract records.
//!
//! Contract records are stored separately from the indicator registry and the
//! claim relationship registry; this checker fails closed when they drift.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

use super::model_contracts::{TAXONOMY_TO_MODEL, load};

pub(super) fn schema_requirements(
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

pub(super) fn check_contract_alignment(
    path: &Path,
    root: &Path,
    contracts: &Value,
    registry: &Value,
    relationships: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(relationship_rows) = relationships.get("entries").and_then(Value::as_array) else {
        return;
    };
    let relationships_by_id: BTreeMap<&str, &Value> = relationship_rows
        .iter()
        .filter_map(|row| row.get("claim_id").and_then(Value::as_str).zip(Some(row)))
        .collect();
    if let Some(claims) = contracts.get("claims").and_then(Value::as_array) {
        for row in claims {
            let Some(claim_id) = row.get("claim_id").and_then(Value::as_str) else {
                continue;
            };
            let Some(relationship) = relationships_by_id.get(claim_id) else {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("claim contract {claim_id} has no relationship record"),
                ));
                continue;
            };
            if let Some(message) = contract_claim_alignment_error(row, relationship) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!(
                        "claim contract {claim_id} disagrees with claim-relationships: {message}"
                    ),
                ));
            }
        }
    }
    let indicator_by_id: BTreeMap<&str, &Value> = registry
        .get("indicators")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| row.get("id").and_then(Value::as_str).zip(Some(row)))
        .collect();
    if let Some(indicators) = contracts.get("indicators").and_then(Value::as_array) {
        for row in indicators {
            let Some(id) = row.get("record_id").and_then(Value::as_str) else {
                continue;
            };
            let Some(source) = indicator_by_id.get(id) else {
                continue;
            };
            if let Some(message) = contract_indicator_alignment_error(row, source) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("indicator contract {id} disagrees with indicators.json: {message}"),
                ));
            }
        }
    }
    let event_by_id: BTreeMap<&str, &Value> = registry
        .get("events")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| row.get("id").and_then(Value::as_str).zip(Some(row)))
        .collect();
    let taxonomy_owner: BTreeMap<&str, &str> = TAXONOMY_TO_MODEL.into_iter().collect();
    let indicator_owner: BTreeMap<&str, &str> = registry
        .get("indicators")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let id = row.get("id").and_then(Value::as_str)?;
            let taxonomy = row.get("taxonomy").and_then(Value::as_str)?;
            let owner = taxonomy_owner.get(taxonomy)?;
            Some((id, *owner))
        })
        .collect();
    if let Some(events) = contracts.get("events").and_then(Value::as_array) {
        for row in events {
            let Some(id) = row.get("record_id").and_then(Value::as_str) else {
                continue;
            };
            let Some(source) = event_by_id.get(id) else {
                continue;
            };
            if let Some(message) = contract_event_alignment_error(row, source) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("event contract {id} disagrees with indicators.json: {message}"),
                ));
            }
            let indicator = source
                .get("indicator")
                .and_then(Value::as_str)
                .unwrap_or("");
            if let Some(expected_owner) = indicator_owner.get(indicator)
                && row.get("owner_model").and_then(Value::as_str) != Some(*expected_owner)
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!(
                        "event contract {id} owner_model must be {expected_owner}, not {}",
                        row.get("owner_model")
                            .and_then(Value::as_str)
                            .unwrap_or("missing")
                    ),
                ));
            }
        }
    }
}

fn string_list(value: &Value, key: &str) -> Option<Vec<String>> {
    value.get(key).and_then(Value::as_array).map(|values| {
        values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    })
}

fn contract_claim_alignment_error(contract: &Value, relationship: &Value) -> Option<String> {
    for key in ["model_owner", "primitive_family", "source_indicators"] {
        let contract_value = if key == "source_indicators" {
            string_list(contract, key)
        } else {
            contract
                .get(key)
                .and_then(Value::as_str)
                .map(|value| vec![value.to_owned()])
        };
        let relationship_value = if key == "source_indicators" {
            string_list(relationship, key)
        } else {
            relationship
                .get(key)
                .and_then(Value::as_str)
                .map(|value| vec![value.to_owned()])
        };
        if contract_value != relationship_value {
            return Some(format!("{key} differs"));
        }
    }
    for key in [
        "related_claims",
        "computation_dependencies",
        "semantic_overlap",
        "evidence_dependence",
    ] {
        if string_list(contract, key) != string_list(relationship, key) {
            return Some(format!("{key} differs"));
        }
    }
    let policy = contract
        .get("permitted_composition")
        .and_then(Value::as_object)
        .and_then(|object| object.get("policy"))
        .and_then(Value::as_str);
    if policy
        != relationship
            .get("composition_policy")
            .and_then(Value::as_str)
    {
        return Some("permitted_composition.policy differs from composition_policy".to_owned());
    }
    None
}

fn contract_indicator_alignment_error(contract: &Value, source: &Value) -> Option<String> {
    for key in ["formula", "role", "taxonomy"] {
        if contract.get(key).and_then(Value::as_str) != source.get(key).and_then(Value::as_str) {
            return Some(format!("{key} differs"));
        }
    }
    for key in ["inputs", "parameters"] {
        if string_list(contract, key) != string_list(source, key) {
            return Some(format!("{key} differs"));
        }
    }
    if contract.get("code").and_then(Value::as_u64) != source.get("code").and_then(Value::as_u64) {
        return Some("code differs".to_owned());
    }
    if contract.get("available_at").and_then(Value::as_str)
        != source.get("availability").and_then(Value::as_str)
    {
        return Some("available_at differs from availability".to_owned());
    }
    None
}

fn contract_event_alignment_error(contract: &Value, source: &Value) -> Option<String> {
    let (contract_key, source_key) = ("trigger", "formula");
    if contract.get(contract_key).and_then(Value::as_str)
        != source.get(source_key).and_then(Value::as_str)
    {
        return Some(format!("{contract_key} differs from {source_key}"));
    }
    if contract.get("code").and_then(Value::as_u64) != source.get("code").and_then(Value::as_u64) {
        return Some("code differs".to_owned());
    }
    if string_list(contract, "precedence").unwrap_or_default()
        != string_list(source, "precedence").unwrap_or_default()
    {
        return Some("precedence differs".to_owned());
    }
    let indicator = source
        .get("indicator")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !string_list(contract, "source_indicator_bindings")
        .unwrap_or_default()
        .iter()
        .any(|binding| binding == indicator)
    {
        return Some(format!(
            "source_indicator_bindings does not include {indicator}"
        ));
    }
    None
}

pub(super) fn check_relationship_reciprocity(
    path: &Path,
    root: &Path,
    entries: &[Value],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut related_by_claim: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in entries {
        let Some(claim_id) = entry.get("claim_id").and_then(Value::as_str) else {
            continue;
        };
        let related = entry
            .get("related_claims")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        related_by_claim.insert(claim_id.to_owned(), related);
    }
    for (claim_id, related) in &related_by_claim {
        for other in related {
            if !related_by_claim
                .get(other)
                .is_some_and(|links| links.contains(claim_id))
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("relationship {claim_id}->{other} is not reciprocal"),
                ));
            }
        }
    }
}

fn finding(path: &Path, root: &Path, message: impl Into<String>) -> Diagnostic {
    Diagnostic::path("model-contracts", path, root, message)
}

#[cfg(test)]
mod tests {
    use super::contract_claim_alignment_error;
    use serde_json::json;

    #[test]
    fn claim_contract_alignment_rejects_relationship_drift() {
        let contract = json!({
            "model_owner": "trend",
            "primitive_family": "trend",
            "source_indicators": ["ema"],
            "related_claims": [],
            "computation_dependencies": [],
            "semantic_overlap": [],
            "evidence_dependence": ["scope=model_dev;condition=no_accepted_evidence_programme_closure_retired_or_untested;evidence=docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md"],
            "permitted_composition": {"policy": "allowed"}
        });
        let matching = json!({
            "model_owner": "trend",
            "primitive_family": "trend",
            "source_indicators": ["ema"],
            "related_claims": [],
            "computation_dependencies": [],
            "semantic_overlap": [],
            "evidence_dependence": ["scope=model_dev;condition=no_accepted_evidence_programme_closure_retired_or_untested;evidence=docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md"],
            "composition_policy": "allowed"
        });
        let relationship = json!({
            "model_owner": "trend",
            "primitive_family": "trend",
            "source_indicators": ["ema"],
            "related_claims": ["CLM-0001"],
            "computation_dependencies": [],
            "semantic_overlap": ["ema"],
            "evidence_dependence": ["scope=model_dev;condition=no_accepted_evidence_programme_closure_retired_or_untested;evidence=docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md"],
            "composition_policy": "explicit_evidence_required"
        });
        assert!(contract_claim_alignment_error(&contract, &matching).is_none());
        let error =
            contract_claim_alignment_error(&contract, &relationship).expect("drift is rejected");
        assert!(error.contains("related_claims"), "{error}");
    }
}
