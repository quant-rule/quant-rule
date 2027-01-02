use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use quantrule_runtime::client::REQUEST_TIMEOUT;
use quantrule_runtime::{Config, HealthRegistry};
use tower::ServiceExt;

use super::proxy::{LONG_REQUEST_TIMEOUT, proxy_deadline};
use super::{AppState, Services, router};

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

#[tokio::test]
async fn admission_limit_returns_service_unavailable_and_recovers_when_a_permit_frees() {
    let state = Arc::new(AppState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        Services {
            max_inflight_requests: Some(1),
            ..Services::default()
        },
    ));
    let held = Arc::clone(&state.inflight)
        .try_acquire_owned()
        .expect("the single permit is free");
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get("/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    drop(held);
    let response = router(state)
        .oneshot(
            Request::get("/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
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
