//! Multi-model research governance HTTP routes and immutability rules.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{
    AcceptanceDecision, EVIDENCE_CONTRACT_SCHEMA, EXPERIMENT_LEDGER_SCHEMA, ErrorCode,
    ErrorEnvelope, EvidenceContract, ExperimentLedgerEntry, RESEARCH_PROBE_SCHEMA,
    RESEARCH_PROGRAMME_SCHEMA, ResearchProbeManifest, ResearchProgrammeVersion, ValidatorDecision,
};
use quantrule_research::ResearchProbe;
use research_routes_support::harness;
use serde_json::json;

fn programme_version(version: u32, parent: Option<u32>) -> serde_json::Value {
    serde_json::to_value(ResearchProgrammeVersion {
        schema: RESEARCH_PROGRAMME_SCHEMA.to_owned(),
        programme_id: "PROGRAM-2026-12-17-01".to_owned(),
        version,
        parent_version: parent,
        error_control: "hierarchical FWER Bonferroni".to_owned(),
        family_definition: "15 model families x 10 cells".to_owned(),
        acceptance_rule: "model primary family plus programme correction".to_owned(),
        error_budget: 0.05,
        consumed_budget: 0.0,
        model_families: 15,
        primary_cells: 150,
        frozen_date: "2026-12-17".to_owned(),
        confirmatory_access: false,
    })
    .expect("programme version")
}

fn experiment() -> serde_json::Value {
    serde_json::to_value(ExperimentLedgerEntry {
        schema: EXPERIMENT_LEDGER_SCHEMA.to_owned(),
        experiment_id: "EXP-0001".to_owned(),
        preregistered_at: "2026-12-17T01:00:00Z".to_owned(),
        config_hash: "sha256:aa".to_owned(),
        code_hash: "sha256:bb".to_owned(),
        parent_hypothesis: Some("TR-01".to_owned()),
        partition: "model_dev".to_owned(),
        result_ref: None,
        amendment_of: None,
        payload: json!({"indicator": "supertrend", "threshold": 0.0}),
    })
    .expect("experiment")
}

fn evidence(grade: &str, id: &str) -> serde_json::Value {
    serde_json::to_value(EvidenceContract {
        envelope: quantrule_api::ProvenanceEnvelope {
            record_id: id.to_owned(),
            schema_version: EVIDENCE_CONTRACT_SCHEMA.to_owned(),
            owner: "trend".to_owned(),
            source_version: "docs/registry/indicators.json@2026-12-17.2".to_owned(),
            created_date: "2026-12-17".to_owned(),
        },
        evidence_id: id.to_owned(),
        claim_id: "CLM-0237".to_owned(),
        partition_keys: vec!["model_dev".to_owned()],
        data_keys: vec!["sha256:data".to_owned()],
        sample_count: 300,
        cohort: "BTCUSDT".to_owned(),
        measured_results: json!({"lift": 0.1}),
        uncertainty: json!({"lower": 0.02}),
        controls: json!({"shuffle_p": 0.001}),
        correction_family: "PROGRAM-2026-12-17-01".to_owned(),
        correction_method: "bonferroni".to_owned(),
        corrected_thresholds: json!({"alpha": 0.000333}),
        grade: grade.to_owned(),
        validator_record: "VAL-1".to_owned(),
        immutable_history: vec![json!({"seq": 1, "event": "recorded"})],
    })
    .expect("evidence")
}

fn validator(verdict: &str) -> serde_json::Value {
    serde_json::to_value(ValidatorDecision {
        decision_id: "VAL-1".to_owned(),
        evidence_id: "E-1".to_owned(),
        validator: "Quant Validator".to_owned(),
        verdict: verdict.to_owned(),
        date: "2026-12-17".to_owned(),
    })
    .expect("validator")
}

fn acceptance() -> serde_json::Value {
    serde_json::to_value(AcceptanceDecision {
        acceptance_id: "ACC-1".to_owned(),
        evidence_id: "E-1".to_owned(),
        decision_id: "VAL-1".to_owned(),
        baseline_id: "MODEL-TREND-TEST-01".to_owned(),
        accepted_by: "Human".to_owned(),
        accepted_on: "2026-12-17".to_owned(),
        scope: "trend supertrend flip claim".to_owned(),
    })
    .expect("acceptance")
}

