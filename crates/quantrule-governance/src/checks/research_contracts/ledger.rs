//! Experiment-ledger validation for the frozen research programme.
//!
//! The ledger is split from the protocol/claims checks so the per-experiment
//! history can grow without exceeding the source file-size limit.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::report::Diagnostic;

use super::super::model_contracts::load;
use super::{finding, is_sha256_token, valid_timestamp};

const PROGRAMME_PREFIX: &str = "EXP-PROGRAM-2026-12-17-01-";
const PRIOR_PREFIXES: [(&str, &str, usize); 4] = [
    ("EXP-PROGRAM-2026-12-14-01-", "PROGRAM-2026-12-14-01", 3),
    ("EXP-PROGRAM-2026-12-15-01-", "PROGRAM-2026-12-15-01", 10),
    ("EXP-PROGRAM-2026-12-15-02-", "PROGRAM-2026-12-15-02", 90),
    ("EXP-PROGRAM-2026-12-16-01-", "PROGRAM-2026-12-16-01", 26),
];
const EXPECTED_LEDGER_ENTRIES: usize = 279;

type PriorCells = BTreeMap<&'static str, BTreeMap<String, Value>>;

pub(super) fn check(
    path: &Path,
    root: &Path,
    program: &Value,
    cell_charters: &BTreeMap<String, Value>,
    cell_hashes: &BTreeMap<String, (String, String)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Ok(ledger) = load(path, root, "experiment-ledger-v2.json") else {
        diagnostics.push(finding(path, root, "cannot read experiment-ledger-v2.json"));
        return;
    };
    if ledger.get("schema").and_then(Value::as_str) != Some("quantrule.experiment-ledger/v1") {
        diagnostics.push(finding(
            path,
            root,
            "ledger schema must be quantrule.experiment-ledger/v1",
        ));
    }
    if ledger.get("version").and_then(Value::as_u64) != Some(4)
        || ledger.get("ledger_version").and_then(Value::as_u64) != Some(2)
    {
        diagnostics.push(finding(
            path,
            root,
            "ledger must be programme version 4 / ledger version 2",
        ));
    }
    let expected_code_hash = program
        .get("experiment_ledger_contract")
        .and_then(Value::as_object)
        .and_then(|object| object.get("code_hash"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if !is_sha256_token(expected_code_hash) {
        diagnostics.push(finding(
            path,
            root,
            "program.json must declare experiment_ledger_contract.code_hash",
        ));
    }
    let Some(entries) = ledger.get("entries").and_then(Value::as_array) else {
        diagnostics.push(finding(path, root, "ledger must contain entries"));
        return;
    };
    if entries.len() != EXPECTED_LEDGER_ENTRIES {
        diagnostics.push(finding(
            path,
            root,
            format!(
                "ledger must contain {EXPECTED_LEDGER_ENTRIES} entries, found {}",
                entries.len()
            ),
        ));
    }
    if ledger.get("entries_count").and_then(Value::as_u64) != Some(entries.len() as u64) {
        diagnostics.push(finding(
            path,
            root,
            "ledger entries_count disagrees with its entries array",
        ));
    }
    let mut prior_counts: BTreeMap<&str, usize> = BTreeMap::new();
    let prior = prior_cells(root, diagnostics);
    let mut seen_prior: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut current_count = 0_usize;
    let mut seen_ids = BTreeSet::new();
    let mut ledger_cells = BTreeSet::new();
    let mut previous_time: Option<String> = None;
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
            let present = entry
                .get(field)
                .is_some_and(|value| !value.is_null() && value.as_str() != Some(""));
            if !present {
                diagnostics.push(finding(path, root, format!("{label} missing {field}")));
            }
        }
        let timestamp = entry
            .get("preregistered_at")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !valid_timestamp(timestamp) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} preregistered_at is not YYYY-MM-DDTHH:MM:SSZ"),
            ));
        } else if let Some(previous) = &previous_time
            && timestamp < previous.as_str()
        {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} is out of chronological order"),
            ));
        }
        if valid_timestamp(timestamp) {
            previous_time = Some(timestamp.to_owned());
        }
        let id = entry
            .get("experiment_id")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !id.is_empty() && !seen_ids.insert(id.to_owned()) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} repeats experiment_id {id}"),
            ));
        }
        if let Some(amendment) = entry.get("amendment_of").and_then(Value::as_str)
            && !seen_ids.contains(amendment)
        {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} amendment_of names an unknown or later entry {amendment}"),
            ));
        }
        let config_hash = entry
            .get("config_hash")
            .and_then(Value::as_str)
            .unwrap_or("");
        let code_hash = entry.get("code_hash").and_then(Value::as_str).unwrap_or("");
        if !is_sha256_token(config_hash) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} config_hash is not a sha256 token"),
            ));
        }
        if !is_sha256_token(code_hash) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} code_hash is not a sha256 token"),
            ));
        }
        if is_sha256_token(expected_code_hash) && code_hash != expected_code_hash {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} code_hash disagrees with program experiment_ledger_contract"),
            ));
        }
        if let Some(result_ref) = entry.get("result_ref").and_then(Value::as_str) {
            if root.join(result_ref).is_file() {
                // resolved
            } else {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{label} result_ref does not exist: {result_ref}"),
                ));
            }
        } else {
            diagnostics.push(finding(path, root, format!("{label} has no result_ref")));
        }
        let payload = entry.get("payload").and_then(Value::as_object);
        if payload.is_none() {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} payload must be an object"),
            ));
        }
        if let Some(cell_id) = id.strip_prefix(PROGRAMME_PREFIX) {
            current_count += 1;
            ledger_cells.insert(cell_id.to_owned());
            if !cell_charters.contains_key(cell_id) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{label} names unknown programme premise {cell_id}"),
                ));
            }
            if let Some(hashes) = cell_hashes.get(cell_id) {
                if config_hash != hashes.0 {
                    diagnostics.push(finding(
                        path,
                        root,
                        format!("{label} config_hash disagrees with protocol {cell_id}"),
                    ));
                }
                if code_hash != hashes.1 {
                    diagnostics.push(finding(
                        path,
                        root,
                        format!("{label} code_hash disagrees with protocol {cell_id}"),
                    ));
                }
            }
            if let (Some(payload), Some(charter)) = (payload, cell_charters.get(cell_id)) {
                for field in [
                    "premise_id",
                    "target_variable",
                    "null_hypothesis",
                    "expected_direction",
                    "minimum_meaningful_effect",
                ] {
                    if field == "premise_id" {
                        if payload.get("premise_id").and_then(Value::as_str) != Some(cell_id) {
                            diagnostics.push(finding(
                                path,
                                root,
                                format!("{label} payload.premise_id must equal {cell_id}"),
                            ));
                        }
                    } else if payload.get(field) != charter.get(field) {
                        diagnostics.push(finding(
                            path,
                            root,
                            format!("{label} payload.{field} disagrees with protocol {cell_id}"),
                        ));
                    }
                }
            }
        } else if let Some((prefix, programme, _)) = PRIOR_PREFIXES
            .iter()
            .find(|(prefix, _, _)| id.starts_with(prefix))
        {
            *prior_counts.entry(*programme).or_insert(0) += 1;
            check_prior_entry(
                path,
                root,
                programme,
                prefix,
                id,
                payload,
                &prior,
                &mut seen_prior,
                diagnostics,
            );
        } else {
            diagnostics.push(finding(
                path,
                root,
                format!("{label} experiment_id has an unknown programme prefix: {id}"),
            ));
        }
    }
    for (prefix, programme, expected) in PRIOR_PREFIXES {
        let found = prior_counts.get(programme).copied().unwrap_or(0);
        if found != expected {
            diagnostics.push(finding(
                path,
                root,
                format!(
                    "ledger must contain {expected} {programme} entries, found {found} (prefix {prefix})"
                ),
            ));
        }
        if let Some(expected_cells) = prior.get(programme) {
            let seen = seen_prior.get(programme).cloned().unwrap_or_default();
            for cell_id in expected_cells.keys() {
                if !seen.contains(cell_id) {
                    diagnostics.push(finding(
                        path,
                        root,
                        format!("ledger has no entry for prior {programme} cell {cell_id}"),
                    ));
                }
            }
        }
    }
    if current_count != 150 {
        diagnostics.push(finding(
            path,
            root,
            format!("ledger must contain 150 current programme entries, found {current_count}"),
        ));
    }
    if let Some(legacy_path) = path
        .parent()
        .map(|parent| parent.join("experiment-ledger.json"))
        && let Ok(legacy) = load(&legacy_path, root, "experiment-ledger.json")
    {
        if legacy.get("version").and_then(Value::as_u64) != Some(3)
            || legacy
                .get("entries")
                .and_then(Value::as_array)
                .map(Vec::len)
                != Some(154)
        {
            diagnostics.push(finding(
                &legacy_path,
                root,
                "the superseded ledger must remain frozen as version 3 with 154 entries",
            ));
        }
    } else {
        diagnostics.push(finding(
            path,
            root,
            "the superseded experiment-ledger.json history must remain readable",
        ));
    }
    for premise in cell_charters.keys() {
        if !ledger_cells.contains(premise) {
            diagnostics.push(finding(
                path,
                root,
                format!("ledger has no entry for programme premise {premise}"),
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn check_prior_entry(
    path: &Path,
    root: &Path,
    programme: &str,
    prefix: &str,
    id: &str,
    payload: Option<&serde_json::Map<String, Value>>,
    prior: &PriorCells,
    seen_prior: &mut BTreeMap<String, BTreeSet<String>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let suffix = id.strip_prefix(prefix).unwrap_or("");
    if suffix.trim().is_empty() {
        diagnostics.push(finding(
            path,
            root,
            format!("prior entry {id} has no cell suffix after {prefix}"),
        ));
        return;
    }
    seen_prior
        .entry(programme.to_owned())
        .or_default()
        .insert(suffix.to_owned());
    let Some(payload) = payload else {
        return;
    };
    if payload.get("programme").and_then(Value::as_str) != Some(programme) {
        diagnostics.push(finding(
            path,
            root,
            format!("prior entry {id} payload.programme must equal {programme}"),
        ));
    }
    if payload
        .get("status")
        .and_then(Value::as_str)
        .is_none_or(|status| status.trim().is_empty())
    {
        diagnostics.push(finding(
            path,
            root,
            format!("prior entry {id} is missing payload.status"),
        ));
    }
    let Some(expected) = prior.get(programme).and_then(|cells| cells.get(suffix)) else {
        if prior.contains_key(programme) {
            diagnostics.push(finding(
                path,
                root,
                format!("prior entry {id} names unknown {programme} cell {suffix}"),
            ));
        }
        return;
    };
    match programme {
        "PROGRAM-2026-12-14-01" => {
            if let Some(cell_id) = payload.get("cell_id").and_then(Value::as_str)
                && cell_id != suffix
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("prior entry {id} payload.cell_id must equal {suffix}"),
                ));
            }
            if let Some(config) = payload.get("config").and_then(Value::as_str)
                && !root.join(config).is_file()
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("prior entry {id} payload.config does not exist: {config}"),
                ));
            }
        }
        "PROGRAM-2026-12-15-01" | "PROGRAM-2026-12-15-02" => {
            if payload.get("cell_id").and_then(Value::as_str) != Some(suffix) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("prior entry {id} payload.cell_id must equal {suffix}"),
                ));
            }
            if payload.get("subject").and_then(Value::as_str)
                != expected.get("claim_id").and_then(Value::as_str)
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("prior entry {id} payload.subject disagrees with {programme} claims"),
                ));
            }
        }
        "PROGRAM-2026-12-16-01" => {
            if payload.get("cell_id").and_then(Value::as_str) != Some(suffix) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("prior entry {id} payload.cell_id must equal {suffix}"),
                ));
            }
            if payload.get("claim_id") != expected.get("claim_id") {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("prior entry {id} payload.claim_id disagrees with {programme} claims"),
                ));
            }
            if payload.get("metric") != expected.get("metric") {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("prior entry {id} payload.metric disagrees with {programme} claims"),
                ));
            }
        }
        _ => {}
    }
}

