//! Simulation command output tests.

use serde_json::json;

use crate::cases::assertions::{assert_success, stdout};
use crate::support::{Fixture, digest};

#[test]
fn simulation_list_prints_sorted_rows() {
    let fixture = Fixture::start();
    let output = fixture.run(&["simulation", "list", "--status", "draft"]);
    assert_success(&output);
    assert_eq!(
        stdout(&output),
        "simulations: 2\nsim-1 status=draft windows=3 marks=0 premise=first\n\
         sim-2 status=marking windows=4 marks=2 premise=second\n"
    );
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("status")
            .map(String::as_str),
        Some("draft")
    );
}

#[test]
fn simulation_create_sends_the_contract_body() {
    let fixture = Fixture::start();
    let bundle = digest('1');
    let output = fixture.run(&[
        "simulation",
        "create",
        "--premise",
        "a higher low holds",
        "--bundle",
        &bundle,
        "--inputs",
        "EMA stack and RSI zone",
        "--seed",
        "7",
        "--criteria",
        "good entry within five bars",
    ]);
    assert_success(&output);
    assert_eq!(stdout(&output), "sim_id: sim-3\n");
    assert_eq!(
        fixture.last_request().json(),
        json!({
            "premise": "a higher low holds",
            "bundle": bundle,
            "inputs": "EMA stack and RSI zone",
            "seed": 7,
            "criteria": "good entry within five bars",
        })
    );
}

#[test]
fn simulation_create_omits_optional_inputs_like_the_browser() {
    let fixture = Fixture::start();
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/client-parity/simulation-create-minimal.json"
    ))
    .expect("the shared minimal create fixture is JSON");
    let bundle = expected["bundle"].as_str().expect("bundle");
    let output = fixture.run(&[
        "simulation",
        "create",
        "--premise",
        expected["premise"].as_str().expect("premise"),
        "--bundle",
        bundle,
        "--seed",
        "7",
        "--criteria",
        expected["criteria"].as_str().expect("criteria"),
    ]);
    assert_success(&output);
    assert_eq!(fixture.last_request().json(), expected);
    assert!(
        !String::from_utf8_lossy(&fixture.last_request().body).contains("inputs"),
        "the shell must omit an optional input"
    );
}

#[test]
fn simulation_windows_prints_the_gateway_selection() {
    let fixture = Fixture::start();
    let output = fixture.run(&["simulation", "windows", "sim-1"]);
    assert_success(&output);
    assert_eq!(
        stdout(&output),
        "{\"sim_id\":\"sim-1\",\"windows\":[{\"end\":120,\"start\":0,\"window\":1},{\"end\":240,\"start\":121,\"window\":2}]}\n"
    );
    assert_eq!(
        fixture.last_request().path,
        "/simulation/runs/sim-1/windows"
    );
}

#[test]
fn simulation_mark_sends_every_mark_field() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "simulation",
        "mark",
        "sim-1",
        "--chart",
        "w1",
        "--bar",
        "12",
        "--action",
        "entry",
        "--quality",
        "good",
        "--side",
        "long",
        "--note",
        "higher low",
    ]);
    assert_success(&output);
    assert_eq!(stdout(&output), "mark_id: mark-1\n");
    assert_eq!(
        fixture.last_request().json(),
        json!({
            "chart": "w1",
            "bar": 12,
            "action": "entry",
            "quality": "good",
            "side": "long",
            "note": "higher low",
        })
    );
}

#[test]
fn simulation_marks_and_oracle_print_their_records() {
    let fixture = Fixture::start();
    let marked = fixture.run(&[
        "simulation",
        "mark",
        "sim-1",
        "--chart",
        "w1",
        "--bar",
        "12",
        "--action",
        "entry",
        "--quality",
        "good",
        "--side",
        "long",
    ]);
    assert_success(&marked);

    let marks = fixture.run(&["simulation", "marks", "sim-1", "--origin", "human"]);
    assert_success(&marks);
    let text = stdout(&marks);
    assert!(text.contains("\"mark_id\":\"mark-1\""), "{text}");
    assert!(text.contains("\"origin\":\"human\""), "{text}");
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("origin")
            .map(String::as_str),
        Some("human")
    );

    let oracle = fixture.run(&["simulation", "oracle", "sim-1"]);
    assert_success(&oracle);
    assert!(stdout(&oracle).contains("\"origin\":\"oracle\""));
}

