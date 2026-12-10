//! Generate the strategy registry tables from the repository registry.
//!
//! The strategy engines need one source of truth for the registered event
//! identities and roles. The registry JSON is the human-owned artifact; this
//! build step turns it into static tables so the engine does not read a file at
//! runtime and cannot silently accept an unregistered identity.
//!
//! The registry has two dimensions: the stable event code and the
//! `(type, subtype, source)` key a strategy may use. A level event can be
//! emitted for several sources, so the source key table expands the registry's
//! `sources` array. The code table keeps the unique identity, including codes
//! that share a type/subtype/source triple.
//!
//! The workspace is the product, so the build reads the checked-in registry.
//! A missing or malformed registry fails the build rather than producing an
//! empty table.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::PathBuf;

fn merge_role(left: &'static str, right: &'static str) -> &'static str {
    if left == "Diagnostic" || right == "Diagnostic" {
        "Diagnostic"
    } else if left == "Signal" || right == "Signal" {
        "Signal"
    } else {
        "Context"
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let registry = manifest.join("../../docs/registry/indicators.json");
    println!("cargo:rerun-if-changed={}", registry.display());
    println!("cargo:rerun-if-changed=build.rs");

    let text = fs::read_to_string(&registry).unwrap_or_else(|error| {
        panic!(
            "cannot read the strategy registry {}: {error}",
            registry.display()
        )
    });
    let value: serde_json::Value =
        serde_json::from_str(&text).expect("the strategy registry is valid JSON");
    let events = value
        .get("events")
        .and_then(serde_json::Value::as_array)
        .expect("the strategy registry has an events array");

    // One row per stable code, sorted by code for the runtime lookup.
    let mut by_code: BTreeMap<u16, (u8, u8, u16, &'static str)> = BTreeMap::new();
    // One key per (type, subtype, source, code), sorted for the key lookup.
    let mut keys: BTreeSet<(u8, u8, u16, u16)> = BTreeSet::new();
    // One merged role per source key, used by the build-time assertion and
    // the existing triple lookup.
    let mut source_roles: BTreeMap<(u8, u8, u16), &'static str> = BTreeMap::new();
    let mut ids: BTreeMap<String, u16> = BTreeMap::new();
    let mut active_events = 0_usize;

    for event in events {
        if event.get("status").and_then(serde_json::Value::as_str) != Some("active") {
            continue;
        }
        let code = event
            .get("code")
            .and_then(serde_json::Value::as_u64)
            .expect("an event has a code");
        let event_type = event
            .get("event_type")
            .and_then(serde_json::Value::as_u64)
            .expect("an event has an event_type");
        let subtype = event
            .get("subtype")
            .and_then(serde_json::Value::as_u64)
            .expect("an event has a subtype");
        let source = event
            .get("source")
            .and_then(serde_json::Value::as_u64)
            .expect("an event has a source");
        let sources: Vec<u64> = match event.get("sources") {
            Some(serde_json::Value::Array(values)) => values
                .iter()
                .map(|value| {
                    value
                        .as_u64()
                        .expect("an event source alias is an unsigned integer")
                })
                .collect(),
            Some(_) => panic!("an event sources field is an array"),
            None => vec![source],
        };
        let role = match event
            .get("role")
            .and_then(serde_json::Value::as_str)
            .expect("an event has a role")
        {
            "signal" => "Signal",
            "context" => "Context",
            "diagnostic" => "Diagnostic",
            other => panic!("unknown event role {other:?}"),
        };
        let code = u16::try_from(code).expect("the event code fits u16");
        let id = event
            .get("id")
            .and_then(serde_json::Value::as_str)
            .expect("an event has an id")
            .to_owned();
        ids.insert(id, code);
        let event_type = u8::try_from(event_type).expect("the event type fits u8");
        let subtype = u8::try_from(subtype).expect("the subtype fits u8");
        let source = u16::try_from(source).expect("the source fits u16");
        active_events += 1;
        if sources.is_empty() {
            panic!("active event {code} has no source");
        }
        for alias in sources {
            let alias = u16::try_from(alias).expect("the source alias fits u16");
            keys.insert((event_type, subtype, alias, code));
            source_roles
                .entry((event_type, subtype, alias))
                .and_modify(|existing| *existing = merge_role(existing, role))
                .or_insert(role);
        }
        assert!(
            keys.contains(&(event_type, subtype, source, code)),
            "active event {code} does not list its primary source {source} as an alias"
        );
        if by_code
            .insert(code, (event_type, subtype, source, role))
            .is_some()
        {
            panic!("the registry reuses event code {code}");
        }
    }

    assert_eq!(
        by_code.len(),
        active_events,
        "every active registry event must contribute exactly one code"
    );
    assert_eq!(
        source_roles.get(&(3, 8, 5)),
        Some(&"Signal"),
        "the registry must contain the compression-range event as a signal"
    );

    let mut generated = String::from(
        "// @generated by build.rs from docs/registry/indicators.json\n\
         pub(crate) const EVENTS: &[(u16, u8, u8, u16, EventRole)] = &[\n",
    );
    for (code, (event_type, subtype, source, role)) in by_code {
        generated.push_str(&format!(
            "    ({code}, {event_type}, {subtype}, {source}, EventRole::{role}),\n"
        ));
    }
    generated.push_str("];\n");
    generated.push_str("pub(crate) const IDS: &[(&str, u16)] = &[\n");
    for (id, code) in &ids {
        generated.push_str(&format!("    ({id:?}, {code}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(crate) const KEYS: &[(u8, u8, u16, u16)] = &[\n");
    for (event_type, subtype, source, code) in keys {
        generated.push_str(&format!(
            "    ({event_type}, {subtype}, {source}, {code}),\n"
        ));
    }
    generated.push_str("];\n");

    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("strategy_registry.rs");
    fs::write(&out, generated).unwrap_or_else(|error| {
        panic!("cannot write {}: {error}", out.display());
    });
}
