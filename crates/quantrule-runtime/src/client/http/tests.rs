use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::client::DataClient;

/// A transport that answers a scripted status sequence and counts calls.
struct ScriptedTransport {
    calls: std::sync::Arc<AtomicUsize>,
    statuses: Mutex<VecDeque<u16>>,
    fail: bool,
}

impl ScriptedTransport {
    fn new(statuses: impl IntoIterator<Item = u16>) -> Self {
        Self {
            calls: std::sync::Arc::new(AtomicUsize::new(0)),
            statuses: Mutex::new(statuses.into_iter().collect()),
            fail: false,
        }
    }

    fn unavailable() -> Self {
        Self {
            calls: std::sync::Arc::new(AtomicUsize::new(0)),
            statuses: Mutex::new(VecDeque::new()),
            fail: true,
        }
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Transport for ScriptedTransport {
    fn send(&self, _request: Request<Body>) -> TransportFuture {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let status = self
            .statuses
            .lock()
            .expect("statuses")
            .pop_front()
            .unwrap_or(200);
        let fail = self.fail;
        Box::pin(async move {
            if fail {
                return Err("connection refused".to_owned());
            }
            Response::builder()
                .status(status)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{}"))
                .map_err(|error| error.to_string())
        })
    }
}

fn retrying_client(
    transport: std::sync::Arc<ScriptedTransport>,
    metrics: crate::metrics::Metrics,
    shutdown: crate::shutdown::Shutdown,
) -> HttpServiceClient {
    HttpServiceClient::new(Service::Data, "http://data:8080")
        .expect("client")
        .with_transport(transport)
        .with_policy(crate::retry::Policy::default(), metrics, shutdown)
}

#[tokio::test]
async fn the_default_send_is_one_attempt() {
    let transport = std::sync::Arc::new(ScriptedTransport::new([503]));
    let client = HttpServiceClient::new(Service::Data, "http://data:8080")
        .expect("client")
        .with_transport(std::sync::Arc::clone(&transport) as std::sync::Arc<dyn Transport>);
    let response = client
        .send(Service::Data, ServiceRequest::get("/x"))
        .await
        .expect("response");
    assert_eq!(response.status, 503);
    assert_eq!(transport.calls(), 1);
}

#[tokio::test]
async fn a_config_read_preserves_a_missing_pack() {
    struct MissingPack;
    impl Transport for MissingPack {
        fn send(&self, _request: Request<Body>) -> TransportFuture {
            Box::pin(async {
                let body = serde_json::to_vec(&ErrorEnvelope::of(
                    ErrorCode::PackNotFound,
                    "pack sha256:0000 is unknown",
                ))
                .expect("envelope");
                Response::builder()
                    .status(404)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .map_err(|error| error.to_string())
            })
        }
    }
    let client = HttpServiceClient::new(Service::Data, "http://data:8080")
        .expect("client")
        .with_transport(std::sync::Arc::new(MissingPack));
    let error = client
        .get_config_json::<serde_json::Value>(
            Service::Data,
            None,
            "/internal/v1/configs/cfg".to_owned(),
        )
        .await
        .expect_err("a missing pack is not an unknown config");
    match error {
        ClientError::Status {
            status: 404,
            ref message,
            ..
        } => assert!(message.starts_with("pack.not_found:"), "{message}"),
        other => panic!("unexpected error: {other:?}"),
    }
}

struct BigBody(usize);

impl Transport for BigBody {
    fn send(&self, _request: Request<Body>) -> TransportFuture {
        let size = self.0;
        Box::pin(async move {
            Response::builder()
                .status(200)
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(Body::from(vec![b'x'; size]))
                .map_err(|error| error.to_string())
        })
    }
}

fn body_client(size: usize) -> HttpServiceClient {
    HttpServiceClient::new(Service::Data, "http://data:8080")
        .expect("client")
        .with_transport(std::sync::Arc::new(BigBody(size)))
}

#[tokio::test]
async fn a_raw_body_above_eight_mib_is_read() {
    let size = 8 * 1024 * 1024 + 1;
    let client = body_client(size);
    let body = client
        .get_bytes(Service::Data, None, "/bytes".to_owned())
        .await
        .expect("the raw read")
        .expect("a body");
    assert_eq!(body.len(), size);
}

#[tokio::test]
async fn a_signal_above_eight_mib_resolves() {
    let size = 8 * 1024 * 1024 + 1;
    let client = body_client(size);
    let body = client
        .signal_bytes(
            quantrule_api::ProfileId::parse("default").expect("profile"),
            quantrule_api::Digest::sha256(b"signal"),
        )
        .await
        .expect("the signal read")
        .expect("bytes");
    assert_eq!(body.len(), size);
}

#[tokio::test]
async fn a_signal_above_sixty_four_mib_resolves() {
    let size = 64 * 1024 * 1024 + 1;
    let client = body_client(size);
    let body = client
        .signal_bytes(
            quantrule_api::ProfileId::parse("default").expect("profile"),
            quantrule_api::Digest::sha256(b"large-signal"),
        )
        .await
        .expect("the large signal read")
        .expect("bytes");
    assert_eq!(body.len(), size);
}

#[test]
fn the_signal_read_cap_is_explicit_and_above_the_pack_cap() {
    let cap = std::hint::black_box(MAX_SIGNAL_ARTIFACT_BYTES);
    let pack = std::hint::black_box(MAX_INTERNAL_BYTES);
    assert!(cap > pack);
    assert!(cap < usize::MAX);
}

#[tokio::test]
async fn a_raw_body_over_sixty_four_mib_is_refused() {
    let size = 64 * 1024 * 1024 + 1;
    let client = body_client(size);
    let error = client
        .get_bytes(Service::Data, None, "/bytes".to_owned())
        .await
        .expect_err("the raw cap");
    assert!(matches!(error, ClientError::InvalidResponse { .. }));
}

#[tokio::test]
async fn a_typed_body_over_eight_mib_is_still_refused() {
    let size = 8 * 1024 * 1024 + 1;
    let client = body_client(size);
    let error = client
        .get_json::<serde_json::Value>(Service::Data, None, "/json".to_owned())
        .await
        .expect_err("the typed cap");
    assert!(matches!(error, ClientError::InvalidResponse { .. }));
}

#[tokio::test(start_paused = true)]
async fn a_stalled_body_hits_the_request_deadline() {
    let client = stalled_body_client(Service::Evidence);
    let started = tokio::time::Instant::now();
    let result = tokio::time::timeout(
        REQUEST_TIMEOUT * 2,
        client.send(Service::Evidence, ServiceRequest::get("/x")),
    )
    .await;
    let error = result
        .expect("the outer timeout must not fire")
        .expect_err("a stalled body is not a response");
    assert!(matches!(
        error,
        ClientError::Timeout {
            service: Service::Evidence
        }
    ));
    assert!(started.elapsed() >= REQUEST_TIMEOUT);
}

#[tokio::test(start_paused = true)]
async fn a_forwarded_body_hits_the_request_deadline() {
    let client = stalled_body_client(Service::Evidence);
    let request = Request::builder()
        .uri("/x")
        .body(Body::empty())
        .expect("a forwarded request");
    let started = tokio::time::Instant::now();
    let response = client
        .forward_with_deadline(Service::Evidence, request, REQUEST_TIMEOUT)
        .await
        .expect("the headers arrive before the deadline");
    let result = tokio::time::timeout(
        REQUEST_TIMEOUT * 2,
        axum::body::to_bytes(response.into_body(), usize::MAX),
    )
    .await;
    let error = result
        .expect("the outer timeout must not fire")
        .expect_err("a stalled forwarded body is not a complete response");
    assert!(
        error.to_string().contains("exceeded the transfer deadline")
            || error.to_string().contains("timed out"),
        "{error}"
    );
    assert!(started.elapsed() >= REQUEST_TIMEOUT);
}

#[tokio::test(start_paused = true)]
async fn a_stage_completion_uses_its_longer_deadline() {
    let client = stalled_body_client(Service::Evidence);
    let started = tokio::time::Instant::now();
    let result = tokio::time::timeout(
        REQUEST_TIMEOUT * 3,
        client.post_json_with_deadline::<serde_json::Value, _>(
            Service::Evidence,
            "/stage".to_owned(),
            &serde_json::json!({}),
            REQUEST_TIMEOUT * 2,
        ),
    )
    .await;
    let error = result
        .expect("the outer timeout must not fire")
        .expect_err("a stalled stage completion is not a response");
    assert!(matches!(
        error,
        ClientError::Timeout {
            service: Service::Evidence
        }
    ));
    assert!(started.elapsed() >= REQUEST_TIMEOUT * 2);
}

#[tokio::test(start_paused = true)]
async fn a_get_retries_but_a_post_and_a_stream_do_not() {
    let transport = std::sync::Arc::new(ScriptedTransport::new([503, 503, 200]));
    let metrics = crate::metrics::Metrics::new("data", "1.5.2", None);
    let (_, shutdown) = crate::shutdown::Shutdown::channel();
    let client = retrying_client(std::sync::Arc::clone(&transport), metrics.clone(), shutdown);

    let value: serde_json::Value = client
        .get_json(Service::Data, None, "/x".to_owned())
        .await
        .expect("read")
        .expect("body");
    assert_eq!(value, serde_json::json!({}));
    assert_eq!(transport.calls(), 3);

    // A POST keeps the single-attempt path even on a retrying client.
    *transport.statuses.lock().expect("statuses") = VecDeque::from([503, 503, 200]);
    transport.calls.store(0, Ordering::SeqCst);
    let error = client
        .post_json::<serde_json::Value, _>(
            Service::Data,
            "/write".to_owned(),
            &serde_json::json!({}),
        )
        .await
        .expect_err("the write must not retry");
    assert!(matches!(error, ClientError::Status { status: 503, .. }));
    assert_eq!(transport.calls(), 1);

    // A forwarded streaming body keeps the single-attempt path too.
    *transport.statuses.lock().expect("statuses") = VecDeque::from([503, 200]);
    transport.calls.store(0, Ordering::SeqCst);
    let request = Request::builder()
        .method("POST")
        .uri("/stream")
        .body(Body::from("bytes"))
        .expect("request");
    let response = client
        .forward(Service::Data, request)
        .await
        .expect("the stream response is passed through");
    assert_eq!(response.status(), 503);
    assert_eq!(transport.calls(), 1);

    let text = metrics.encode();
    assert!(
        text.contains("quantrule_http_retries_total{reason=\"status_503\",service=\"data\"} 2"),
        "{text}"
    );
}

#[tokio::test(start_paused = true)]
async fn an_unreachable_read_retries_and_a_drain_stops_it() {
    let transport = std::sync::Arc::new(ScriptedTransport::unavailable());
    let metrics = crate::metrics::Metrics::new("data", "1.5.2", None);
    let (trigger, shutdown) = crate::shutdown::Shutdown::channel();
    let client = retrying_client(std::sync::Arc::clone(&transport), metrics.clone(), shutdown);
    trigger.trigger();
    let error = client
        .get_json::<serde_json::Value>(Service::Data, None, "/x".to_owned())
        .await
        .expect_err("a drain stops the read");
    assert!(matches!(error, ClientError::Interrupted { .. }));
    assert_eq!(transport.calls(), 0);

    let (_, shutdown) = crate::shutdown::Shutdown::channel();
    let client = retrying_client(transport.clone(), metrics, shutdown);
    let error = client
        .get_json::<serde_json::Value>(Service::Data, None, "/x".to_owned())
        .await
        .expect_err("the retry budget is spent");
    assert!(matches!(error, ClientError::Unreachable { .. }));
    assert_eq!(transport.calls(), 3);
}
