use super::*;

fn digest(seed: &[u8]) -> Digest {
    Digest::sha256(seed)
}

fn file(name: &str, seed: &[u8]) -> ArtifactRef {
    ArtifactRef {
        name: name.to_owned(),
        bytes: seed.len() as u64,
        sha256: digest(seed),
    }
}

fn provenance() -> StageProvenance {
    StageProvenance {
        data_version: digest(b"data"),
        config_hash: digest(b"config"),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: digest(b"image"),
    }
}

fn artifact() -> StageArtifact {
    StageArtifact::from_files(vec![file("model.json", b"{}")]).expect("the artifact")
}

fn detail() -> StageRunDetail {
    StageRunDetail {
        stage_run_id: StageRunId(digest(b"stage")),
        kind: StageKind::Model,
        state: StageState::Succeeded,
        owner: "operator".to_owned(),
        config_id: "cfg-1".to_owned(),
        input: StageInput::DataVersion {
            data_version: digest(b"data"),
        },
        provenance: provenance(),
        artifact: Some(artifact()),
        submitted_at: "2026-11-17T00:00:00Z".to_owned(),
        error: None,
        attempts: 1,
        cited: false,
        evidence: false,
    }
}

#[test]
fn only_three_states_are_terminal() {
    for state in [
        StageState::Succeeded,
        StageState::Failed,
        StageState::Cancelled,
    ] {
        assert!(state.is_terminal(), "{state:?}");
    }
    assert!(!StageState::Queued.is_terminal());
    assert!(!StageState::Running.is_terminal());
}

#[test]
fn only_active_states_are_cancellable() {
    assert!(StageState::Queued.is_cancellable());
    assert!(StageState::Running.is_cancellable());
    for state in [
        StageState::Succeeded,
        StageState::Failed,
        StageState::Cancelled,
    ] {
        assert!(!state.is_cancellable(), "{state:?}");
    }
}

#[test]
fn the_tokens_round_trip() {
    for kind in [StageKind::Model, StageKind::Strategy, StageKind::Portfolio] {
        assert_eq!(StageKind::parse(kind.as_str()), Some(kind));
    }
    for state in [
        StageState::Queued,
        StageState::Running,
        StageState::Succeeded,
        StageState::Failed,
        StageState::Cancelled,
    ] {
        assert_eq!(StageState::parse(state.as_str()), Some(state));
    }
    assert_eq!(StageKind::parse("backtest"), None);
    assert_eq!(StageState::parse("done"), None);
}

#[test]
fn states_and_kinds_serialize_in_snake_case() {
    assert_eq!(
        serde_json::to_string(&StageKind::Portfolio).expect("encode"),
        "\"portfolio\""
    );
    assert_eq!(
        serde_json::to_string(&StageState::Succeeded).expect("encode"),
        "\"succeeded\""
    );
}

#[test]
fn a_stage_input_round_trips_and_exposes_its_digest() {
    let inputs = [
        StageInput::DataVersion {
            data_version: digest(b"data"),
        },
        StageInput::ModelArtifact {
            model_artifact_id: digest(b"model"),
        },
        StageInput::DecisionsArtifact {
            decisions_artifact_id: digest(b"decisions"),
        },
    ];
    for input in inputs {
        let text = serde_json::to_string(&input).expect("encode");
        assert_eq!(
            serde_json::from_str::<StageInput>(&text).expect("decode"),
            input
        );
    }
    assert_eq!(
        StageInput::DataVersion {
            data_version: digest(b"d")
        }
        .label(),
        "data_version"
    );
    assert_eq!(
        StageInput::ModelArtifact {
            model_artifact_id: digest(b"m")
        }
        .label(),
        "model_artifact"
    );
    assert_eq!(
        StageInput::DecisionsArtifact {
            decisions_artifact_id: digest(b"d")
        }
        .label(),
        "decisions_artifact"
    );
}

