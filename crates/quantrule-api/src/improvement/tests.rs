use super::*;

fn manifest() -> Value {
    serde_json::json!({
        "schema": IMPROVEMENT_RUN_SCHEMA,
        "improvement_id": "MODEL-2026-11-17-01",
        "tier": "model",
        "hypothesis": "a retest holds",
        "created_utc": "2026-11-17T00:00:00Z",
        "changed": "model",
        "frozen": ["strategy", "portfolio"],
        "partition": "model_dev",
        "data_version": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "config_id": "cfg_1",
        "criteria_id": null,
        "green_criteria": {"return": 0.1},
        "holdout_access": "none",
        "baseline": null,
        "code_commit": "abc123",
        "seed": 0,
        "command": "run submit",
        "analytics": true
    })
}

#[test]
fn a_v3_manifest_round_trips() {
    let manifest = ImprovementManifest::parse(&manifest()).expect("parse");
    let text = serde_json::to_string(&manifest).expect("encode");
    assert_eq!(
        serde_json::from_str::<ImprovementManifest>(&text).expect("decode"),
        manifest
    );
}

#[test]
fn a_v2_schema_is_refused() {
    let mut value = manifest();
    value["schema"] = serde_json::json!(IMPROVEMENT_RUN_SCHEMA_V2);
    assert!(ImprovementManifest::parse(&value).is_err());
    let historical = serde_json::json!({
        "schema": IMPROVEMENT_RUN_SCHEMA_V2,
        "improvement_id": "MODEL-2026-11-17-01",
        "run_config": "configs/dev.toml"
    });
    let error = ImprovementManifest::parse(&historical).expect_err("v2 is historical");
    assert!(error.to_string().contains("historical"), "{error}");
}

#[test]
fn each_manifest_rule_is_enforced() {
    for mutate in [
        |value: &mut Value| value["improvement_id"] = serde_json::json!("MODEL-2026-11-17"),
        |value: &mut Value| value["improvement_id"] = serde_json::json!("MODEL-2026-02-30-01"),
        |value: &mut Value| value["improvement_id"] = serde_json::json!("MODEL-2026-11-17-00"),
        |value: &mut Value| value["changed"] = serde_json::json!("strategy"),
        |value: &mut Value| value["frozen"] = serde_json::json!(["strategy", "strategy"]),
        |value: &mut Value| value["frozen"] = serde_json::json!(["strategy", "model"]),
        |value: &mut Value| value["frozen"] = serde_json::json!(["strategy"]),
        |value: &mut Value| value["partition"] = serde_json::json!("portfolio_holdout"),
        |value: &mut Value| value["partition"] = serde_json::json!("strategy_dev"),
        |value: &mut Value| value["holdout_access"] = serde_json::json!("final"),
        |value: &mut Value| value["created_utc"] = serde_json::json!("2026-11-17T00:00:00+01:00"),
        |value: &mut Value| value["created_utc"] = serde_json::json!("2026-11-18T00:00:00Z"),
        |value: &mut Value| value["green_criteria"] = serde_json::json!({}),
        |value: &mut Value| value["config_id"] = serde_json::json!("../cfg"),
        |value: &mut Value| value["config_id"] = serde_json::json!(".."),
        |value: &mut Value| value["criteria_id"] = serde_json::json!("../criteria"),
        |value: &mut Value| value["command"] = serde_json::json!("backtest run"),
        |value: &mut Value| value["seed"] = serde_json::json!(-1),
        |value: &mut Value| value["hypothesis"] = serde_json::json!(""),
        |value: &mut Value| value["unexpected"] = serde_json::json!(true),
        |value: &mut Value| value["baseline"] = serde_json::json!("../baseline"),
        |value: &mut Value| value["data_version"] = serde_json::json!("/data/set"),
    ] {
        let mut value = manifest();
        mutate(&mut value);
        assert!(ImprovementManifest::parse(&value).is_err(), "{value}");
    }
}

#[test]
fn the_frozen_set_is_exact_for_the_tier() {
    let mut value = manifest();
    value["frozen"] = serde_json::json!(["strategy"]);
    assert!(ImprovementManifest::parse(&value).is_err());
    value["frozen"] = serde_json::json!(["strategy", "portfolio", "strategy"]);
    assert!(ImprovementManifest::parse(&value).is_err());
    value["frozen"] = serde_json::json!(["portfolio", "strategy"]);
    assert!(ImprovementManifest::parse(&value).is_ok());
}

#[test]
fn created_utc_matches_the_improvement_date() {
    let mut value = manifest();
    value["created_utc"] = serde_json::json!("2026-11-18T00:00:00Z");
    let error = ImprovementManifest::parse(&value).expect_err("the date mismatch");
    assert!(error.to_string().contains("match"), "{error}");
}

