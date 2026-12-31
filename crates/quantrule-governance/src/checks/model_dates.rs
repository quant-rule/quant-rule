//! Check model-edition, registry-version, and claim dates against UTC day.
//!
//! The identity contract allows a future-dated freeze only when a dated human
//! approval is recorded in `docs/registry/model-freeze-exceptions.json`. This
//! checker also rejects future claim dates and duplicate same-line same-day
//! model freezes so a date cannot be invented without a visible decision.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::report::Diagnostic;

const EXCEPTIONS: &str = "docs/registry/model-freeze-exceptions.json";
const MODEL_DIR: &str = "docs/model";
const MODEL_README: &str = "docs/model/README.md";
const VALIDATION: &str = "docs/registry/validation.json";
const REGISTRY_FILES: [&str; 4] = [
    "docs/registry/indicators.json",
    "docs/registry/verification.json",
    "docs/registry/contracts.json",
    "docs/registry/claim-relationships.json",
];

/// Check the repository against the current UTC date.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    check_at(root, &utc_today())
}

fn check_at(root: &Path, today: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let exceptions_path = root.join(EXCEPTIONS);
    let Ok(text) = fs::read_to_string(&exceptions_path) else {
        return vec![Diagnostic::path(
            "model-dates",
            &exceptions_path,
            root,
            "the model freeze exception record is missing",
        )];
    };
    let Ok(exceptions) = serde_json::from_str::<Value>(&text) else {
        return vec![Diagnostic::path(
            "model-dates",
            &exceptions_path,
            root,
            "the model freeze exception record is not valid JSON",
        )];
    };
    let mut approved_models = BTreeSet::new();
    let mut approved_versions = BTreeSet::new();
    validate_exceptions(
        root,
        &exceptions_path,
        &exceptions,
        today,
        &mut approved_models,
        &mut approved_versions,
        &mut diagnostics,
    );

    check_model_editions(root, today, &approved_models, &mut diagnostics);
    check_registry_versions(root, today, &approved_versions, &mut diagnostics);
    check_claims(
        root,
        today,
        &approved_models,
        &approved_versions,
        &mut diagnostics,
    );
    diagnostics
}

