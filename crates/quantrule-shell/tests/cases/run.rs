//! Run command output tests.

use std::fs;

use serde_json::{Value, json};

use crate::cases::assertions::{assert_failure, assert_success, body, stderr, stdout};
use crate::support::{Fixture, canonical_digest, data_version, digest, run_id};

#[test]
fn run_submit_sends_the_contract_body() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "submit", &data_version(), "cfg_abc"]);
    assert_success(&output);
    assert_eq!(
        body(&output),
        format!("run_id: {}\nstatus: queued\ncreated: true\n", run_id())
    );
    let request = fixture.last_request();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/runs");
    assert_eq!(
        request.json(),
        json!({ "data_version": data_version(), "config_id": "cfg_abc" })
    );
}

#[test]
fn run_submit_sends_the_optional_model_artifact() {
    let fixture = Fixture::start();
    let artifact = digest('9');
    let output = fixture.run(&[
        "run",
        "submit",
        &data_version(),
        "cfg_abc",
        "--model-artifact",
        &artifact,
    ]);
    assert_success(&output);
    let request = fixture.last_request();
    assert_eq!(request.path, "/runs");
    assert_eq!(
        request.json(),
        json!({
            "data_version": data_version(),
            "config_id": "cfg_abc",
            "model_artifact_id": artifact,
        })
    );
}

#[test]
fn run_analysis_prints_the_rich_report_and_a_stable_section_filter() {
    let fixture = Fixture::start();
    let full = fixture.run(&["run", "analysis", &run_id()]);
    assert_success(&full);
    let header = stdout(&full);
    assert!(
        header.starts_with("QUANTRULE / Runs / run analysis"),
        "{header}"
    );
    assert!(header.contains("PROFILE              default"), "{header}");
    assert!(header.contains("quantrule run charts"), "{header}");
    assert!(header.contains("HELP    help metrics"), "{header}");
    let text = body(&full);
    assert!(text.starts_with("  STATUS"), "{text}");
    assert!(text.contains("HEADLINE"), "{text}");
    assert!(text.contains("TOTAL RETURN"), "{text}");
    assert!(text.contains("12.40%"), "{text}");
    assert!(
        text.contains('▁') || text.contains('▂') || text.contains('▃'),
        "the sparkline is missing: {text}"
    );

    let summary = fixture.run(&["run", "analysis", &run_id(), "--section", "summary"]);
    assert_success(&summary);
    let summary_text = body(&summary);
    assert!(summary_text.contains("HEADLINE"), "{summary_text}");
    assert!(summary_text.contains("ROBUSTNESS"), "{summary_text}");
    assert!(
        !summary_text.contains("TRADE PERFORMANCE"),
        "{summary_text}"
    );

    let risk = fixture.run(&["run", "analysis", &run_id(), "--section", "risk"]);
    assert_success(&risk);
    let risk_text = body(&risk);
    assert!(risk_text.contains("RISK"), "{risk_text}");
    assert!(!risk_text.contains("HEADLINE"), "{risk_text}");
    assert!(!risk_text.contains("NET COSTS"), "{risk_text}");

    let json = fixture.run(&["--json", "run", "analysis", &run_id()]);
    assert_success(&json);
    let parsed: Value = serde_json::from_str(body(&json).trim()).expect("analysis JSON");
    let shared: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/client-parity/analysis.json"
    ))
    .expect("the shared analysis fixture");
    assert_eq!(
        parsed, shared,
        "the shell does not print the shared analysis fixture"
    );

    let again = fixture.run(&["run", "analysis", &run_id()]);
    assert_eq!(
        body(&full),
        body(&again),
        "the analysis rendering is not byte-identical"
    );
}

#[test]
fn run_charts_extracts_the_gallery_and_writes_a_safe_index() {
    let fixture = Fixture::start();
    fs::create_dir_all(fixture.home()).expect("the fixture home");
    let directory = fixture.home().join("charts");
    let output = fixture.run_in(fixture.home(), &["run", "charts", &run_id(), "charts"]);
    assert_success(&output);
    let header = stdout(&output);
    assert!(
        header.starts_with("QUANTRULE / Runs / run charts"),
        "{header}"
    );
    assert!(header.contains("PROFILE              default"), "{header}");
    let text = body(&output);
    assert!(
        text.starts_with(&format!("run_id: {}\n", run_id())),
        "{text}"
    );
    assert!(text.contains("WRITTEN"), "{text}");
    assert!(text.contains("DIRECTORY"), "{text}");
    assert!(text.contains("index.html"), "{text}");
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/charts.zip", run_id())
    );
    let index = fs::read_to_string(directory.join("index.html")).expect("the gallery index");
    assert!(index.contains("href=\"equity.svg\""), "{index}");
    assert!(index.contains("Equity"), "{index}");
    assert!(index.contains("Published equity"), "{index}");
    assert!(!index.contains("manifest.json\""), "{index}");
    for name in ["equity.svg", "manifest.json", "README.txt"] {
        assert!(directory.join(name).is_file(), "{name} was not extracted");
    }
}

