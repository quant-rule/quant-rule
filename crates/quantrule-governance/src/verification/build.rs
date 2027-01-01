//! Build the verification manifest and both evidence matrices.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

use super::docs;
use super::evidence;
use super::json::Json;

/// Evidence classes in the manifest order.
pub(super) const CLASSES: [&str; 12] = [
    "formula",
    "causality",
    "determinism",
    "golden",
    "property",
    "edge",
    "availability",
    "no_double_count",
    "precedence",
    "math",
    "spec",
    "emitter",
];

static EMPTY_SLOT: Slot = Slot {
    scope: "n/a",
    tests: Vec::new(),
};

/// One evidence slot.
#[derive(Clone, Debug)]
pub(super) struct Slot {
    /// `row`, `family`, `regression`, `tool`, or `n/a`.
    pub scope: &'static str,
    /// Test names that prove the class.
    pub tests: Vec<String>,
}

/// The evidence map of one registry row.
pub(super) struct Evidence {
    /// Slots in manifest order.
    pub slots: Vec<(&'static str, Slot)>,
}

impl Evidence {
    pub(super) fn new() -> Self {
        Self {
            slots: CLASSES
                .into_iter()
                .map(|name| (name, slot("n/a", Vec::new())))
                .collect(),
        }
    }

    pub(super) fn set(&mut self, name: &str, value: Slot) {
        if let Some((_, target)) = self.slots.iter_mut().find(|(key, _)| *key == name) {
            *target = value;
        }
    }

