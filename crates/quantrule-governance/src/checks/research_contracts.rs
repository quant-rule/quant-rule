//! Cross-file checks for the multi-model research programme records.
//!
//! The programme manifest, the 15 wave protocols, the claims inventory, and
//! the committed experiment ledger are separate JSON records. This checker
//! validates their multiplicity, charter, ordering, provenance, and result
//! references together instead of trusting each file in isolation.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::report::Diagnostic;

use super::model_contracts::load;

const PROGRAMME_ID: &str = "PROGRAM-2026-12-17-01";
const PROGRAMME_PREFIX: &str = "EXP-PROGRAM-2026-12-17-01-";
const EPSILON: f64 = 1e-15;

pub(super) fn check(root: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let program_dir = root.join("config/research").join(PROGRAMME_ID);
    if !program_dir.is_dir() {
        return;
    }
    let program_path = program_dir.join("program.json");
    let claims_path = program_dir.join("claims.json");
    let ledger_path = program_dir.join("experiment-ledger.json");
    let Ok(program) = load(&program_path, root, "program.json") else {
        diagnostics.push(finding(&program_path, root, "cannot read program.json"));
        return;
    };
    let Ok(claims) = load(&claims_path, root, "claims.json") else {
        diagnostics.push(finding(&claims_path, root, "cannot read claims.json"));
        return;
    };

    check_program(
        &program_path,
        &claims_path,
        root,
        &program,
        &claims,
        diagnostics,
    );

    let mut protocols = Vec::new();
    if let Ok(entries) = fs::read_dir(&program_dir) {
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with("-protocol.json"))
            })
            .collect();
        paths.sort();
        protocols = paths;
    }
    let expected_alpha = expected_full_search_alpha(&program);
    let mut cell_charters: BTreeMap<String, Value> = BTreeMap::new();
    let mut cell_hashes: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut cell_protocols: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut protocol_count = 0_usize;
    for path in &protocols {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Ok(protocol) = load(path, root, name) else {
            continue;
        };
        protocol_count += 1;
        check_protocol(
            path,
            name,
            root,
            &protocol,
            expected_alpha,
            &mut cell_charters,
            &mut cell_hashes,
            &mut cell_protocols,
            diagnostics,
        );
    }
    if protocol_count != 15 {
        diagnostics.push(finding(
            &program_dir,
            root,
            format!("expected 15 wave protocols, found {protocol_count}"),
        ));
    }
    if cell_charters.len() != 150 {
        diagnostics.push(finding(
            &program_dir,
            root,
            format!("expected 150 protocol cells, found {}", cell_charters.len()),
        ));
    }
    check_claims_inventory(&claims_path, root, &claims, &cell_charters, diagnostics);
    check_ledger(
        &ledger_path,
        root,
        &program,
        &cell_charters,
        &cell_hashes,
        diagnostics,
    );
    check_cell_results(
        root,
        &program_dir,
        expected_alpha,
        &cell_charters,
        &cell_protocols,
        diagnostics,
    );
}

fn expected_full_search_alpha(program: &Value) -> Option<f64> {
    let correction = program.get("correction")?.as_object()?;
    let opportunities = correction
        .get("search_space_opportunities")
        .and_then(Value::as_f64)?;
    let budget = correction.get("error_budget").and_then(Value::as_f64)?;
    (opportunities > 0.0 && budget > 0.0).then_some(budget / opportunities)
}

