//! Negative fixtures for the experiment-ledger checker.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

fn temp_root(name: &str) -> std::path::PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-ledger-check-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("config/research/PROGRAM-2026-12-17-01"))
        .expect("ledger fixture directory");
    fs::write(root.join("result.json"), "{}").expect("result fixture");
    root
}

fn hash(byte: char) -> String {
    format!("sha256:{}", byte.to_string().repeat(64))
}

fn entry(id: &str, config_hash: &str, code_hash: &str) -> Value {
    json!({
        "schema": "quantrule.experiment-ledger-entry/v1",
        "experiment_id": id,
        "preregistered_at": "2026-12-18T00:00:00Z",
        "config_hash": config_hash,
        "code_hash": code_hash,
        "partition": "model_dev",
        "result_ref": "result.json",
        "payload": { "premise_id": "P-01" }
    })
}

fn ledger(entries: Vec<Value>) -> Value {
    json!({
        "schema": "quantrule.experiment-ledger/v1",
        "version": 4,
        "ledger_version": 2,
        "entries_count": entries.len(),
        "entries": entries,
    })
}

fn run_check(
    root: &std::path::Path,
    ledger: &Value,
    program: &Value,
    charters: &BTreeMap<String, Value>,
    hashes: &BTreeMap<String, (String, String)>,
) -> Vec<String> {
    let path = root.join("config/research/PROGRAM-2026-12-17-01/experiment-ledger-v2.json");
    fs::write(&path, serde_json::to_string(ledger).expect("ledger JSON")).expect("ledger write");
    let mut diagnostics = Vec::new();
    check(&path, root, program, charters, hashes, &mut diagnostics);
    diagnostics
        .into_iter()
        .map(|diagnostic| diagnostic.message)
        .collect()
}

fn program() -> Value {
    json!({ "experiment_ledger_contract": { "code_hash": hash('a') } })
}