    pub(super) fn get(&self, name: &str) -> &Slot {
        self.slots
            .iter()
            .find(|(key, _)| *key == name)
            .map_or(&EMPTY_SLOT, |(_, value)| value)
    }
}

/// One indicator or event entry.
pub(super) struct Entry {
    /// Registry identifier.
    pub id: String,
    /// `indicator` or `event`.
    pub kind: &'static str,
    /// Evidence map.
    pub evidence: Evidence,
}

/// The complete manifest.
pub(super) struct Manifest {
    /// Manifest schema.
    pub schema: &'static str,
    /// Registry version.
    pub version: String,
    /// Indicator entries.
    pub indicators: Vec<Entry>,
    /// Event entries.
    pub events: Vec<Entry>,
}

/// Build the manifest and both matrices under `root`.
///
/// # Errors
///
/// Returns a read, parse, or write error.
pub(super) fn run(root: &Path) -> Result<(), String> {
    let registry = load(&root.join("docs/registry/indicators.json"))?;
    let validation = load(&root.join("docs/registry/validation.json"))?;
    let indicators = registry
        .get("indicators")
        .and_then(Value::as_array)
        .ok_or_else(|| "the registry has no indicators array".to_owned())?;
    let events = registry
        .get("events")
        .and_then(Value::as_array)
        .ok_or_else(|| "the registry has no events array".to_owned())?;
    let version = registry
        .get("version")
        .and_then(Value::as_str)
        .ok_or_else(|| "the registry has no version".to_owned())?
        .to_owned();
    let claims = claims(&validation);
    let fixtures = fixture_event_tests(root, events)?;
    let manifest = Manifest {
        schema: "quantrule.verification/v1",
        version,
        indicators: indicators
            .iter()
            .map(|indicator| indicator_entry(indicator, &claims, events))
            .collect(),
        events: events
            .iter()
            .filter(|event| event.get("status").and_then(Value::as_str) == Some("active"))
            .map(|event| event_entry(event, &claims, &fixtures))
            .collect(),
    };
    fs::write(
        root.join("docs/registry/verification.json"),
        manifest_json(&manifest).render(),
    )
    .map_err(|error| format!("cannot write verification.json: {error}"))?;
    docs::write_indicators(root, &manifest, indicators, events, &claims)?;
    docs::write_events(root, &manifest, events, &claims)?;
    println!(
        "wrote verification: {} indicators, {} events",
        manifest.indicators.len(),
        manifest.events.len()
    );
    Ok(())
}

fn manifest_json(manifest: &Manifest) -> Json {
    Json::object(vec![
        ("schema".to_owned(), Json::string(manifest.schema)),
        ("version".to_owned(), Json::string(&manifest.version)),
        (
            "indicators".to_owned(),
            Json::Array(manifest.indicators.iter().map(entry_json).collect()),
        ),
        (
            "events".to_owned(),
            Json::Array(manifest.events.iter().map(entry_json).collect()),
        ),
    ])
}

fn entry_json(entry: &Entry) -> Json {
    Json::object(vec![
        ("id".to_owned(), Json::string(&entry.id)),
        ("kind".to_owned(), Json::string(entry.kind)),
        (
            "evidence".to_owned(),
            Json::object(
                entry
                    .evidence
                    .slots
                    .iter()
                    .map(|(name, slot)| {
                        (
                            (*name).to_owned(),
                            Json::object(vec![
                                ("scope".to_owned(), Json::string(slot.scope)),
                                (
                                    "tests".to_owned(),
                                    Json::Array(slot.tests.iter().map(Json::string).collect()),
                                ),
                            ]),
                        )
                    })
                    .collect(),
            ),
        ),
    ])
}

fn indicator_entry(indicator: &Value, claims: &BTreeMap<String, Value>, events: &[Value]) -> Entry {
    let ident = string(indicator, "id");
    let mut tests = claim_tests(claims, &ident);
    if let Some(extra) = evidence::indicator_formula_extra(&ident) {
        tests.extend(extra.iter().map(|test| (*test).to_owned()));
    }
    let formula_scope = tests
        .first()
        .map_or("family", |test| row_scope(test, &ident));
    let family = indicator_family(&ident);
    let family_tests = indicator_tests(family);
    let has_events = events
        .iter()
        .any(|event| event.get("indicator").and_then(Value::as_str) == Some(ident.as_str()));
    let mut map = Evidence::new();
    map.set(
        "formula",
        if tests.is_empty() {
            slot("n/a", Vec::new())
        } else {
            slot(formula_scope, tests.clone())
        },
    );
    map.set("causality", family_tests[0].clone());
    map.set("determinism", family_tests[1].clone());
    map.set("golden", family_tests[2].clone());
    map.set(
        "property",
        if ident == "anchored_price_activity" {
            slot(
                "family",
                tests_of(&[
                    "elpm_pressure::anchored_price_activity_pressure_readings_contract",
                    "elpm_activity_golden::anchored_price_activity_row_contract",
                ]),
            )
        } else {
            slot(
                "family",
                tests_of(&[
                    "domain_properties::domain_readings_preserve_length_and_finiteness",
                    "domain_properties::domain_readings_are_causal_and_deterministic",
                    "domain_properties::domain_events_are_causal_ordered_and_deterministic",
                    "domain_properties::domain_events_handle_edge_cases",
                ]),
            )
        },
    );
    map.set("edge", family_tests[3].clone());
    // Arithmetic evidence is the numeric row contract or golden fixture, not a
    // governance gate. A checker proves the registry parses; it does not prove
    // that the implemented arithmetic is right.
    map.set(
        "math",
        if tests.is_empty() {
            slot("n/a", Vec::new())
        } else {
            slot(formula_scope, tests.clone())
        },
    );
    map.set(
        "spec",
        if has_events {
            slot(
                "family",
                tests_of(&[
                    "report_spec_isolation::two_model_specs_with_disjoint_active_events_stay_disjoint",
                ]),
            )
        } else {
            slot("n/a", Vec::new())
        },
    );
    if let Some(rows) = evidence::row_indicator_tests(&ident) {
        for (name, tests) in rows {
            map.set(name, slot("row", tests_of(tests)));
        }
    }
    let row_test = row_test(&ident);
    if let Some(row_test) = &row_test {
        for name in ["formula", "causality", "determinism", "golden", "edge"] {
            map.set(name, slot("row", row_test.clone()));
        }
    }
    if let Some(extra) = evidence::indicator_formula_extra(&ident)
        && let Some(row_test) = &row_test
    {
        let mut tests = row_test.clone();
        tests.extend(extra.iter().map(|test| (*test).to_owned()));
        map.set("formula", slot("row", tests));
    }
    if evidence::ROW_INDICATOR_CONTRACTS.contains(&ident.as_str())
        && let Some(row_test) = &row_test
    {
        let mut tests = row_test.clone();
        if let Some(extra) = evidence::indicator_edge_extra(&ident) {
            tests.extend(extra.iter().map(|test| (*test).to_owned()));
        }
        tests.extend(
            evidence::EXTENDED_EDGE_TESTS
                .iter()
                .map(|test| (*test).to_owned()),
        );
        map.set("edge", slot("row", tests));
    }
    if let Some(tests) = evidence::indicator_availability(&ident) {
        map.set("availability", slot("row", tests_of(tests)));
    } else if let Some(row_test) = &row_test {
        map.set("availability", slot("row", row_test.clone()));
    } else if !tests.is_empty() {
        // Context and progression have family-level golden tests rather than a
        // per-row contract; the golden fixture still pins the first valid bar.
        map.set("availability", slot(formula_scope, tests.clone()));
    }
    for name in ["causality", "determinism", "golden"] {
        if let Some(extra) = evidence::indicator_class_extra(&ident, name) {
            let mut existing = map.get(name).tests.clone();
            existing.extend(extra.iter().map(|test| (*test).to_owned()));
            map.set(name, slot("row", existing));
        }
    }
    Entry {
        id: ident,
        kind: "indicator",
        evidence: map,
    }
}

fn event_entry(
    event: &Value,
    claims: &BTreeMap<String, Value>,
    fixtures: &BTreeMap<String, Vec<String>>,
) -> Entry {
    let ident = string(event, "id");
    if event.get("status").and_then(Value::as_str) == Some("retired") {
        // A retired code is history. Its emitter and math checks still apply,
        // but it publishes no measurement, so it has no formula or golden
        // evidence to claim.
        let mut map = Evidence::new();
        map.set(
            "math",
            slot(
                "tool",
                tests_of(&["qr-governance check --checker registry"]),
            ),
        );
        map.set(
            "emitter",
            slot(
                "tool",
                tests_of(&["qr-governance check --checker event-emitters"]),
            ),
        );
        return Entry {
            id: ident,
            kind: "event",
            evidence: map,
        };
    }
    let tests = claim_tests(claims, &ident);
    let formula_scope = tests
        .first()
        .map_or("family", |test| row_scope(test, &ident));
    let mut map = Evidence::new();
    map.set(
        "formula",
        if tests.is_empty() {
            slot("n/a", Vec::new())
        } else {
            slot(formula_scope, tests)
        },
    );
    map.set(
        "causality",
        slot(
            "family",
            tests_of(&["event_validation::appending_bars_does_not_change_past_events"]),
        ),
    );
    map.set(
        "determinism",
        slot(
            "family",
            tests_of(&["event_validation::repeated_model_runs_publish_the_same_events"]),
        ),
    );
    map.set(
        "golden",
        slot(
            "family",
            evidence::event_golden_override(&ident)
                .map_or_else(|| tests_of(event_golden(event)), tests_of),
        ),
    );
    let event_indicator = event
        .get("indicator")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let panel_or_session = evidence::ROW_PANEL_CONTRACTS.contains(&event_indicator)
        || evidence::ROW_SESSION_CONTRACTS.contains(&event_indicator)
        || matches!(
            event_indicator,
            "opening_range_extension"
                | "time_of_day_baseline"
                | "session_opening_gap"
                | "session_overlap"
        );
    map.set(
        "property",
        if panel_or_session {
            slot(
                "family",
                tests_of(&["event_edge_cases::event_batches_are_safe_on_edge_inputs"]),
            )
        } else if ident == "signal.liquidation_pressure_imbalance" {
            slot(
                "family",
                tests_of(&["elpm_pressure::liquidation_pressure_imbalance_event_golden_contract"]),
            )
        } else {
            slot(
                "family",
                tests_of(&[
                    "domain_properties::domain_events_are_causal_ordered_and_deterministic",
                    "domain_properties::domain_events_handle_edge_cases",
                ]),
            )
        },
    );
    let mut edge = if ident == "signal.liquidation_pressure_imbalance" {
        tests_of(&["elpm_pressure::liquidation_pressure_imbalance_event_golden_contract"])
    } else {
        tests_of(evidence::EVENT_EDGE_TESTS)
    };
    if let Some(extra) = evidence::event_edge_extra(&ident) {
        edge.extend(extra.iter().map(|test| (*test).to_owned()));
    }
    map.set(
        "edge",
        slot(
            if ident == "signal.liquidation_pressure_imbalance" {
                "row"
            } else {
                "family"
            },
            edge,
        ),
    );
    map.set(
        "availability",
        slot(
            "family",
            tests_of(&["event_validation::every_batch_respects_availability_and_order"]),
        ),
    );
    map.set(
        "no_double_count",
        slot(
            "family",
            tests_of(&["event_validation::one_occurrence_is_recorded_once"]),
        ),
    );
    map.set(
        "precedence",
        evidence::row_event_precedence(&ident).map_or_else(
            || slot("n/a", Vec::new()),
            |test| slot("row", tests_of(&[test])),
        ),
    );
    map.set(
        "math",
        slot(
            "tool",
            tests_of(&["qr-governance check --checker registry"]),
        ),
    );
    map.set(
        "spec",
        slot(
            "family",
            tests_of(&[
                "report_spec_isolation::two_model_specs_with_disjoint_active_events_stay_disjoint",
            ]),
        ),
    );
    map.set(
        "emitter",
        slot(
            "tool",
            tests_of(&["qr-governance check --checker event-emitters"]),
        ),
    );
    if let Some(rows) = evidence::row_event_tests(&ident) {
        for name in [
            "formula",
            "causality",
            "determinism",
            "availability",
            "no_double_count",
        ] {
            map.set(name, slot("row", tests_of(rows)));
        }
        if evidence::row_event_golden(&ident) {
            map.set("golden", slot("row", tests_of(rows)));
        }
    }
    if evidence::row_event_tests(&ident).is_none()
        && let Some(tests) = fixtures.get(&ident)
    {
        // The extended and session fixtures are generated from the
        // implementation. They lock a formula's current output; they are not an
        // independent oracle. The family causality, determinism, availability,
        // and no-double-count tests remain the stronger evidence.
        map.set("formula", slot("regression", tests.clone()));
        map.set("golden", slot("regression", tests.clone()));
    }
    if let Some(extra) = evidence::event_formula_extra(&ident) {
        let base = map.get("formula").tests.clone();
        let mut tests = base;
        tests.extend(extra.iter().map(|test| (*test).to_owned()));
        map.set("formula", slot("row", tests));
    }
    if let Some(tests) = evidence::event_availability_override(&ident) {
        map.set("availability", slot("family", tests_of(tests)));
    }
    Entry {
        id: ident,
        kind: "event",
        evidence: map,
    }
}

fn indicator_family(ident: &str) -> &'static str {
    if evidence::ROW_PANEL_CONTRACTS.contains(&ident) {
        return "panel";
    }
    if evidence::ROW_SESSION_CONTRACTS.contains(&ident) {
        return "session";
    }
    if ident == "progression" {
        return "progression";
    }
    if ident == "context" {
        return "context";
    }
    if evidence::AREAS[0].1.contains(&ident) {
        return "base";
    }
    "extended"
}

