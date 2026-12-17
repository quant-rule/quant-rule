//! V3 immutable validation-claim flattening and history validation.

use std::collections::BTreeSet;
use std::path::Path;

use crate::report::Diagnostic;
use serde_json::{Map, Value};

const CLAIM_RECORD_KEYS: [&str; 6] = [
    "claim_id",
    "subject",
    "kind",
    "definition",
    "definition_sha256",
    "history",
];
const HISTORY_KEYS: [&str; 10] = [
    "seq",
    "date",
    "event",
    "actor",
    "definition_sha256",
    "predictive_status",
    "trust_grade",
    "acceptance_status",
    "note",
    "validation_result",
];
const HISTORY_REQUIRED: [&str; 8] = [
    "seq",
    "date",
    "event",
    "actor",
    "definition_sha256",
    "predictive_status",
    "trust_grade",
    "acceptance_status",
];
const HISTORY_EVENTS: [&str; 7] = [
    "registered",
    "migrated",
    "validation_recorded",
    "accepted",
    "retired",
    "superseded",
    "decision_recorded",
];
const ACCEPTANCE_STATUSES: [&str; 4] = ["not_accepted", "accepted", "retired", "superseded"];
const TRUST_GRADES: [&str; 4] = ["A", "B", "C", "D"];
const DEFINITION_KEYS: [&str; 28] = [
    "construct_tests",
    "construct_status",
    "primary_outcome",
    "horizon_bars",
    "target_atr",
    "stop_atr",
    "baseline",
    "claim_type",
    "metric",
    "calibration",
    "target_claim",
    "source_column",
    "state_column",
    "state_values",
    "state_min",
    "state_max",
    "state_all",
    "expected_direction",
    "min_effect",
    "notes",
    "source_version",
    "model_version",
    "units",
    "timeframes",
    "preregistration",
    "data_partitions",
    "validation_results",
    "source_formula",
];
const DEFINITION_REQUIRED: [&str; 11] = [
    "construct_tests",
    "construct_status",
    "primary_outcome",
    "claim_type",
    "source_version",
    "model_version",
    "units",
    "timeframes",
    "preregistration",
    "data_partitions",
    "validation_results",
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

pub(super) fn flatten_v3_claims(
    claims: &[Value],
    path: &Path,
    root: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Value> {
    let mut flattened = Vec::new();
    let mut seen_claim_ids = BTreeSet::new();
    for (index, raw) in claims.iter().enumerate() {
        let label = format!("claims[{index}]");
        let Some(record) = raw.as_object() else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label} must be an object"),
            ));
            continue;
        };
        let keys: BTreeSet<&str> = record.keys().map(String::as_str).collect();
        let missing: Vec<_> = CLAIM_RECORD_KEYS
            .iter()
            .filter(|key| !keys.contains(**key))
            .collect();
        let extra: Vec<_> = keys
            .iter()
            .filter(|key| !CLAIM_RECORD_KEYS.contains(key))
            .collect();
        if !missing.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label} missing keys: {missing:?}"),
            ));
        }
        if !extra.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label} unknown keys: {extra:?}"),
            ));
        }
        let Some(claim_id) = record
            .get("claim_id")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.claim_id must be a non-empty string"),
            ));
            continue;
        };
        if !claim_id.strip_prefix("CLM-").is_some_and(|suffix| {
            !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
        }) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.claim_id must match CLM-<digits>"),
            ));
        }
        if !seen_claim_ids.insert(claim_id.to_owned()) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.claim_id duplicate: {claim_id}"),
            ));
        }
        let Some(subject) = record
            .get("subject")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.subject must be a non-empty string"),
            ));
            continue;
        };
        let Some(kind) = record.get("kind").and_then(Value::as_str) else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.kind must be a string"),
            ));
            continue;
        };
        if !KINDS.contains(&kind) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.kind is invalid"),
            ));
            continue;
        }
        let Some(definition) = record.get("definition").and_then(Value::as_object) else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.definition must be an object"),
            ));
            continue;
        };
        let definition_keys: BTreeSet<&str> = definition.keys().map(String::as_str).collect();
        let missing_definition: Vec<_> = DEFINITION_REQUIRED
            .iter()
            .filter(|key| !definition_keys.contains(**key))
            .collect();
        let extra_definition: Vec<_> = definition_keys
            .iter()
            .filter(|key| !DEFINITION_KEYS.contains(key))
            .collect();
        if !missing_definition.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.definition missing keys: {missing_definition:?}"),
            ));
        }
        if !extra_definition.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.definition unknown keys: {extra_definition:?}"),
            ));
        }
        validate_claim_metadata(definition, &label, path, root, diagnostics);
        let canonical =
            serde_json::to_string(&Value::Object(definition.clone())).unwrap_or_default();
        let computed_hash = crate::claims::sha256_hex(canonical.as_bytes());
        let stored_hash = record
            .get("definition_sha256")
            .and_then(Value::as_str)
            .unwrap_or("");
        if computed_hash != stored_hash {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.definition_sha256 does not match the immutable definition"),
            ));
        }
        let Some(history) = record.get("history").and_then(Value::as_array) else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.history must be an array"),
            ));
            continue;
        };
        if history.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.history must not be empty"),
            ));
            continue;
        }
        let latest = validate_history(history, &label, &computed_hash, path, root, diagnostics);
        let Some(latest) = latest else {
            continue;
        };
        let mut flat = definition.clone();
        for key in [
            "source_version",
            "model_version",
            "units",
            "timeframes",
            "preregistration",
            "data_partitions",
            "validation_results",
            "source_formula",
        ] {
            flat.remove(key);
        }
        flat.insert("id".to_owned(), Value::String(subject.to_owned()));
        flat.insert("kind".to_owned(), Value::String(kind.to_owned()));
        flat.insert("claim_id".to_owned(), Value::String(claim_id.to_owned()));
        flat.insert(
            "predictive_status".to_owned(),
            Value::String(latest.predictive_status),
        );
        flat.insert(
            "trust_grade".to_owned(),
            latest.trust_grade.map(Value::String).unwrap_or(Value::Null),
        );
        flat.insert(
            "acceptance_status".to_owned(),
            Value::String(latest.acceptance_status),
        );
        flattened.push(Value::Object(flat));
    }
    flattened
}