#[test]
fn an_input_matches_only_its_stage_kind() {
    let data = StageInput::DataVersion {
        data_version: digest(b"data"),
    };
    let model = StageInput::ModelArtifact {
        model_artifact_id: digest(b"model"),
    };
    let decisions = StageInput::DecisionsArtifact {
        decisions_artifact_id: digest(b"decisions"),
    };
    assert!(data.matches(StageKind::Model));
    assert!(model.matches(StageKind::Strategy));
    assert!(decisions.matches(StageKind::Portfolio));
    assert!(!data.matches(StageKind::Strategy));
    assert!(!model.matches(StageKind::Portfolio));
    assert!(!decisions.matches(StageKind::Model));
    assert_eq!(data.data_version(), Some(&digest(b"data")));
    assert_eq!(data.model_artifact_id(), None);
    assert_eq!(model.model_artifact_id(), Some(&digest(b"model")));
    assert_eq!(model.model_artifact_ids(), Some(vec![digest(b"model")]));
    assert_eq!(model.decisions_artifact_id(), None);
    assert_eq!(
        decisions.decisions_artifact_id(),
        Some(&digest(b"decisions"))
    );
    assert_eq!(decisions.data_version(), None);
}

#[test]
fn a_multi_model_input_is_canonical_and_matches_only_strategy() {
    let first = digest(b"model-a");
    let second = digest(b"model-b");
    let input = StageInput::model_artifacts(vec![second.clone(), first.clone(), first.clone()])
        .expect("multi-model input");
    assert!(input.is_consistent());
    assert!(input.matches(StageKind::Strategy));
    assert!(!input.matches(StageKind::Model));
    assert_eq!(input.label(), "model_artifacts");
    assert_eq!(
        input.model_artifact_ids(),
        Some(vec![
            if first <= second {
                first.clone()
            } else {
                second.clone()
            },
            if first <= second { second } else { first }
        ])
    );
    assert!(StageInput::model_artifacts(Vec::new()).is_err());
    let text = serde_json::to_string(&input).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageInput>(&text).expect("decode"),
        input
    );
    let mut forged = input.clone();
    if let StageInput::ModelArtifacts {
        selection_digest, ..
    } = &mut forged
    {
        *selection_digest = digest(b"forged");
    }
    assert!(!forged.is_consistent());
    assert!(!forged.matches(StageKind::Strategy) || !forged.is_consistent());
}

#[test]
fn a_request_round_trips_and_checks_its_input() {
    let request = StageRunRequest {
        kind: StageKind::Model,
        config_id: "cfg-1".to_owned(),
        input: StageInput::DataVersion {
            data_version: digest(b"data"),
        },
    };
    let text = serde_json::to_string(&request).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageRunRequest>(&text).expect("decode"),
        request
    );
    assert!(request.is_consistent());
    let inconsistent = StageRunRequest {
        kind: StageKind::Strategy,
        ..request
    };
    assert!(!inconsistent.is_consistent());
}

#[test]
fn a_request_rejects_an_unknown_field() {
    let text = format!(
        "{{\"kind\":\"model\",\"config_id\":\"cfg\",\"input\":\
         {{\"kind\":\"data_version\",\"data_version\":\"sha256:{d}\"}},\
         \"path\":\"/tmp\"}}",
        d = "a".repeat(64)
    );
    let error = serde_json::from_str::<StageRunRequest>(&text).expect_err("must reject");
    assert!(error.to_string().contains("unknown field"), "{error}");
}

#[test]
fn provenance_rejects_an_unknown_field() {
    let text = format!(
        "{{\"data_version\":\"sha256:{d}\",\"config_hash\":\"sha256:{d}\",\
         \"model_version\":\"model:price-core@2026-12-12\",\"image_digest\":\"sha256:{d}\",\"host\":\"x\"}}",
        d = "a".repeat(64)
    );
    assert!(serde_json::from_str::<StageProvenance>(&text).is_err());
}

