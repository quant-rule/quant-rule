//! Validate pre-registered statistical protocol records.
//!
//! The checker is prospective: it validates committed records declaring the
//! `quantrule.research-protocol/v1` schema and, from the cutover date, new
//! research programmes must carry a valid `statistical_protocol` object and new
//! protocol files must use the protocol schema. Historical research-wave
//! protocols and programmes are left untouched.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::report::Diagnostic;

const SCHEMA: &str = "quantrule.research-protocol/v1";
const CUTOVER: &str = "2027-01-02";
const CORRECTIONS: [&str; 3] = ["none", "bonferroni", "holm_bonferroni"];

/// Check all committed research-protocol records under `config/research`.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let directory = root.join("config/research");
    if !directory.is_dir() {
        return diagnostics;
    }
    let mut files = Vec::new();
    collect(&directory, &mut files);
    files.sort();
    for path in files {
        let raw = match fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(_) => continue,
        };
        let value = match serde_json::from_str::<Value>(&raw) {
            Ok(value) => value,
            Err(_) => {
                diagnostics.push(Diagnostic::path(
                    "research-protocol",
                    &path,
                    root,
                    "research record is not valid JSON",
                ));
                continue;
            }
        };
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let schema = value.get("schema").and_then(Value::as_str);
        if schema == Some(SCHEMA) {
            validate(&path, root, &value, &raw, &mut diagnostics);
            continue;
        }
        let is_program = name == "program.json";
        let is_protocol = name == "protocol.json" || name.ends_with("-protocol.json");
        if !is_program && !is_protocol {
            continue;
        }
        let date = record_date(&value, &relative);
        if !date.is_some_and(|date| date.as_str() >= CUTOVER) {
            continue;
        }
        if is_program {
            match value.get("statistical_protocol") {
                Some(protocol) => {
                    if protocol.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
                        diagnostics.push(Diagnostic::path(
                            "research-protocol",
                            &path,
                            root,
                            "new program.json statistical_protocol must declare quantrule.research-protocol/v1",
                        ));
                        continue;
                    }
                    if object_seed_key_count(&raw, "statistical_protocol") != Some(1) {
                        diagnostics.push(Diagnostic::path(
                            "research-protocol",
                            &path,
                            root,
                            "statistical_protocol must contain exactly one seed key (ambiguous seed is rejected)",
                        ));
                    }
                    let nested = serde_json::to_string(protocol).unwrap_or_default();
                    validate(&path, root, protocol, &nested, &mut diagnostics);
                }
                None => diagnostics.push(Diagnostic::path(
                    "research-protocol",
                    &path,
                    root,
                    "new program.json dated on or after 2027-01-02 must declare statistical_protocol",
                )),
            }
        } else {
            diagnostics.push(Diagnostic::path(
                "research-protocol",
                &path,
                root,
                "new protocol file dated on or after 2027-01-02 must declare schema quantrule.research-protocol/v1",
            ));
        }
    }
    diagnostics
}

fn record_date(value: &Value, relative: &str) -> Option<String> {
    if let Some(date) = value.get("approved_on").and_then(Value::as_str)
        && date.len() >= 10
    {
        return Some(date[..10].to_owned());
    }
    for component in relative.split('/') {
        let parts: Vec<&str> = component.split('-').collect();
        if parts.len() >= 5
            && matches!(parts[0], "PROGRAM" | "STRATEGY")
            && parts[1].len() == 4
            && parts[2].len() == 2
            && parts[3].len() == 2
        {
            return Some(format!("{}-{}-{}", parts[1], parts[2], parts[3]));
        }
    }
    None
}

fn collect(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            found.push(path);
        }
    }
}

fn non_empty_string(value: &Value, field: &str) -> bool {
    value
        .get(field)
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}

fn seed_key_count(raw: &str) -> usize {
    // Count object keys named "seed"; a duplicate key is ambiguous because
    // serde_json keeps only the last value while readers can disagree.
    let mut count = 0;
    let bytes = raw.as_bytes();
    let needle = b"\"seed\"";
    let mut index = 0;
    while index + needle.len() <= bytes.len() {
        if &bytes[index..index + needle.len()] == needle {
            let after = &raw[index + needle.len()..];
            if after.trim_start().starts_with(':') {
                count += 1;
            }
        }
        index += 1;
    }
    count
}

/// Count direct `"seed"` keys inside the named top-level JSON object without
/// losing duplicate keys (serde_json keeps only the last duplicate).
fn object_seed_key_count(raw: &str, object_key: &str) -> Option<usize> {
    let marker = format!("\"{object_key}\"");
    let key_start = raw.find(&marker)?;
    let after_key = &raw[key_start + marker.len()..];
    let colon = after_key.find(':')?;
    let rest = after_key[colon + 1..].trim_start();
    if !rest.starts_with('{') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut depth = 0_usize;
    let mut index = 0_usize;
    let mut count = 0_usize;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'"' {
            let start = index + 1;
            let mut end = start;
            let mut escaped = false;
            while end < bytes.len() {
                if escaped {
                    escaped = false;
                } else if bytes[end] == b'\\' {
                    escaped = true;
                } else if bytes[end] == b'"' {
                    break;
                }
                end += 1;
            }
            let text = &rest[start..end.min(bytes.len())];
            if depth == 1 && text == "seed" {
                let after = rest.get(end + 1..).unwrap_or("").trim_start();
                if after.starts_with(':') {
                    count += 1;
                }
            }
            index = end.saturating_add(1);
            continue;
        }
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        index += 1;
    }
    Some(count)
}