fn probe_manifest() -> ResearchProbeManifest {
    let probe = ResearchProbe::freeze(
        "PROBE-2026-12-17-01",
        "model:trend@2026-12-17",
        vec!["CLM-0237".to_owned()],
        "fixed fixture rules",
        "fixture:control",
        "fixture:execution",
        "fixture:portfolio",
    )
    .expect("probe freezes");
    let value = serde_json::to_value(probe).expect("probe json");
    serde_json::from_value(value).expect("probe manifest")
}

#[tokio::test]
async fn programme_versions_are_sequenced_immutable_and_idempotent() {
    let harness = harness();
    let path = "/research/governance/programmes/PROGRAM-2026-12-17-01/versions";

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(programme_version(1, None)),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let repeated = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(programme_version(1, None)),
    )
    .await;
    assert_eq!(repeated.status(), StatusCode::OK);

    let mut conflicting = programme_version(1, None);
    conflicting["error_budget"] = json!(0.01);
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(conflicting),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let mut skipped = programme_version(3, Some(1));
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(skipped.clone()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let second = programme_version(2, Some(1));
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(second),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    skipped = programme_version(2, Some(1));
    skipped["programme_id"] = json!("PROGRAM-OTHER");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(skipped),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let response =
        research_routes_support::send(harness.state.clone(), "default", Method::GET, path, None)
            .await;
    let versions: Vec<ResearchProgrammeVersion> =
        serde_json::from_slice(&body_bytes(response).await).expect("versions");
    assert_eq!(
        versions.iter().map(|row| row.version).collect::<Vec<_>>(),
        vec![1, 2]
    );

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("{path}/2"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("{path}/9"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_malformed_programme_version_path_returns_the_error_envelope() {
    let harness = harness();
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/governance/programmes/PROGRAM-2026-12-17-01/versions/not-a-number",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = serde_json::from_slice(&body_bytes(response).await)
        .expect("the malformed path returns the JSON error envelope");
    assert_eq!(envelope.error.code, ErrorCode::ResearchInvalid);
    assert!(!envelope.error.message.is_empty());
}

#[tokio::test]
async fn experiment_ledger_is_chronological_append_only_and_amendable() {
    let harness = harness();
    let path = "/research/governance/experiments";
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(experiment()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let repeated = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(experiment()),
    )
    .await;
    assert_eq!(repeated.status(), StatusCode::OK);

    let mut changed = experiment();
    changed["config_hash"] = json!("sha256:cc");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(changed),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let mut earlier = experiment();
    earlier["experiment_id"] = json!("EXP-0002");
    earlier["preregistered_at"] = json!("2026-12-17T00:30:00Z");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(earlier),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let mut amendment = experiment();
    amendment["experiment_id"] = json!("EXP-0002");
    amendment["preregistered_at"] = json!("2026-12-17T02:00:00Z");
    amendment["amendment_of"] = json!("EXP-0001");
    amendment["payload"] = json!({"indicator": "supertrend", "threshold": 0.5, "reason": "fix"});
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(amendment),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let mut orphan = experiment();
    orphan["experiment_id"] = json!("EXP-0003");
    orphan["preregistered_at"] = json!("2026-12-17T03:00:00Z");
    orphan["amendment_of"] = json!("EXP-9999");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(orphan),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let response =
        research_routes_support::send(harness.state.clone(), "default", Method::GET, path, None)
            .await;
    let rows: Vec<ExperimentLedgerEntry> =
        serde_json::from_slice(&body_bytes(response).await).expect("experiments");
    assert_eq!(
        rows.iter()
            .map(|row| row.experiment_id.as_str())
            .collect::<Vec<_>>(),
        vec!["EXP-0001", "EXP-0002"]
    );
}

#[tokio::test]
async fn evidence_validator_and_acceptance_are_separate_immutable_records() {
    let harness = harness();
    let evidence_path = "/research/governance/evidence";
    let validator_path = "/research/governance/validator-decisions";
    let acceptance_path = "/research/governance/acceptances";

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        evidence_path,
        Some(evidence("B", "E-1")),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let repeated = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        evidence_path,
        Some(evidence("B", "E-1")),
    )
    .await;
    assert_eq!(repeated.status(), StatusCode::OK);

    // No acceptance before a passing validator decision exists.
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        acceptance_path,
        Some(acceptance()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        validator_path,
        Some(validator("fail")),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        acceptance_path,
        Some(acceptance()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    // A second evidence record with a passing validator is stable across acceptance.
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        evidence_path,
        Some(evidence("C", "E-C")),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let mut validator_c = validator("pass");
    validator_c["decision_id"] = json!("VAL-C");
    validator_c["evidence_id"] = json!("E-C");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        validator_path,
        Some(validator_c),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let mut acceptance_c = acceptance();
    acceptance_c["acceptance_id"] = json!("ACC-C");
    acceptance_c["evidence_id"] = json!("E-C");
    acceptance_c["decision_id"] = json!("VAL-C");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        acceptance_path,
        Some(acceptance_c),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    // E-1 needs a passing decision; add one and accept it.
    let mut validator_pass = validator("pass");
    validator_pass["decision_id"] = json!("VAL-2");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        validator_path,
        Some(validator_pass),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let mut acceptance_2 = acceptance();
    acceptance_2["decision_id"] = json!("VAL-2");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        acceptance_path,
        Some(acceptance_2),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("{evidence_path}/E-1"),
        None,
    )
    .await;
    let stored: EvidenceContract =
        serde_json::from_slice(&body_bytes(response).await).expect("evidence");
    assert_eq!(stored.evidence_id, "E-1");
    assert_eq!(stored.immutable_history.len(), 1);

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("{evidence_path}?claim_id=CLM-0237"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let rows: Vec<EvidenceContract> =
        serde_json::from_slice(&body_bytes(response).await).expect("evidence list");
    assert_eq!(rows.len(), 2);

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        acceptance_path,
        None,
    )
    .await;
    let acceptances: Vec<AcceptanceDecision> =
        serde_json::from_slice(&body_bytes(response).await).expect("acceptances");
    assert_eq!(acceptances.len(), 1);
    assert_eq!(acceptances[0].baseline_id, "MODEL-TREND-TEST-01");

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        validator_path,
        None,
    )
    .await;
    let decisions: Vec<ValidatorDecision> =
        serde_json::from_slice(&body_bytes(response).await).expect("validator decisions");
    assert_eq!(decisions.len(), 3);
}

#[tokio::test]
async fn frozen_probes_verify_their_hash_and_cannot_be_overwritten() {
    let harness = harness();
    let path = "/research/governance/probes";
    let probe = probe_manifest();
    let body = serde_json::to_value(&probe).expect("probe body");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(body.clone()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let repeated = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(body),
    )
    .await;
    assert_eq!(repeated.status(), StatusCode::OK);

    let mut tampered = serde_json::to_value(&probe).expect("probe body");
    tampered["manifest_hash"] = json!("fnv1a64:0000000000000000");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(tampered),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let mut changed = serde_json::to_value(&probe).expect("probe body");
    changed["evaluation_rules"] = json!("different rules with a stale hash");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        path,
        Some(changed),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let response =
        research_routes_support::send(harness.state.clone(), "default", Method::GET, path, None)
            .await;
    let rows: Vec<ResearchProbeManifest> =
        serde_json::from_slice(&body_bytes(response).await).expect("probes");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].probe_id, "PROBE-2026-12-17-01");
    assert!(!rows[0].production_strategy_selectable);
    assert_eq!(rows[0].schema, RESEARCH_PROBE_SCHEMA);

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("{path}/PROBE-2026-12-17-01"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("{path}/PROBE-MISSING"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes/PROBE-2026-12-17-01/evaluate",
        Some(json!({"observations": [0.1, 0.2, 0.3]})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let result: quantrule_research::ProbeResult =
        serde_json::from_slice(&body_bytes(response).await).expect("probe result");
    assert_eq!(result.observations, 3);
    assert!(!result.claim_acceptance_created);
    assert!(!result.production_strategy_selectable);

    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes/PROBE-2026-12-17-01/evaluate",
        Some(json!({"observations": []})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

fn probe_config(
    config_id: &str,
    model_id: &str,
    from: &str,
    to: &str,
) -> quantrule_service_api::ConfigBundle {
    use std::collections::BTreeMap;
    let run = serde_json::json!({
        "model_id": model_id,
        "strategy": "strategy.json",
    })
    .to_string();
    let data = serde_json::json!({"from": from, "to": to}).to_string();
    quantrule_service_api::ConfigBundle {
        config_id: config_id.to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([
            ("run.json".to_owned(), run),
            ("strategy.json".to_owned(), PROBE_STRATEGY.to_owned()),
            ("execution.json".to_owned(), PROBE_EXECUTION.to_owned()),
            ("portfolio.json".to_owned(), PROBE_PORTFOLIO.to_owned()),
            ("data.json".to_owned(), data),
        ]),
        valid: true,
        message: None,
        config_hash: Some(quantrule_api::Digest::sha256(config_id.as_bytes())),
    }
}

const PROBE_STRATEGY: &str = r#"{"schema":"quantrule.strategy/v11","id":"strategy:probe-control@2026-12-17","engine":"event_composite","execution_timeframe":"1h","context_timeframes":[],"entry":[],"exit":[],"risk":{"stop_atr_multiple":2.0,"reward_to_risk":1.5}}"#;
const PROBE_EXECUTION: &str =
    r#"{"schema":"quantrule.execution/v1","cost_bps":0,"slippage_bps":0,"fill":"next_open"}"#;
const PROBE_PORTFOLIO: &str =
    r#"{"schema":"quantrule.portfolio/v1","initial_cash":10000,"risk_fraction":0.01}"#;

fn frozen_trend_probe(probe_id: &str) -> ResearchProbeManifest {
    let probe = ResearchProbe::freeze(
        probe_id,
        "model:trend@2026-12-17",
        vec!["CLM-0237".to_owned()],
        "fixed fixture rules",
        &quantrule_api::Digest::sha256(PROBE_STRATEGY.as_bytes()).to_string(),
        &quantrule_api::Digest::sha256(PROBE_EXECUTION.as_bytes()).to_string(),
        &quantrule_api::Digest::sha256(PROBE_PORTFOLIO.as_bytes()).to_string(),
    )
    .expect("probe freezes");
    serde_json::from_value(serde_json::to_value(probe).expect("probe json"))
        .expect("probe manifest")
}

#[tokio::test]
async fn a_frozen_probe_executes_through_the_coupled_model_tier_path_diagnostically() {
    let harness = harness();
    let probe = frozen_trend_probe("PROBE-2026-12-17-02");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes",
        Some(serde_json::to_value(&probe).expect("probe body")),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    harness.data.add_config(
        &research_routes_support::profile("default"),
        probe_config(
            "cfg_probe",
            "model:trend@2026-12-17",
            "2018-01-01",
            "2020-12-31",
        ),
    );

    let body = json!({
        "data_version": harness.data_version.to_string(),
        "config_id": "cfg_probe",
    });
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes/PROBE-2026-12-17-02/execute",
        Some(body.clone()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let result: quantrule_api::ProbeExecutionResult =
        serde_json::from_slice(&body_bytes(response).await).expect("probe execution");
    assert!(result.is_diagnostic_only());
    assert_eq!(result.model_id, "model:trend@2026-12-17");
    assert_eq!(result.partition, "model_dev");
    assert_eq!(result.run_status, quantrule_api::RunState::Queued);
    assert!(result.created);
    assert!(!result.claim_acceptance_created);
    assert!(!result.production_strategy_selectable);
    assert!(result.experiment_id.starts_with("EXP-PROBE-2026-12-17-02-"));
    assert_eq!(harness.queue.messages().len(), 1);
    assert_eq!(harness.queue.messages()[0].0, "run.requested");

    let repeated = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes/PROBE-2026-12-17-02/execute",
        Some(body),
    )
    .await;
    assert_eq!(repeated.status(), StatusCode::OK);
    let repeated: quantrule_api::ProbeExecutionResult =
        serde_json::from_slice(&body_bytes(repeated).await).expect("probe execution replay");
    assert!(!repeated.created);
    assert_eq!(repeated.run_id, result.run_id);
    assert_eq!(repeated.experiment_id, result.experiment_id);
    // A repeated queued submission republishes its recovery intent, not a
    // second run or ledger row.
    assert_eq!(harness.queue.messages().len(), 2);
    assert!(
        harness
            .queue
            .messages()
            .iter()
            .all(|(key, _)| key == "run.requested")
    );

    let detail = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("/runs/{}", result.run_id),
        None,
    )
    .await;
    assert_eq!(detail.status(), StatusCode::OK);
    let detail: quantrule_api::RunDetail =
        serde_json::from_slice(&body_bytes(detail).await).expect("run detail");
    assert_eq!(detail.provenance.model_version, "model:trend@2026-12-17");
    assert_eq!(detail.status, quantrule_api::RunState::Queued);

    let experiments = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/governance/experiments",
        None,
    )
    .await;
    assert_eq!(experiments.status(), StatusCode::OK);
    let rows: Vec<ExperimentLedgerEntry> =
        serde_json::from_slice(&body_bytes(experiments).await).expect("experiments");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].experiment_id, result.experiment_id);
    assert_eq!(rows[0].partition, "model_dev");
    assert_eq!(
        rows[0].parent_hypothesis.as_deref(),
        Some("PROBE-2026-12-17-02")
    );
    assert_eq!(
        rows[0].result_ref.as_deref(),
        Some(format!("run:{}", result.run_id).as_str())
    );
    assert_eq!(rows[0].payload["diagnostic_only"], true);
    assert_eq!(rows[0].payload["claim_acceptance_created"], false);
    assert_eq!(rows[0].payload["production_strategy_selectable"], false);

    for path in [
        "/research/governance/evidence",
        "/research/governance/validator-decisions",
        "/research/governance/acceptances",
    ] {
        let response = research_routes_support::send(
            harness.state.clone(),
            "default",
            Method::GET,
            path,
            None,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        let rows: Vec<serde_json::Value> =
            serde_json::from_slice(&body_bytes(response).await).expect("rows");
        assert!(rows.is_empty(), "{path} must stay empty");
    }
}

#[tokio::test]
async fn probe_execution_rejects_changed_control_config() {
    let harness = harness();
    let probe = frozen_trend_probe("PROBE-2026-12-17-04");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes",
        Some(serde_json::to_value(&probe).expect("probe body")),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let mut config = probe_config(
        "cfg_probe_changed",
        "model:trend@2026-12-17",
        "2018-01-01",
        "2020-12-31",
    );
    config.files.insert(
        "execution.json".to_owned(),
        r#"{"changed":true}"#.to_owned(),
    );
    harness
        .data
        .add_config(&research_routes_support::profile("default"), config);
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes/PROBE-2026-12-17-04/execute",
        Some(json!({
            "data_version": harness.data_version.to_string(),
            "config_id": "cfg_probe_changed",
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = String::from_utf8(body_bytes(response).await).expect("body");
    assert!(body.contains("hash does not match"), "{body}");
}

#[tokio::test]
async fn probe_execution_rejects_mismatched_models_and_confirmation_partitions() {
    let harness = harness();
    let probe = frozen_trend_probe("PROBE-2026-12-17-03");
    let response = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes",
        Some(serde_json::to_value(&probe).expect("probe body")),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    harness.data.add_config(
        &research_routes_support::profile("default"),
        probe_config(
            "cfg_probe_mismatch",
            "model:price-core@2026-12-24",
            "2018-01-01",
            "2020-12-31",
        ),
    );
    harness.data.add_config(
        &research_routes_support::profile("default"),
        probe_config(
            "cfg_probe_validation",
            "model:trend@2026-12-17",
            "2021-01-01",
            "2022-12-31",
        ),
    );
    let mismatch = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes/PROBE-2026-12-17-03/execute",
        Some(json!({
            "data_version": harness.data_version.to_string(),
            "config_id": "cfg_probe_mismatch",
        })),
    )
    .await;
    assert_eq!(mismatch.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(mismatch).await).expect("utf8");
    assert!(text.contains("does not match the config model"), "{text}");

    let validation = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/governance/probes/PROBE-2026-12-17-03/execute",
        Some(json!({
            "data_version": harness.data_version.to_string(),
            "config_id": "cfg_probe_validation",
        })),
    )
    .await;
    assert_eq!(validation.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(validation).await).expect("utf8");
    assert!(text.contains("outside the model_dev partition"), "{text}");
    assert!(harness.queue.messages().is_empty());
    let experiments = research_routes_support::send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/governance/experiments",
        None,
    )
    .await;
    let rows: Vec<ExperimentLedgerEntry> =
        serde_json::from_slice(&body_bytes(experiments).await).expect("experiments");
    assert!(rows.is_empty());
}