struct LatestState {
    predictive_status: String,
    trust_grade: Option<String>,
    acceptance_status: String,
}

fn validate_claim_metadata(
    definition: &Map<String, Value>,
    label: &str,
    path: &Path,
    root: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for key in ["source_version", "model_version"] {
        if !definition
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty())
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.definition.{key} must be a non-empty string"),
            ));
        }
    }
    if let Some(units) = definition.get("units")
        && !units.is_null()
        && !units.as_str().is_some_and(|value| !value.trim().is_empty())
    {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.definition.units must be null or a non-empty string"),
        ));
    }
    for key in ["timeframes", "data_partitions"] {
        let Some(values) = definition.get(key).and_then(Value::as_array) else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.definition.{key} must be an array"),
            ));
            continue;
        };
        if values
            .iter()
            .any(|value| !value.as_str().is_some_and(|text| !text.is_empty()))
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.definition.{key} must contain non-empty strings"),
            ));
        }
    }
    if let Some(direction) = definition.get("expected_direction") {
        let valid = direction
            .as_str()
            .is_some_and(|value| matches!(value, "increase" | "decrease"));
        if !valid {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.definition.expected_direction must be increase or decrease"),
            ));
        }
    }
    if let Some(preregistration) = definition.get("preregistration")
        && !preregistration.is_null()
        && !preregistration
            .as_str()
            .is_some_and(|value| !value.trim().is_empty())
    {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.definition.preregistration must be null or a non-empty string"),
        ));
    }
    let Some(results) = definition
        .get("validation_results")
        .and_then(Value::as_array)
    else {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.definition.validation_results must be an array"),
        ));
        return;
    };
    for (result_index, result) in results.iter().enumerate() {
        let result_label = format!("{label}.definition.validation_results[{result_index}]");
        let Some(result) = result.as_object() else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{result_label} must be an object"),
            ));
            continue;
        };
        if !result
            .get("path")
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty())
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{result_label}.path must be a non-empty string"),
            ));
        }
        if !result
            .get("sha256")
            .and_then(Value::as_str)
            .is_some_and(|value| {
                value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{result_label}.sha256 must be 64 hex characters"),
            ));
        }
    }
}