#[test]
fn rejects_wrong_entry_count_and_missing_legacy_ledger() {
    let root = temp_root("count");
    let messages = run_check(
        &root,
        &ledger(Vec::new()),
        &program(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("ledger must contain 279 entries, found 0"))
    );
    assert!(messages.iter().any(|message| {
        message.contains("superseded experiment-ledger.json history must remain readable")
    }));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_duplicate_and_unknown_experiment_prefixes() {
    let root = temp_root("prefix");
    let messages = run_check(
        &root,
        &ledger(vec![
            entry("EXP-UNKNOWN-01", &hash('b'), &hash('a')),
            entry("EXP-UNKNOWN-01", &hash('b'), &hash('a')),
            entry("EXP-PROGRAM-2026-12-17-01-P-01", &hash('b'), &hash('a')),
        ]),
        &program(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("unknown programme prefix"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("repeats experiment_id EXP-UNKNOWN-01"))
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_a_protocol_config_hash_mismatch() {
    let root = temp_root("hash");
    let mut charters = BTreeMap::new();
    charters.insert(
        "P-01".to_owned(),
        json!({
            "premise_id": "P-01",
            "target_variable": "range_atr",
            "null_hypothesis": "no effect",
            "expected_direction": "increase",
            "minimum_meaningful_effect": 0.1,
        }),
    );
    let mut hashes = BTreeMap::new();
    hashes.insert("P-01".to_owned(), (hash('1'), hash('a')));
    let mut item = entry("EXP-PROGRAM-2026-12-17-01-P-01", &hash('2'), &hash('a'));
    item["payload"] = json!({
        "premise_id": "P-01",
        "target_variable": "range_atr",
        "null_hypothesis": "no effect",
        "expected_direction": "increase",
        "minimum_meaningful_effect": 0.1,
    });
    let messages = run_check(&root, &ledger(vec![item]), &program(), &charters, &hashes);
    assert!(
        messages
            .iter()
            .any(|message| message.contains("config_hash disagrees with protocol P-01"))
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_prior_cell_unknown_payload_mismatch_and_missing_coverage() {
    let root = temp_root("prior");
    let path = root.join("config/research/PROGRAM-2026-12-17-01/experiment-ledger-v2.json");
    let mut prior: PriorCells = BTreeMap::new();
    let mut cells = BTreeMap::new();
    cells.insert("CELL-01".to_owned(), json!({ "claim_id": "rvol" }));
    cells.insert("CELL-02".to_owned(), json!({ "claim_id": "adx" }));
    prior.insert("PROGRAM-2026-12-15-01", cells);
    let mut seen = BTreeMap::new();
    let mut diagnostics = Vec::new();

    let mismatch = json!({
        "programme": "PROGRAM-2026-12-15-01",
        "status": "retired",
        "cell_id": "CELL-01",
        "subject": "adx",
    });
    check_prior_entry(
        &path,
        &root,
        "PROGRAM-2026-12-15-01",
        "EXP-PROGRAM-2026-12-15-01-",
        "EXP-PROGRAM-2026-12-15-01-CELL-01",
        mismatch.as_object(),
        &prior,
        &mut seen,
        &mut diagnostics,
    );
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic
            .message
            .contains("payload.subject disagrees with PROGRAM-2026-12-15-01 claims")
    }));

    let unknown = json!({
        "programme": "PROGRAM-2026-12-15-01",
        "status": "retired",
        "cell_id": "CELL-99",
        "subject": "unknown",
    });
    check_prior_entry(
        &path,
        &root,
        "PROGRAM-2026-12-15-01",
        "EXP-PROGRAM-2026-12-15-01-",
        "EXP-PROGRAM-2026-12-15-01-CELL-99",
        unknown.as_object(),
        &prior,
        &mut seen,
        &mut diagnostics,
    );
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic
            .message
            .contains("names unknown PROGRAM-2026-12-15-01 cell CELL-99")
    }));

    let missing = seen
        .get("PROGRAM-2026-12-15-01")
        .cloned()
        .unwrap_or_default();
    diagnostics.clear();
    let expected = prior.get("PROGRAM-2026-12-15-01").expect("prior cells");
    check_prior_coverage(
        "PROGRAM-2026-12-15-01",
        expected,
        &missing,
        &path,
        &root,
        &mut diagnostics,
    );
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic
            .message
            .contains("ledger has no entry for prior PROGRAM-2026-12-15-01 cell CELL-02")
    }));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_characterization_claim_and_metric_mismatch() {
    let root = temp_root("characterization");
    let path = root.join("config/research/PROGRAM-2026-12-17-01/experiment-ledger-v2.json");
    let mut prior: PriorCells = BTreeMap::new();
    let mut cells = BTreeMap::new();
    cells.insert(
        "RVOL-CHAR-A-ABS".to_owned(),
        json!({ "claim_id": "CLM-0209", "metric": "abs_return_atr" }),
    );
    prior.insert("PROGRAM-2026-12-16-01", cells);
    let payload = json!({
        "programme": "PROGRAM-2026-12-16-01",
        "status": "retired_no_edge",
        "cell_id": "RVOL-CHAR-A-ABS",
        "claim_id": "CLM-9999",
        "metric": "range_atr",
    });
    let mut diagnostics = Vec::new();
    let mut seen = BTreeMap::new();
    check_prior_entry(
        &path,
        &root,
        "PROGRAM-2026-12-16-01",
        "EXP-PROGRAM-2026-12-16-01-",
        "EXP-PROGRAM-2026-12-16-01-RVOL-CHAR-A-ABS",
        payload.as_object(),
        &prior,
        &mut seen,
        &mut diagnostics,
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("payload.claim_id disagrees"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("payload.metric disagrees"))
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn rejects_a_malformed_frozen_legacy_ledger() {
    let root = temp_root("legacy-malformed");
    let legacy = root.join("config/research/PROGRAM-2026-12-17-01/experiment-ledger.json");
    fs::write(&legacy, r#"{"version":2,"entries":[]}"#).expect("legacy fixture");
    let messages = run_check(
        &root,
        &ledger(Vec::new()),
        &program(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    );
    assert!(messages.iter().any(|message| {
        message.contains("superseded ledger must remain frozen as version 3 with 154 entries")
    }));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn reports_malformed_prior_programme_records() {
    let root = temp_root("prior-malformed");
    let dir = root.join("config/research/PROGRAM-2026-12-15-01");
    fs::create_dir_all(&dir).expect("prior directory");
    fs::write(dir.join("program.json"), "{not json").expect("malformed program");
    fs::write(dir.join("claims.json"), r#"{"claims":[]}"#).expect("claims fixture");
    let messages = run_check(
        &root,
        &ledger(Vec::new()),
        &program(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    );
    assert!(messages.iter().any(|message| {
        message.contains("cannot read prior programme records for PROGRAM-2026-12-15-01")
    }));
    let _ = fs::remove_dir_all(root);
}
