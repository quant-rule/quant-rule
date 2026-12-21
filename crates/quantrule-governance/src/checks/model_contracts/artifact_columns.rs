//! Check that per-model artifact column lists match the active indicator registry.
//!
//! The registry is the authority for active indicator outputs. Each domain
//! model's artifact columns are the base bar identity columns, the active
//! outputs bound to its taxonomy, and an explicit declared override table for
//! additions and exclusions. A new or renamed registry output that is neither
//! published nor excluded fails the check, and a column that is not base,
//! registry-derived, or declared fails the check too.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{TAXONOMY_TO_MODEL, finding};
use crate::report::Diagnostic;

/// Columns appended to every model artifact after the declared columns.
const COMMON_ADDITIONS: &[&str] = &["available_at"];

/// Explicit additions and exclusions that differ from the raw registry outputs.
struct ModelOverride {
    line: &'static str,
    additions: &'static [&'static str],
    exclusions: &'static [&'static str],
}

/// The explicit ELPM artifact fields published by the diagnostic model. The
/// registry owns the distribution indicator; the artifact expands it into the
/// per-level columns the bundle writer emits.
const LIQUIDATION_PRESSURE_ARTIFACT_COLUMNS: &[&str] = &[
    "availability",
    "unavailable_reason",
    "distribution_coverage",
    "reference_close",
    "window_start_bar_index",
    "window_end_bar_index",
    "long_5x_band_a_mass",
    "long_5x_band_b_mass",
    "long_5x_band_c_mass",
    "long_5x_band_d_mass",
    "long_5x_band_e_mass",
    "long_5x_band_f_mass",
    "long_5x_band_g_mass",
    "long_10x_band_a_mass",
    "long_10x_band_b_mass",
    "long_10x_band_c_mass",
    "long_10x_band_d_mass",
    "long_10x_band_e_mass",
    "long_10x_band_f_mass",
    "long_10x_band_g_mass",
    "long_20x_band_a_mass",
    "long_20x_band_b_mass",
    "long_20x_band_c_mass",
    "long_20x_band_d_mass",
    "long_20x_band_e_mass",
    "long_20x_band_f_mass",
    "long_20x_band_g_mass",
    "long_50x_band_a_mass",
    "long_50x_band_b_mass",
    "long_50x_band_c_mass",
    "long_50x_band_d_mass",
    "long_50x_band_e_mass",
    "long_50x_band_f_mass",
    "long_50x_band_g_mass",
    "long_100x_band_a_mass",
    "long_100x_band_b_mass",
    "long_100x_band_c_mass",
    "long_100x_band_d_mass",
    "long_100x_band_e_mass",
    "long_100x_band_f_mass",
    "long_100x_band_g_mass",
    "short_5x_band_a_mass",
    "short_5x_band_b_mass",
    "short_5x_band_c_mass",
    "short_5x_band_d_mass",
    "short_5x_band_e_mass",
    "short_5x_band_f_mass",
    "short_5x_band_g_mass",
    "short_10x_band_a_mass",
    "short_10x_band_b_mass",
    "short_10x_band_c_mass",
    "short_10x_band_d_mass",
    "short_10x_band_e_mass",
    "short_10x_band_f_mass",
    "short_10x_band_g_mass",
    "short_20x_band_a_mass",
    "short_20x_band_b_mass",
    "short_20x_band_c_mass",
    "short_20x_band_d_mass",
    "short_20x_band_e_mass",
    "short_20x_band_f_mass",
    "short_20x_band_g_mass",
    "short_50x_band_a_mass",
    "short_50x_band_b_mass",
    "short_50x_band_c_mass",
    "short_50x_band_d_mass",
    "short_50x_band_e_mass",
    "short_50x_band_f_mass",
    "short_50x_band_g_mass",
    "short_100x_band_a_mass",
    "short_100x_band_b_mass",
    "short_100x_band_c_mass",
    "short_100x_band_d_mass",
    "short_100x_band_e_mass",
    "short_100x_band_f_mass",
    "short_100x_band_g_mass",
    "long_5x_out_of_range_mass",
    "long_10x_out_of_range_mass",
    "long_20x_out_of_range_mass",
    "long_50x_out_of_range_mass",
    "long_100x_out_of_range_mass",
    "short_5x_out_of_range_mass",
    "short_10x_out_of_range_mass",
    "short_20x_out_of_range_mass",
    "short_50x_out_of_range_mass",
    "short_100x_out_of_range_mass",
];

