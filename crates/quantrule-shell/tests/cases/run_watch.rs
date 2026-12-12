//! Run-watch transition, terminal, failure, cancel, and timeout tests.

use serde_json::{Value, json};

use crate::cases::assertions::{assert_failure, assert_success, body, stderr};
use crate::support::{Fixture, canonical_digest, config_hash, data_version, image_digest, run_id};

fn state(status: &str, stages: &[(&str, &str, Option<u64>)], error: Option<&str>) -> Value {
    let stages: Vec<Value> = stages
        .iter()
        .map(|(name, state, elapsed)| {
            json!({
                "name": name,
                "state": state,
                "elapsed_ms": elapsed,
            })
        })
        .collect();
    json!({
        "run_id": run_id(),
        "status": status,
        "owner": "default",
        "stages": stages,
        "model_artifact_id": null,
        "provenance": {
            "data_version": data_version(),
            "config_hash": config_hash(),
            "model_version": "model:price-core@2026-12-12",
            "image_digest": image_digest(),
        },
        "artifacts": [
            { "name": "results.json", "bytes": 12, "sha256": canonical_digest() }
        ],
        "digest": if status == "succeeded" { json!(canonical_digest()) } else { Value::Null },
        "error": error,
    })
}

fn pending() -> Value {
    state(
        "queued",
        &[
            ("data", "pending", None),
            ("model", "pending", None),
            ("backtest", "pending", None),
            ("evidence", "pending", None),
        ],
        None,
    )
}

fn running() -> Value {
    state(
        "running",
        &[
            ("data", "done", Some(1_000)),
            ("model", "running", None),
            ("backtest", "pending", None),
            ("evidence", "pending", None),
        ],
        None,
    )
}

fn succeeded() -> Value {
    state(
        "succeeded",
        &[
            ("data", "done", Some(1_000)),
            ("model", "done", Some(2_000)),
            ("backtest", "done", Some(3_000)),
            ("evidence", "done", Some(100)),
        ],
        None,
    )
}

#[test]
fn run_watch_prints_only_observed_transitions_until_success() {
    let fixture = Fixture::start();
    fixture.watch_states(vec![pending(), running(), succeeded()]);
    let output = fixture.run(&[
        "run",
        "watch",
        &run_id(),
        "--interval",
        "1",
        "--timeout",
        "5",
    ]);
    assert_success(&output);
    assert_eq!(
        body(&output),
        format!(
            "run_id: {}\nstatus: queued\nstage data: pending -\nstage model: pending -\n\
             stage backtest: pending -\nstage evidence: pending -\n\
             status: running\nstage data: done 1000ms\nstage model: running -\n\
             status: succeeded\nstage model: done 2000ms\nstage backtest: done 3000ms\n\
             stage evidence: done 100ms\n",
            run_id()
        )
    );
    assert_eq!(fixture.requests().len(), 3);
}

#[test]
fn run_watch_prints_failure_and_cancel_and_stops() {
    let fixture = Fixture::start();
    fixture.watch_states(vec![
        running(),
        state(
            "failed",
            &[
                ("data", "done", Some(1_000)),
                ("model", "failed", Some(2_000)),
                ("backtest", "skipped", None),
                ("evidence", "skipped", None),
            ],
            Some("the model stage failed"),
        ),
    ]);
    let failed = fixture.run(&[
        "run",
        "watch",
        &run_id(),
        "--interval",
        "1",
        "--timeout",
        "5",
    ]);
    assert_success(&failed);
    let text = body(&failed);
    assert!(text.contains("status: failed"), "{text}");
    assert!(text.contains("error: the model stage failed"), "{text}");
    assert!(text.contains("stage model: failed 2000ms"), "{text}");

    let fixture = Fixture::start();
    fixture.watch_states(vec![
        pending(),
        state(
            "cancelled",
            &[
                ("data", "skipped", None),
                ("model", "skipped", None),
                ("backtest", "skipped", None),
                ("evidence", "skipped", None),
            ],
            None,
        ),
    ]);
    let cancelled = fixture.run(&[
        "run",
        "watch",
        &run_id(),
        "--interval",
        "1",
        "--timeout",
        "5",
    ]);
    assert_success(&cancelled);
    assert!(body(&cancelled).contains("status: cancelled"));
}

#[test]
fn run_watch_times_out_without_a_terminal_state() {
    let fixture = Fixture::start();
    fixture.watch_states(vec![running(), running()]);
    let output = fixture.run(&[
        "run",
        "watch",
        &run_id(),
        "--interval",
        "1",
        "--timeout",
        "1",
    ]);
    assert_failure(&output);
    assert!(body(&output).contains("status: running"));
    assert!(
        stderr(&output).contains("timed out after 1s without a terminal state"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn run_watch_json_prints_one_snapshot_per_observed_change() {
    let fixture = Fixture::start();
    fixture.watch_states(vec![pending(), running(), succeeded()]);
    let output = fixture.run(&[
        "run",
        "watch",
        &run_id(),
        "--interval",
        "1",
        "--timeout",
        "5",
        "--json",
    ]);
    assert_success(&output);
    let lines: Vec<Value> = body(&output)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON snapshot"))
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["status"], "queued");
    assert_eq!(lines[1]["status"], "running");
    assert_eq!(lines[2]["status"], "succeeded");
}