#[test]
fn created_utc_requires_fixed_width_rfc3339_fields() {
    for created in [
        "2026-11-17T12x34y56Z",
        "2026-11-17T0:00:00Z",
        "2026-11-17T00:0:00Z",
        "2026-11-17T00:00:0Z",
        "2026-1-17T00:00:00Z",
        "2026-11-7T00:00:00Z",
        "2026-11-17T00:00:00.Z",
        "2026-11-17T00:00:00+01:00",
    ] {
        let mut value = manifest();
        value["created_utc"] = serde_json::json!(created);
        assert!(
            ImprovementManifest::parse(&value).is_err(),
            "{created} must be refused"
        );
    }
    assert!(is_rfc3339_utc("2026-11-17T00:00:00Z"));
    assert!(is_rfc3339_utc("2026-11-17T00:00:00.000Z"));
    assert!(is_rfc3339_utc("2026-11-17T00:00:00+00:00"));
}

#[test]
fn a_strategy_manifest_needs_a_criteria_reference() {
    let mut value = manifest();
    value["improvement_id"] = serde_json::json!("STRATEGY-2026-11-17-01");
    value["tier"] = serde_json::json!("strategy");
    value["changed"] = serde_json::json!("strategy");
    value["frozen"] = serde_json::json!(["model", "portfolio"]);
    value["partition"] = serde_json::json!("strategy_dev");
    assert!(ImprovementManifest::parse(&value).is_err());
    value["criteria_id"] = serde_json::json!("criteria_1");
    assert!(ImprovementManifest::parse(&value).is_ok());
}

#[test]
fn the_portfolio_holdout_is_final_only() {
    let mut value = manifest();
    value["improvement_id"] = serde_json::json!("PORTFOLIO-2026-11-17-01");
    value["tier"] = serde_json::json!("portfolio");
    value["changed"] = serde_json::json!("portfolio");
    value["frozen"] = serde_json::json!(["model", "strategy"]);
    value["partition"] = serde_json::json!("portfolio_holdout");
    value["criteria_id"] = serde_json::json!("criteria_1");
    value["holdout_access"] = serde_json::json!("final");
    assert!(ImprovementManifest::parse(&value).is_ok());
    value["holdout_access"] = serde_json::json!("none");
    assert!(ImprovementManifest::parse(&value).is_err());
}

#[test]
fn partitions_match_the_declared_windows() {
    let text = include_str!("../../../../data/partitions.json");
    let value: serde_json::Value = serde_json::from_str(text).expect("the partition file");
    let partitions = value["partitions"].as_object().expect("partitions");
    for (name, config) in partitions {
        let partition = ImprovementPartition::parse(name).expect("a declared partition");
        assert_eq!(
            partition.window().0,
            config["window"]["from"].as_str().expect("from"),
            "{name} from"
        );
        assert_eq!(
            partition.window().1,
            config["window"]["to"].as_str().expect("to"),
            "{name} to"
        );
    }
}

#[test]
fn the_partition_unix_window_is_half_open() {
    let (start, end) = ImprovementPartition::ModelDev.unix_window();
    assert_eq!(start, 1_514_764_800, "2018-01-01 UTC");
    assert_eq!(end, 1_609_459_200, "2021-01-01 UTC, exclusive");
}

#[test]
fn model_confirmation_has_the_approved_distinct_instruments() {
    use std::collections::BTreeSet;
    let instruments = ImprovementPartition::ModelConfirmation.instruments();
    assert_eq!(instruments.len(), 8);
    let set: BTreeSet<_> = instruments.iter().copied().collect();
    assert_eq!(set.len(), instruments.len());
    assert_eq!(
        set,
        BTreeSet::from([
            "EURUSD",
            "XAUUSD",
            "XAGUSD",
            "ESANDP500",
            "AAPLUSUSD",
            "GOOGLUSUSD",
            "NVDAUSUSD",
            "TSLAUSUSD",
        ])
    );
    assert!(instruments.iter().all(|name| !name.starts_with("BTC")));
    assert_eq!(
        ImprovementPartition::ModelConfirmation.window(),
        ("2023-01-01", "2023-12-31")
    );
}

#[test]
fn baseline_record_fields_match_the_client_view() {
    use std::collections::BTreeSet;

    const CONTRACT: &str = include_str!("../../../../contracts/client-surface.json");
    let contract: Value = serde_json::from_str(CONTRACT).expect("the client contract is JSON");
    let view: BTreeSet<String> = contract["views"]["BaselineRecord"]["fields"]
        .as_array()
        .expect("BaselineRecord fields")
        .iter()
        .map(|field| {
            field["name"]
                .as_str()
                .expect("a BaselineRecord field name")
                .to_owned()
        })
        .collect();
    let record = BaselineRecord {
        baseline_id: "MODEL-2026-11-04-04..05".to_owned(),
        tier: ImprovementTier::Model,
        model_version: Some("model:price-core@2026-12-25".to_owned()),
        run_id: Some("run-1".to_owned()),
        improvement_id: None,
        accepted_by: "Human".to_owned(),
        accepted_on: "2026-11-04".to_owned(),
        scope: "1m".to_owned(),
        supersedes: None,
        created_at: "2026-11-04T00:00:00Z".to_owned(),
    };
    let serialized = serde_json::to_value(&record).expect("serialize the baseline");
    let fields: BTreeSet<String> = serialized
        .as_object()
        .expect("an object")
        .keys()
        .cloned()
        .collect();
    assert_eq!(fields, view);
}
