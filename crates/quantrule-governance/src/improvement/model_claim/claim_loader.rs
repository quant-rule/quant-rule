//! Resolve a claim record from either a historical v2 claims file or the
//! immutable v3 registry.

use serde_json::Value;

const CLAIM_SCHEMA_V2: &str = "quantrule.validation/v2";
const CLAIM_SCHEMA_V3: &str = "quantrule.validation/v3";

/// Resolve the requested claim to a flat definition value.
pub(super) fn load_claim_value(document: &Value, claim_id: &str) -> Result<Value, String> {
    let schema = document.get("schema").and_then(Value::as_str).unwrap_or("");
    if schema != CLAIM_SCHEMA_V2 && schema != CLAIM_SCHEMA_V3 {
        return Err(format!(
            "claims schema must be {CLAIM_SCHEMA_V2} or {CLAIM_SCHEMA_V3}"
        ));
    }
    let raw_claims = document
        .get("claims")
        .and_then(Value::as_array)
        .ok_or_else(|| "claims must be an array".to_owned())?;
    if schema == CLAIM_SCHEMA_V2 {
        let mut found = raw_claims
            .iter()
            .find(|claim| claim.get("id").and_then(Value::as_str) == Some(claim_id))
            .cloned()
            .ok_or_else(|| format!("claim {claim_id} is not registered"))?;
        if let Some(object) = found.as_object_mut() {
            let has_subject = object
                .get("subject")
                .and_then(Value::as_str)
                .is_some_and(|value| !value.trim().is_empty());
            if !has_subject {
                let subject = object
                    .get("id")
                    .cloned()
                    .unwrap_or_else(|| Value::String(claim_id.to_owned()));
                object.insert("subject".to_owned(), subject);
            }
        }
        return Ok(found);
    }
    let selected = raw_claims
        .iter()
        .find(|claim| claim.get("claim_id").and_then(Value::as_str) == Some(claim_id))
        .or_else(|| {
            raw_claims
                .iter()
                .filter(|claim| claim.get("subject").and_then(Value::as_str) == Some(claim_id))
                .min_by_key(|claim| claim_history_closed(claim))
        })
        .ok_or_else(|| format!("claim {claim_id} is not registered"))?;
    let definition = selected
        .get("definition")
        .and_then(Value::as_object)
        .ok_or_else(|| format!("claim {claim_id} has no definition object"))?;
    let latest = selected
        .get("history")
        .and_then(Value::as_array)
        .and_then(|history| history.last())
        .ok_or_else(|| format!("claim {claim_id} has no history"))?;
    let mut flat = definition.clone();
    flat.insert("id".to_owned(), Value::String(claim_id.to_owned()));
    if let Some(subject) = selected.get("subject").cloned() {
        flat.insert("subject".to_owned(), subject);
    }
    flat.insert(
        "subject".to_owned(),
        selected
            .get("subject")
            .cloned()
            .unwrap_or_else(|| Value::String(claim_id.to_owned())),
    );
    flat.insert(
        "kind".to_owned(),
        selected
            .get("kind")
            .cloned()
            .unwrap_or_else(|| Value::String(String::new())),
    );
    flat.insert(
        "predictive_status".to_owned(),
        latest
            .get("predictive_status")
            .cloned()
            .unwrap_or_else(|| Value::String(String::new())),
    );
    flat.insert(
        "acceptance_status".to_owned(),
        latest
            .get("acceptance_status")
            .cloned()
            .unwrap_or_else(|| Value::String(String::new())),
    );
    flat.insert(
        "trust_grade".to_owned(),
        latest.get("trust_grade").cloned().unwrap_or(Value::Null),
    );
    flat.insert(
        "claim_id".to_owned(),
        selected
            .get("claim_id")
            .cloned()
            .unwrap_or_else(|| Value::String(String::new())),
    );
    Ok(Value::Object(flat))
}

fn claim_history_closed(claim: &Value) -> bool {
    let latest = claim
        .get("history")
        .and_then(Value::as_array)
        .and_then(|history| history.last());
    matches!(
        latest
            .and_then(|event| event.get("acceptance_status"))
            .and_then(Value::as_str),
        Some("superseded" | "retired")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_v2_claim_keeps_its_explicit_subject_and_defaults_to_its_id() {
        let document = json!({
            "schema": CLAIM_SCHEMA_V2,
            "claims": [
                {"id": "BP-07-test", "subject": "level.balance_price_test", "kind": "event"},
                {"id": "signal.ema_pair_cross", "kind": "event"}
            ]
        });
        let explicit = load_claim_value(&document, "BP-07-test").expect("explicit subject");
        assert_eq!(explicit["subject"], "level.balance_price_test");
        assert_eq!(explicit["id"], "BP-07-test");
        let implicit =
            load_claim_value(&document, "signal.ema_pair_cross").expect("default subject");
        assert_eq!(implicit["subject"], "signal.ema_pair_cross");
    }
}
