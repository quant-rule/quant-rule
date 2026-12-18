//! Command-layer tests that do not need a gateway.
//!
//! The HTTP surface is covered by the integration tests; these tests protect
//! the one registry that drives help, the README, and the surface checker.

use std::io::Write;

use super::help::{names, run_help};
use super::types::HelpTopic;

#[test]
fn help_renders_every_registered_command() {
    for name in names() {
        let mut buffer = Vec::new();
        run_help(&HelpTopic::Command(name.to_owned()), false, &mut buffer).expect("help renders");
        let text = String::from_utf8(buffer).expect("help is UTF-8");
        assert!(text.starts_with(name), "{name}: {text}");
        assert!(text.contains("usage:"), "{name}: {text}");
        assert!(text.contains("output:"), "{name}: {text}");
    }
}

#[test]
fn help_all_lists_every_usage_once() {
    let mut buffer = Vec::new();
    run_help(&HelpTopic::All, false, &mut buffer).expect("help renders");
    buffer.flush().expect("the buffer flushes");
    let text = String::from_utf8(buffer).expect("help is UTF-8");
    for name in names() {
        assert!(
            text.contains(&format!("{name}\n  usage:")),
            "{name} is missing"
        );
    }
}

#[test]
fn a_usage_error_carries_the_registry_usage() {
    use super::parse::parse_line;

    for name in names() {
        // `help` answers an unknown topic instead of echoing a usage line.
        if name == "help" {
            continue;
        }
        let input = format!("{name} --bogus");
        let error = parse_line(&input).expect_err("an unknown option is rejected");
        let registry = super::help::usage(name).expect("the registry lists the command");
        assert!(
            error.to_string().contains(registry),
            "{name}: {error}\nregistry usage: {registry}"
        );
    }
}

#[test]
fn the_short_map_names_the_global_flags_and_environment() {
    let mut buffer = Vec::new();
    run_help(&HelpTopic::Short, false, &mut buffer).expect("help renders");
    let text = String::from_utf8(buffer).expect("help is UTF-8");
    for expected in [
        "--profile",
        "--token",
        "--json",
        "--color",
        "--plain",
        "QUANTRULE_API_URL",
        "QUANTRULE_HOME",
        "QUANTRULE_PROFILE",
        "QUANTRULE_TOKEN",
    ] {
        assert!(text.contains(expected), "{expected} is missing");
    }
}

#[test]
fn run_detail_prints_the_frozen_model_artifact_or_none() {
    use quantrule_api::{Digest, Provenance, RunDetail, RunId, RunState, StageProgress};

    let digest = Digest::sha256(b"fixture");
    let detail = RunDetail {
        run_id: RunId(digest.clone()),
        status: RunState::Queued,
        owner: "default".to_owned(),
        config_id: "cfg".to_owned(),
        stages: Vec::<StageProgress>::new(),
        model_artifact_id: Some(digest.clone()),
        model_selection: None,
        provenance: Provenance {
            data_version: digest.clone(),
            config_hash: Some(digest.clone()),
            config_hash_unavailable: None,
            model_version: "model:price-core@2026-12-12".to_owned(),
            image_digest: Some(digest.clone()),
            image_digest_unavailable: None,
        },
        artifacts: Vec::new(),
        digest: None,
        error: None,
    };
    let mut buffer = Vec::new();
    crate::output::run_detail(&mut buffer, &detail).expect("run detail");
    let text = String::from_utf8(buffer).expect("UTF-8");
    assert!(
        text.contains(&format!("model_artifact_id: {digest}")),
        "{text}"
    );

    let mut buffer = Vec::new();
    let mut plain = detail;
    plain.model_artifact_id = None;
    crate::output::run_detail(&mut buffer, &plain).expect("run detail");
    let text = String::from_utf8(buffer).expect("UTF-8");
    assert!(text.contains("model_artifact_id: none"), "{text}");
}

#[test]
fn run_detail_prints_a_multi_model_selection() {
    use quantrule_api::{
        Digest, ModelSelectionEntry, ModelSelectionManifest, Provenance, RunDetail, RunId,
        RunState, StageInput, StageProgress,
    };

    let digest = Digest::sha256(b"fixture");
    let entries = vec![
        ModelSelectionEntry {
            model_id: "model:trend@2026-12-17".to_owned(),
            model_version: "model:trend@2026-12-17".to_owned(),
            model_artifact_id: Digest::sha256(b"trend"),
            baseline_ref: Some("MODEL-TREND-01".to_owned()),
        },
        ModelSelectionEntry {
            model_id: "model:volatility@2026-12-17".to_owned(),
            model_version: "model:volatility@2026-12-17".to_owned(),
            model_artifact_id: Digest::sha256(b"vol"),
            baseline_ref: None,
        },
    ];
    let selection_digest = StageInput::model_artifacts(
        entries
            .iter()
            .map(|entry| entry.model_artifact_id.clone())
            .collect(),
    )
    .expect("selection input")
    .digest()
    .clone();
    let selection = ModelSelectionManifest::new(
        digest.clone(),
        "cfg".to_owned(),
        digest.clone(),
        selection_digest,
        entries,
    )
    .expect("selection");
    let detail = RunDetail {
        run_id: RunId(digest.clone()),
        status: RunState::Succeeded,
        owner: "default".to_owned(),
        config_id: "cfg".to_owned(),
        stages: Vec::<StageProgress>::new(),
        model_artifact_id: None,
        model_selection: Some(selection),
        provenance: Provenance {
            data_version: digest.clone(),
            config_hash: Some(digest.clone()),
            config_hash_unavailable: None,
            model_version: "model:trend@2026-12-17,model:volatility@2026-12-17".to_owned(),
            image_digest: Some(digest),
            image_digest_unavailable: None,
        },
        artifacts: Vec::new(),
        digest: None,
        error: None,
    };
    let mut buffer = Vec::new();
    crate::output::run_detail(&mut buffer, &detail).expect("run detail");
    let text = String::from_utf8(buffer).expect("UTF-8");
    assert!(text.contains("model_selection: 2 models"), "{text}");
    assert!(text.contains("model model:trend@2026-12-17"), "{text}");
    assert!(text.contains("baseline=MODEL-TREND-01"), "{text}");
    assert!(text.contains("baseline=none"), "{text}");
}