fn indicator_tests(family: &str) -> [Slot; 4] {
    match family {
        "base" => [
            row("hardening::every_prefix_keeps_the_output_lengths_and_ranges"),
            row("hardening::the_model_run_is_deterministic_across_repeated_runs"),
            row("readings_golden::every_scalar_reading_matches_the_golden_values"),
            row("hardening::every_prefix_keeps_the_output_lengths_and_ranges"),
        ],
        "extended" => [
            row("extended_readings_golden::appending_bars_does_not_change_past_readings"),
            row("extended_readings_golden::repeated_computation_is_identical"),
            row("extended_readings_golden::the_extended_readings_match_the_golden_fixture"),
            row("edge_cases::an_empty_series_publishes_no_readings"),
        ],
        "panel" => [
            row("panel_readings_golden::appending_bars_does_not_change_past_panel_readings"),
            row("panel_readings_golden::repeated_panel_computation_is_identical"),
            row("panel_readings_golden::the_panel_readings_match_the_golden_fixture"),
            row("edge_cases::a_one_bar_panel_and_session_are_safe"),
        ],
        "session" => [
            row("session_readings_golden::appending_bars_does_not_change_past_session_readings"),
            row("session_readings_golden::repeated_session_computation_is_identical"),
            row("session_readings_golden::the_session_readings_match_the_golden_fixture"),
            row("edge_cases::a_one_bar_panel_and_session_are_safe"),
        ],
        "progression" => [
            row("progression_golden::every_prefix_matches_the_full_series"),
            row("progression_golden::the_per_bar_fixture_matches_the_computed_series"),
            row("progression_golden::the_per_bar_fixture_matches_the_computed_series"),
            row("edge_cases::an_empty_series_publishes_no_readings"),
        ],
        _ => [
            row("context_golden::later_candles_do_not_change_earlier_context"),
            row("context_golden::the_context_is_deterministic"),
            row("context_golden::the_context_matches_the_golden_fixture"),
            row("edge_cases::an_empty_series_publishes_no_readings"),
        ],
    }
}

