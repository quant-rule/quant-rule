//! Research command output tests.

use crate::cases::assertions::{assert_success, body};
use crate::support::Fixture;

#[test]
fn research_export_saves_the_server_comparison_pdf_with_its_baseline() {
    let fixture = Fixture::start();
    let expected_pdf = crate::support::fixture_pdf();
    let target = fixture.home().join("comparison.pdf");
    let output = fixture.run(&[
        "--json",
        "research",
        "export",
        "MODEL-2026-11-17-01",
        "--format",
        "pdf",
        "--baseline",
        "MODEL-2026-11-04-04..05",
        "--out",
        target.to_str().expect("utf8 path"),
    ]);
    assert_success(&output);
    let value: serde_json::Value = serde_json::from_str(&body(&output)).expect("receipt JSON");
    assert_eq!(value["kind"], "research_comparison");
    assert_eq!(value["source_id"], "MODEL-2026-11-17-01");
    assert_eq!(
        value["document_schema"],
        "quantrule.research-comparison-document/v1"
    );
    assert_eq!(value["filename"], "research-comparison.pdf");
    assert_eq!(value["bytes"], expected_pdf.len());
    assert_eq!(value["saved_to"], target.to_str().expect("utf8 path"));
    assert_eq!(std::fs::read(&target).expect("the pdf"), expected_pdf);
    let request = fixture.last_request();
    assert_eq!(
        request.path,
        "/research/runs/MODEL-2026-11-17-01/comparison.pdf"
    );
    assert_eq!(
        request.query.get("baseline").map(String::as_str),
        Some("MODEL-2026-11-04-04..05")
    );

    let human = fixture.run(&[
        "research",
        "export",
        "MODEL-2026-11-17-01",
        "--format",
        "pdf",
        "--out",
        target.to_str().expect("utf8 path"),
    ]);
    assert_success(&human);
    assert!(body(&human).contains("kind: research_comparison"));

    let wrong_format = fixture.run(&[
        "research",
        "export",
        "MODEL-2026-11-17-01",
        "--format",
        "csv",
        "--out",
        target.to_str().expect("utf8 path"),
    ]);
    assert!(!wrong_format.status.success());
    assert!(String::from_utf8_lossy(&wrong_format.stderr).contains("--format expects pdf"));
}

#[test]
fn research_email_sends_to_self_with_baseline_and_previews() {
    let fixture = Fixture::start();
    let id = "MODEL-2026-11-17-01";
    let baseline = "MODEL-2026-11-04-04..05";
    let sent = fixture.run(&["research", "email", id, "--baseline", baseline]);
    assert_success(&sent);
    let rendered = body(&sent);
    assert!(rendered.starts_with(
        "sent: true\nrecipient: operator@quantrule.test\nemail_id: email-research-1\n\
         sent_at: 2026-12-06T12:00:00Z\nreason: none\nmessage_bytes: 2048\nattachments: 1\n"
    ));
    assert!(rendered.contains(
        "attachment: name=research-comparison.pdf kind=research_comparison_pdf content_type=application/pdf bytes=1024"
    ));
    let request = fixture.last_request();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, format!("/research/runs/{id}/email"));
    assert_eq!(
        request.query.get("baseline").map(String::as_str),
        Some(baseline)
    );

    let preview = fixture.run(&["research", "email", "preview", id, "--baseline", baseline]);
    assert_success(&preview);
    let rendered = body(&preview);
    assert!(rendered.starts_with(&format!(
        "document_kind: research_comparison\nsource_id: {id}\nbaseline_id: {baseline}\n\
         recipient: operator@quantrule.test\n\
         subject: QuantRule research comparison {id}\n\
         message_bytes: 2048\nalready_sent: false\nattachments: 1\n"
    )));
    assert!(rendered.contains(
        "attachment: name=research-comparison.pdf kind=research_comparison_pdf content_type=application/pdf bytes=1024"
    ));
    assert!(rendered.ends_with("body:\n  Research comparison fixture body.\n"));
    let request = fixture.last_request();
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, format!("/research/runs/{id}/email/preview"));
    assert_eq!(
        request.query.get("baseline").map(String::as_str),
        Some(baseline)
    );
}