fn prior_cells(root: &Path, diagnostics: &mut Vec<Diagnostic>) -> PriorCells {
    let base = root.join("config/research");
    let mut all: PriorCells = BTreeMap::new();

    let programme = "PROGRAM-2026-12-14-01";
    let cells_dir = base.join(programme).join("cells");
    let mut cells = BTreeMap::new();
    match fs::read_dir(&cells_dir) {
        Ok(entries) => {
            let mut names: Vec<String> = entries
                .flatten()
                .filter(|entry| entry.path().is_dir())
                .filter_map(|entry| entry.file_name().into_string().ok())
                .collect();
            names.sort();
            for name in names {
                cells.insert(name, json!({}));
            }
        }
        Err(_) => diagnostics.push(finding(
            &cells_dir,
            root,
            format!("cannot read prior {programme} cell records"),
        )),
    }
    if cells.len() != 3 {
        diagnostics.push(finding(
            &cells_dir,
            root,
            format!(
                "prior {programme} must declare 3 cells, found {}",
                cells.len()
            ),
        ));
    }
    all.insert(programme, cells);

    for (programme, expected_count) in [
        ("PROGRAM-2026-12-15-01", 10_usize),
        ("PROGRAM-2026-12-15-02", 90_usize),
    ] {
        let program_path = base.join(programme).join("program.json");
        let claims_path = base.join(programme).join("claims.json");
        let mut cells = BTreeMap::new();
        match (
            load(&program_path, root, "prior program.json"),
            load(&claims_path, root, "prior claims.json"),
        ) {
            (Ok(program), Ok(claims)) => {
                let claim_ids: BTreeSet<String> = claims
                    .get("claims")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|claim| claim.get("id").and_then(Value::as_str))
                    .map(str::to_owned)
                    .collect();
                for cell in program
                    .get("cells")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    let Some(cell_id) = cell.get("cell_id").and_then(Value::as_str) else {
                        continue;
                    };
                    let Some(claim_id) = cell.get("claim_id").and_then(Value::as_str) else {
                        continue;
                    };
                    if !claim_ids.contains(claim_id) {
                        diagnostics.push(finding(
                            &program_path,
                            root,
                            format!(
                                "prior {programme} cell {cell_id} names claim {claim_id} absent from claims.json"
                            ),
                        ));
                    }
                    cells.insert(cell_id.to_owned(), json!({ "claim_id": claim_id }));
                }
            }
            _ => diagnostics.push(finding(
                &program_path,
                root,
                format!("cannot read prior programme records for {programme}"),
            )),
        }
        if cells.len() != expected_count {
            diagnostics.push(finding(
                &program_path,
                root,
                format!(
                    "prior {programme} must declare {expected_count} cells, found {}",
                    cells.len()
                ),
            ));
        }
        all.insert(programme, cells);
    }

    let programme = "PROGRAM-2026-12-16-01";
    let protocol_path = base.join(programme).join("protocol.json");
    let claims_path = base.join(programme).join("claims.json");
    let mut cells = BTreeMap::new();
    match (
        load(&protocol_path, root, "prior protocol.json"),
        load(&claims_path, root, "prior claims.json"),
    ) {
        (Ok(protocol), Ok(claims)) => {
            let claims_by_id: BTreeMap<String, (Option<String>, Option<String>)> = claims
                .get("claims")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|claim| {
                    let claim_id = claim.get("claim_id").and_then(Value::as_str)?;
                    Some((
                        claim_id.to_owned(),
                        (
                            claim
                                .get("cell_id")
                                .and_then(Value::as_str)
                                .map(str::to_owned),
                            claim
                                .get("metric")
                                .and_then(Value::as_str)
                                .map(str::to_owned),
                        ),
                    ))
                })
                .collect();
            for cell in protocol
                .get("cells")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Some(cell_id) = cell.get("cell_id").and_then(Value::as_str) else {
                    continue;
                };
                let Some(claim_id) = cell.get("claim_id").and_then(Value::as_str) else {
                    continue;
                };
                let Some((claim_cell, metric)) = claims_by_id.get(claim_id) else {
                    diagnostics.push(finding(
                        &protocol_path,
                        root,
                        format!(
                            "prior {programme} cell {cell_id} names claim {claim_id} absent from claims.json"
                        ),
                    ));
                    continue;
                };
                if claim_cell.as_deref() != Some(cell_id) {
                    diagnostics.push(finding(
                        &protocol_path,
                        root,
                        format!(
                            "prior {programme} cell {cell_id} disagrees with claims.json cell for {claim_id}"
                        ),
                    ));
                }
                cells.insert(
                    cell_id.to_owned(),
                    json!({ "claim_id": claim_id, "metric": metric }),
                );
            }
        }
        _ => diagnostics.push(finding(
            &protocol_path,
            root,
            format!("cannot read prior programme records for {programme}"),
        )),
    }
    if cells.len() != 26 {
        diagnostics.push(finding(
            &protocol_path,
            root,
            format!(
                "prior {programme} must declare 26 cells, found {}",
                cells.len()
            ),
        ));
    }
    all.insert(programme, cells);

    all
}

#[cfg(test)]
mod tests {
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
        fs::write(&path, serde_json::to_string(ledger).expect("ledger JSON"))
            .expect("ledger write");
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
}