fn validate_exceptions(
    root: &Path,
    path: &Path,
    exceptions: &Value,
    today: &str,
    approved_models: &mut BTreeSet<String>,
    approved_versions: &mut BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if exceptions.get("schema").and_then(Value::as_str)
        != Some("quantrule.model-freeze-exceptions/v1")
    {
        diagnostics.push(finding(
            path,
            root,
            "schema must be quantrule.model-freeze-exceptions/v1",
        ));
    }
    let approved_on = exceptions
        .get("approved_on")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !is_date(approved_on) {
        diagnostics.push(finding(path, root, "approved_on must be a YYYY-MM-DD date"));
    } else if approved_on > today {
        diagnostics.push(finding(
            path,
            root,
            format!("approved_on {approved_on} is later than the current UTC date {today}"),
        ));
    }
    if let Some(decision) = exceptions.get("decision").and_then(Value::as_str) {
        if !root.join(decision).is_file() {
            diagnostics.push(finding(
                path,
                root,
                format!("decision record {decision} is missing"),
            ));
        }
    } else {
        diagnostics.push(finding(path, root, "decision record path is missing"));
    }
    let mut seen_lines = BTreeMap::<String, String>::new();
    if let Some(rows) = exceptions.get("model_editions").and_then(Value::as_array) {
        for row in rows {
            let Some(model_id) = row.get("model_id").and_then(Value::as_str) else {
                diagnostics.push(finding(path, root, "model edition entry has no model_id"));
                continue;
            };
            let Some((line, edition)) = parse_model_id(model_id) else {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("model edition {model_id} is not a model identity"),
                ));
                continue;
            };
            let row_approved = row.get("approved_on").and_then(Value::as_str).unwrap_or("");
            if !is_date(row_approved) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("model edition {model_id} has no valid approved_on date"),
                ));
            } else if row_approved > today {
                diagnostics.push(finding(
                    path,
                    root,
                    format!(
                        "model edition {model_id} approval date {row_approved} is later than {today}"
                    ),
                ));
            }
            if !approved_models.insert(model_id.to_owned()) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("duplicate model edition exception {model_id}"),
                ));
            }
            if let Some(previous) =
                seen_lines.insert(format!("{line}@{edition}"), model_id.to_owned())
            {
                diagnostics.push(finding(
                    path,
                    root,
                    format!(
                        "duplicate same-line same-day freeze {model_id} conflicts with {previous}"
                    ),
                ));
            }
        }
    } else {
        diagnostics.push(finding(path, root, "model_editions must be an array"));
    }
    if let Some(rows) = exceptions
        .get("registry_versions")
        .and_then(Value::as_array)
    {
        for row in rows {
            let Some(version) = row.get("version").and_then(Value::as_str) else {
                diagnostics.push(finding(path, root, "registry version entry has no version"));
                continue;
            };
            if parse_registry_version(version).is_none() {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("registry version {version} is not a registry version"),
                ));
                continue;
            }
            let row_approved = row.get("approved_on").and_then(Value::as_str).unwrap_or("");
            if !is_date(row_approved) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("registry version {version} has no valid approved_on date"),
                ));
            } else if row_approved > today {
                diagnostics.push(finding(
                    path,
                    root,
                    format!(
                        "registry version {version} approval date {row_approved} is later than {today}"
                    ),
                ));
            }
            if !approved_versions.insert(version.to_owned()) {
                diagnostics.push(finding(
                    path,
                    root,
                    format!("duplicate registry version exception {version}"),
                ));
            }
        }
    } else {
        diagnostics.push(finding(path, root, "registry_versions must be an array"));
    }
}

fn check_model_editions(
    root: &Path,
    today: &str,
    approved_models: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let directory = root.join(MODEL_DIR);
    let Ok(entries) = fs::read_dir(&directory) else {
        diagnostics.push(finding(&directory, root, "docs/model is missing"));
        return;
    };
    let mut identities = BTreeSet::new();
    let mut freeze_lines = BTreeMap::<String, String>::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(day) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !is_date(day) {
            continue;
        }
        let price_core = path.join("price-core.md");
        if !price_core.is_file() {
            continue;
        }
        let text = match fs::read_to_string(&price_core) {
            Ok(text) => text,
            Err(_) => {
                diagnostics.push(finding(&price_core, root, "cannot read price-core.md"));
                continue;
            }
        };
        let Some(model_id) = text
            .lines()
            .find_map(|line| line.strip_prefix("- Model ID: "))
            .map(|value| value.trim().trim_matches('`').to_owned())
        else {
            diagnostics.push(finding(
                &price_core,
                root,
                "price-core.md has no Model ID line",
            ));
            continue;
        };
        let Some((line, edition)) = parse_model_id(&model_id) else {
            diagnostics.push(finding(
                &price_core,
                root,
                format!("{model_id} is not a model identity"),
            ));
            continue;
        };
        if edition != day {
            diagnostics.push(finding(
                &price_core,
                root,
                format!("model edition {model_id} does not match directory date {day}"),
            ));
        }
        if !identities.insert(model_id.clone()) {
            diagnostics.push(finding(
                &price_core,
                root,
                format!("duplicate model identity {model_id} in dated contracts"),
            ));
        }
        let key = format!("{line}@{edition}");
        if let Some(previous) = freeze_lines.insert(key, model_id.clone()) {
            diagnostics.push(finding(
                &price_core,
                root,
                format!("duplicate same-line same-day freeze {model_id} conflicts with {previous}"),
            ));
        }
        if edition.as_str() > today && !approved_models.contains(&model_id) {
            diagnostics.push(finding(
                &price_core,
                root,
                format!("future-dated model edition {model_id} has no recorded human exception"),
            ));
        }
    }
    let readme_path = root.join(MODEL_README);
    match fs::read_to_string(&readme_path) {
        Ok(readme) => {
            let Some(model_id) = readme
                .lines()
                .find_map(|line| line.strip_prefix("- Model:"))
                .map(|value| value.trim().trim_matches('`').to_owned())
            else {
                diagnostics.push(finding(
                    &readme_path,
                    root,
                    "docs/model/README.md has no Model line",
                ));
                return;
            };
            let Some((_, edition)) = parse_model_id(&model_id) else {
                diagnostics.push(finding(
                    &readme_path,
                    root,
                    format!("current model edition {model_id} is not a model identity"),
                ));
                return;
            };
            if edition.as_str() > today && !approved_models.contains(&model_id) {
                diagnostics.push(finding(
                    &readme_path,
                    root,
                    format!(
                        "current model edition {model_id} is future-dated without a recorded exception"
                    ),
                ));
            }
        }
        Err(_) => diagnostics.push(finding(
            &readme_path,
            root,
            "docs/model/README.md is missing",
        )),
    }
}

