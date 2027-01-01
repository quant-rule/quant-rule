//! History command output tests.

use crate::cases::assertions::{assert_success, body};
use crate::support::{Fixture, run_id, stage_id};

#[test]
fn history_list_prints_the_run_kind() {
    let fixture = Fixture::start();
    let output = fixture.run(&["history", "list", "--kind", "run"]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.starts_with("runs: 1\n"), "{text}");
    assert!(
        text.contains(&format!("{} status=succeeded", run_id())),
        "{text}"
    );
    assert!(text.contains("archived=no"), "{text}");
}

#[test]
fn history_archive_prints_the_receipt() {
    let fixture = Fixture::start();
    let output = fixture.run(&["history", "archive", "--kind", "run", "--id", &run_id()]);
    assert_success(&output);
    assert_eq!(body(&output), format!("archived run {}\n", run_id()));
    let request = fixture.last_request();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, format!("/runs/{}/archive", run_id()));
}

#[test]
fn history_erase_requires_confirmation_and_prints_bytes() {
    let fixture = Fixture::start();
    let rejected = fixture.run(&[
        "history",
        "erase",
        "--kind",
        "run",
        "--id",
        &run_id(),
        "--confirm",
        "sha256:other",
    ]);
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("--confirm"));

    let output = fixture.run(&[
        "history",
        "erase",
        "--kind",
        "run",
        "--id",
        &run_id(),
        "--confirm",
        &run_id(),
    ]);
    assert_success(&output);
    assert_eq!(body(&output), format!("erased run {} bytes=0\n", run_id()));
    let request = fixture.last_request();
    assert_eq!(request.method, "DELETE");
    assert_eq!(request.path, format!("/runs/{}", run_id()));
}

#[test]
fn history_erase_of_a_stage_prints_a_receipt_after_no_content() {
    let fixture = Fixture::start();
    let id = stage_id();
    let output = fixture.run(&[
        "history",
        "erase",
        "--kind",
        "stage",
        "--id",
        &id,
        "--confirm",
        &id,
    ]);
    assert_success(&output);
    assert_eq!(body(&output), format!("erased stage {id} bytes=none\n"));
    let request = fixture.last_request();
    assert_eq!(request.method, "DELETE");
    assert_eq!(request.path, format!("/stages/runs/{id}"));
}

#[test]
fn history_erase_of_a_simulation_prints_bytes_none() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "history",
        "erase",
        "--kind",
        "simulation",
        "--id",
        "sim-1",
        "--confirm",
        "sim-1",
    ]);
    assert_success(&output);
    assert_eq!(body(&output), "erased simulation sim-1 bytes=none\n");
    let request = fixture.last_request();
    assert_eq!(request.method, "DELETE");
    assert_eq!(request.path, "/simulation/runs/sim-1");
}

#[test]
fn history_dry_run_calls_nothing() {
    let fixture = Fixture::start();
    let before = fixture.requests().len();
    let output = fixture.run(&[
        "history",
        "archive",
        "--kind",
        "run",
        "--id",
        &run_id(),
        "--dry-run",
    ]);
    assert_success(&output);
    assert_eq!(body(&output), format!("would archive run {}\n", run_id()));
    assert_eq!(fixture.requests().len(), before);
}

#[test]
fn history_dry_run_json_carries_the_declared_result_shape() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "--json",
        "history",
        "archive",
        "--kind",
        "run",
        "--id",
        &run_id(),
        "--dry-run",
    ]);
    assert_success(&output);
    let value: serde_json::Value =
        serde_json::from_str(body(&output).trim()).expect("the dry-run JSON");
    assert_eq!(
        value,
        serde_json::json!({
            "kind": "run",
            "id": run_id(),
            "dry_run": true,
            "bytes": null
        })
    );
}

#[test]
fn history_archive_refuses_a_stage() {
    let fixture = Fixture::start();
    let output = fixture.run(&["history", "archive", "--kind", "stage", "--id", "x"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no archive"));
}

#[test]
fn history_erase_surfaces_a_protected_refusal() {
    let fixture = Fixture::start();
    let protected = format!("sha256:{}", "f".repeat(64));
    let output = fixture.run(&[
        "history",
        "erase",
        "--kind",
        "run",
        "--id",
        &protected,
        "--confirm",
        &protected,
    ]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("history.protected"), "{error}");
    assert!(error.contains("evidence"), "{error}");
}

#[test]
fn history_list_caps_datasets_at_the_contract_default() {
    let fixture = Fixture::start();
    fixture.set_dataset_count(60);
    let output = fixture.run(&["history", "list", "--kind", "dataset"]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.starts_with("datasets: 50\n"), "{text}");
    assert_eq!(text.lines().count(), 51, "{text}");
}

#[test]
fn history_list_carries_the_selected_profile() {
    let fixture = Fixture::start();
    let output = fixture.run(&["--profile", "alpha", "history", "list", "--kind", "run"]);
    assert_success(&output);
    assert_eq!(
        fixture.last_request().header("x-quantrule-profile"),
        Some("alpha")
    );
}

#[test]
fn history_list_json_matches_the_declared_row_view() {
    let fixture = Fixture::start();
    let output = fixture.run(&["--json", "history", "list", "--kind", "run"]);
    assert_success(&output);
    let rows: serde_json::Value =
        serde_json::from_str(body(&output).trim()).expect("history list JSON");
    let rows = rows.as_array().expect("history list is an array");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0],
        serde_json::json!({
            "kind": "run",
            "id": run_id(),
            "state": "succeeded",
            "timestamp": "2026-11-13T12:00:00Z",
            "archived_at": null,
            "bytes": null,
        })
    );
}

#[test]
fn history_archive_json_matches_the_declared_action_view() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "--json",
        "history",
        "archive",
        "--kind",
        "run",
        "--id",
        &run_id(),
    ]);
    assert_success(&output);
    let value: serde_json::Value =
        serde_json::from_str(body(&output).trim()).expect("history archive JSON");
    assert_eq!(
        value,
        serde_json::json!({
            "kind": "run",
            "id": run_id(),
            "dry_run": false,
            "bytes": null,
        })
    );
}

#[test]
fn history_erase_json_matches_the_declared_action_view() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "--json",
        "history",
        "erase",
        "--kind",
        "run",
        "--id",
        &run_id(),
        "--confirm",
        &run_id(),
    ]);
    assert_success(&output);
    let value: serde_json::Value =
        serde_json::from_str(body(&output).trim()).expect("history erase JSON");
    assert_eq!(
        value,
        serde_json::json!({
            "kind": "run",
            "id": run_id(),
            "dry_run": false,
            "bytes": 0,
        })
    );
}
