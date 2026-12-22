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
use sha2::{Digest, Sha256};

use crate::report::Diagnostic;

use super::model_contracts::load;
mod ledger;

const PROGRAMME_ID: &str = "PROGRAM-2026-12-17-01";
const EPSILON: f64 = 1e-15;

pub(super) fn check(root: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let program_dir = root.join("config/research").join(PROGRAMME_ID);
    if !program_dir.is_dir() {
        return;
    }
    let program_path = program_dir.join("program.json");
    let claims_path = program_dir.join("claims.json");
    let Ok(program) = load(&program_path, root, "program.json") else {
        diagnostics.push(finding(&program_path, root, "cannot read program.json"));
        return;
    };
    let ledger_rel = program
        .get("experiment_ledger")
        .and_then(Value::as_str)
        .unwrap_or("config/research/PROGRAM-2026-12-17-01/experiment-ledger-v2.json");
    let ledger_path = root.join(ledger_rel);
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
    ledger::check(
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
    if version < 4 {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json must record programme version >= 4",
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
    let Some(space) = program.get("search_space").and_then(Value::as_object) else {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json must declare the search_space decomposition",
        ));
        return;
    };
    let Some(total) = search_space_total(space) else {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json search_space components are missing or invalid",
        ));
        return;
    };
    let Some(declared_total) = space
        .get("total_recorded_opportunities")
        .and_then(Value::as_u64)
    else {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json search_space.total_recorded_opportunities is missing",
        ));
        return;
    };
    if total != declared_total {
        diagnostics.push(finding(
            program_path,
            root,
            format!("program.json search_space components sum to {total}, not {declared_total}"),
        ));
    }
    if program_opps != Some(declared_total) {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json correction.search_space_opportunities disagrees with search_space.total_recorded_opportunities",
        ));
    }
    let support = space
        .get("remaining_wave_support_claims")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let registered = space
        .get("remaining_wave_registered_claims")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if support > registered {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json search_space support claims exceed registered claims",
        ));
    }
    if let Some(programmes) = space
        .get("prior_campaign_programmes")
        .and_then(Value::as_object)
    {
        let sum: u64 = programmes.values().filter_map(Value::as_u64).sum();
        let prior = space
            .get("prior_campaign_cells")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if sum != prior {
            diagnostics.push(finding(
                program_path,
                root,
                format!("program.json prior campaign programme counts sum to {sum}, not {prior}"),
            ));
        }
    } else {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json search_space.prior_campaign_programmes is missing",
        ));
    }
    if let Some(manifest) = program
        .get("legacy_validation_manifest")
        .and_then(Value::as_object)
    {
        let manifest_path = manifest.get("path").and_then(Value::as_str).unwrap_or("");
        let manifest_hash = manifest.get("sha256").and_then(Value::as_str).unwrap_or("");
        match fs::read(root.join(manifest_path)) {
            Ok(bytes) => {
                let digest = format!("sha256:{}", hex_digest(&bytes));
                if manifest_hash != digest {
                    diagnostics.push(finding(
                        program_path,
                        root,
                        format!(
                            "program.json legacy_validation_manifest.sha256 disagrees with {manifest_path}"
                        ),
                    ));
                }
            }
            Err(_) => diagnostics.push(finding(
                program_path,
                root,
                format!(
                    "program.json legacy_validation_manifest path is unreadable: {manifest_path}"
                ),
            )),
        }
    } else {
        diagnostics.push(finding(
            program_path,
            root,
            "program.json must declare legacy_validation_manifest with path and sha256",
        ));
    }
}

// The checker threads the charter maps and diagnostics through one protocol
// pass; grouping them would add a wrapper with no domain meaning.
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

fn search_space_total(space: &serde_json::Map<String, Value>) -> Option<u64> {
    let primary = space.get("primary_cells")?.as_u64()?;
    let registered = space.get("remaining_wave_registered_claims")?.as_u64()?;
    let trend = space.get("trend_registered_claims")?.as_u64()?;
    let prior = space.get("prior_campaign_cells")?.as_u64()?;
    let legacy = space.get("legacy_validation_records")?.as_u64()?;
    Some(primary + registered + trend + prior + legacy)
}

fn hex_digest(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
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
    use super::{hex_digest, is_sha256_token, search_space_total, valid_timestamp};
    use serde_json::json;

    #[test]
    fn ledger_timestamp_and_hash_tokens_are_strict() {
        assert!(valid_timestamp("2026-12-18T00:00:00Z"));
        assert!(!valid_timestamp("2026-12-18"));
        assert!(!valid_timestamp("2026-12-18T00:00:00"));
        assert!(is_sha256_token(&format!("sha256:{}", "a".repeat(64))));
        assert!(!is_sha256_token("sha256:abc"));
        assert!(!is_sha256_token("fnv1a64:abc"));
    }

    #[test]
    fn search_space_total_counts_the_conservative_envelope() {
        let space = json!({
            "primary_cells": 150,
            "remaining_wave_registered_claims": 147,
            "remaining_wave_support_claims": 28,
            "trend_registered_claims": 14,
            "prior_campaign_cells": 129,
            "prior_campaign_programmes": {
                "PROGRAM-2026-12-14-01": 3,
                "PROGRAM-2026-12-15-01": 10,
                "PROGRAM-2026-12-15-02": 90,
                "PROGRAM-2026-12-16-01": 26
            },
            "legacy_validation_records": 447,
            "total_recorded_opportunities": 887
        });
        let total = search_space_total(space.as_object().expect("object"));
        assert_eq!(total, Some(887));
        let mut incomplete = space.clone();
        incomplete
            .as_object_mut()
            .expect("object")
            .remove("prior_campaign_cells");
        assert_eq!(
            search_space_total(incomplete.as_object().expect("object")),
            None
        );
        assert_eq!(
            hex_digest(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
