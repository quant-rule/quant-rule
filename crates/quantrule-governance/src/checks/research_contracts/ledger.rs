//! Experiment-ledger validation for the frozen research programme.
//!
//! The ledger is split from the protocol/claims checks so the per-experiment
//! history can grow without exceeding the source file-size limit.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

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
        } else if let Some((_, programme, _)) = PRIOR_PREFIXES
            .iter()
            .find(|(prefix, _, _)| id.starts_with(prefix))
        {
            *prior_counts.entry(*programme).or_insert(0) += 1;
            if let Some(payload) = payload
                && payload.get("programme").and_then(Value::as_str) != Some(*programme)
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{label} payload.programme must equal {programme}"),
                ));
            }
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
