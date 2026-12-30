//! Simulation command output tests.

use serde_json::json;

use crate::cases::assertions::{assert_success, body};
use crate::support::{Fixture, digest};

#[test]
fn simulation_list_prints_sorted_rows() {
    let fixture = Fixture::start();
    let output = fixture.run(&["simulation", "list", "--status", "draft"]);
    assert_success(&output);
    assert_eq!(
        body(&output),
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
    assert_eq!(body(&output), "sim_id: sim-3\n");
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
        body(&output),
        "{\"end\":120,\"index\":0,\"start\":0,\"timeframe_secs\":900}\n{\"end\":240,\"index\":1,\"start\":121,\"timeframe_secs\":900}\n"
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
    assert_eq!(body(&output), "mark_id: mark-1\n");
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
    let text = body(&marks);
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
    assert!(body(&oracle).contains("\"origin\":\"oracle\""));
}

#[test]
fn simulation_show_prints_the_recorded_detail() {
    let fixture = Fixture::start();
    let show = fixture.run(&["simulation", "show", "sim-1"]);
    assert_success(&show);
    let text = body(&show);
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
        "model_version: model:price-core@2026-12-12",
        "registry_version: 2026-12-12.2",
        "partition: strategy_dev",
        "timeframe_secs: 900",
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
        body(&check),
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
        body(&decide),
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
        body(&output),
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

#[test]
fn simulation_series_prints_the_numbered_candle_table() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "simulation",
        "series",
        "sim-1",
        "--chart",
        "0",
        "--candles",
        "100",
        "--context-bars",
        "50",
    ]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("series: sim_id=sim-1 chart=0 timeframe_secs=900 window_bars=2 context_bars=1 marking=10..11 context=9..12"), "{text}");
    assert!(text.contains("bar absolute_bar time context markable open high low close volume ema_fast ema_mid ema_slow panel"), "{text}");
    assert!(
        text.contains("9 9 2026-11-14T09:45:00Z true false 0.5 1.0 0.4 0.8 5.0 0.7 0.8 0.9 50.0"),
        "{text}"
    );
    assert!(
        text.contains("0 10 2026-11-14T10:00:00Z false true 1.0 2.0 0.5 1.5 10.0 1.5 1.5 1.5 55.0"),
        "{text}"
    );
    let request = fixture.last_request();
    assert_eq!(request.path, "/simulation/runs/sim-1/windows/0/series");
    assert_eq!(
        request.query.get("candles").map(String::as_str),
        Some("100")
    );
    assert_eq!(
        request.query.get("context_bars").map(String::as_str),
        Some("50")
    );
}

#[test]
fn simulation_chart_downloads_the_server_svg_and_prints_its_ranges() {
    let fixture = Fixture::start();
    let directory = fixture.home().join("charts");
    let target = directory.join("chart.svg");
    let output = fixture.run(&[
        "simulation",
        "chart",
        "sim-1",
        "--chart",
        "0",
        "--candles",
        "100",
        "--context-bars",
        "10",
        "--origin",
        "all",
        "--out",
        target.to_str().expect("utf8 path"),
    ]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("timeframe_secs: 900"), "{text}");
    assert!(text.contains("marking_start: 10"), "{text}");
    assert!(text.contains("marking_end: 11"), "{text}");
    assert!(text.contains("path: "), "{text}");
    let written = std::fs::read_to_string(&target).expect("the chart file");
    assert!(written.contains("data-absolute-bar=\"10\""));
    let chart_request = fixture
        .requests()
        .into_iter()
        .find(|request| request.path.ends_with("/chart.svg"))
        .expect("the chart request");
    assert_eq!(
        chart_request.query.get("candles").map(String::as_str),
        Some("100")
    );
    assert_eq!(
        chart_request.query.get("context_bars").map(String::as_str),
        Some("10")
    );
    assert_eq!(
        chart_request.query.get("origin").map(String::as_str),
        Some("all")
    );
}

#[test]
fn simulation_chart_stdout_prints_only_the_svg() {
    let fixture = Fixture::start();
    let output = fixture.run(&["simulation", "chart", "sim-1", "--chart", "0", "--stdout"]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.starts_with("<?xml"));
    assert!(text.contains("<svg"));
    assert!(!text.contains("timeframe_secs:"));
    let plain = fixture.run(&[
        "--plain",
        "simulation",
        "chart",
        "sim-1",
        "--chart",
        "0",
        "--stdout",
    ]);
    assert_success(&plain);
    assert_eq!(
        body(&plain),
        text,
        "--plain must not transliterate raw SVG stdout"
    );
}

#[test]
fn simulation_chart_rejects_stdout_with_json() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "--json",
        "simulation",
        "chart",
        "sim-1",
        "--chart",
        "0",
        "--stdout",
    ]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("cannot be combined with --json"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fixture.requests().len(), 0);
}

