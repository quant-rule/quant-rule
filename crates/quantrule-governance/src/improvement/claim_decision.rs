//! Append an immutable claim-decision event to the validation registry.
//!
//! This is the deterministic bridge from an evidence/validator/human decision
//! record to the append-only claim history that strategy compilation reads.
//! It never changes a claim's immutable definition or hash; it only appends a
//! new history event and validates the resulting registry with the same
//! fail-closed parser used by research tooling.

use std::fs;
use std::path::PathBuf;

use serde_json::{Map, Value, json};

use crate::claims::ClaimRegistry;

const EVENTS: [&str; 4] = [
    "accepted",
    "retired",
    "validation_recorded",
    "decision_recorded",
];
const PREDICTIVE: [&str; 6] = [
    "pending",
    "pass",
    "no_edge",
    "defect",
    "inconclusive",
    "not_applicable",
];
const GRADES: [&str; 4] = ["A", "B", "C", "D"];
const ACCEPTANCE: [&str; 4] = ["not_accepted", "accepted", "retired", "superseded"];

struct Args {
    registry: PathBuf,
    claim_id: String,
    event: String,
    date: String,
    actor: String,
    predictive_status: String,
    trust_grade: Option<String>,
    acceptance_status: Option<String>,
    note: Option<String>,
    evidence_id: Option<String>,
    validator_id: Option<String>,
}

/// Run `qr-governance improvement claim-decision`.
///
/// # Errors
///
/// Returns a message for invalid arguments, an unknown claim, an invalid
/// transition, or a write failure.
pub fn run(args: &[String]) -> Result<(), String> {
    let parsed = parse_args(args)?;
    append(&parsed)
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut registry = PathBuf::from("docs/registry/validation.json");
    let mut claim_id = None;
    let mut event = None;
    let mut date = None;
    let mut actor = None;
    let mut predictive_status = None;
    let mut trust_grade = None;
    let mut acceptance_status = None;
    let mut note = None;
    let mut evidence_id = None;
    let mut validator_id = None;
    let mut write = false;
    let mut index = 0;
    while index < args.len() {
        let key = args[index].as_str();
        let value = |index: &mut usize| -> Result<String, String> {
            *index += 1;
            args.get(*index)
                .cloned()
                .ok_or_else(|| format!("{key} needs a value"))
        };
        match key {
            "--write" => write = true,
            "--registry" => registry = PathBuf::from(value(&mut index)?),
            "--claim-id" => claim_id = Some(value(&mut index)?),
            "--event" => event = Some(value(&mut index)?),
            "--date" => date = Some(value(&mut index)?),
            "--actor" => actor = Some(value(&mut index)?),
            "--predictive-status" => predictive_status = Some(value(&mut index)?),
            "--trust-grade" => trust_grade = Some(value(&mut index)?),
            "--acceptance-status" => acceptance_status = Some(value(&mut index)?),
            "--note" => note = Some(value(&mut index)?),
            "--evidence-id" => evidence_id = Some(value(&mut index)?),
            "--validator-id" => validator_id = Some(value(&mut index)?),
            other => return Err(format!("unknown argument {other}")),
        }
        index += 1;
    }
    let (Some(claim_id), Some(event), Some(date), Some(actor), Some(predictive_status)) =
        (claim_id, event, date, actor, predictive_status)
    else {
        return Err(
            "--claim-id, --event, --date, --actor, and --predictive-status are required".to_owned(),
        );
    };
    if !EVENTS.contains(&event.as_str()) {
        return Err(
            "--event must be accepted, retired, validation_recorded, or decision_recorded"
                .to_owned(),
        );
    }
    if !PREDICTIVE.contains(&predictive_status.as_str()) {
        return Err("--predictive-status is invalid".to_owned());
    }
    if let Some(grade) = &trust_grade
        && !GRADES.contains(&grade.as_str())
    {
        return Err("--trust-grade must be A, B, C, or D".to_owned());
    }
    if let Some(status) = &acceptance_status
        && !ACCEPTANCE.contains(&status.as_str())
    {
        return Err(
            "--acceptance-status must be not_accepted, accepted, retired, or superseded".to_owned(),
        );
    }
    if !write {
        return Err("--write is required to update the validation registry".to_owned());
    }
    Ok(Args {
        registry,
        claim_id,
        event,
        date,
        actor,
        predictive_status,
        trust_grade,
        acceptance_status,
        note,
        evidence_id,
        validator_id,
    })
}

