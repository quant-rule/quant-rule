//! Tests for the immutable claim registry reader and eligibility contract.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::*;

fn event(seq: u64, event: &str, grade: Option<&str>, acceptance: &str, status: &str) -> Value {
    json!({
        "seq": seq,
        "date": "2026-12-16",
        "event": event,
        "actor": "test",
        "definition_sha256": "placeholder",
        "predictive_status": status,
        "trust_grade": grade,
        "acceptance_status": acceptance,
        "note": "fixture"
    })
}

fn record(claim_id: &str, subject: &str, definition: Value, history: Vec<Value>) -> Value {
    let hash = definition_sha256(&definition);
    let mut history = history;
    for item in &mut history {
        item["definition_sha256"] = Value::String(hash.clone());
    }
    json!({
        "claim_id": claim_id,
        "subject": subject,
        "kind": "indicator",
        "definition": definition,
        "definition_sha256": hash,
        "history": history
    })
}

fn definition(claim_type: &str) -> Value {
    json!({
        "claim_type": claim_type,
        "construct_status": "covered",
        "construct_tests": ["test"],
        "primary_outcome": "participation",
        "source_version": "test@1",
        "model_version": "model:price-core@2026-12-13",
        "units": "ratio",
        "timeframes": ["1h"],
        "preregistration": null,
        "data_partitions": [],
        "validation_results": []
    })
}

fn parsed(history: Vec<Value>, claim_type: &str) -> Result<ClaimRegistry, Vec<String>> {
    ClaimRegistry::parse(&json!({
        "schema": SCHEMA,
        "version": "test.1",
        "claims": [record("CLM-0001", "rvol", definition(claim_type), history)]
    }))
}

fn accepted_history(grade: &str) -> Vec<Value> {
    vec![
        event(1, "registered", None, "not_accepted", "pending"),
        event(2, "validation_recorded", None, "not_accepted", "pass"),
        event(3, "accepted", Some(grade), "accepted", "pass"),
    ]
}

#[test]
fn an_accepted_a_claim_is_eligible() {
    let registry = parsed(accepted_history("A"), "magnitude").expect("registry");
    let claim = registry.get("CLM-0001").expect("claim");
    assert_eq!(
        claim.eligibility(),
        Eligibility::Eligible {
            grade: TrustGrade::A
        }
    );
    assert!(claim.is_eligible());
}

#[test]
fn an_accepted_b_claim_is_eligible() {
    let registry = parsed(accepted_history("B"), "magnitude").expect("registry");
    let claim = registry.get("CLM-0001").expect("claim");
    assert_eq!(
        claim.eligibility(),
        Eligibility::Eligible {
            grade: TrustGrade::B
        }
    );
}

#[test]
fn grade_c_is_diagnostic_only() {
    let registry = parsed(accepted_history("C"), "magnitude");
    assert!(registry.is_err(), "accepted grade C must not parse");
    let claim = Claim {
        claim_id: "CLM-0001".to_owned(),
        subject: "rvol".to_owned(),
        kind: "indicator".to_owned(),
        definition: definition("magnitude"),
        definition_sha256: String::new(),
        history: vec![ClaimEvent {
            seq: 1,
            date: "2026-12-16".to_owned(),
            event: "migrated".to_owned(),
            actor: "test".to_owned(),
            definition_sha256: String::new(),
            predictive_status: "pending".to_owned(),
            trust_grade: Some(TrustGrade::C),
            acceptance_status: AcceptanceStatus::NotAccepted,
            note: None,
            validation_result: None,
        }],
    };
    assert_eq!(claim.eligibility(), Eligibility::DiagnosticOnly);
    assert!(!claim.is_eligible());
}