fn row_test(ident: &str) -> Option<Vec<String>> {
    if ident == "anchored_price_activity" {
        return Some(vec![
            "elpm_activity_golden::anchored_price_activity_row_contract".to_owned(),
            "elpm_pressure::anchored_price_activity_pressure_readings_contract".to_owned(),
        ]);
    }
    if evidence::ROW_INDICATOR_CONTRACTS.contains(&ident) {
        return Some(vec![format!(
            "per_row_extended_indicators::{ident}_row_contract"
        )]);
    }
    if evidence::ROW_PANEL_CONTRACTS.contains(&ident) {
        return Some(vec![format!(
            "per_row_panel_indicators::{ident}_row_contract"
        )]);
    }
    if evidence::ROW_SESSION_CONTRACTS.contains(&ident) {
        return Some(vec![format!(
            "per_row_session_indicators::{ident}_row_contract"
        )]);
    }
    evidence::row_base_contract(ident).map(|test| vec![test.to_owned()])
}

fn event_golden(event: &Value) -> &'static [&'static str] {
    let event_type = event.get("event_type").and_then(Value::as_i64).unwrap_or(0);
    let source = event.get("source").and_then(Value::as_i64).unwrap_or(0);
    if event_type == 1 {
        &["level_events_golden::the_level_events_match_the_golden_fixture"]
    } else if event_type == 2 {
        &["divergence_events_golden::the_divergence_events_match_the_golden_fixture_at_both_scales"]
    } else if source >= 19 {
        &["event_validation::extended_and_session_events_match_their_fixtures"]
    } else {
        &["signal_events_golden::the_signal_events_match_the_golden_fixture"]
    }
}