#[test]
fn run_charts_leaves_no_folder_when_the_archive_is_refused() {
    let fixture = Fixture::start();
    fs::create_dir_all(fixture.home()).expect("the fixture home");
    let directory = fixture.home().join("refused-charts");
    let path = format!("/runs/{}/charts.zip", run_id());
    fixture.fail_next("GET", &path, 404, 1);
    let output = fixture.run_in(
        fixture.home(),
        &["run", "charts", &run_id(), "refused-charts"],
    );
    assert_failure(&output);
    assert!(!directory.exists(), "a refused archive left a folder");
    let leftovers: Vec<_> = fs::read_dir(fixture.home())
        .expect("the fixture home")
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with(".refused-charts.charts-")
        })
        .collect();
    assert!(
        leftovers.is_empty(),
        "a refused archive left a staging folder"
    );
}

#[test]
fn run_charts_refuses_unsafe_target_paths_before_any_request() {
    let fixture = Fixture::start();
    fs::create_dir_all(fixture.home()).expect("the fixture home");
    let absolute = fixture.home().join("absolute-charts");
    let absolute = absolute.to_str().expect("the directory is UTF-8");
    for target in [".", "..", "/", absolute, "nested/../charts"] {
        let output = fixture.run_in(fixture.home(), &["run", "charts", &run_id(), target]);
        assert_failure(&output);
        assert!(
            fixture.requests().is_empty(),
            "unsafe target {target:?} reached the gateway"
        );
    }
    assert!(
        !fixture.home().join("absolute-charts").exists(),
        "a refused absolute target was created"
    );
}

#[test]
fn run_charts_refuses_an_existing_non_empty_target_and_preserves_its_files() {
    let fixture = Fixture::start();
    fs::create_dir_all(fixture.home()).expect("the fixture home");
    let existing = fixture.home().join("existing");
    fs::create_dir_all(&existing).expect("the existing directory");
    fs::write(existing.join("keep.txt"), "keep").expect("the sentinel file");
    let output = fixture.run_in(fixture.home(), &["run", "charts", &run_id(), "existing"]);
    assert_failure(&output);
    assert!(
        fixture.requests().is_empty(),
        "an existing non-empty target reached the gateway"
    );
    assert_eq!(
        fs::read_to_string(existing.join("keep.txt")).expect("the sentinel file"),
        "keep"
    );
    assert!(!existing.join("index.html").exists());

    let file_target = fixture.home().join("not-a-directory");
    fs::write(&file_target, "keep").expect("the file target");
    let output = fixture.run_in(
        fixture.home(),
        &["run", "charts", &run_id(), "not-a-directory"],
    );
    assert_failure(&output);
    assert_eq!(
        fs::read_to_string(&file_target).expect("the file target"),
        "keep"
    );
}

#[test]
fn run_charts_accepts_an_empty_target_directory() {
    let fixture = Fixture::start();
    fs::create_dir_all(fixture.home()).expect("the fixture home");
    let empty = fixture.home().join("empty-charts");
    fs::create_dir(&empty).expect("the empty directory");
    let output = fixture.run_in(
        fixture.home(),
        &["run", "charts", &run_id(), "empty-charts"],
    );
    assert_success(&output);
    assert!(empty.join("index.html").is_file());
    assert!(empty.join("equity.svg").is_file());
}

#[test]
fn run_status_prints_stages_provenance_artifacts_and_digest() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "status", &run_id()]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.starts_with(&format!("run_id: {}\nstatus: succeeded\n", run_id())));
    assert!(text.contains("stage data: done 1200ms"));
    assert!(text.contains("stage evidence: done 120ms"));
    assert!(text.contains(&format!("digest: {}", canonical_digest())));
    assert!(text.ends_with("error: none\n"));
}