#[test]
fn grade_d_blocks_promotion() {
    let claim = Claim {
        claim_id: "CLM-0001".to_owned(),
        subject: "rvol".to_owned(),
        kind: "indicator".to_owned(),
        definition: definition("magnitude"),
        definition_sha256: String::new(),
        history: vec![ClaimEvent {
            seq: 1,
            date: "2026-12-16".to_owned(),
            event: "migrated".to_owned(),
            actor: "test".to_owned(),
            definition_sha256: String::new(),
            predictive_status: "pending".to_owned(),
            trust_grade: Some(TrustGrade::D),
            acceptance_status: AcceptanceStatus::NotAccepted,
            note: None,
            validation_result: None,
        }],
    };
    assert_eq!(
        claim.eligibility(),
        Eligibility::Ineligible("trust grade D blocks promotion")
    );
}

#[test]
fn legacy_and_diagnostic_claims_are_ineligible() {
    for claim_type in ["legacy", "diagnostic"] {
        let registry = parsed(
            vec![event(1, "migrated", None, "not_accepted", "pending")],
            claim_type,
        )
        .expect("registry");
        let claim = registry.get("CLM-0001").expect("claim");
        assert!(matches!(claim.eligibility(), Eligibility::Ineligible(_)));
    }
}

#[test]
fn a_pending_claim_is_ineligible() {
    let registry = parsed(
        vec![event(1, "migrated", None, "not_accepted", "pending")],
        "magnitude",
    )
    .expect("registry");
    assert_eq!(
        registry.get("CLM-0001").expect("claim").eligibility(),
        Eligibility::Ineligible("not_accepted")
    );
}

#[test]
fn an_accepted_claim_can_be_retired() {
    let mut history = accepted_history("B");
    history.push(event(4, "retired", Some("B"), "retired", "pass"));
    let registry = parsed(history, "magnitude").expect("registry");
    let claim = registry.get("CLM-0001").expect("claim");
    assert_eq!(claim.latest().acceptance_status, AcceptanceStatus::Retired);
    assert_eq!(claim.eligibility(), Eligibility::Ineligible("retired"));
}

#[test]
fn an_accepted_claim_cannot_be_accepted_twice() {
    let mut history = accepted_history("B");
    history.push(event(4, "accepted", Some("B"), "accepted", "pass"));
    let result = parsed(history, "magnitude");
    assert!(result.is_err());
    let errors = result.expect_err("duplicate acceptance");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("must retire or supersede")),
        "{errors:?}"
    );
}

#[test]
fn a_retired_claim_cannot_be_appended() {
    let mut history = accepted_history("B");
    history.push(event(4, "retired", Some("B"), "retired", "pass"));
    history.push(event(
        5,
        "validation_recorded",
        Some("B"),
        "retired",
        "pass",
    ));
    let result = parsed(history, "magnitude");
    assert!(result.is_err());
    let errors = result.expect_err("append after retirement");
    assert!(
        errors.iter().any(|error| error.contains("cannot append")),
        "{errors:?}"
    );
}

#[test]
fn duplicate_claim_ids_fail() {
    let claim = record(
        "CLM-0001",
        "rvol",
        definition("magnitude"),
        vec![event(1, "migrated", None, "not_accepted", "pending")],
    );
    let result = ClaimRegistry::parse(&json!({
        "schema": SCHEMA,
        "version": "test.1",
        "claims": [claim.clone(), claim]
    }));
    assert!(result.is_err());
    assert!(
        result
            .expect_err("duplicate")
            .iter()
            .any(|error| error.contains("duplicate"))
    );
}

#[test]
fn an_edited_definition_fails_the_hash() {
    let mut claim = record(
        "CLM-0001",
        "rvol",
        definition("magnitude"),
        vec![event(1, "migrated", None, "not_accepted", "pending")],
    );
    claim["definition"]["claim_type"] = json!("direction");
    let result = ClaimRegistry::parse(&json!({
        "schema": SCHEMA,
        "version": "test.1",
        "claims": [claim]
    }));
    assert!(result.is_err());
    assert!(
        result
            .expect_err("edited definition")
            .iter()
            .any(|error| error.contains("definition_sha256 does not match"))
    );
}