#[test]
fn an_artifact_sorts_its_files_and_computes_one_id() {
    let first = StageArtifact::from_files(vec![
        file("results.json", b"results"),
        file("fills.csv", b"fills"),
    ])
    .expect("the artifact");
    let second = StageArtifact::from_files(vec![
        file("fills.csv", b"fills"),
        file("results.json", b"results"),
    ])
    .expect("the artifact");
    assert_eq!(first, second);
    assert_eq!(
        first
            .files
            .iter()
            .map(|entry| entry.name.as_str())
            .collect::<Vec<_>>(),
        vec!["fills.csv", "results.json"]
    );
    assert_eq!(first.artifact_id, second.artifact_id);
    assert!(first.is_consistent());
}

#[test]
fn an_artifact_rejects_an_empty_set_a_blank_name_and_a_duplicate() {
    assert_eq!(
        StageArtifact::from_files(Vec::new()),
        Err(StageArtifactError::Empty)
    );
    assert_eq!(
        StageArtifact::from_files(vec![file("", b"a")]),
        Err(StageArtifactError::EmptyName)
    );
    assert_eq!(
        StageArtifact::from_files(vec![file("a.csv", b"a"), file("a.csv", b"b")]),
        Err(StageArtifactError::DuplicateName("a.csv".to_owned()))
    );
}

#[test]
fn a_changed_file_changes_the_artifact_id() {
    let base = StageArtifact::from_files(vec![file("results.json", b"a")]).expect("artifact");
    let changed = StageArtifact::from_files(vec![file("results.json", b"b")]).expect("artifact");
    assert_ne!(base.artifact_id, changed.artifact_id);
    let renamed = StageArtifact::from_files(vec![file("other.json", b"a")]).expect("artifact");
    assert_ne!(base.artifact_id, renamed.artifact_id);
}

#[test]
fn a_forged_artifact_id_is_not_consistent() {
    let mut artifact = artifact();
    artifact.artifact_id = digest(b"forged");
    assert!(!artifact.is_consistent());
    let mut unsorted = StageArtifact::from_files(vec![file("a.csv", b"a"), file("b.csv", b"b")])
        .expect("artifact");
    unsorted.files.swap(0, 1);
    assert!(!unsorted.is_consistent());
}

#[test]
fn a_summary_and_a_detail_round_trip_and_are_never_evidence() {
    let detail = detail();
    let text = serde_json::to_string(&detail).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageRunDetail>(&text).expect("decode"),
        detail
    );
    assert!(!detail.evidence);
    let mut with_unknown = serde_json::to_value(&detail).expect("value");
    with_unknown["path"] = serde_json::json!("/tmp");
    assert_eq!(
        serde_json::from_value::<StageRunDetail>(with_unknown).expect("additive field"),
        detail,
        "a detail ignores an additive field for forward compatibility"
    );
    let summary = StageRunSummary {
        stage_run_id: detail.stage_run_id.clone(),
        kind: detail.kind,
        state: detail.state,
        config_id: detail.config_id.clone(),
        submitted_at: detail.submitted_at.clone(),
        artifact_id: Some(artifact().artifact_id),
        cited: false,
        evidence: false,
    };
    let text = serde_json::to_string(&summary).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageRunSummary>(&text).expect("decode"),
        summary
    );
    assert!(!summary.evidence);
}

#[test]
fn a_detail_is_not_a_run_record() {
    let text = serde_json::to_string(&detail()).expect("encode");
    assert!(!text.contains("\"run_id\""));
    assert!(!text.contains("\"digest\""));
    assert!(!text.contains("canonical"));
}

#[test]
fn a_stage_run_id_round_trips() {
    let id = StageRunId(digest(b"stage"));
    let text = serde_json::to_string(&id).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageRunId>(&text).expect("decode"),
        id
    );
    assert_eq!(id.to_string(), digest(b"stage").to_string());
    assert_eq!(id.digest(), &digest(b"stage"));
}

#[test]
fn a_submit_response_round_trips_and_is_not_a_run() {
    let response = StageSubmitResponse {
        stage_run_id: StageRunId(digest(b"stage")),
        state: StageState::Queued,
        created: true,
    };
    let text = serde_json::to_string(&response).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageSubmitResponse>(&text).expect("decode"),
        response
    );
    assert!(response.created);
    assert!(!text.contains("\"run_id\""));
    assert!(!text.contains("\"digest\""));
}