#[test]
fn run_list_passes_the_filters_and_sorts_the_rows() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "list", "--status", "succeeded", "--limit", "5"]);
    assert_success(&output);
    assert_eq!(
        body(&output),
        format!(
            "runs: 1\n{} status=succeeded config=cfg_abc data={} submitted=2026-11-13T12:00:00Z elapsed=1200ms\n",
            run_id(),
            data_version()
        )
    );
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("status")
            .map(String::as_str),
        Some("succeeded")
    );
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("limit")
            .map(String::as_str),
        Some("5")
    );
}

#[test]
fn run_fetch_writes_every_artifact_and_verifies_its_digest() {
    let fixture = Fixture::start();
    let directory = fixture.home().join("artifacts");
    let output = fixture.run(&[
        "run",
        "fetch",
        &run_id(),
        directory.to_str().expect("UTF-8 path"),
    ]);
    assert_success(&output);
    let written = fs::read(directory.join("results.json")).expect("the artifact is written");
    assert_eq!(written, b"{\"ok\":true}\n");
    let text = body(&output);
    assert!(text.contains("artifact results.json: bytes="));
    assert!(text.contains("written="));
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/artifacts/results.json", run_id())
    );
}

#[test]
fn run_fetch_retries_a_transient_artifact_status() {
    let fixture = Fixture::start();
    let path = format!("/runs/{}/artifacts/results.json", run_id());
    fixture.fail_next("GET", &path, 503, 1);
    let directory = fixture.home().join("retried-artifacts");
    let output = fixture.run(&[
        "run",
        "fetch",
        &run_id(),
        directory.to_str().expect("UTF-8 path"),
    ]);
    assert_success(&output);
    assert_eq!(
        fs::read(directory.join("results.json")).expect("the artifact is written"),
        b"{\"ok\":true}\n"
    );
    assert_eq!(
        fixture
            .requests()
            .into_iter()
            .filter(|request| request.path == path)
            .count(),
        2,
        "the artifact download did not retry the documented transient status"
    );
}

#[test]
fn run_fetch_attempts_a_retryable_download_three_times() {
    let fixture = Fixture::start();
    let path = format!("/runs/{}/artifacts/results.json", run_id());
    fixture.fail_next("GET", &path, 503, 3);
    let directory = fixture.home().join("failed-artifacts");
    let output = fixture.run(&[
        "run",
        "fetch",
        &run_id(),
        directory.to_str().expect("UTF-8 path"),
    ]);
    assert_failure(&output);
    assert_eq!(
        fixture
            .requests()
            .into_iter()
            .filter(|request| request.path == path)
            .count(),
        3,
        "the artifact download must use the documented three attempts"
    );
    assert!(!directory.join("results.json").exists());
    assert!(!directory.join(".results.json.part").exists());
}

#[test]
fn run_fetch_streams_an_artifact_larger_than_ten_megabytes() {
    let bytes: Vec<u8> = (0..18 * 1024 * 1024)
        .map(|index| (index % 251) as u8)
        .collect();
    let fixture = Fixture::start_with_artifact(bytes.clone());
    let directory = fixture.home().join("large-artifacts");
    let output = fixture.run(&[
        "run",
        "fetch",
        &run_id(),
        directory.to_str().expect("UTF-8 path"),
    ]);
    assert_success(&output);
    let written = fs::read(directory.join("results.json")).expect("the artifact is written");
    assert_eq!(written.len(), bytes.len());
    assert_eq!(written, bytes);
    let text = body(&output);
    assert!(text.contains("artifact results.json: bytes="));
    assert!(!directory.join(".results.json.part").exists());
}

#[test]
fn run_fetch_refuses_a_mismatched_artifact_and_leaves_no_partial_file() {
    let declared = vec![0x11; 100];
    let served = vec![0x22; 200];
    let fixture = Fixture::start_with_mismatched_artifact(declared, served);
    let directory = fixture.home().join("mismatched-artifacts");
    let output = fixture.run(&[
        "run",
        "fetch",
        &run_id(),
        directory.to_str().expect("UTF-8 path"),
    ]);
    assert_failure(&output);
    assert!(stderr(&output).contains("refused"));
    assert!(!directory.join("results.json").exists());
    assert!(!directory.join(".results.json.part").exists());
}

#[test]
fn run_cancel_prints_the_new_state() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "cancel", &run_id()]);
    assert_success(&output);
    assert!(body(&output).contains("status: cancelled"));
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/cancel", run_id())
    );
}