fn validate(path: &Path, root: &Path, value: &Value, raw: &str, diagnostics: &mut Vec<Diagnostic>) {
    let mut fail = |message: &str| {
        diagnostics.push(Diagnostic::path("research-protocol", path, root, message));
    };
    if !non_empty_string(value, "protocol_id") {
        fail("protocol_id must be a non-empty string");
    }
    if !non_empty_string(value, "test_family") {
        fail("test_family must be a non-empty string");
    }
    if !non_empty_string(value, "primary_metric") {
        fail("primary_metric must be a non-empty string");
    }
    if !non_empty_string(value, "stopping_rule") {
        fail("stopping_rule must be a non-empty string");
    }
    let primary = value.get("primary_metric").and_then(Value::as_str);
    let mut declared: Vec<&str> = Vec::new();
    let metrics_ok = match value.get("metrics").and_then(Value::as_array) {
        Some(metrics) => {
            for metric in metrics {
                let Some(text) = metric.as_str().filter(|text| !text.trim().is_empty()) else {
                    fail("metrics must contain non-empty strings");
                    break;
                };
                if declared.contains(&text) {
                    fail("metrics must not contain duplicates");
                    break;
                }
                declared.push(text);
            }
            primary.is_some_and(|name| declared.contains(&name))
        }
        None => false,
    };
    if !metrics_ok {
        fail("metrics must be a non-empty unique list containing primary_metric");
    }
    if let Some(reported) = value.get("reported_metrics") {
        let Some(items) = reported.as_array() else {
            fail("reported_metrics must be an array of declared metric names");
            return;
        };
        for metric in items {
            let Some(text) = metric.as_str() else {
                fail("reported_metrics must contain strings");
                continue;
            };
            if !declared.contains(&text) {
                fail("reported_metrics adds a metric not declared before the run");
            }
        }
    }
    let correction_ok = match value.get("correction").and_then(Value::as_object) {
        Some(correction) => {
            let method = correction.get("method").and_then(Value::as_str);
            let size = correction.get("family_size").and_then(Value::as_u64);
            match (method, size) {
                (Some(name), Some(family_size))
                    if family_size >= 1 && CORRECTIONS.contains(&name) =>
                {
                    name != "none" || family_size == 1
                }
                _ => false,
            }
        }
        None => false,
    };
    if !correction_ok {
        fail("correction must name a valid method and family_size consistent with it");
    }
    match value.get("seed") {
        Some(seed) => {
            if seed.as_u64().is_none() {
                fail("seed must be a non-negative integer");
            }
            if seed_key_count(raw) != 1 {
                fail("seed must appear exactly once (ambiguous seed is rejected)");
            }
        }
        None => fail("seed is required"),
    }
    let minimum_ok = value
        .get("minimum_sample")
        .and_then(Value::as_u64)
        .is_some_and(|sample| sample > 0);
    let power_ok = non_empty_string(value, "power_rationale");
    if !minimum_ok && !power_ok {
        fail("minimum_sample must be positive or power_rationale must be non-empty");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str, raw: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "qr-research-protocol-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("config/research")).expect("tree");
        fs::write(root.join("config/research/protocol.json"), raw).expect("fixture");
        root
    }

    fn write_at(root: &Path, relative: &str, raw: &str) {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent");
        }
        fs::write(path, raw).expect("write");
    }

    const VALID: &str = r#"{
      "schema": "quantrule.research-protocol/v1",
      "protocol_id": "P-2027-01-02-01",
      "test_family": "pricing-wave",
      "primary_metric": "expectancy_r",
      "metrics": ["expectancy_r", "profit_factor"],
      "correction": {"method": "holm_bonferroni", "family_size": 2},
      "seed": 7,
      "minimum_sample": 30,
      "power_rationale": "30 trades for a 95% precision check",
      "stopping_rule": "stop at the pre-registered sample"
    }"#;

    #[test]
    fn valid_protocol_passes() {
        let root = fixture("valid", VALID);
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn missing_or_ambiguous_seed_fails() {
        let missing = VALID.replace("\"seed\": 7,", "");
        let root = fixture("missing", &missing);
        assert!(check(&root).iter().any(|d| d.message.contains("seed")));
        fs::remove_dir_all(&root).expect("cleanup");
        let duplicate = VALID.replace("\"seed\": 7,", "\"seed\": 7, \"seed\": 8,");
        let root = fixture("duplicate", &duplicate);
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("exactly once"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn malformed_json_fails_closed() {
        let root = fixture("malformed-json", "{ not valid json");
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("not valid JSON")),
            "{:?}",
            check(&root)
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn new_program_with_top_level_and_nested_seed_passes() {
        let root =
            std::env::temp_dir().join(format!("qr-research-program-seeds-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        write_at(
            &root,
            "config/research/PROGRAM-2027-01-02-01/program.json",
            r#"{
              "schema": "quantrule.research-program/v1",
              "approved_on": "2027-01-02",
              "seed": 0,
              "statistical_protocol": {
                "schema": "quantrule.research-protocol/v1",
                "protocol_id": "P-2027-01-02-01",
                "test_family": "pricing-wave",
                "primary_metric": "expectancy_r",
                "metrics": ["expectancy_r", "profit_factor"],
                "correction": {"method": "holm_bonferroni", "family_size": 2},
                "seed": 7,
                "minimum_sample": 30,
                "stopping_rule": "stop at the pre-registered sample"
              }
            }"#,
        );
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        write_at(
            &root,
            "config/research/PROGRAM-2027-01-02-01/program.json",
            r#"{
              "schema": "quantrule.research-program/v1",
              "approved_on": "2027-01-02",
              "seed": 0,
              "statistical_protocol": {
                "schema": "quantrule.research-protocol/v1",
                "protocol_id": "P-2027-01-02-01",
                "test_family": "pricing-wave",
                "primary_metric": "expectancy_r",
                "metrics": ["expectancy_r", "profit_factor"],
                "correction": {"method": "holm_bonferroni", "family_size": 2},
                "seed": 7, "seed": 8,
                "minimum_sample": 30,
                "stopping_rule": "stop at the pre-registered sample"
              }
            }"#,
        );
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("exactly one seed key")),
            "{:?}",
            check(&root)
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn missing_correction_or_undeclared_metric_fails() {
        let bad = VALID.replace(
            "\"correction\": {\"method\": \"holm_bonferroni\", \"family_size\": 2}",
            "\"correction\": {\"method\": \"none\", \"family_size\": 2}",
        );
        let root = fixture("correction", &bad);
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("correction"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
        let added = VALID.replace(
            "\"stopping_rule\"",
            "\"reported_metrics\": [\"expectancy_r\", \"post_hoc_metric\"], \"stopping_rule\"",
        );
        let root = fixture("reported", &added);
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("not declared"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
        let malformed = VALID.replace(
            "\"stopping_rule\"",
            "\"reported_metrics\": \"expectancy_r\", \"stopping_rule\"",
        );
        let root = fixture("malformed-reported", &malformed);
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("reported_metrics must be an array"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn missing_sample_and_power_fails_but_rationale_passes() {
        let bad = VALID.replace("\"minimum_sample\": 30,", "").replace(
            "\"power_rationale\": \"30 trades for a 95% precision check\",",
            "",
        );
        let root = fixture("sample", &bad);
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains("minimum_sample"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
        let rationale = VALID.replace("\"minimum_sample\": 30,", "");
        let root = fixture("rationale", &rationale);
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn historical_program_is_untouched_but_new_program_requires_a_protocol() {
        let root = std::env::temp_dir().join(format!(
            "qr-research-program-protocol-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        write_at(
            &root,
            "config/research/PROGRAM-2026-12-31-01/program.json",
            r#"{"schema":"quantrule.research-program/v1","approved_on":"2026-12-31","seed":0}"#,
        );
        assert!(check(&root).is_empty());

        write_at(
            &root,
            "config/research/PROGRAM-2027-01-02-01/program.json",
            r#"{"schema":"quantrule.research-program/v1","approved_on":"2027-01-02"}"#,
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("statistical_protocol")),
            "{diagnostics:?}"
        );

        let valid_program = r#"{
          "schema": "quantrule.research-program/v1",
          "approved_on": "2027-01-02",
          "statistical_protocol": {
            "schema": "quantrule.research-protocol/v1",
            "protocol_id": "P-2027-01-02-01",
            "test_family": "pricing-wave",
            "primary_metric": "expectancy_r",
            "metrics": ["expectancy_r", "profit_factor"],
            "correction": {"method": "holm_bonferroni", "family_size": 2},
            "seed": 7,
            "minimum_sample": 30,
            "stopping_rule": "stop at the pre-registered sample"
          }
        }"#;
        write_at(
            &root,
            "config/research/PROGRAM-2027-01-02-01/program.json",
            valid_program,
        );
        assert!(check(&root).is_empty(), "{:?}", check(&root));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn new_protocol_file_must_use_the_protocol_schema() {
        let root =
            std::env::temp_dir().join(format!("qr-research-new-protocol-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        write_at(
            &root,
            "config/research/PROGRAM-2027-01-02-01/wave-protocol.json",
            r#"{"schema":"quantrule.research-wave/v1","seed":0}"#,
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.message.contains("must declare schema")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