fn check_registry_versions(
    root: &Path,
    today: &str,
    approved_versions: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for relative in REGISTRY_FILES {
        let path = root.join(relative);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(_) => {
                diagnostics.push(finding(&path, root, format!("cannot read {relative}")));
                continue;
            }
        };
        let value = match serde_json::from_str::<Value>(&text) {
            Ok(value) => value,
            Err(_) => {
                diagnostics.push(finding(
                    &path,
                    root,
                    format!("{relative} is not valid JSON"),
                ));
                continue;
            }
        };
        let version = value
            .get("version")
            .or_else(|| value.get("registry_version"))
            .and_then(Value::as_str);
        let Some(version) = version else {
            diagnostics.push(finding(&path, root, format!("{relative} has no version")));
            continue;
        };
        let Some((day, _)) = parse_registry_version(version) else {
            diagnostics.push(finding(
                &path,
                root,
                format!("registry version {version} is not a registry version"),
            ));
            continue;
        };
        if day.as_str() > today && !approved_versions.contains(version) {
            diagnostics.push(finding(
                &path,
                root,
                format!("future-dated registry version {version} has no recorded human exception"),
            ));
        }
    }
}

fn check_claims(
    root: &Path,
    today: &str,
    approved_models: &BTreeSet<String>,
    approved_versions: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let path = root.join(VALIDATION);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(_) => {
            diagnostics.push(finding(&path, root, "validation.json is missing"));
            return;
        }
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        diagnostics.push(finding(&path, root, "validation.json is not valid JSON"));
        return;
    };
    let Some(claims) = value.get("claims").and_then(Value::as_array) else {
        diagnostics.push(finding(
            &path,
            root,
            "validation.json claims must be an array",
        ));
        return;
    };
    for claim in claims {
        let claim_id = claim
            .get("claim_id")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let definition = claim.get("definition").unwrap_or(&Value::Null);
        if let Some(model_id) = definition.get("model_version").and_then(Value::as_str)
            && let Some((_, edition)) = parse_model_id(model_id)
            && edition.as_str() > today
            && !approved_models.contains(model_id)
        {
            diagnostics.push(finding(
                &path,
                root,
                format!(
                    "claim {claim_id} names future-dated model {model_id} without a recorded exception"
                ),
            ));
        }
        if let Some(source) = definition.get("source_version").and_then(Value::as_str)
            && let Some(version) = source.split('@').nth(1)
            && let Some((day, _)) = parse_registry_version(version)
            && day.as_str() > today
            && !approved_versions.contains(version)
        {
            diagnostics.push(finding(
                &path,
                root,
                format!(
                    "claim {claim_id} names future-dated registry {version} without a recorded exception"
                ),
            ));
        }
        if let Some(history) = claim.get("history").and_then(Value::as_array) {
            for row in history {
                if let Some(date) = row.get("date").and_then(Value::as_str)
                    && is_date(date)
                    && date > today
                {
                    diagnostics.push(finding(
                        &path,
                        root,
                        format!("claim {claim_id} has a future-dated history entry {date}"),
                    ));
                }
            }
        }
    }
}