fn check_program(
    program_path: &Path,
    claims_path: &Path,
    root: &Path,
    program: &Value,
    claims: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if program.get("schema").and_then(Value::as_str) != Some("quantrule.research-program/v1") {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json schema must be quantrule.research-program/v1",
        ));
    }
    if program.get("program_id").and_then(Value::as_str) != Some(PROGRAMME_ID) {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json names an unexpected programme_id",
        ));
    }
    let version = program.get("version").and_then(Value::as_u64).unwrap_or(0);
    if version < 3 {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json must record programme version >= 3",
        ));
    }
    let status = program.get("status").and_then(Value::as_str).unwrap_or("");
    if status.contains("pending") {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json status is still pending after closure",
        ));
    }
    let Some(alpha) = expected_full_search_alpha(program) else {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json must declare correction.error_budget and search_space_opportunities",
        ));
        return;
    };
    let correction = program.get("correction").and_then(Value::as_object);
    let declared = correction
        .and_then(|object| object.get("full_search_alpha"))
        .and_then(Value::as_f64);
    if !declared.is_some_and(|value| (value - alpha).abs() <= EPSILON) {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json full_search_alpha does not equal error_budget / search_space_opportunities",
        ));
    }
    let per_premise = correction
        .and_then(|object| object.get("per_premise_alpha"))
        .and_then(Value::as_f64);
    if !per_premise.is_some_and(|value| (value - alpha).abs() <= EPSILON) {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json per_premise_alpha must equal the full-search alpha",
        ));
    }
    if claims.get("schema").and_then(Value::as_str) != Some("quantrule.model-premise-claims/v1") {
        diagnostics.push(finding(
            claims_path,
            root,
            "claims.json schema must be quantrule.model-premise-claims/v1",
        ));
    }
    let claims_alpha = claims
        .get("correction")
        .and_then(Value::as_object)
        .and_then(|object| object.get("full_search_alpha"))
        .and_then(Value::as_f64);
    if !claims_alpha.is_some_and(|value| (value - alpha).abs() <= EPSILON) {
        diagnostics.push(finding(
            claims_path,
            root,
            "claims.json full_search_alpha must equal the programme full-search alpha",
        ));
    }
    let claims_opps = claims
        .get("correction")
        .and_then(Value::as_object)
        .and_then(|object| object.get("recorded_opportunities"))
        .and_then(Value::as_u64);
    let program_opps = program
        .get("correction")
        .and_then(Value::as_object)
        .and_then(|object| object.get("search_space_opportunities"))
        .and_then(Value::as_u64);
    if claims_opps != program_opps {
        diagnostics.push(finding(
            claims_path,
            root,
            "claims.json recorded_opportunities disagrees with program.json",
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn check_protocol(
    path: &Path,
    name: &str,
    root: &Path,
    protocol: &Value,
    expected_alpha: Option<f64>,
    cell_charters: &mut BTreeMap<String, Value>,
    cell_hashes: &mut BTreeMap<String, (String, String)>,
    cell_protocols: &mut BTreeMap<String, (String, String)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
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
                path,
                root,
                format!("{name} missing charter field {field}"),
            ));
        }
    }
    if let Some(expected) = expected_alpha {
        let declared = protocol.get("corrected_alpha").and_then(Value::as_f64);
        if !declared.is_some_and(|value| (value - expected).abs() <= EPSILON) {
            diagnostics.push(finding(
                path,
                root,
                format!("{name} corrected_alpha must equal the full-search alpha"),
            ));
        }
        let full = protocol
            .get("correction")
            .and_then(Value::as_object)
            .and_then(|object| object.get("full_search_alpha"))
            .and_then(Value::as_f64);
        if !full.is_some_and(|value| (value - expected).abs() <= EPSILON) {
            diagnostics.push(finding(
                path,
                root,
                format!("{name} correction.full_search_alpha must equal the full-search alpha"),
            ));
        }
    }
    let config_hash = protocol
        .get("experiment_ledger")
        .and_then(Value::as_object)
        .and_then(|object| object.get("config_hash"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let code_hash = protocol
        .get("experiment_ledger")
        .and_then(Value::as_object)
        .and_then(|object| object.get("code_hash"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if !is_sha256_token(&config_hash) {
        diagnostics.push(finding(
            path,
            root,
            format!("{name} experiment_ledger.config_hash is missing or invalid"),
        ));
    }
    if !is_sha256_token(&code_hash) {
        diagnostics.push(finding(
            path,
            root,
            format!("{name} experiment_ledger.code_hash is missing or invalid"),
        ));
    }
    let Some(cells) = protocol.get("cells").and_then(Value::as_array) else {
        diagnostics.push(finding(path, root, format!("{name} has no cells array")));
        return;
    };
    if cells.len() != 10 {
        diagnostics.push(finding(
            path,
            root,
            format!("{name} must have 10 cells, found {}", cells.len()),
        ));
    }
    let wave = protocol
        .get("wave")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    for cell in cells {
        let premise = cell
            .get("premise_id")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned();
        if cell_charters.contains_key(&premise) {
            diagnostics.push(finding(
                path,
                root,
                format!("{name} repeats premise {premise}"),
            ));
        }
        for field in [
            "null_hypothesis",
            "expected_direction",
            "target_variable",
            "evaluation_population",
            "minimum_evidence",
            "budget",
        ] {
            let value = cell.get(field).and_then(Value::as_str).unwrap_or("").trim();
            if value.is_empty() {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{name} {premise} missing cell field {field}"),
                ));
            }
            if value.contains("undefined") {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("{name} {premise} contains placeholder {field}"),
                ));
            }
        }
        let target = cell
            .get("target_variable")
            .and_then(Value::as_str)
            .unwrap_or("");
        if matches!(target, "C" | "D" | "M" | "R" | "S") {
            diagnostics.push(finding(
                path,
                root,
                format!("{name} {premise} target_variable is still a type code"),
            ));
        }
        if !cell
            .get("minimum_meaningful_effect")
            .and_then(Value::as_f64)
            .is_some_and(|value| value > 0.0)
        {
            diagnostics.push(finding(
                path,
                root,
                format!("{name} {premise} missing positive minimum_meaningful_effect"),
            ));
        }
        cell_hashes.insert(premise.clone(), (config_hash.clone(), code_hash.clone()));
        cell_protocols.insert(premise.clone(), (wave.clone(), name.to_owned()));
        cell_charters.insert(premise, cell.clone());
    }
}