fn fixture_event_tests(
    root: &Path,
    events: &[Value],
) -> Result<BTreeMap<String, Vec<String>>, String> {
    let by_code: BTreeMap<i64, String> = events
        .iter()
        .filter_map(|event| {
            Some((
                event.get("code").and_then(Value::as_i64)?,
                event.get("id").and_then(Value::as_str)?.to_owned(),
            ))
        })
        .collect();
    let mut tests = BTreeMap::new();
    for relative in evidence::EVENT_FIXTURES {
        let text = fs::read_to_string(root.join(relative))
            .map_err(|error| format!("cannot read {relative}: {error}"))?;
        for line in text.lines() {
            if line.is_empty() || line.starts_with('#') || line.starts_with("bar,") {
                continue;
            }
            let Some(code) = line.split(',').nth(1).and_then(|value| value.parse().ok()) else {
                continue;
            };
            let Some(ident) = by_code.get(&code) else {
                continue;
            };
            tests.insert(
                ident.clone(),
                vec![format!(
                    "per_row_extended_session_events::{}_row_contract",
                    ident.replace('.', "_")
                )],
            );
        }
    }
    Ok(tests)
}

fn claims(validation: &Value) -> BTreeMap<String, Value> {
    validation
        .get("claims")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|claim| {
            let subject = claim.get("subject").and_then(Value::as_str)?.to_owned();
            let latest = claim.get("history")?.as_array()?.last()?;
            if latest.get("acceptance_status").and_then(Value::as_str) == Some("retired") {
                return None;
            }
            let mut flat = claim.get("definition")?.as_object()?.clone();
            flat.insert("id".to_owned(), Value::String(subject.clone()));
            flat.insert(
                "predictive_status".to_owned(),
                latest.get("predictive_status")?.clone(),
            );
            Some((subject, Value::Object(flat)))
        })
        .collect()
}

fn claim_tests(claims: &BTreeMap<String, Value>, ident: &str) -> Vec<String> {
    claims
        .get(ident)
        .and_then(|claim| claim.get("construct_tests"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn row_scope(test: &str, ident: &str) -> &'static str {
    let suffix = ident
        .rsplit('.')
        .next()
        .unwrap_or(ident)
        .replace('_', "")
        .to_lowercase();
    if !suffix.is_empty() && test.replace('_', "").to_lowercase().contains(&suffix) {
        "row"
    } else {
        "family"
    }
}

fn slot(scope: &'static str, tests: Vec<String>) -> Slot {
    Slot { scope, tests }
}

fn row(test: &str) -> Slot {
    slot("row", vec![test.to_owned()])
}

fn tests_of(tests: &[&str]) -> Vec<String> {
    tests.iter().map(|test| (*test).to_owned()).collect()
}

fn string(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn load(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot parse {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fixture_does_not_override_a_row_contract() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let registry = load(&root.join("docs/registry/indicators.json")).expect("registry");
        let events = registry
            .get("events")
            .and_then(Value::as_array)
            .expect("events");
        let fixtures = fixture_event_tests(&root, events).expect("fixtures");
        let event = events
            .iter()
            .find(|event| event.get("id").and_then(Value::as_str) == Some("signal.gap_fade"))
            .expect("signal.gap_fade");
        let entry = event_entry(event, &BTreeMap::new(), &fixtures);
        let formula = entry.evidence.get("formula");
        assert!(
            formula
                .tests
                .iter()
                .any(|test| test
                    == "events::extended::row_signal_tests::signal_gap_fade_row_contract"),
            "{formula:?}"
        );
        assert!(
            !formula
                .tests
                .iter()
                .any(|test| test.starts_with("per_row_extended_session_events::signal_gap_fade")),
            "{formula:?}"
        );
    }
}
