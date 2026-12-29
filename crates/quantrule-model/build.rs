//! Generate the deterministic model-portfolio catalog from the source registry.
//!
//! The indicator/event registry is the single authority for active indicators
//! and events. This build step maps each active registry entry to its candidate
//! domain model by taxonomy and writes sorted tables into `OUT_DIR`; the runtime
//! model crates never read a JSON registry file.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

const MODELS: [(&str, &str); 16] = [
    ("trend", "trend"),
    ("momentum", "momentum"),
    ("volatility", "volatility"),
    ("risk", "risk"),
    ("volume", "volume"),
    ("participation", "participation"),
    ("flow", "flow"),
    ("liquidity", "liquidity"),
    ("price-action", "price_action"),
    ("structure", "structure"),
    ("progression", "progression"),
    ("path", "path"),
    ("cross-asset", "cross_asset"),
    ("session", "session"),
    ("calendar", "calendar"),
    ("liquidation-pressure", "liquidation_pressure"),
];

fn owner_for_taxonomy(taxonomy: &str) -> Option<&'static str> {
    MODELS
        .iter()
        .find_map(|(line, area)| (*area == taxonomy).then_some(*line))
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let registry = manifest.join("../../docs/registry/indicators.json");
    println!("cargo:rerun-if-changed={}", registry.display());
    println!("cargo:rerun-if-changed=build.rs");

    let text = fs::read_to_string(&registry).unwrap_or_else(|error| {
        panic!(
            "cannot read the indicator registry {}: {error}",
            registry.display()
        )
    });
    let value: Value = serde_json::from_str(&text).expect("the indicator registry is valid JSON");
    let indicators = value
        .get("indicators")
        .and_then(Value::as_array)
        .expect("the registry has an indicators array");
    let events = value
        .get("events")
        .and_then(Value::as_array)
        .expect("the registry has an events array");

    let mut active_indicators: BTreeMap<String, String> = BTreeMap::new();
    let mut indicator_owners: BTreeMap<String, &'static str> = BTreeMap::new();
    let mut raw_inputs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut indicator_definitions: BTreeMap<String, String> = BTreeMap::new();
    for indicator in indicators {
        if indicator.get("status").and_then(Value::as_str) != Some("active") {
            continue;
        }
        let id = indicator
            .get("id")
            .and_then(Value::as_str)
            .expect("an indicator has an id")
            .to_owned();
        let taxonomy = indicator
            .get("taxonomy")
            .and_then(Value::as_str)
            .expect("an indicator has a taxonomy");
        let owner = owner_for_taxonomy(taxonomy)
            .unwrap_or_else(|| panic!("active indicator {id} has unmapped taxonomy {taxonomy}"));
        active_indicators.insert(id.clone(), taxonomy.to_owned());
        indicator_owners.insert(id.clone(), owner);
        indicator_definitions.insert(
            id.clone(),
            serde_json::to_string(indicator).expect("indicator serializes"),
        );
        let inputs = indicator
            .get("inputs")
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        raw_inputs.insert(id, inputs);
    }

    let mut event_owners: BTreeMap<u16, &'static str> = BTreeMap::new();
    let mut event_types: BTreeMap<u16, u8> = BTreeMap::new();
    let mut event_inputs: BTreeSet<(u16, String)> = BTreeSet::new();
    let mut owned_event_definitions: BTreeMap<&'static str, Vec<(u16, String)>> = BTreeMap::new();
    for event in events {
        if event.get("status").and_then(Value::as_str) != Some("active") {
            continue;
        }
        let code = event
            .get("code")
            .and_then(Value::as_u64)
            .and_then(|value| u16::try_from(value).ok())
            .expect("an active event has a u16 code");
        let indicator = event
            .get("indicator")
            .and_then(Value::as_str)
            .expect("an active event has an owning indicator");
        let owner = *indicator_owners
            .get(indicator)
            .unwrap_or_else(|| panic!("active event {code} names unowned indicator {indicator}"));
        let event_type = event
            .get("event_type")
            .and_then(Value::as_u64)
            .and_then(|value| u8::try_from(value).ok())
            .expect("an active event has a u8 event_type");
        assert!(
            event_owners.insert(code, owner).is_none(),
            "the registry reuses active event code {code}"
        );
        event_types.insert(code, event_type);
        if let Some(inputs) = event.get("inputs").and_then(Value::as_array) {
            for input in inputs.iter().filter_map(Value::as_str) {
                if active_indicators.contains_key(input) {
                    event_inputs.insert((code, input.to_owned()));
                }
            }
        }
        owned_event_definitions.entry(owner).or_default().push((
            code,
            serde_json::to_string(event).expect("event serializes"),
        ));
    }

    // Event 81 (`level.wick_test`) reads the last confirmed pivot high/low
    // from the structure series. Its detector dependency is declared here
    // until the registry event definition carries explicit inputs, so a scoped
    // model that owns event 81 computes the pivot and structure inputs.
    const EXPLICIT_EVENT_INPUTS: &[(u16, &str)] = &[(81, "pivots"), (81, "swing_structure")];
    for (code, input) in EXPLICIT_EVENT_INPUTS {
        if event_owners.contains_key(code) && active_indicators.contains_key(*input) {
            event_inputs.insert((*code, (*input).to_owned()));
        }
    }

    let mut indicator_inputs: BTreeSet<(String, String)> = BTreeSet::new();
    for (id, inputs) in &raw_inputs {
        for input in inputs {
            if active_indicators.contains_key(input) {
                indicator_inputs.insert((input.clone(), id.clone()));
            }
        }
    }

    let mut generated = String::from(
        "// @generated by build.rs from docs/registry/indicators.json\n\
         pub(super) const CANDIDATE_MODELS: &[(&str, &str)] = &[\n",
    );
    for (line, area) in MODELS {
        generated.push_str(&format!("    ({line:?}, {area:?}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(super) const INDICATOR_OWNERS: &[(&str, &str)] = &[\n");
    for (id, owner) in &indicator_owners {
        generated.push_str(&format!("    ({id:?}, {owner:?}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(super) const EVENT_OWNERS: &[(u16, &str)] = &[\n");
    for (code, owner) in &event_owners {
        generated.push_str(&format!("    ({code}, {owner:?}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(super) const EVENT_TYPES: &[(u16, u8)] = &[\n");
    for (code, event_type) in &event_types {
        generated.push_str(&format!("    ({code}, {event_type}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(super) const INDICATOR_INPUTS: &[(&str, &str)] = &[\n");
    for (input, dependent) in &indicator_inputs {
        generated.push_str(&format!("    ({input:?}, {dependent:?}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(super) const EVENT_INPUTS: &[(u16, &str)] = &[\n");
    for (code, input) in &event_inputs {
        generated.push_str(&format!("    ({code}, {input:?}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(super) const MODEL_DEPENDENCY_FINGERPRINTS: &[(&str, &str)] = &[\n");
    for (line, _) in MODELS {
        let mut owned_event_codes: Vec<u16> = owned_event_definitions
            .get(line)
            .map(|events| {
                events
                    .iter()
                    .map(|(code, _)| *code)
                    .filter(|code| !matches!(*code, 50..=52))
                    .collect()
            })
            .unwrap_or_default();
        owned_event_codes.sort_unstable();
        let mut bound: Vec<String> = indicator_owners
            .iter()
            .filter_map(|(id, owner)| {
                (*owner == line && id.as_str() != "absorption").then_some(id.clone())
            })
            .collect();
        for code in &owned_event_codes {
            bound.extend(
                event_inputs
                    .iter()
                    .filter(|(event_code, _)| event_code == code)
                    .map(|(_, input)| input.clone()),
            );
        }
        let mut closure = BTreeSet::new();
        let mut pending = bound;
        while let Some(current) = pending.pop() {
            if current == "absorption" || !closure.insert(current.clone()) {
                continue;
            }
            if let Some(inputs) = raw_inputs.get(&current) {
                for input in inputs {
                    if input != "absorption"
                        && active_indicators.contains_key(input)
                        && !closure.contains(input)
                    {
                        pending.push(input.clone());
                    }
                }
            }
        }
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut feed = |text: &str| {
            for byte in text.as_bytes() {
                hash ^= u64::from(*byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for id in &closure {
            feed("indicator:");
            feed(id);
            feed(":");
            feed(indicator_definitions.get(id).map_or("", String::as_str));
            feed("\n");
        }
        if let Some(event_list) = owned_event_definitions.get(line) {
            let mut sorted = event_list.clone();
            sorted.sort_by_key(|(code, _)| *code);
            for (code, raw) in sorted {
                feed("event:");
                feed(&code.to_string());
                feed(":");
                feed(&raw);
                feed("\n");
            }
        }
        generated.push_str(&format!("    ({line:?}, \"{hash:016x}\"),\n"));
    }
    generated.push_str("];\n");

    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("model_portfolio.rs");
    fs::write(&out, generated)
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", out.display()));
}