#[test]
fn a_missing_history_field_fails() {
    let mut claim = record(
        "CLM-0001",
        "rvol",
        definition("magnitude"),
        vec![event(1, "migrated", None, "not_accepted", "pending")],
    );
    claim["history"][0]
        .as_object_mut()
        .expect("event")
        .remove("actor");
    let result = ClaimRegistry::parse(&json!({
        "schema": SCHEMA,
        "version": "test.1",
        "claims": [claim]
    }));
    assert!(result.is_err());
    assert!(
        result
            .expect_err("missing actor")
            .iter()
            .any(|error| error.contains("actor is required"))
    );
}

#[test]
fn an_unknown_history_field_fails() {
    let mut claim = record(
        "CLM-0001",
        "rvol",
        definition("magnitude"),
        vec![event(1, "migrated", None, "not_accepted", "pending")],
    );
    claim["history"][0]["unexpected"] = json!(true);
    let result = ClaimRegistry::parse(&json!({
        "schema": SCHEMA,
        "version": "test.1",
        "claims": [claim]
    }));
    assert!(result.is_err());
    assert!(
        result
            .expect_err("unknown field")
            .iter()
            .any(|error| error.contains("is unknown"))
    );
}

#[test]
fn definition_hash_is_independent_of_key_order() {
    let first: Value = serde_json::from_str(
        r#"{"claim_type":"magnitude","construct_status":"covered","construct_tests":["test"]}"#,
    )
    .expect("first");
    let second: Value = serde_json::from_str(
        r#"{"construct_tests":["test"],"construct_status":"covered","claim_type":"magnitude"}"#,
    )
    .expect("second");
    assert_eq!(definition_sha256(&first), definition_sha256(&second));
}

#[test]
fn an_ambiguous_subject_lookup_never_picks_silently() {
    let first = record(
        "CLM-0001",
        "rvol",
        definition("magnitude"),
        accepted_history("A"),
    );
    let second = record(
        "CLM-0002",
        "rvol",
        definition("magnitude"),
        accepted_history("B"),
    );
    let registry = ClaimRegistry::parse(&json!({
        "schema": SCHEMA,
        "version": "test.1",
        "claims": [first, second]
    }))
    .expect("registry");
    assert!(
        registry
            .eligible_claim_for_subject("rvol")
            .expect_err("ambiguous")
            .contains("several eligible claims")
    );
}

#[test]
fn the_repository_registry_preserves_accepted_and_superseded_claims() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let registry = ClaimRegistry::load(&root.join("docs/registry/validation.json"))
        .expect("repository registry");
    assert_eq!(registry.claims.len(), 241);
    let accepted = registry
        .claims
        .iter()
        .filter(|claim| claim.latest().acceptance_status == AcceptanceStatus::Accepted)
        .map(|claim| claim.claim_id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(accepted, ["CLM-0038", "CLM-0172"]);
    for claim_id in ["CLM-0038", "CLM-0172"] {
        let claim = registry.get(claim_id).expect("accepted claim");
        assert!(claim.is_eligible(), "{claim_id} must be eligible");
        assert_eq!(claim.history.len(), 3);
        assert!(
            !claim
                .definition
                .get("validation_results")
                .and_then(Value::as_array)
                .expect("validation results")
                .is_empty()
        );
    }
    for claim_id in ["CLM-0207", "CLM-0208"] {
        let claim = registry.get(claim_id).expect("historical claim");
        assert_eq!(
            claim.latest().acceptance_status,
            AcceptanceStatus::Superseded
        );
        assert!(!claim.is_eligible());
    }
    let eligible = registry
        .claims
        .iter()
        .filter(|claim| claim.is_eligible())
        .count();
    assert_eq!(eligible, 2);
    let legacy = registry
        .claims
        .iter()
        .filter(|claim| claim.claim_type() == "legacy")
        .count();
    assert!(legacy > 0);
    let preregistered = (209..=234)
        .map(|id| format!("CLM-{id:04}"))
        .filter_map(|id| registry.get(&id))
        .collect::<Vec<_>>();
    assert_eq!(preregistered.len(), 26);
    assert!(preregistered.iter().all(|claim| !claim.is_eligible()));
    let retired = preregistered
        .iter()
        .filter(|claim| claim.latest().acceptance_status == AcceptanceStatus::Retired)
        .count();
    let pending = preregistered
        .iter()
        .filter(|claim| claim.latest().acceptance_status == AcceptanceStatus::NotAccepted)
        .count();
    assert_eq!(retired, 12);
    assert_eq!(pending, 14);
    assert!(preregistered.iter().all(|claim| claim.history.len() == 2));
}