#[test]
fn run_lineage_prints_the_recorded_reference_set() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "lineage", &run_id()]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains(&format!("run_id: {}\n", run_id())), "{text}");
    assert!(text.contains("references: 3\n"), "{text}");
    assert!(
        text.contains("reference 0: kind=model_artifact id="),
        "{text}"
    );
    assert!(
        text.contains("reference 1: kind=strategy_pack id="),
        "{text}"
    );
    assert!(text.contains("pack_name=parity-pack"), "{text}");
    assert!(
        text.contains("reference 2: kind=signal_artifact id="),
        "{text}"
    );
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/lineage", run_id())
    );
}

#[test]
fn run_report_prints_the_published_metrics_and_months() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "report", &run_id()]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("available: true"), "{text}");
    assert!(text.contains("total_return: 0.02"), "{text}");
    assert!(text.contains("profit_factor: 2"), "{text}");
    assert!(text.contains("monthly 2026-12: 0.02"), "{text}");
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/report", run_id())
    );
}

#[test]
fn run_email_prints_the_receipt_and_posts() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "email", &run_id()]);
    assert_success(&output);
    let rendered = body(&output);
    assert!(rendered.starts_with(
        "sent: true\nrecipient: operator@quantrule.test\nemail_id: email-1\n\
         sent_at: 2026-12-06T12:00:00Z\nreason: none\nmessage_bytes: 2048\nattachments: 1\n"
    ));
    assert!(rendered.contains(
        "attachment: name=run-report.pdf kind=run_report_pdf content_type=application/pdf bytes=1024"
    ));
    let request = fixture.last_request();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, format!("/runs/{}/email", run_id()));
}

#[test]
fn run_email_preview_prints_the_attachment_plan_and_gets() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "email", "preview", &run_id()]);
    assert_success(&output);
    let rendered = body(&output);
    assert!(rendered.starts_with(&format!(
        "document_kind: run_report\nsource_id: {}\nbaseline_id: none\n\
         recipient: operator@quantrule.test\n\
         subject: QuantRule run {} succeeded\n\
         message_bytes: 2048\nalready_sent: false\nattachments: 1\n",
        run_id(),
        run_id()
    )));
    assert!(rendered.contains(
        "attachment: name=run-report.pdf kind=run_report_pdf content_type=application/pdf bytes=1024"
    ));
    assert!(rendered.contains("included=true reason=none"));
    assert!(rendered.ends_with("body:\n  QuantRule run fixture body.\n"));
    let request = fixture.last_request();
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, format!("/runs/{}/email/preview", run_id()));

    let json = fixture.run(&["--json", "run", "email", "preview", &run_id()]);
    assert_success(&json);
    let value: Value = serde_json::from_str(&body(&json)).expect("preview JSON");
    assert_eq!(value["document_kind"], json!("run_report"));
    assert_eq!(value["attachments"][0]["kind"], json!("run_report_pdf"));
}

#[test]
fn run_report_json_prints_the_report_object() {
    let fixture = Fixture::start();
    let output = fixture.run(&["--json", "run", "report", &run_id()]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&body(&output)).expect("report JSON");
    assert_eq!(value["available"], json!(true));
    assert_eq!(value["metrics"]["total_return"], json!(0.02));
    assert_eq!(value["metrics"]["monthly_returns"][0]["month"], json!(12));
}

#[test]
fn run_trades_prints_the_published_rows_and_passes_the_limit() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "trades", &run_id(), "--limit", "5"]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("available: true"), "{text}");
    assert!(text.contains("total: 1"), "{text}");
    assert!(text.contains("trade 1: side=long"), "{text}");
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/trades", run_id())
    );
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("limit")
            .map(String::as_str),
        Some("5")
    );
}

#[test]
fn run_trades_accepts_the_contract_maximum() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "trades", &run_id(), "--limit", "500"]);
    assert_success(&output);
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("limit")
            .map(String::as_str),
        Some("500")
    );

    let maximum = fixture.run(&["run", "trades", &run_id(), "--limit", "1000"]);
    assert_success(&maximum);
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("limit")
            .map(String::as_str),
        Some("1000")
    );

    let refused = fixture.run(&["run", "trades", &run_id(), "--limit", "1001"]);
    assert_failure(&refused);
    assert!(
        stderr(&refused).contains("1 and 1000"),
        "{}",
        stderr(&refused)
    );
}

