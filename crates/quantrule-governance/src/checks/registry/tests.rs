use super::*;

#[test]
fn a_missing_registry_is_reported() {
    let root = std::env::temp_dir().join(format!("qr-registry-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("tree");
    let diagnostics = check(&root);
    assert_eq!(diagnostics.len(), 1);
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_stale_table_is_reported() {
    let root = std::env::temp_dir().join(format!("qr-registry-stale-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/registry")).expect("tree");
    fs::create_dir_all(root.join("crates/quantrule-model/src/events")).expect("tree");
    fs::write(
        root.join("docs/registry/indicators.json"),
        r#"{"schema":"quantrule.registry/v1","version":"1","indicators":[],"events":[],"parameters":[],"codes":{"event_types":{},"level_subtypes":{},"divergence_subtypes":{},"signal_subtypes":{},"sources":{},"roles":{},"scales":{},"target_bases":{},"lifecycles":{},"stages":{},"unavailable_reasons":{},"elpm_unavailable_reasons":{},"elpm_distribution_coverage":{},"elpm_sides":{},"ema_stack_states":{},"rsi_zones":{},"atr_buckets":{},"fib_leg_states":{},"macd_states":{},"macd_histogram_states":{},"adx_regimes":{},"adx_slopes":{},"di_states":{},"rvol_regimes":{},"vol_regimes":{},"structure_states":{},"leg_directions":{}}}"#,
    )
    .expect("fixture");
    fs::write(
        root.join("docs/registry/schema.json"),
        r#"{"required":["schema","version","indicators","events","parameters","codes"],"properties":{"schema":{},"version":{},"indicators":{},"events":{},"parameters":{},"codes":{}},"additionalProperties":false,"$defs":{"indicator":{"required":["id","code","name","taxonomy","role","claim","formula","inputs","parameters","outputs","availability","events","tests","status"]},"event":{"required":["id","code","event_type","subtype","source","indicator","role","claim","formula","parameters","tests","status"]},"parameter":{"required":["id","path","type","default","unit","configurable","affects","status"]}}}"#,
    )
    .expect("fixture");
    fs::write(
        root.join("crates/quantrule-model/src/events/codes.rs"),
        "pub const COUNT: usize = 0;\n",
    )
    .expect("fixture");
    fs::write(
        root.join("crates/quantrule-model/src/events/source_codes.rs"),
        "pub const EXAMPLE_SOURCE_CODE: u16 = 1;\n",
    )
    .expect("fixture");
    fs::write(
        root.join("crates/quantrule-model/src/lib.rs"),
        "pub const REGISTRY_VERSION: &str = \"1\";\n",
    )
    .expect("fixture");
    fs::write(root.join("docs/registry/indicators.md"), "stale\n").expect("fixture");
    let diagnostics = check(&root);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("stale"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

fn write_registry_fixture(root: &Path, indicators: Value, events: Value) {
    let _ = fs::remove_dir_all(root);
    fs::create_dir_all(root.join("docs/registry")).expect("tree");
    fs::create_dir_all(root.join("crates/quantrule-model/src/events")).expect("tree");
    let codes = serde_json::json!({
        "event_types": {"1": "x"},
        "level_subtypes": {"1": "x"},
        "divergence_subtypes": {"1": "x"},
        "signal_subtypes": {"1": "x"},
        "sources": {"1": "x"},
        "roles": {"1": "x"},
        "scales": {"1": "x"},
        "target_bases": {"1": "x"},
        "lifecycles": {"1": "x"},
        "stages": {"1": "x"},
        "unavailable_reasons": {"1": "x"},
        "elpm_unavailable_reasons": {"1": "x"},
        "elpm_distribution_coverage": {"1": "x"},
        "elpm_sides": {"1": "x"},
        "ema_stack_states": {"1": "x"},
        "rsi_zones": {"1": "x"},
        "atr_buckets": {"1": "x"},
        "fib_leg_states": {"1": "x"},
        "macd_states": {"1": "x"},
        "macd_histogram_states": {"1": "x"},
        "adx_regimes": {"1": "x"},
        "adx_slopes": {"1": "x"},
        "di_states": {"1": "x"},
        "rvol_regimes": {"1": "x"},
        "vol_regimes": {"1": "x"},
        "structure_states": {"1": "x"},
        "leg_directions": {"1": "x"}
    });
    let registry = serde_json::json!({
        "schema": "quantrule.registry/v1",
        "version": "1",
        "indicators": indicators,
        "events": events,
        "parameters": [],
        "codes": codes
    });
    fs::write(
        root.join("docs/registry/indicators.json"),
        serde_json::to_string(&registry).expect("fixture JSON"),
    )
    .expect("fixture");
    fs::write(
        root.join("docs/registry/schema.json"),
        r#"{"required":["schema","version","indicators","events","parameters","codes"],"properties":{"schema":{},"version":{},"indicators":{},"events":{},"parameters":{},"codes":{}},"additionalProperties":false,"$defs":{"indicator":{"required":["id","code","name","taxonomy","role","claim","formula","inputs","parameters","outputs","availability","events","tests","status"]},"event":{"required":["id","code","event_type","subtype","source","indicator","role","claim","formula","parameters","tests","status"]},"parameter":{"required":["id","path","type","default","unit","configurable","affects","status"]}}}"#,
    )
    .expect("fixture");
    fs::write(
        root.join("crates/quantrule-model/src/events/codes.rs"),
        "pub const SIGNAL_X: u16 = 1;\npub const COUNT: usize = 1;\n",
    )
    .expect("fixture");
    fs::write(
        root.join("crates/quantrule-model/src/events/source_codes.rs"),
        "pub const X_SOURCE_CODE: u16 = 1;\n",
    )
    .expect("fixture");
    fs::write(
        root.join("crates/quantrule-model/src/lib.rs"),
        "pub const REGISTRY_VERSION: &str = \"1\";\n",
    )
    .expect("fixture");
    fs::write(
        root.join("docs/registry/indicators.md"),
        crate::checks::registry::markdown::render_markdown(&registry),
    )
    .expect("fixture");
}

fn indicator(id: &str, code: i64, role: &str, claim: &str, events: Value) -> Value {
    serde_json::json!({
        "id": id,
        "code": code,
        "name": id,
        "taxonomy": "trend",
        "role": role,
        "claim": claim,
        "formula": "formula",
        "inputs": ["close"],
        "parameters": [],
        "outputs": ["x"],
        "availability": "bar 0",
        "events": events,
        "tests": ["event"],
        "status": "active",
        "implementation_revision": "1"
    })
}

fn event(indicator: &str, inputs: Option<Value>) -> Value {
    let mut value = serde_json::json!({
        "id": "signal.x",
        "code": 1,
        "event_type": 3,
        "subtype": 1,
        "source": 1,
        "indicator": indicator,
        "role": "context",
        "claim": "descriptive",
        "formula": "x",
        "parameters": [],
        "tests": ["event"],
        "status": "active",
        "implementation_revision": "1"
    });
    if let Some(inputs) = inputs {
        value["inputs"] = inputs;
    }
    value
}

#[test]
fn registry_rejects_diagnostic_claims_cross_owner_refs_and_bad_event_inputs() {
    let root = std::env::temp_dir().join(format!("qr-registry-ownership-{}", std::process::id()));
    let indicators = serde_json::json!([
        indicator(
            "a",
            1,
            "diagnostic",
            "none",
            serde_json::json!(["signal.x"])
        ),
        indicator(
            "b",
            2,
            "context",
            "descriptive",
            serde_json::json!(["signal.x"])
        )
    ]);
    let events = serde_json::json!([event("b", Some(serde_json::json!(["missing"])))]);
    write_registry_fixture(&root, indicators, events);
    let diagnostics = check(&root);
    let messages: Vec<&str> = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("descriptive measurement claim")),
        "{messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("owned by b")),
        "{messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("unknown active indicator missing")),
        "{messages:?}"
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn registry_accepts_descriptive_diagnostic_claims_and_owned_event_refs() {
    let root = std::env::temp_dir().join(format!("qr-registry-owned-{}", std::process::id()));
    let indicators = serde_json::json!([
        indicator(
            "a",
            1,
            "diagnostic",
            "describes a measurement",
            serde_json::json!([])
        ),
        indicator(
            "b",
            2,
            "context",
            "descriptive",
            serde_json::json!(["signal.x"])
        )
    ]);
    let events = serde_json::json!([event("b", Some(serde_json::json!(["b"])))]);
    write_registry_fixture(&root, indicators, events);
    let diagnostics = check(&root);
    let messages: Vec<&str> = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert!(
        !messages.iter().any(|message| {
            message.contains("descriptive measurement claim")
                || message.contains("owned by")
                || message.contains("unknown active indicator")
        }),
        "{messages:?}"
    );
    fs::remove_dir_all(&root).expect("cleanup");
}