fn check_claims_inventory(
    path: &Path,
    root: &Path,
    claims: &Value,
    cell_charters: &BTreeMap<String, Value>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(cells) = claims.get("claims").and_then(Value::as_array) else {
        diagnostics.push(finding(path, root, "claims.json has no claims array"));
        return;
    };
    if cells.len() != 150 {
        diagnostics.push(finding(
            path,
            root,
            format!("claims.json must have 150 cells, found {}", cells.len()),
        ));
    }
    let mut seen = BTreeSet::new();
    for cell in cells {
        let Some(cell_id) = cell.get("cell_id").and_then(Value::as_str) else {
            diagnostics.push(finding(path, root, "claims.json cell missing cell_id"));
            continue;
        };
        if !seen.insert(cell_id.to_owned()) {
            diagnostics.push(finding(
                path,
                root,
                format!("claims.json repeats cell {cell_id}"),
            ));
        }
        let Some(charter) = cell_charters.get(cell_id) else {
            diagnostics.push(finding(
                path,
                root,
                format!("claims.json cell {cell_id} has no protocol charter"),
            ));
            continue;
        };
        for field in [
            "claim_id",
            "null_hypothesis",
            "target_variable",
            "expected_direction",
            "minimum_meaningful_effect",
        ] {
            if cell.get(field) != charter.get(field) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("claims.json {cell_id} {field} disagrees with its protocol cell"),
                ));
            }
        }
    }
    for premise in cell_charters.keys() {
        if !seen.contains(premise) {
            diagnostics.push(finding(
                path,
                root,
                format!("claims.json is missing protocol cell {premise}"),
            ));
        }
    }
}