#[test]
fn simulation_show_prints_the_recorded_detail() {
    let fixture = Fixture::start();
    let show = fixture.run(&["simulation", "show", "sim-1"]);
    assert_success(&show);
    let text = stdout(&show);
    for expected in [
        "sim_id: sim-1",
        "status: draft",
        "premise: first",
        "bundle: ",
        "inputs: context inputs",
        "inputs_digest: ",
        "seed: 7",
        "criteria: min_events=30",
        "data_version: ",
        "model_version: M1.3",
        "registry_version: 2026-11-10.2",
        "partition: strategy_dev",
        "created_at: 2026-11-14T10:00:00Z",
        "counts: windows=3 marked_windows=0 human_marks=0 oracle_marks=0",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

#[test]
fn simulation_check_and_decide_print_the_gateway_result() {
    let fixture = Fixture::start();
    let check = fixture.run(&["simulation", "check", "sim-1"]);
    assert_success(&check);
    assert_eq!(
        stdout(&check),
        "check: survives\nevent: signal.ema_pair_cross (149)\nfrom: \"2018-01-01\"\nto: \"2022-12-31\"\ncost_bps: 6.0\ncontrol_mode: \"event\"\nevents: 31\nmean_net: 0.01\nhit_rate: 0.6\ncontrol: 60\ncontrol_mean_net: 0.0\ncontrol_hit_rate: 0.5\npositive_half_years: 3\npassed: true\nside long: survives filter={\"atr_bucket\":\"ge1\"}\n"
    );

    let decide = fixture.run(&[
        "simulation",
        "decide",
        "sim-1",
        "test",
        "--note",
        "looks stable",
    ]);
    assert_success(&decide);
    assert_eq!(
        stdout(&decide),
        "{\"decision\":\"test\",\"note\":\"looks stable\",\"sim_id\":\"sim-1\"}\n"
    );
    assert_eq!(
        fixture.last_request().json(),
        json!({ "decision": "test", "note": "looks stable" })
    );
}

#[test]
fn simulation_exit_lab_prints_the_comparison_and_sends_the_options() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "simulation",
        "exit-lab",
        "sim-1",
        "--horizon-bars",
        "40",
        "--cost-bps",
        "2.5",
    ]);
    assert_success(&output);
    assert_eq!(
        stdout(&output),
        "sim_id: sim-1\nhorizon_bars: 60\ncost_bps: 6.0\n\
         label_window: 2024-01-01T00:00:00Z..2024-01-02T00:00:00Z\n\
         check_window: 2024-01-03T00:00:00Z..2024-01-04T00:00:00Z\n\
         label_entries: 2\ncheck_entries: 3\n\
         label side=long rule=fixed_2r n=2 mean_return=0.0123 hit_rate=0.5 mean_captured=0.4\n\
         check side=short rule=time n=3 mean_return=-0.004 hit_rate=0.3333 mean_captured=none\n\
         claim: descriptive exit comparison; no edge claim\n"
    );
    let request = fixture.last_request();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/simulation/runs/sim-1/exit-lab");
    let body: serde_json::Value = serde_json::from_slice(&request.body).expect("a JSON body");
    assert_eq!(body["horizon_bars"], serde_json::json!(40));
    assert_eq!(body["cost_bps"], serde_json::json!(2.5));
    assert!(body.get("target_atr").is_none());
}

#[test]
fn simulation_exit_lab_rejects_a_non_numeric_option_before_the_gateway() {
    let fixture = Fixture::start();
    let output = fixture.run(&["simulation", "exit-lab", "sim-1", "--cost-bps", "cheap"]);
    assert!(!output.status.success());
    assert_eq!(fixture.requests().len(), 0);
}
