use axum::http::Method;
use quantrule_runtime::client::REQUEST_TIMEOUT;

use super::proxy::{LONG_REQUEST_TIMEOUT, proxy_deadline};

#[test]
fn long_routes_get_the_transfer_deadline() {
    assert_eq!(
        proxy_deadline(&Method::POST, "/catalog/datasets"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::POST, "/catalog/configs"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::POST, "/catalog/packs"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::POST, "/model/compute"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/datasets/sha256:abc/candles"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/runs/sha256:abc/artifacts/results.json"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/runs/sha256:abc/report"),
        REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/runs/sha256:abc/report.pdf"),
        LONG_REQUEST_TIMEOUT
    );
    for path in [
        "/model/elpm/report",
        "/inspect/events",
        "/runs/sha256:abc/analysis",
        "/runs/sha256:abc/charts",
        "/runs/sha256:abc/charts/equity.svg",
        "/runs/sha256:abc/charts.zip",
    ] {
        assert_eq!(
            proxy_deadline(&Method::GET, path),
            LONG_REQUEST_TIMEOUT,
            "{path}"
        );
    }
    assert_eq!(
        proxy_deadline(
            &Method::GET,
            "/research/runs/MODEL-2026-11-17-01/comparison.pdf"
        ),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/simulation/runs/sim-1/review.pdf"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/runs/sha256:abc/trades"),
        REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/runs/sha256:abc/equity"),
        REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/runs/sha256:abc/compare"),
        REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/stages/runs/abc/artifacts/results.json"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/signals/sha256:abc/bytes"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::POST, "/signals"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(proxy_deadline(&Method::GET, "/signals"), REQUEST_TIMEOUT);
    assert_eq!(
        proxy_deadline(&Method::GET, "/signals/sha256:abc"),
        REQUEST_TIMEOUT
    );
    assert_eq!(proxy_deadline(&Method::GET, "/runs"), REQUEST_TIMEOUT);
    assert_eq!(proxy_deadline(&Method::POST, "/runs"), REQUEST_TIMEOUT);
    assert_eq!(
        proxy_deadline(&Method::GET, "/inspect/candles"),
        REQUEST_TIMEOUT
    );
}

#[test]
fn the_documented_api_base_gets_the_same_deadline() {
    assert_eq!(
        proxy_deadline(&Method::POST, "/api/v1/catalog/datasets"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::POST, "/api/v1/model/compute"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::POST, "/api/v1/catalog/configs"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::POST, "/api/v1/catalog/packs"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/api/v1/datasets/sha256:abc/candles"),
        LONG_REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/api/v1/signals/sha256:abc/bytes"),
        LONG_REQUEST_TIMEOUT
    );
    for path in [
        "/api/v1/model/elpm/report",
        "/api/v1/inspect/events",
        "/api/v1/runs/sha256:abc/analysis",
        "/api/v1/runs/sha256:abc/charts",
        "/api/v1/runs/sha256:abc/charts.zip",
    ] {
        assert_eq!(
            proxy_deadline(&Method::GET, path),
            LONG_REQUEST_TIMEOUT,
            "{path}"
        );
    }
    assert_eq!(
        proxy_deadline(&Method::GET, "/api/v1/runs"),
        REQUEST_TIMEOUT
    );
    assert_eq!(
        proxy_deadline(&Method::GET, "/api/v1api/v1/runs"),
        REQUEST_TIMEOUT
    );
}