fn append(args: &Args) -> Result<(), String> {
    let text = fs::read_to_string(&args.registry)
        .map_err(|error| format!("cannot read {}: {error}", args.registry.display()))?;
    let mut document: Value = serde_json::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", args.registry.display()))?;
    let claims = document
        .get_mut("claims")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| "validation registry has no claims array".to_owned())?;
    let claim = claims
        .iter_mut()
        .find(|claim| claim.get("claim_id").and_then(Value::as_str) == Some(args.claim_id.as_str()))
        .ok_or_else(|| format!("unknown claim {}", args.claim_id))?;
    let definition_sha256 = claim
        .get("definition_sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| "claim has no definition_sha256".to_owned())?
        .to_owned();
    let history = claim
        .get_mut("history")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| "claim has no history array".to_owned())?;
    let seq = history
        .iter()
        .filter_map(|event| event.get("seq").and_then(Value::as_u64))
        .max()
        .unwrap_or(0)
        + 1;
    let acceptance_status =
        args.acceptance_status
            .clone()
            .unwrap_or_else(|| match args.event.as_str() {
                "accepted" => "accepted".to_owned(),
                "retired" => "retired".to_owned(),
                _ => "not_accepted".to_owned(),
            });
    let mut event = Map::new();
    event.insert("seq".to_owned(), json!(seq));
    event.insert("date".to_owned(), json!(args.date));
    event.insert("event".to_owned(), json!(args.event));
    event.insert("actor".to_owned(), json!(args.actor));
    event.insert("definition_sha256".to_owned(), json!(definition_sha256));
    event.insert(
        "predictive_status".to_owned(),
        json!(args.predictive_status),
    );
    event.insert(
        "trust_grade".to_owned(),
        args.trust_grade
            .as_ref()
            .map_or(Value::Null, |grade| json!(grade)),
    );
    event.insert("acceptance_status".to_owned(), json!(acceptance_status));
    if let Some(note) = &args.note {
        event.insert("note".to_owned(), json!(note));
    }
    if args.evidence_id.is_some() || args.validator_id.is_some() {
        event.insert(
            "validation_result".to_owned(),
            json!({
                "evidence_id": args.evidence_id,
                "validator_id": args.validator_id,
            }),
        );
    }
    history.push(Value::Object(event));
    ClaimRegistry::parse(&document).map_err(|errors| errors.join("; "))?;
    let encoded = serde_json::to_string_pretty(&document)
        .map_err(|error| format!("cannot encode validation registry: {error}"))?;
    fs::write(&args.registry, format!("{encoded}\n"))
        .map_err(|error| format!("cannot write {}: {error}", args.registry.display()))?;
    println!(
        "claim {} appended seq {} event {} ({} / {})",
        args.claim_id, seq, args.event, args.predictive_status, acceptance_status
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::claims::{ClaimRegistry, definition_sha256};
    use serde_json::json;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(1);

    fn fixture() -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "qr-claim-decision-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).expect("temp root");
        let definition = json!({
            "claim_type": "magnitude",
            "metric": "range_atr",
            "horizon_bars": 20,
            "baseline": "matched",
            "min_effect": 0.1,
            "construct_tests": ["a::test"],
            "construct_status": "covered",
            "primary_outcome": "volatility",
            "source_version": "test@1",
            "model_version": "model:test@2026-12-17",
            "units": "ATR",
            "timeframes": ["1h"],
            "preregistration": "test-protocol",
            "data_partitions": ["model_dev"],
            "validation_results": []
        });
        let hash = definition_sha256(&definition);
        let document = json!({
            "schema": "quantrule.validation/v3",
            "version": "test.1",
            "claims": [{
                "claim_id": "CLM-0001",
                "subject": "ema",
                "kind": "indicator",
                "definition": definition,
                "definition_sha256": hash,
                "history": [{
                    "seq": 1,
                    "date": "2026-12-17",
                    "event": "registered",
                    "actor": "human",
                    "definition_sha256": hash,
                    "predictive_status": "pending",
                    "trust_grade": null,
                    "acceptance_status": "not_accepted"
                }]
            }]
        });
        let path = root.join("validation.json");
        fs::write(
            &path,
            serde_json::to_string_pretty(&document).expect("fixture json"),
        )
        .expect("fixture write");
        path
    }

    fn args(path: &Path, extra: &[(&str, &str)]) -> Vec<String> {
        let mut args = vec![
            "--registry".to_owned(),
            path.to_string_lossy().into_owned(),
            "--claim-id".to_owned(),
            "CLM-0001".to_owned(),
            "--date".to_owned(),
            "2026-12-17".to_owned(),
            "--actor".to_owned(),
            "human".to_owned(),
            "--write".to_owned(),
        ];
        for (key, value) in extra {
            args.push((*key).to_owned());
            args.push((*value).to_owned());
        }
        args
    }

    #[test]
    fn appends_an_accepted_decision_without_rewriting_the_definition() {
        let path = fixture();
        let args = args(
            &path,
            &[
                ("--event", "accepted"),
                ("--predictive-status", "pass"),
                ("--trust-grade", "B"),
                ("--note", "accepted fixture"),
                ("--evidence-id", "E-1"),
                ("--validator-id", "V-1"),
            ],
        );
        run(&args).expect("append");
        let registry = ClaimRegistry::load(&path).expect("registry remains valid");
        let claim = registry.get("CLM-0001").expect("claim");
        assert_eq!(claim.history.len(), 2);
        assert_eq!(claim.history[1].seq, 2);
        assert_eq!(claim.history[1].acceptance_status.as_str(), "accepted");
        assert!(claim.is_eligible());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn rejects_an_accepted_decision_without_a_passing_ab_grade() {
        let path = fixture();
        let args = args(
            &path,
            &[("--event", "accepted"), ("--predictive-status", "pending")],
        );
        let error = run(&args).expect_err("invalid acceptance");
        assert!(error.contains("accepted claim requires"), "{error}");
        let registry = ClaimRegistry::load(&path).expect("registry unchanged");
        assert_eq!(registry.get("CLM-0001").expect("claim").history.len(), 1);
        let _ = fs::remove_file(&path);
    }
}