#[test]
fn the_migration_mapping_preserves_every_current_v2_claim() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/reports/2026-12-16/validation-v2-source.json"))
            .expect("v2 source snapshot"),
    )
    .expect("v2 source JSON");
    let map: BTreeMap<String, String> = serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/reports/2026-12-16/claim-id-map.json"))
            .expect("claim id map"),
    )
    .expect("claim id map JSON");
    let registry = ClaimRegistry::load(&root.join("docs/registry/validation.json"))
        .expect("repository registry");
    let source_claims = source["claims"].as_array().expect("v2 claims");
    assert_eq!(source_claims.len(), 206);
    assert_eq!(map.len(), 206);
    for source_claim in source_claims {
        let subject = source_claim["id"].as_str().expect("v2 id");
        let claim_id = map.get(subject).expect("mapped claim id");
        let claim = registry.get(claim_id).expect("migrated claim");
        assert_eq!(claim.subject, subject);
        assert_eq!(claim.kind, source_claim["kind"].as_str().expect("kind"));
        let source_object = source_claim.as_object().expect("v2 object");
        for (key, value) in source_object {
            if matches!(
                key.as_str(),
                "id" | "kind" | "target_claim" | "predictive_status"
            ) {
                continue;
            }
            assert_eq!(
                claim.definition.get(key),
                Some(value),
                "{claim_id}.{key} changed during migration"
            );
        }
        if let Some(target) = source_claim.get("target_claim").and_then(Value::as_str) {
            assert_eq!(
                claim.definition.get("target_claim").and_then(Value::as_str),
                map.get(target).map(String::as_str),
                "{claim_id}.target_claim was not remapped"
            );
        }
        assert_eq!(
            claim.latest().predictive_status,
            source_claim["predictive_status"].as_str().expect("status")
        );
        let expected_acceptance = if subject == "rvol" || subject == "signal.rvol_expansion" {
            AcceptanceStatus::Accepted
        } else {
            AcceptanceStatus::NotAccepted
        };
        assert_eq!(
            claim.latest().acceptance_status,
            expected_acceptance,
            "{claim_id} acceptance changed"
        );
    }
}

#[test]
fn the_superseded_migration_preserves_the_historical_definitions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source: Value = serde_json::from_str(
        &std::fs::read_to_string(
            root.join("docs/reports/2026-12-16/validation-v2-superseded.json"),
        )
        .expect("superseded source snapshot"),
    )
    .expect("superseded source JSON");
    let map: BTreeMap<String, String> = serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/reports/2026-12-16/claim-id-map.json"))
            .expect("claim id map"),
    )
    .expect("claim id map JSON");
    let registry = ClaimRegistry::load(&root.join("docs/registry/validation.json"))
        .expect("repository registry");
    for source_claim in source["claims"].as_array().expect("claims") {
        let subject = source_claim["id"].as_str().expect("id");
        let claim = registry
            .by_subject(subject)
            .find(|claim| claim.latest().acceptance_status == AcceptanceStatus::Superseded)
            .expect("superseded claim");
        assert_eq!(claim.kind, source_claim["kind"].as_str().expect("kind"));
        let source_object = source_claim.as_object().expect("object");
        for (key, value) in source_object {
            if key == "id" || key == "kind" || key == "target_claim" {
                continue;
            }
            assert_eq!(
                claim.definition.get(key),
                Some(value),
                "{} {key} changed during migration",
                claim.claim_id
            );
        }
        assert_eq!(
            claim.definition.get("target_claim").and_then(Value::as_str),
            source_claim
                .get("target_claim")
                .and_then(Value::as_str)
                .and_then(|target| map.get(target))
                .map(String::as_str),
            "{} target_claim changed",
            claim.claim_id
        );
    }
}
