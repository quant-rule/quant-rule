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

struct ClaimRow {
    claim_id: String,
    subject: String,
    kind: String,
    claim_type: String,
    eligible: bool,
    trust_grade: Option<String>,
    acceptance_status: String,
    predictive_status: String,
    source_column: Option<String>,
    units: Option<String>,
    timeframes: Vec<String>,
    horizon_bars: Option<i64>,
    model_version: String,
    source_version: String,
    definition_sha256: String,
    owner_model: &'static str,
}

fn owner_model_for_taxonomy(taxonomy: &str) -> Option<&'static str> {
    match taxonomy {
        "trend" => Some("trend"),
        "momentum" => Some("momentum"),
        "volatility" => Some("volatility"),
        "risk" => Some("risk"),
        "volume" => Some("volume"),
        "participation" => Some("participation"),
        "flow" => Some("flow"),
        "liquidity" => Some("liquidity"),
        "price_action" => Some("price-action"),
        "structure" => Some("structure"),
        "progression" => Some("progression"),
        "path" => Some("path"),
        "cross_asset" => Some("cross-asset"),
        "session" => Some("session"),
        "calendar" => Some("calendar"),
        _ => None,
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let registry = manifest.join("../../docs/registry/indicators.json");
    let validation = manifest.join("../../docs/registry/validation.json");
    let relationships = manifest.join("../../docs/registry/claim-relationships.json");
    println!("cargo:rerun-if-changed={}", registry.display());
    println!("cargo:rerun-if-changed={}", validation.display());
    println!("cargo:rerun-if-changed={}", relationships.display());
    println!("cargo:rerun-if-changed=build.rs");

    let text = fs::read_to_string(&registry).unwrap_or_else(|error| {
        panic!(
            "cannot read the strategy registry {}: {error}",
            registry.display()
        )
    });
    let value: serde_json::Value =
        serde_json::from_str(&text).expect("the strategy registry is valid JSON");
    let relationship_text = fs::read_to_string(&relationships).unwrap_or_else(|error| {
        panic!(
            "cannot read the claim relationships {}: {error}",
            relationships.display()
        )
    });
    let relationship_value: serde_json::Value =
        serde_json::from_str(&relationship_text).expect("the claim relationships are valid JSON");
    let relationship_entries = relationship_value
        .get("entries")
        .and_then(serde_json::Value::as_array)
        .expect("the claim relationships have entries");
    let events = value
        .get("events")
        .and_then(serde_json::Value::as_array)
        .expect("the strategy registry has an events array");

    let indicators = value
        .get("indicators")
        .and_then(serde_json::Value::as_array)
        .expect("the strategy registry has an indicators array");
    let mut indicator_owners: BTreeMap<String, &'static str> = BTreeMap::new();
    for indicator in indicators {
        let id = indicator
            .get("id")
            .and_then(serde_json::Value::as_str)
            .expect("an indicator has an id")
            .to_owned();
        let taxonomy = indicator
            .get("taxonomy")
            .and_then(serde_json::Value::as_str)
            .expect("an indicator has a taxonomy");
        if let Some(owner) = owner_model_for_taxonomy(taxonomy) {
            indicator_owners.insert(id, owner);
        }
    }
    let mut event_owners: BTreeMap<String, &'static str> = BTreeMap::new();
    for event in events {
        let id = event
            .get("id")
            .and_then(serde_json::Value::as_str)
            .expect("an event has an id")
            .to_owned();
        let indicator = event
            .get("indicator")
            .and_then(serde_json::Value::as_str)
            .expect("an event has an indicator");
        if let Some(owner) = indicator_owners.get(indicator) {
            event_owners.insert(id, owner);
        }
    }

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

    let validation_text = fs::read_to_string(&validation).unwrap_or_else(|error| {
        panic!(
            "cannot read the validation registry {}: {error}",
            validation.display()
        )
    });
    let validation_value: serde_json::Value =
        serde_json::from_str(&validation_text).expect("the validation registry is valid JSON");
    assert_eq!(
        validation_value
            .get("schema")
            .and_then(serde_json::Value::as_str),
        Some("quantrule.validation/v3"),
        "the validation registry must use quantrule.validation/v3"
    );
    let claims = validation_value
        .get("claims")
        .and_then(serde_json::Value::as_array)
        .expect("the validation registry has a claims array");
    let mut claim_rows: Vec<ClaimRow> = Vec::new();
    let mut measurement_columns: BTreeSet<String> = BTreeSet::new();
    for claim in claims {
        let definition = claim
            .get("definition")
            .and_then(serde_json::Value::as_object)
            .expect("a claim has a definition object");
        let history = claim
            .get("history")
            .and_then(serde_json::Value::as_array)
            .expect("a claim has a history array");
        let latest = history.last().expect("a claim history is not empty");
        let claim_id = claim
            .get("claim_id")
            .and_then(serde_json::Value::as_str)
            .expect("a claim has a claim_id")
            .to_owned();
        let subject = claim
            .get("subject")
            .and_then(serde_json::Value::as_str)
            .expect("a claim has a subject")
            .to_owned();
        let kind = claim
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .expect("a claim has a kind")
            .to_owned();
        let claim_type = definition
            .get("claim_type")
            .and_then(serde_json::Value::as_str)
            .expect("a claim definition has a claim_type")
            .to_owned();
        let predictive = latest
            .get("predictive_status")
            .and_then(serde_json::Value::as_str)
            .expect("a claim event has a predictive_status")
            .to_owned();
        let acceptance = latest
            .get("acceptance_status")
            .and_then(serde_json::Value::as_str)
            .expect("a claim event has an acceptance_status")
            .to_owned();
        let grade = latest
            .get("trust_grade")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let eligible = matches!(grade.as_deref(), Some("A" | "B"))
            && acceptance == "accepted"
            && predictive == "pass"
            && !matches!(claim_type.as_str(), "legacy" | "diagnostic");
        let source_column = definition
            .get("source_column")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        if let Some(column) = &source_column {
            measurement_columns.insert(column.clone());
        }
        let units = definition
            .get("units")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let timeframes = definition
            .get("timeframes")
            .and_then(serde_json::Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let horizon = definition
            .get("horizon_bars")
            .and_then(serde_json::Value::as_i64);
        let model_version = definition
            .get("model_version")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned();
        let source_version = definition
            .get("source_version")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned();
        let definition_sha256 = claim
            .get("definition_sha256")
            .and_then(serde_json::Value::as_str)
            .expect("a claim has a definition_sha256")
            .to_owned();
        let owner_model = match kind.as_str() {
            "indicator" => indicator_owners.get(&subject).copied(),
            "event" => event_owners.get(&subject).copied(),
            _ => None,
        }
        .unwrap_or("");
        claim_rows.push(ClaimRow {
            claim_id,
            subject,
            kind,
            claim_type,
            eligible,
            trust_grade: grade,
            acceptance_status: acceptance,
            predictive_status: predictive,
            source_column,
            units,
            timeframes,
            horizon_bars: horizon,
            model_version,
            source_version,
            definition_sha256,
            owner_model,
        });
    }
    claim_rows.sort_by(|left, right| left.claim_id.cmp(&right.claim_id));
    for pair in claim_rows.windows(2) {
        assert_ne!(
            pair[0].claim_id, pair[1].claim_id,
            "the validation registry reuses a claim_id"
        );
    }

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
    generated.push_str("pub(crate) const ID_BY_CODE: &[(u16, &str)] = &[\n");
    let mut by_id: BTreeMap<u16, &str> = BTreeMap::new();
    for (id, code) in &ids {
        by_id.insert(*code, id.as_str());
    }
    for (code, id) in by_id {
        generated.push_str(&format!("    ({code}, {id:?}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(crate) const MEASUREMENT_COLUMNS: &[&str] = &[\n");
    for column in &measurement_columns {
        generated.push_str(&format!("    {column:?},\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(crate) const CLAIMS: &[ClaimMeta] = &[\n");
    for row in claim_rows {
        let timeframes = row
            .timeframes
            .iter()
            .map(|value| format!("{value:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        let grade = match row.trust_grade {
            Some(value) => format!("Some({value:?})"),
            None => "None".to_owned(),
        };
        let source_column = match row.source_column {
            Some(value) => format!("Some({value:?})"),
            None => "None".to_owned(),
        };
        let units = match row.units {
            Some(value) => format!("Some({value:?})"),
            None => "None".to_owned(),
        };
        let horizon = match row.horizon_bars {
            Some(value) => format!("Some({value})"),
            None => "None".to_owned(),
        };
        generated.push_str(&format!(
            "    ClaimMeta {{ claim_id: {:?}, subject: {:?}, kind: {:?}, claim_type: {:?}, eligible: {}, trust_grade: {grade}, acceptance_status: {:?}, predictive_status: {:?}, source_column: {source_column}, units: {units}, timeframes: &[{timeframes}], horizon_bars: {horizon}, model_version: {:?}, source_version: {:?}, definition_sha256: {:?}, owner_model: {:?} }},\n",
            row.claim_id,
            row.subject,
            row.kind,
            row.claim_type,
            row.eligible,
            row.acceptance_status,
            row.predictive_status,
            row.model_version,
            row.source_version,
            row.definition_sha256,
            row.owner_model
        ));
    }
    generated.push_str("];\n");
    generated.push_str("pub(crate) const RELATIONSHIPS: &[ClaimRelationship] = &[\n");
    let mut sorted_relationships: Vec<&serde_json::Value> = relationship_entries.iter().collect();
    sorted_relationships.sort_by_key(|entry| {
        entry
            .get("claim_id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned()
    });
    for entry in sorted_relationships {
        let string = |key: &str| {
            entry
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        let list = |key: &str| {
            entry
                .get(key)
                .and_then(serde_json::Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(|value| format!("{value:?}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default()
        };
        generated.push_str(&format!(
            "    ClaimRelationship {{ claim_id: {:?}, subject: {:?}, model_owner: {:?}, primitive_family: {:?}, dependency_classification: {:?}, composition_policy: {:?}, related_claims: &[{}], computation_dependencies: &[{}], semantic_overlap: &[{}], evidence_dependence: &[{}], source_indicators: &[{}] }},\n",
            string("claim_id"),
            string("subject"),
            string("model_owner"),
            string("primitive_family"),
            string("dependency_classification"),
            string("composition_policy"),
            list("related_claims"),
            list("computation_dependencies"),
            list("semantic_overlap"),
            list("evidence_dependence"),
            list("source_indicators"),
        ));
    }
    generated.push_str("];\n");

    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("strategy_registry.rs");
    fs::write(&out, generated).unwrap_or_else(|error| {
        panic!("cannot write {}: {error}", out.display());
    });
}