const OVERRIDES: &[ModelOverride] = &[
    ModelOverride {
        line: "participation",
        additions: &["extended_rvol_ratio"],
        exclusions: &[
            "rvol_ratio",
            "absorption_flag",
            "absorption_direction",
            "absorption_strength",
        ],
    },
    ModelOverride {
        line: "structure",
        additions: &[],
        exclusions: &[
            "minor_high",
            "minor_low",
            "major_high",
            "major_low",
            "confirmed_levels",
        ],
    },
    ModelOverride {
        line: "progression",
        additions: &[],
        exclusions: &["published_leg", "minor_leg", "major_leg"],
    },
    ModelOverride {
        line: "liquidation-pressure",
        additions: LIQUIDATION_PRESSURE_ARTIFACT_COLUMNS,
        exclusions: &["anchored_price_activity_distribution"],
    },
];

/// Validate the artifact column constants against the active registry outputs.
pub(super) fn check(
    root: &Path,
    registry_path: &Path,
    registry: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let portfolio_path = root.join("crates/quantrule-model/src/portfolio.rs");
    let Ok(source) = fs::read_to_string(&portfolio_path) else {
        diagnostics.push(finding(
            &portfolio_path,
            root,
            "cannot read the model portfolio source",
        ));
        return;
    };
    let issues = audit(&source, registry);
    if let Some(unknown) = registry_taxonomy_issue(registry) {
        diagnostics.push(finding(registry_path, root, unknown));
    }
    for issue in issues {
        diagnostics.push(finding(&portfolio_path, root, issue));
    }
}

fn registry_taxonomy_issue(registry: &Value) -> Option<String> {
    let owners: BTreeMap<&str, &str> = TAXONOMY_TO_MODEL.into_iter().collect();
    let indicators = registry.get("indicators")?.as_array()?;
    for indicator in indicators {
        if indicator.get("status").and_then(Value::as_str) != Some("active") {
            continue;
        }
        let id = indicator.get("id").and_then(Value::as_str).unwrap_or("?");
        let taxonomy = indicator
            .get("taxonomy")
            .and_then(Value::as_str)
            .unwrap_or("?");
        if !owners.contains_key(taxonomy) {
            return Some(format!(
                "active indicator {id} has unmapped taxonomy {taxonomy}"
            ));
        }
    }
    None
}

fn audit(source: &str, registry: &Value) -> Vec<String> {
    let mut issues = Vec::new();
    let Some(base) = parse_columns(source, "BASE_ARTIFACT_COLUMNS") else {
        return vec!["missing BASE_ARTIFACT_COLUMNS".to_owned()];
    };
    let mut outputs: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let owners: BTreeMap<&str, &str> = TAXONOMY_TO_MODEL.into_iter().collect();
    if let Some(indicators) = registry.get("indicators").and_then(Value::as_array) {
        for indicator in indicators {
            if indicator.get("status").and_then(Value::as_str) != Some("active") {
                continue;
            }
            let Some(taxonomy) = indicator.get("taxonomy").and_then(Value::as_str) else {
                continue;
            };
            let Some(line) = owners.get(taxonomy) else {
                continue;
            };
            let entry = outputs.entry(line).or_default();
            if let Some(values) = indicator.get("outputs").and_then(Value::as_array) {
                for value in values {
                    if let Some(output) = value.as_str() {
                        entry.insert(output);
                    }
                }
            }
        }
    }
    let override_lines: BTreeMap<&str, &ModelOverride> =
        OVERRIDES.iter().map(|item| (item.line, item)).collect();
    for item in OVERRIDES {
        if !TAXONOMY_TO_MODEL.iter().any(|(_, line)| *line == item.line) {
            issues.push(format!("override names unknown model line {}", item.line));
        }
        let registry_outputs = outputs.get(item.line).cloned().unwrap_or_default();
        for exclusion in item.exclusions {
            if !registry_outputs.contains(exclusion) {
                issues.push(format!(
                    "{} excludes undeclared registry output {exclusion}",
                    item.line
                ));
            }
            if item.additions.contains(exclusion) {
                issues.push(format!("{} both adds and excludes {exclusion}", item.line));
            }
        }
        for addition in item.additions {
            if registry_outputs.contains(addition) {
                issues.push(format!(
                    "{} declares addition {addition} that the registry already publishes",
                    item.line
                ));
            }
        }
        let mut seen = BTreeSet::new();
        for addition in item.additions {
            if !seen.insert(*addition) {
                issues.push(format!("{} repeats addition {addition}", item.line));
            }
        }
    }
    for (_, line) in TAXONOMY_TO_MODEL {
        let const_name = format!("{}_COLUMNS", line.to_uppercase().replace('-', "_"));
        let Some(columns) = parse_columns(source, &const_name) else {
            issues.push(format!("missing {const_name} for model line {line}"));
            continue;
        };
        if !source.contains(&format!("\"{line}\" => Some({const_name})")) {
            issues.push(format!(
                "artifact_reading_columns does not return {const_name} for {line}"
            ));
        }
        if columns.len() < base.len() || columns[..base.len()] != base[..] {
            issues.push(format!(
                "{line}: columns must start with BASE_ARTIFACT_COLUMNS"
            ));
        }
        let mut seen = BTreeSet::new();
        for column in &columns {
            if !seen.insert(column.as_str()) {
                issues.push(format!("{line}: duplicate column {column}"));
            }
        }
        if columns.last().map(String::as_str) != Some("available_at") {
            issues.push(format!("{line}: available_at must be the last column"));
        }
        let override_item = override_lines.get(line).copied();
        let exclusions: BTreeSet<&str> = override_item
            .map(|item| item.exclusions.iter().copied().collect())
            .unwrap_or_default();
        let additions: BTreeSet<&str> = COMMON_ADDITIONS
            .iter()
            .chain(
                override_item
                    .map(|item| item.additions.iter())
                    .into_iter()
                    .flatten(),
            )
            .copied()
            .collect();
        let registry_outputs = outputs.get(line).cloned().unwrap_or_default();
        let expected: BTreeSet<&str> = registry_outputs
            .iter()
            .copied()
            .filter(|output| !exclusions.contains(output))
            .chain(additions.iter().copied())
            .collect();
        let present: BTreeSet<&str> = columns
            .iter()
            .skip(base.len())
            .map(String::as_str)
            .collect();
        for column in &present {
            if !expected.contains(column) {
                issues.push(format!(
                    "{line}: undeclared artifact column {column} (not base, registry output, or declared addition)"
                ));
            }
        }
        for column in &expected {
            if !present.contains(column) {
                issues.push(format!(
                    "{line}: missing declared or registry artifact column {column}"
                ));
            }
        }
    }
    issues
}

