//! Programme and charter output tests.

use crate::cases::assertions::{assert_success, stdout};
use crate::support::Fixture;

#[test]
fn programme_prints_the_record_cells_budget_and_links() {
    let fixture = Fixture::start();
    let output = fixture.run(&["programme"]);
    assert_success(&output);
    let text = stdout(&output);
    assert!(
        text.contains("programme_id: PROGRAM-2026-11-04-04"),
        "{text}"
    );
    assert!(text.contains("tier: model"), "{text}");
    assert!(
        text.contains("partition model_dev: 2018-01-01..2020-12-31"),
        "{text}"
    );
    assert!(
        text.contains("budget: max_parallel_cells=1 iteration_cap=1 holdout=closed"),
        "{text}"
    );
    assert!(text.contains("cell CELL-01: primary=true"), "{text}");
    assert!(text.contains("iterations_used: 1"), "{text}");
    assert!(text.contains("runs: 1"), "{text}");
    assert!(text.contains("baselines: 1"), "{text}");
    assert_eq!(fixture.last_request().path, "/programme");
}
