//! Health command output tests.

use crate::cases::assertions::{assert_success, body};
use crate::support::{Fixture, image_digest};

#[test]
fn health_prints_the_aggregate_and_sorted_services() {
    let fixture = Fixture::start();
    let output = fixture.run(&["health"]);
    assert_success(&output);
    assert_eq!(
        body(&output),
        format!(
            "api: quantrule.api/v1\nstate: degraded\nqueue_depth: 2\nworkers: 1\n\
             image_digest: {}\nservice minio: degraded (slow)\nservice postgres: healthy\n",
            image_digest()
        )
    );
    let request = fixture.last_request();
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, "/ready");
    assert_eq!(request.header("x-quantrule-profile"), Some("default"));
}

#[test]
fn health_renders_a_503_readiness_body_as_down() {
    let fixture = Fixture::start();
    fixture.set_readiness_down(true);
    let output = fixture.run(&["health"]);
    assert_success(&output);
    let printed = body(&output);
    assert!(printed.contains("state: down\n"), "{printed}");
    assert!(
        printed.contains("service data: down (connection refused)\n"),
        "{printed}"
    );
    assert_eq!(fixture.last_request().path, "/ready");
}