fn parse_columns(source: &str, name: &str) -> Option<Vec<String>> {
    let marker = format!("const {name}: &[&str] = &[");
    let start = source.find(&marker)? + marker.len();
    let end = source[start..].find("];")? + start;
    let mut rest = &source[start..end];
    let mut columns = Vec::new();
    while let Some(open) = rest.find('"') {
        rest = &rest[open + 1..];
        let close = rest.find('"')?;
        columns.push(rest[..close].to_owned());
        rest = &rest[close + 1..];
    }
    Some(columns)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::Value;

    use super::audit;

    fn repository() -> (String, Value) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("workspace root");
        let source = std::fs::read_to_string(root.join("crates/quantrule-model/src/portfolio.rs"))
            .expect("portfolio source");
        let registry =
            std::fs::read_to_string(root.join("docs/registry/indicators.json")).expect("registry");
        (
            source,
            serde_json::from_str(&registry).expect("registry JSON"),
        )
    }

    #[test]
    fn the_repository_artifact_columns_match_the_registry() {
        let (source, registry) = repository();
        assert!(audit(&source, &registry).is_empty());
    }

    #[test]
    fn a_missing_registry_output_is_reported() {
        let (source, registry) = repository();
        let mutated = source.replacen("    \"ema_fast\",\n", "", 1);
        let issues = audit(&mutated, &registry);
        assert!(
            issues.iter().any(
                |issue| issue.contains("missing declared or registry artifact column ema_fast")
            ),
            "{issues:?}"
        );
    }

    #[test]
    fn an_undeclared_column_is_reported() {
        let (source, registry) = repository();
        let mutated = source.replacen(
            "    \"available_at\",\n];\n\nconst VOLATILITY_COLUMNS",
            "    \"bogus_column\",\n    \"available_at\",\n];\n\nconst VOLATILITY_COLUMNS",
            1,
        );
        let issues = audit(&mutated, &registry);
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("undeclared artifact column bogus_column")),
            "{issues:?}"
        );
    }

    #[test]
    fn a_declared_exclusion_cannot_be_published() {
        let (source, registry) = repository();
        let mutated = source.replacen("    \"rvol\",\n", "    \"rvol\",\n    \"rvol_ratio\",\n", 1);
        let issues = audit(&mutated, &registry);
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("undeclared artifact column rvol_ratio")),
            "{issues:?}"
        );
    }
}