#[test]
fn simulation_bounds_match_the_contract() {
    let fixture = Fixture::start();
    for args in [
        vec![
            "simulation",
            "chart",
            "sim-1",
            "--chart",
            "0",
            "--context-bars",
            "10001",
            "--stdout",
        ],
        vec!["simulation", "exit-lab", "sim-1", "--horizon-bars", "0"],
        vec!["simulation", "exit-lab", "sim-1", "--horizon-bars", "10001"],
    ] {
        let output = fixture.run(&args);
        assert!(!output.status.success(), "{args:?}");
        assert_eq!(fixture.requests().len(), 0, "{args:?}");
    }
}

#[test]
fn simulation_meta_prints_rows_cells_and_the_underpowered_verdict() {
    let fixture = Fixture::start();
    let output = fixture.run(&["simulation", "meta", "sim-1", "--origin", "human"]);
    assert_success(&output);
    let text = body(&output);
    assert!(
        text.contains(
            "meta: sim_id=sim-1 timeframe_secs=900 horizon_bars=20 min_cell=30 origin=human"
        ),
        "{text}"
    );
    assert!(
        text.contains("label_window: 2018-01-01T00:00:00Z..2019-12-31T23:59:59Z"),
        "{text}"
    );
    assert!(
        text.contains("row chart=w001 chart_index=0 bar=10 window_bar=0 side=long quality=good"),
        "{text}"
    );
    assert!(
        text.contains("cell side=long ema_stack=bull atr_bucket=ge1 n=1"),
        "{text}"
    );
    assert!(text.contains("candidate: none"), "{text}");
    assert!(text.contains("check: none"), "{text}");
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("origin")
            .map(String::as_str),
        Some("human")
    );
}

#[test]
fn simulation_chart_requires_a_local_target() {
    let fixture = Fixture::start();
    let output = fixture.run(&["simulation", "chart", "sim-1", "--chart", "0"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--out or --stdout is required"));
    assert_eq!(fixture.requests().len(), 0);
}

#[test]
fn simulation_export_saves_the_server_review_pdf_and_prints_the_receipt() {
    let fixture = Fixture::start();
    let expected_pdf = crate::support::fixture_pdf();
    let target = fixture.home().join("review.pdf");
    let output = fixture.run(&[
        "--json",
        "simulation",
        "export",
        "sim-1",
        "--format",
        "pdf",
        "--out",
        target.to_str().expect("utf8 path"),
    ]);
    assert_success(&output);
    let value: serde_json::Value = serde_json::from_str(&body(&output)).expect("receipt JSON");
    assert_eq!(value["kind"], "simulation_review");
    assert_eq!(value["source_id"], "sim-1");
    assert_eq!(
        value["document_schema"],
        "quantrule.simulation-review-document/v1"
    );
    assert_eq!(value["filename"], "simulation-review.pdf");
    assert_eq!(value["bytes"], expected_pdf.len());
    assert_eq!(value["saved_to"], target.to_str().expect("utf8 path"));
    assert_eq!(std::fs::read(&target).expect("the pdf"), expected_pdf);
    let request = fixture.last_request();
    assert_eq!(request.path, "/simulation/runs/sim-1/review.pdf");
    assert!(request.query.is_empty());

    let missing = fixture.run(&["simulation", "export", "sim-1", "--format", "pdf"]);
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("--out is required"));
}

#[test]
fn simulation_email_sends_to_self_and_previews() {
    let fixture = Fixture::start();
    let sent = fixture.run(&["simulation", "email", "sim-1"]);
    assert_success(&sent);
    let rendered = body(&sent);
    assert!(rendered.starts_with(
        "sent: true\nrecipient: operator@quantrule.test\nemail_id: email-sim-1\n\
         sent_at: 2026-12-06T12:00:00Z\nreason: none\nmessage_bytes: 2048\nattachments: 1\n"
    ));
    assert!(rendered.contains(
        "attachment: name=simulation-review.pdf kind=simulation_review_pdf content_type=application/pdf bytes=1024"
    ));
    let request = fixture.last_request();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/simulation/runs/sim-1/email");

    let preview = fixture.run(&["simulation", "email", "preview", "sim-1"]);
    assert_success(&preview);
    let rendered = body(&preview);
    assert!(rendered.starts_with(
        "document_kind: simulation_review\nsource_id: sim-1\nbaseline_id: none\n\
         recipient: operator@quantrule.test\n\
         subject: QuantRule simulation review sim-1\n\
         message_bytes: 2048\nalready_sent: false\nattachments: 1\n"
    ));
    assert!(rendered.contains(
        "attachment: name=simulation-review.pdf kind=simulation_review_pdf content_type=application/pdf bytes=1024"
    ));
    assert!(rendered.ends_with("body:\n  Simulation review fixture body.\n"));
    let request = fixture.last_request();
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, "/simulation/runs/sim-1/email/preview");
}