#[test]
fn run_equity_prints_the_published_series() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "equity", &run_id()]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("points: 2"), "{text}");
    assert!(text.contains("equity 2023-11-15T22:13:20Z:"), "{text}");
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/equity", run_id())
    );
}

#[test]
fn run_trades_json_prints_the_contract_shape() {
    let fixture = Fixture::start();
    let output = fixture.run(&["--json", "run", "trades", &run_id()]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&body(&output)).expect("trades JSON");
    assert_eq!(value["trades"][0]["exit_reason"], json!("target"));
    assert_eq!(value["limit"], json!(100));
}

#[test]
fn run_compare_prints_the_candidate_baseline_and_delta() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "compare", &run_id(), &digest('e')]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("available: true"), "{text}");
    assert!(text.contains("metric total_return:"), "{text}");
    assert!(text.contains("delta=0.01"), "{text}");
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/compare", run_id())
    );
    assert_eq!(
        fixture
            .last_request()
            .query
            .get("baseline")
            .map(String::as_str),
        Some(digest('e').as_str())
    );
}

#[test]
fn run_export_prints_markdown_and_csv_from_the_published_report() {
    let fixture = Fixture::start();
    let markdown = fixture.run(&["run", "export", &run_id(), "--format", "markdown"]);
    assert_success(&markdown);
    // Git on Windows may check the shared fixture out with CRLF while the
    // shell writes its deterministic LF text to a pipe; normalize only the
    // checkout line endings before comparing.
    let expected =
        include_str!("../../../../tests/fixtures/report-export/report.md").replace("\r\n", "\n");
    assert_eq!(
        body(&markdown),
        expected,
        "the shell Markdown report drifted from the shared fixture"
    );
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/report", run_id())
    );

    let csv = fixture.run(&["run", "export", &run_id(), "--format", "csv"]);
    assert_success(&csv);
    let text = body(&csv);
    assert!(text.contains("field,value"), "{text}");
    assert!(text.contains("metric.total_return,0.02"), "{text}");
    assert!(text.contains("monthly.2026-12,0.02"), "{text}");
}

#[test]
fn run_export_json_prints_the_raw_report() {
    let fixture = Fixture::start();
    let output = fixture.run(&["--json", "run", "export", &run_id(), "--format", "markdown"]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&body(&output)).expect("report JSON");
    assert_eq!(value["metrics"]["total_return"], json!(0.02));
}

#[test]
fn run_export_requires_a_format() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "export", &run_id()]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--format is required"));
    assert!(fixture.requests().is_empty());
}

#[test]
fn run_export_pdf_saves_server_bytes_and_prints_the_receipt() {
    let fixture = Fixture::start();
    let expected_pdf = crate::support::fixture_pdf();
    let expected_sha = quantrule_api::Digest::sha256(&expected_pdf).to_string();
    let target = fixture.home().join("run-report.pdf");
    let output = fixture.run(&[
        "--json",
        "run",
        "export",
        &run_id(),
        "--format",
        "pdf",
        "--out",
        target.to_str().expect("utf8 path"),
    ]);
    assert_success(&output);
    let value: Value = serde_json::from_str(&body(&output)).expect("receipt JSON");
    assert_eq!(value["kind"], "run_report");
    assert_eq!(value["source_id"], run_id());
    assert_eq!(value["document_schema"], "quantrule.run-report-document/v1");
    assert_eq!(value["renderer_version"], "quantrule.pdf-renderer/v1");
    assert_eq!(value["sha256"], expected_sha);
    assert_eq!(value["bytes"], expected_pdf.len());
    assert_eq!(value["filename"], "run-report.pdf");
    assert_eq!(value["saved_to"], target.to_str().expect("utf8 path"));
    assert_eq!(std::fs::read(&target).expect("the pdf"), expected_pdf);
    let request = fixture.last_request();
    assert_eq!(request.path, format!("/runs/{}/report.pdf", run_id()));
    assert!(request.query.is_empty(), "the local path is never sent");
    assert!(
        !target
            .parent()
            .expect("parent")
            .join(".run-report.pdf.part")
            .exists()
    );

    let human = fixture.run(&[
        "run",
        "export",
        &run_id(),
        "--format",
        "pdf",
        "--out",
        target.to_str().expect("utf8 path"),
    ]);
    assert_success(&human);
    let text = body(&human);
    assert!(text.contains("kind: run_report"), "{text}");
    assert!(text.contains(&format!("sha256: {expected_sha}")), "{text}");
    assert!(text.contains("bytes: "), "{text}");
    assert!(text.contains("saved_to: "), "{text}");
}