fn check_ledger(
    path: &Path,
    root: &Path,
    program: &Value,
    cell_charters: &BTreeMap<String, Value>,
    cell_hashes: &BTreeMap<String, (String, String)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Ok(ledger) = load(path, root, "experiment-ledger.json") else {
        diagnostics.push(finding(path, root, "cannot read experiment-ledger.json"));
        return;
    };
    if ledger.get("schema").and_then(Value::as_str) != Some("quantrule.experiment-ledger/v1") {
        diagnostics.push(finding(
            path,
            root,
            "ledger schema must be quantrule.experiment-ledger/v1",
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
    if entries.is_empty() {
        diagnostics.push(finding(path, root, "ledger entries must not be empty"));
        return;
    }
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
        }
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

fn check_cell_results(
    root: &Path,
    program_dir: &Path,
    expected_alpha: Option<f64>,
    cell_charters: &BTreeMap<String, Value>,
    cell_protocols: &BTreeMap<String, (String, String)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let path = root.join("docs/reports/2026-12-18/model-premise-results/cell-results.json");
    let Ok(document) = load(&path, root, "cell-results.json") else {
        diagnostics.push(finding(&path, root, "cannot read cell-results.json"));
        return;
    };
    if document.get("schema").and_then(Value::as_str)
        != Some("quantrule.model-premise-cell-results/v1")
    {
        diagnostics.push(finding(
            &path,
            root,
            "cell-results schema must be quantrule.model-premise-cell-results/v1",
        ));
    }
    let Some(results) = document.get("results").and_then(Value::as_array) else {
        diagnostics.push(finding(&path, root, "cell-results has no results array"));
        return;
    };
    if results.len() != 150 {
        diagnostics.push(finding(
            &path,
            root,
            format!(
                "cell-results must contain 150 rows, found {}",
                results.len()
            ),
        ));
    }
    let mut seen = BTreeSet::new();
    for result in results {
        let Some(premise) = result.get("premise_id").and_then(Value::as_str) else {
            diagnostics.push(finding(&path, root, "cell result missing premise_id"));
            continue;
        };
        if !seen.insert(premise.to_owned()) {
            diagnostics.push(finding(
                &path,
                root,
                format!("cell-results repeats premise {premise}"),
            ));
        }
        if !cell_charters.contains_key(premise) {
            diagnostics.push(finding(
                &path,
                root,
                format!("cell-results names unknown premise {premise}"),
            ));
        }
        if let Some((wave, protocol_name)) = cell_protocols.get(premise)
            && result.get("wave").and_then(Value::as_str) != Some(wave.as_str())
        {
            diagnostics.push(finding(
                &path,
                root,
                format!("cell-results {premise} wave disagrees with {protocol_name}"),
            ));
        }
        if let Some(file) = result.get("result_file").and_then(Value::as_str) {
            if !root.join(file).is_file() {
                diagnostics.push(finding(
                    &path,
                    root,
                    format!("cell-results {premise} result_file does not exist: {file}"),
                ));
            } else if file.ends_with(".json")
                && !file.ends_with("cell-results.json")
                && let Ok(raw) = load(&root.join(file), root, file)
                && let Some(claim_id) = result.get("claim_id").and_then(Value::as_str)
                && raw.get("claim_id").and_then(Value::as_str) != Some(claim_id)
            {
                diagnostics.push(finding(
                    &path,
                    root,
                    format!("cell-results {premise} result_file claim_id disagrees"),
                ));
            }
        } else {
            diagnostics.push(finding(
                &path,
                root,
                format!("cell-results {premise} missing result_file"),
            ));
        }
    }
    for premise in cell_charters.keys() {
        if !seen.contains(premise) {
            diagnostics.push(finding(
                &path,
                root,
                format!("cell-results is missing premise {premise}"),
            ));
        }
    }
    if let Some(expected) = expected_alpha {
        let declared = document
            .get("multiplicity")
            .and_then(Value::as_object)
            .and_then(|object| object.get("full_search_alpha"))
            .and_then(Value::as_f64);
        if !declared.is_some_and(|value| (value - expected).abs() <= EPSILON) {
            diagnostics.push(finding(
                &path,
                root,
                "cell-results multiplicity.full_search_alpha disagrees with programme",
            ));
        }
    }
    let _ = program_dir;
}

fn valid_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[19] == b'Z'
        && bytes.iter().enumerate().all(|(index, byte)| {
            matches!(index, 4 | 7 | 10 | 13 | 16 | 19) || byte.is_ascii_digit()
        })
}

fn is_sha256_token(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(|digits| {
        digits.len() == 64 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

fn finding(path: &Path, root: &Path, message: impl Into<String>) -> Diagnostic {
    Diagnostic::path("model-contracts", path, root, message)
}

#[cfg(test)]
mod tests {
    use super::{is_sha256_token, valid_timestamp};

    #[test]
    fn ledger_timestamp_and_hash_tokens_are_strict() {
        assert!(valid_timestamp("2026-12-18T00:00:00Z"));
        assert!(!valid_timestamp("2026-12-18"));
        assert!(!valid_timestamp("2026-12-18T00:00:00"));
        assert!(is_sha256_token(&format!("sha256:{}", "a".repeat(64))));
        assert!(!is_sha256_token("sha256:abc"));
        assert!(!is_sha256_token("fnv1a64:abc"));
    }
}
