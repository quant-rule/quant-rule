//! Spec isolation over the shared report fixture.
//!
//! The property belongs to the application service, which owns the model-report
//! use case and the spec file boundary. The fixture set is shared with
//! `tools/research/test_spec_preflight.py`, so the bytes are read from one place
//! instead of duplicated.
//!
//! No test reads `data/`, the network, or the wall clock.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use quantrule_app::service::AppService;
use quantrule_app::stages::model::ModelReportRequest;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-shell/tests/fixtures")
        .join(name)
}

fn output_dir(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("report-spec-isolation")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("the output directory is created");
    path
}

#[test]
fn a_v2_panel_symlink_escaping_the_spec_directory_is_rejected() {
    let config = fixture("config-run/run.json");
    let state = fixture("state_m1.csv");
    let template = fs::read_to_string(fixture("config-run/spec-v2.json"))
        .expect("the v2 panel spec fixture is readable");
    let out = output_dir("panel-symlink-escape");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&state, out.join("state_m1.csv")).expect("panel symlink");
    #[cfg(not(unix))]
    fs::copy(&state, out.join("state_m1.csv")).expect("panel copy");
    let mut spec: serde_json::Value =
        serde_json::from_str(&template).expect("the spec fixture is JSON");
    spec["panel"]["sources"]["BTC"] = serde_json::json!("state_m1.csv");
    spec["panel"]["metadata"] = serde_json::json!({
        "BTC": {"session_calendar": "utc-24x7"}
    });
    let spec_path = out.join("spec-v2-panel-symlink.json");
    fs::write(&spec_path, serde_json::to_string(&spec).expect("spec JSON"))
        .expect("the spec is written");
    let error = match AppService::run_model_report(&ModelReportRequest {
        config: &config,
        spec: Some(&spec_path),
        out: Some(&out),
    }) {
        Ok(_) => panic!("a symlink outside the spec directory was accepted"),
        Err(error) => error,
    };
    assert!(
        error.to_string().contains("stay inside the spec directory"),
        "{error}"
    );
}

#[test]
fn a_v2_panel_session_calendar_uses_the_canonical_utc_24x7_token() {
    let config = fixture("config-run/run.json");
    let state = fixture("state_m1.csv");
    let template = fs::read_to_string(fixture("config-run/spec-v2.json"))
        .expect("the v2 panel spec fixture is readable");
    let out = output_dir("panel-session-calendar");
    fs::copy(&state, out.join("state_m1.csv")).expect("the panel state fixture is copied");
    let mut spec: serde_json::Value =
        serde_json::from_str(&template).expect("the spec fixture is JSON");
    spec["panel"]["sources"]["BTC"] = serde_json::json!("state_m1.csv");
    spec["panel"]["metadata"] = serde_json::json!({
        "BTC": {"session_calendar": "utc-24x7"}
    });

    let spec_path = out.join("spec-v2-panel-session.json");
    fs::write(&spec_path, serde_json::to_string(&spec).expect("spec JSON"))
        .expect("the spec is written");
    AppService::run_model_report(&ModelReportRequest {
        config: &config,
        spec: Some(&spec_path),
        out: Some(&out),
    })
    .expect("the canonical panel session calendar matches the default run calendar");
    let provenance = fs::read_to_string(out.join("model").join("provenance.json"))
        .expect("provenance is readable");
    assert!(
        provenance.contains("\"session_calendar\":\"utc-24x7\""),
        "provenance did not record the canonical token: {provenance}"
    );

    spec["panel"]["metadata"]["BTC"]["session_calendar"] =
        serde_json::json!("utc-weekly:open=Sunday-22:00;close=Friday-21:00;holidays=none");
    let bad_out = output_dir("panel-session-calendar-mismatch");
    let bad_spec = bad_out.join("spec-v2-panel-session.json");
    fs::write(&bad_spec, serde_json::to_string(&spec).expect("spec JSON"))
        .expect("the mismatched spec is written");
    let error = match AppService::run_model_report(&ModelReportRequest {
        config: &config,
        spec: Some(&bad_spec),
        out: Some(&bad_out),
    }) {
        Ok(_) => panic!("a conflicting panel session calendar is accepted"),
        Err(error) => error,
    };
    assert!(
        error.to_string().contains("declares session calendar"),
        "{error}"
    );
}

#[test]
fn two_model_specs_with_disjoint_active_events_stay_disjoint() {
    let config = fixture("config-run/run.json");
    let mut codes = Vec::new();
    for (name, spec_name) in [("rsi", "spec-v2-rsi.json"), ("ema", "spec-v2-ema.json")] {
        let out = output_dir(&format!("isolation-{name}"));
        let spec = fixture(&format!("config-run/{spec_name}"));
        AppService::run_model_report(&ModelReportRequest {
            config: &config,
            spec: Some(&spec),
            out: Some(&out),
        })
        .expect("the model report succeeds");
        let csv = String::from_utf8(
            fs::read(out.join("model").join("events.csv")).expect("events.csv is readable"),
        )
        .expect("events.csv is UTF-8");
        let mut lines = csv.lines();
        lines.next();
        codes.push(
            lines
                .map(|line| {
                    line.split(',')
                        .nth(2)
                        .expect("an event_code column")
                        .parse::<u16>()
                        .expect("a numeric event code")
                })
                .collect::<BTreeSet<_>>(),
        );
    }
    assert!(codes[0].contains(&8), "the RSI threshold event is missing");
    assert!(codes[1].contains(&9), "the EMA pair event is missing");
    assert!(
        codes[0].is_disjoint(&codes[1]),
        "the two active-event selections overlap"
    );
}