#[test]
fn run_export_pdf_without_out_prints_raw_bytes_or_a_null_receipt() {
    let fixture = Fixture::start();
    let raw = fixture.run(&["run", "export", &run_id(), "--format", "pdf"]);
    assert_success(&raw);
    assert_eq!(raw.stdout, crate::support::fixture_pdf());
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/report.pdf", run_id())
    );

    let plain = fixture.run(&["--plain", "run", "export", &run_id(), "--format", "pdf"]);
    assert_success(&plain);
    assert_eq!(
        plain.stdout,
        crate::support::fixture_pdf(),
        "--plain must not transliterate binary PDF stdout"
    );

    let json = fixture.run(&["--json", "run", "export", &run_id(), "--format", "pdf"]);
    assert_success(&json);
    let value: Value = serde_json::from_str(&body(&json)).expect("receipt JSON");
    assert_eq!(value["kind"], "run_report");
    assert_eq!(value["saved_to"], Value::Null);
}

#[test]
fn run_export_text_with_out_writes_atomically_and_keeps_stdout_behavior() {
    let fixture = Fixture::start();
    let expected =
        include_str!("../../../../tests/fixtures/report-export/report.md").replace("\r\n", "\n");
    let target = fixture.home().join("report.md");
    let output = fixture.run(&[
        "run",
        "export",
        &run_id(),
        "--format",
        "markdown",
        "--out",
        target.to_str().expect("utf8 path"),
    ]);
    assert_success(&output);
    assert_eq!(
        std::fs::read_to_string(&target).expect("the markdown file"),
        expected
    );
    assert!(body(&output).contains("saved_to: "));
    assert_eq!(
        fixture.last_request().path,
        format!("/runs/{}/report", run_id())
    );

    let csv = fixture.home().join("report.csv");
    let output = fixture.run(&[
        "run",
        "export",
        &run_id(),
        "--format",
        "csv",
        "--out",
        csv.to_str().expect("utf8 path"),
    ]);
    assert_success(&output);
    let text = std::fs::read_to_string(&csv).expect("the csv file");
    assert!(text.contains("field,value"));
    assert!(text.contains("metric.total_return,0.02"));
}

#[test]
fn run_export_rejects_an_unknown_format_before_any_request() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "export", &run_id(), "--format", "html"]);
    assert_failure(&output);
    assert!(stderr(&output).contains("--format expects markdown, csv, or pdf"));
    assert!(fixture.requests().is_empty());
}

#[test]
fn run_annotate_and_annotations_print_the_append_only_history() {
    let fixture = Fixture::start();
    let first = fixture.run(&[
        "run",
        "annotate",
        &run_id(),
        "--note",
        "  the retest held  ",
        "--tags",
        "high-vol, retest, high-vol",
    ]);
    assert_success(&first);
    let text = body(&first);
    assert!(text.contains("version: 1"), "{text}");
    assert!(text.contains("note:   the retest held  "), "{text}");
    let request = fixture.last_request();
    assert_eq!(request.path, format!("/runs/{}/annotations", run_id()));
    assert_eq!(request.json()["note"], "  the retest held  ");
    assert_eq!(
        request.json()["tags"],
        json!(["high-vol", "retest", "high-vol"])
    );

    let second = fixture.run(&["run", "annotate", &run_id(), "--tags", "reviewed"]);
    assert_success(&second);
    let listed = fixture.run(&["run", "annotations", &run_id()]);
    assert_success(&listed);
    let text = body(&listed);
    assert!(text.contains("versions: 2"), "{text}");
    assert!(text.contains("version 2: owner=default"), "{text}");
    assert!(text.contains("version 1: owner=default"), "{text}");
}

#[test]
fn run_annotate_keeps_literal_global_flag_values() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "run",
        "annotate",
        &run_id(),
        "--note",
        "--json",
        "--tags",
        "--profile",
    ]);
    assert_success(&output);
    let request = fixture.last_request();
    assert_eq!(request.json()["note"], "--json");
    assert_eq!(request.json()["tags"], json!(["--profile"]));
    assert_eq!(request.header("x-quantrule-profile"), Some("default"));
}

#[test]
fn run_annotate_requires_a_note_or_tags() {
    let fixture = Fixture::start();
    let output = fixture.run(&["run", "annotate", &run_id()]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("--note or --tags"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(fixture.requests().is_empty());
}
