//! Tests for the validation-claim checker.

use super::*;

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::json;

    use super::*;
    use crate::claims::sha256_hex;

    pub(super) fn flat_to_v3(claim: Value, claim_id: &str) -> Value {
        let mut object = claim.as_object().expect("flat claim").clone();
        let subject = object
            .remove("id")
            .and_then(|value| value.as_str().map(str::to_owned))
            .expect("flat claim id");
        let kind = object
            .remove("kind")
            .and_then(|value| value.as_str().map(str::to_owned))
            .expect("flat claim kind");
        let predictive_status = object
            .remove("predictive_status")
            .unwrap_or_else(|| json!("pending"));
        object
            .entry("source_version".to_owned())
            .or_insert_with(|| json!("test@1"));
        object
            .entry("model_version".to_owned())
            .or_insert_with(|| json!("model:price-core@2026-12-13"));
        object.entry("units".to_owned()).or_insert(Value::Null);
        object
            .entry("timeframes".to_owned())
            .or_insert_with(|| json!([]));
        object
            .entry("preregistration".to_owned())
            .or_insert(Value::Null);
        object
            .entry("data_partitions".to_owned())
            .or_insert_with(|| json!([]));
        object
            .entry("validation_results".to_owned())
            .or_insert_with(|| json!([]));
        let definition = Value::Object(object);
        let hash = sha256_hex(serde_json::to_string(&definition).unwrap().as_bytes());
        json!({
            "claim_id": claim_id,
            "subject": subject,
            "kind": kind,
            "definition": definition,
            "definition_sha256": hash,
            "history": [{
                "seq": 1,
                "date": "2026-12-16",
                "event": "migrated",
                "actor": "migration",
                "definition_sha256": hash,
                "predictive_status": predictive_status,
                "trust_grade": null,
                "acceptance_status": "not_accepted",
                "note": "fixture"
            }]
        })
    }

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
        let flat = json!({
            "id": "level.gap_test",
            "kind": "event",
            "claim_type": "legacy",
            "construct_tests": [format!("reachability::{test_name}")],
            "construct_status": "covered",
            "primary_outcome": "none",
            "predictive_status": "pending"
        });
        let document = json!({
            "schema": "quantrule.validation/v3",
            "claims": [flat_to_v3(flat, "CLM-0001")]
        });
        fs::write(
            root.join("docs/registry/validation.json"),
            serde_json::to_string(&document).expect("json"),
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
    fn a_test_that_observes_the_event_code_is_reachable() {
        let root = reachability_fixture(
            "constructs",
            "    let events: Vec<EventRecord> = Vec::new();\n    assert!(events.iter().any(|event| event.event_code == codes::LEVEL_GAP_TEST));",
        );
        let diagnostics = check(&root);
        assert!(
            !diagnostics
                .iter()
                .any(|d| d.message.contains("do not construct event")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_constant_list_helper_is_not_construct_coverage() {
        let root = reachability_fixture(
            "constant_list_constructs",
            "    let codes = constant_codes();\n    assert_eq!(codes.len(), 1);\n}\n\nfn constant_codes() -> Vec<u64> {\n    vec![codes::LEVEL_GAP_TEST]\n}\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("do not construct event")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_wrong_module_construct_citation_is_reported() {
        let root = reachability_fixture(
            "constructs",
            "    let events: Vec<EventRecord> = Vec::new();\n    assert!(events.iter().any(|event| event.event_code == codes::LEVEL_GAP_TEST));",
        );
        let path = root.join("docs/registry/validation.json");
        let mut document: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("validation fixture"))
                .expect("validation JSON");
        let definition = document["claims"][0]["definition"]
            .as_object_mut()
            .expect("definition");
        definition.insert(
            "construct_tests".to_owned(),
            json!(["other_module::constructs"]),
        );
        let hash = sha256_hex(
            serde_json::to_string(&Value::Object(definition.clone()))
                .expect("canonical definition")
                .as_bytes(),
        );
        document["claims"][0]["definition_sha256"] = json!(hash);
        for event in document["claims"][0]["history"]
            .as_array_mut()
            .expect("history")
        {
            event["definition_sha256"] = json!(hash);
        }
        fs::write(
            &path,
            serde_json::to_string(&document).expect("validation JSON"),
        )
        .expect("rewrite citation");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("names a missing function")),
            "{diagnostics:?}"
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

    use serde_json::json;

    use super::tests::flat_to_v3;
    use super::*;

    fn write_document(root: &Path, claim: Value) {
        let document = json!({
            "schema": "quantrule.validation/v3",
            "claims": [claim]
        });
        fs::write(
            root.join("docs/registry/validation.json"),
            serde_json::to_string(&document).expect("json"),
        )
        .expect("validation");
    }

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
        let flat: Value = serde_json::from_str(claim).expect("claim JSON");
        write_document(&root, flat_to_v3(flat, "CLM-0001"));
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
    fn a_direction_claim_on_an_indicator_requires_source_and_rationale() {
        let claim = RISK.replace(r#""claim_type":"risk""#, r#""claim_type":"direction""#);
        let root = fixture(&claim);
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("indicator direction claim needs source_column and notes rationale")
        }));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_direction_claim_on_a_reading_with_rationale_passes() {
        let claim = r#"{"id":"atr","kind":"indicator","claim_type":"direction","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"path_directional","predictive_status":"pending","metric":"barrier_net","horizon_bars":20,"baseline":"matched_barrier","target_atr":1.0,"stop_atr":1.0,"source_column":"atr","notes":"indicator state sign is a directional hypothesis"}"#;
        let root = fixture(claim);
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_context_claim_with_state_all_passes() {
        let claim = r#"{"id":"atr","kind":"indicator","claim_type":"context","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"participation","predictive_status":"pending","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"CLM-0001","state_all":[{"column":"atr","min":1.0},{"column":"atr","match_prediction":true}],"min_effect":0.01,"notes":"state condition"}"#;
        let root = fixture(claim);
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_state_all_clause_cannot_mix_match_prediction_and_values() {
        let claim = r#"{"id":"atr","kind":"indicator","claim_type":"context","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"participation","predictive_status":"pending","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"CLM-0001","state_all":[{"column":"atr","match_prediction":true,"values":[1]}],"min_effect":0.01}"#;
        let root = fixture(claim);
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("must not mix match_prediction with values or bounds")
        }));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_invalid_expected_direction_is_rejected() {
        let claim = RISK.replace(
            r#""baseline":"unconditional""#,
            r#""baseline":"unconditional","expected_direction":"sideways""#,
        );
        let root = fixture(&claim);
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("expected_direction must be increase or decrease")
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

    #[test]
    fn an_edited_definition_is_reported() {
        let root = fixture(RISK);
        let path = root.join("docs/registry/validation.json");
        let mut document: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        document["claims"][0]["definition"]["notes"] = json!("edited");
        fs::write(&path, serde_json::to_string(&document).expect("json")).expect("write");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| { d.message.contains("definition_sha256 does not match") })
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_context_claim_with_cross_column_state_clauses_passes() {
        let claim = r#"{"id":"atr","kind":"indicator","claim_type":"context","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"participation","predictive_status":"pending","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"CLM-0001","state_all":[{"column":"atr","oppose_prediction":true},{"column":"atr","match_column":"atr"},{"column":"atr","oppose_column":"atr"}],"min_effect":0.01}"#;
        let root = fixture(claim);
        let diagnostics = check(&root);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_state_all_clause_accepts_exactly_one_mode() {
        let claim = r#"{"id":"atr","kind":"indicator","claim_type":"context","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"participation","predictive_status":"pending","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"CLM-0001","state_all":[{"column":"atr","oppose_prediction":true,"match_column":"atr"}],"min_effect":0.01}"#;
        let root = fixture(claim);
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("must choose exactly one of match_prediction")
        }));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_event_state_filter_requires_a_registered_reading_condition() {
        let reading_columns: std::collections::BTreeSet<String> =
            ["atr".to_owned()].into_iter().collect();
        let path = Path::new("validation.json");
        let root = Path::new(".");
        let valid: serde_json::Map<String, Value> = json!({
            "state_column": "atr",
            "state_min": 1.0
        })
        .as_object()
        .expect("object")
        .clone();
        let mut diagnostics = Vec::new();
        crate::checks::validation::check_event_state_filter(
            &valid,
            "claim",
            path,
            root,
            &reading_columns,
            &mut diagnostics,
        );
        assert!(diagnostics.is_empty(), "{diagnostics:?}");

        let invalid: serde_json::Map<String, Value> = json!({
            "state_column": "missing",
            "state_values": [1],
            "state_max": 2.0
        })
        .as_object()
        .expect("object")
        .clone();
        let mut diagnostics = Vec::new();
        crate::checks::validation::check_event_state_filter(
            &invalid,
            "claim",
            path,
            root,
            &reading_columns,
            &mut diagnostics,
        );
        let messages: Vec<String> = diagnostics.iter().map(|d| d.message.clone()).collect();
        assert!(
            messages
                .iter()
                .any(|m| m.contains("not a registered reading"))
        );
        assert!(
            messages
                .iter()
                .any(|m| m.contains("must not mix state_values"))
        );

        let missing: serde_json::Map<String, Value> = json!({"state_values": [1]})
            .as_object()
            .expect("object")
            .clone();
        let mut diagnostics = Vec::new();
        crate::checks::validation::check_event_state_filter(
            &missing,
            "claim",
            path,
            root,
            &reading_columns,
            &mut diagnostics,
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("require state_column"))
        );
    }

    #[test]
    fn an_accepted_c_grade_is_rejected() {
        let root = fixture(RISK);
        let path = root.join("docs/registry/validation.json");
        let mut document: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        let hash = document["claims"][0]["definition_sha256"].clone();
        document["claims"][0]["history"] = json!([
            {
                "seq": 1, "date": "2026-12-16", "event": "migrated", "actor": "migration",
                "definition_sha256": hash, "predictive_status": "pending",
                "trust_grade": null, "acceptance_status": "not_accepted", "note": "fixture"
            },
            {
                "seq": 2, "date": "2026-12-16", "event": "accepted", "actor": "human",
                "definition_sha256": hash, "predictive_status": "pass",
                "trust_grade": "C", "acceptance_status": "accepted", "note": "invalid"
            }
        ]);
        fs::write(&path, serde_json::to_string(&document).expect("json")).expect("write");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| { d.message.contains("trust grade C/D cannot be accepted") })
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_indicator_magnitude_claim_rejects_state_filter_fields() {
        let claim = r#"{"id":"atr","kind":"indicator","claim_type":"magnitude","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"volatility","predictive_status":"pending","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"atr","min_effect":0.1,"state_column":"atr","state_values":[1]}"#;
        let root = fixture(claim);
        let diagnostics = check(&root);
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("state_column is not supported on this claim type")
        }));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_state_all_malformed_bound_is_rejected() {
        let claim = r#"{"id":"atr","kind":"indicator","claim_type":"context","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"participation","predictive_status":"pending","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"CLM-0001","state_all":[{"column":"atr","values":[1],"min":"1"}],"min_effect":0.01}"#;
        let root = fixture(claim);
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.message.contains("min must be a number") })
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_legacy_context_state_gate_requires_a_typed_non_empty_condition() {
        for (state_fields, expected) in [
            (
                r#""state_column":"atr""#,
                "needs state_values or a state bound",
            ),
            (
                r#""state_column":"atr","state_values":[]"#,
                "state_values must be a non-empty numeric list",
            ),
            (
                r#""state_column":"atr","state_values":[1],"state_min":"1""#,
                "state_min must be a number",
            ),
            (
                r#""state_column":"atr","state_min":"1""#,
                "state_min must be a number",
            ),
        ] {
            let claim = format!(
                r#"{{"id":"atr","kind":"indicator","claim_type":"context","construct_tests":["claim_construct"],"construct_status":"covered","primary_outcome":"participation","predictive_status":"pending","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"CLM-0001",{state_fields},"min_effect":0.01}}"#
            );
            let root = fixture(&claim);
            let diagnostics = check(&root);
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.message.contains(expected)),
                "expected {expected:?} in {diagnostics:?}"
            );
            fs::remove_dir_all(&root).expect("cleanup");
        }
    }
}