fn parse_model_id(model_id: &str) -> Option<(String, String)> {
    let rest = model_id.strip_prefix("model:")?;
    let (line, edition) = rest.split_once('@')?;
    if line.is_empty() || !line.chars().all(|ch| ch.is_ascii_lowercase() || ch == '-') {
        return None;
    }
    if !is_date(edition) {
        return None;
    }
    Some((line.to_owned(), edition.to_owned()))
}

fn parse_registry_version(version: &str) -> Option<(String, u32)> {
    let (day, revision) = version.split_once('.')?;
    if !is_date(day) || revision.is_empty() || !revision.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    Some((day.to_owned(), revision.parse().ok()?))
}

fn is_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[8..].iter().all(u8::is_ascii_digit)
        && value[5..7]
            .parse::<u32>()
            .is_ok_and(|month| (1..=12).contains(&month))
        && value[8..10]
            .parse::<u32>()
            .is_ok_and(|day| (1..=31).contains(&day))
}

fn utc_today() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (seconds / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + i64::from(m <= 2), m, d)
}

fn finding(path: &Path, root: &Path, message: impl Into<String>) -> Diagnostic {
    Diagnostic::path("model-dates", path, root, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("qr-model-dates-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/registry")).expect("registry dir");
        fs::create_dir_all(root.join("docs/governance/2026-12-29")).expect("governance dir");
        fs::create_dir_all(root.join("docs/model/2026-12-29")).expect("model dir");
        fs::write(
            root.join("docs/governance/2026-12-29/future-dated-model-freeze-approval.md"),
            "approval",
        )
        .expect("decision");
        fs::write(
            root.join("docs/model/README.md"),
            "- Model: `model:price-core@2026-12-29`\n",
        )
        .expect("readme");
        fs::write(
            root.join("docs/model/2026-12-29/price-core.md"),
            "# price-core\n\n- Model ID: `model:price-core@2026-12-29`\n",
        )
        .expect("contract");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{"version":"2026-12-29.1","indicators":[],"events":[]}"#,
        )
        .expect("indicators");
        fs::write(
            root.join("docs/registry/verification.json"),
            r#"{"version":"2026-12-29.1","indicators":[]}"#,
        )
        .expect("verification");
        fs::write(
            root.join("docs/registry/contracts.json"),
            r#"{"registry_version":"2026-12-29.1"}"#,
        )
        .expect("contracts");
        fs::write(
            root.join("docs/registry/claim-relationships.json"),
            r#"{"version":"2026-12-29.1","entries":[]}"#,
        )
        .expect("relationships");
        fs::write(
            root.join("docs/registry/validation.json"),
            r#"{"version":"2026-12-29.1","claims":[{"claim_id":"CLM-1","definition":{"model_version":"model:price-core@2026-12-29","source_version":"docs/registry/indicators.json@2026-12-29.1"},"history":[{"date":"2026-12-29"}]}]}"#,
        )
        .expect("validation");
        write_exceptions(&root, &[]);
        root
    }

    fn write_exceptions(root: &Path, rows: &[(&str, &str)]) {
        let model_editions: Vec<Value> = rows
            .iter()
            .map(|(id, approved_on)| {
                serde_json::json!({
                    "model_id": id,
                    "approved_on": approved_on,
                    "reason": "test"
                })
            })
            .collect();
        let value = serde_json::json!({
            "schema": "quantrule.model-freeze-exceptions/v1",
            "approved_on": "2026-12-29",
            "decision": "docs/governance/2026-12-29/future-dated-model-freeze-approval.md",
            "model_editions": model_editions,
            "registry_versions": []
        });
        fs::write(root.join(EXCEPTIONS), value.to_string()).expect("exceptions");
    }

    #[test]
    fn a_clean_declared_tree_passes() {
        let root = fixture("clean");
        assert!(
            check_at(&root, "2026-12-29").is_empty(),
            "{:?}",
            check_at(&root, "2026-12-29")
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_undeclared_future_edition_fails() {
        let root = fixture("future-edition");
        fs::create_dir_all(root.join("docs/model/2027-01-02")).expect("model dir");
        fs::write(
            root.join("docs/model/2027-01-02/price-core.md"),
            "# price-core\n\n- Model ID: `model:price-core@2027-01-02`\n",
        )
        .expect("contract");
        let diagnostics = check_at(&root, "2026-12-29");
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("future-dated model edition")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_undeclared_future_registry_version_fails() {
        let root = fixture("future-registry");
        fs::write(
            root.join("docs/registry/indicators.json"),
            r#"{"version":"2027-01-01.1","indicators":[],"events":[]}"#,
        )
        .expect("indicators");
        let diagnostics = check_at(&root, "2026-12-29");
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("future-dated registry version")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn future_claim_dates_and_unapproved_model_fail() {
        let root = fixture("future-claim");
        fs::write(
            root.join("docs/registry/validation.json"),
            r#"{"version":"2026-12-29.1","claims":[{"claim_id":"CLM-1","definition":{"model_version":"model:price-core@2027-01-02","source_version":"docs/registry/indicators.json@2027-01-01.1"},"history":[{"date":"2027-01-01"}]}]}"#,
        )
        .expect("validation");
        let diagnostics = check_at(&root, "2026-12-29");
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("future-dated model")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("future-dated registry")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("future-dated history")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn missing_or_malformed_registry_inputs_fail_closed() {
        let root = fixture("malformed-inputs");
        fs::remove_file(root.join("docs/registry/indicators.json")).expect("remove indicators");
        fs::write(root.join("docs/registry/verification.json"), "{not json")
            .expect("corrupt verification");
        fs::remove_file(root.join("docs/registry/contracts.json")).expect("remove contracts");
        fs::remove_file(root.join("docs/registry/validation.json")).expect("remove validation");
        fs::write(root.join("docs/model/README.md"), "# Model\n").expect("readme without model");
        let diagnostics = check_at(&root, "2026-12-29");
        for needle in [
            "cannot read docs/registry/indicators.json",
            "docs/registry/verification.json is not valid JSON",
            "cannot read docs/registry/contracts.json",
            "validation.json is missing",
            "docs/model/README.md has no Model line",
        ] {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.message.contains(needle)),
                "missing {needle:?}: {diagnostics:?}"
            );
        }
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_malformed_model_contract_file_fails_closed() {
        let root = fixture("malformed-contract");
        fs::write(
            root.join("docs/model/2026-12-29/price-core.md"),
            "# price-core without a model identity\n",
        )
        .expect("malformed price core");
        let diagnostics = check_at(&root, "2026-12-29");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("has no Model ID line")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn duplicate_same_line_same_day_freeze_and_future_approval_fail() {
        let root = fixture("duplicate");
        write_exceptions(
            &root,
            &[
                ("model:price-core@2026-12-29", "2026-12-29"),
                ("model:price-core@2026-12-29", "2026-12-29"),
            ],
        );
        let diagnostics = check_at(&root, "2026-12-29");
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("duplicate model edition exception")),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("duplicate same-line same-day freeze")),
            "{diagnostics:?}"
        );
        write_exceptions(&root, &[("model:price-core@2026-12-29", "2026-12-30")]);
        let diagnostics = check_at(&root, "2026-12-29");
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("approval date 2026-12-30 is later")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
