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