fn validate_history(
    history: &[Value],
    label: &str,
    definition_sha256: &str,
    path: &Path,
    root: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<LatestState> {
    let mut previous: Option<(String, String)> = None;
    let mut latest = None;
    for (expected_seq, raw) in history.iter().enumerate() {
        let event_label = format!("{label}.history[{}]", expected_seq);
        let expected_seq = expected_seq + 1;
        let Some(event) = raw.as_object() else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label} must be an object"),
            ));
            return None;
        };
        let keys: BTreeSet<&str> = event.keys().map(String::as_str).collect();
        let missing: Vec<_> = HISTORY_REQUIRED
            .iter()
            .filter(|key| !keys.contains(**key))
            .collect();
        if !missing.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label} missing keys: {missing:?}"),
            ));
        }
        let extra: Vec<_> = keys
            .iter()
            .filter(|key| !HISTORY_KEYS.contains(key))
            .collect();
        if !extra.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label} unknown keys: {extra:?}"),
            ));
        }
        if event.get("seq").and_then(Value::as_u64) != Some(expected_seq as u64) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.seq must be {expected_seq}"),
            ));
        }
        let date = event.get("date").and_then(Value::as_str).unwrap_or("");
        if !is_date(date) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.date must be YYYY-MM-DD"),
            ));
        }
        let event_name = event.get("event").and_then(Value::as_str).unwrap_or("");
        if !HISTORY_EVENTS.contains(&event_name) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.event is invalid"),
            ));
        }
        if !event
            .get("actor")
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty())
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.actor must be a non-empty string"),
            ));
        }
        if event.get("definition_sha256").and_then(Value::as_str) != Some(definition_sha256) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.definition_sha256 does not match the claim definition"),
            ));
        }
        let predictive_status = event
            .get("predictive_status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if !STATUSES.contains(&predictive_status.as_str()) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.predictive_status is invalid"),
            ));
        }
        let trust_grade = event
            .get("trust_grade")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if let Some(grade) = trust_grade.as_deref()
            && !TRUST_GRADES.contains(&grade)
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.trust_grade must be null or A/B/C/D"),
            ));
        }
        let acceptance_status = event
            .get("acceptance_status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if !ACCEPTANCE_STATUSES.contains(&acceptance_status.as_str()) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.acceptance_status is invalid"),
            ));
        }
        if expected_seq == 1 && !matches!(event_name, "registered" | "migrated") {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.event must be registered or migrated for seq 1"),
            ));
        }
        if expected_seq > 1 && matches!(event_name, "registered" | "migrated") {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.event cannot repeat or introduce an initial event"),
            ));
        }
        if event_name == "accepted" && acceptance_status != "accepted" {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.accepted requires acceptance_status accepted"),
            ));
        }
        if event_name == "retired" && acceptance_status != "retired" {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.retired requires acceptance_status retired"),
            ));
        }
        if event_name == "superseded" && acceptance_status != "superseded" {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label}.superseded requires acceptance_status superseded"),
            ));
        }
        if acceptance_status == "accepted"
            && (!matches!(trust_grade.as_deref(), Some("A" | "B")) || predictive_status != "pass")
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label} accepted claim must have trust_grade A/B and predictive_status pass"),
            ));
        }
        if matches!(trust_grade.as_deref(), Some("C" | "D")) && acceptance_status == "accepted" {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{event_label} trust grade C/D cannot be accepted"),
            ));
        }
        if let Some((previous_date, previous_acceptance)) = &previous {
            if date < previous_date.as_str() {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{event_label}.date precedes the previous event"),
                ));
            }
            if matches!(previous_acceptance.as_str(), "retired" | "superseded") {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{event_label} cannot append to a retired or superseded claim"),
                ));
            }
            if previous_acceptance == "accepted" && !matches!(event_name, "retired" | "superseded")
            {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{event_label} must retire or supersede an accepted claim"),
                ));
            }
        }
        previous = Some((date.to_owned(), acceptance_status.clone()));
        latest = Some(LatestState {
            predictive_status,
            trust_grade,
            acceptance_status,
        });
    }
    latest
}

fn is_date(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value[..4].bytes().all(|byte| byte.is_ascii_digit())
        && value[5..7].bytes().all(|byte| byte.is_ascii_digit())
        && value[8..].bytes().all(|byte| byte.is_ascii_digit())
}
