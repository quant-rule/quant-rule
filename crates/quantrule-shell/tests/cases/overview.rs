//! Trader-overview output tests.

use crate::cases::assertions::{assert_success, body};
use crate::support::{Fixture, canonical_digest, data_version, run_id};

#[test]
fn overview_prints_the_sections_and_counts() {
    let fixture = Fixture::start();
    let output = fixture.run(&["overview"]);
    assert_success(&output);
    let text = body(&output);
    assert!(
        text.contains("[HOME*] [DATA] [DESIGN] [BACKTEST] [RESULTS] [RESEARCH] [SYSTEM]"),
        "{text}"
    );
    assert!(
        text.contains(
            "counts: active_runs=1 recent_results=1 pending_decisions=1 baselines=1 datasets=1"
        ),
        "{text}"
    );
    assert!(text.contains("active_runs: 1"), "{text}");
    assert!(
        text.contains(&format!("{} status=running", run_id())),
        "{text}"
    );
    assert!(text.contains("recent_results: 1"), "{text}");
    assert!(
        text.contains(&format!("{} status=succeeded", canonical_digest())),
        "{text}"
    );
    assert!(text.contains("pending_decisions: 1"), "{text}");
    assert!(text.contains("MODEL-2026-11-17-01 tier=model"), "{text}");
    assert!(text.contains("baselines: 1"), "{text}");
    assert!(
        text.contains("MODEL-2026-11-04-04..05 tier=model"),
        "{text}"
    );
    assert!(text.contains("latest_datasets: 1"), "{text}");
    assert!(
        text.contains(&format!("{} name=candles.csv", data_version())),
        "{text}"
    );
    let request = fixture.last_request();
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, "/overview");
    assert_eq!(request.header("x-quantrule-profile"), Some("default"));
}
