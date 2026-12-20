//! The profile count seam.
//!
//! The gateway summarises a profile with counts read from the service that
//! owns the records. The dataset count is already on [`DataClient`]; this module
//! adds the run count from evidence and the simulation count from simulation.
//!
//! The run and simulation list routes have no exact-count route, so a count is
//! one list page at [`COUNT_PAGE`] rows. A full page cannot prove an exact total,
//! and a missing route cannot prove zero: both are returned as typed errors
//! rather than a fabricated count. The read uses the audited retry path because
//! it is an idempotent GET.
//!
//! [`DataClient`]: crate::client::DataClient

use std::collections::BTreeMap;

use quantrule_api::{PROFILE_HEADER, ProfileId, RunSummary, SimulationSummary};

use crate::adapters::BoxFuture;
use crate::client::{ClientError, HttpServiceClient, Service, ServiceRequest, upstream_message};

/// The largest page a run or simulation list route returns.
pub const COUNT_PAGE: usize = 200;

/// How many run records a profile holds.
pub trait RunCounter: Send + Sync {
    /// Count one profile's runs from the evidence list route.
    fn run_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>>;
}

/// How many simulation runs a profile holds.
pub trait SimulationCounter: Send + Sync {
    /// Count one profile's simulation runs from the simulation list route.
    fn simulation_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>>;
}

/// Read one list page and report how many rows it held.
///
/// The profile is always the one the gateway validated; the service scopes the
/// list. A full page means the count is truncated, and a missing route means the
/// service cannot answer. Neither is reported as a smaller number: a silent cap
/// or a silent zero makes the profile summary lie about its records.
async fn page_count<T>(
    client: &HttpServiceClient,
    service: Service,
    path: String,
    profile: &ProfileId,
) -> Result<u64, ClientError>
where
    T: serde::de::DeserializeOwned,
{
    let request = ServiceRequest::get(path.clone()).with_header(PROFILE_HEADER, profile.as_str());
    let response = client.send_retryable(service, request).await?;
    match response.status {
        200 => {
            let rows: Vec<T> = serde_json::from_slice(&response.body).map_err(|error| {
                ClientError::InvalidResponse {
                    service,
                    message: error.to_string(),
                }
            })?;
            if rows.len() >= COUNT_PAGE {
                return Err(ClientError::InvalidResponse {
                    service,
                    message: format!(
                        "the profile count is truncated at {COUNT_PAGE} rows; the list route exposes no exact count"
                    ),
                });
            }
            Ok(rows.len() as u64)
        }
        404 => Err(ClientError::Status {
            service,
            status: 404,
            message: format!(
                "the profile count route {path} is absent; a missing route is not a zero count"
            ),
        }),
        status => Err(ClientError::Status {
            service,
            status,
            message: upstream_message(&response.body),
        }),
    }
}

impl RunCounter for HttpServiceClient {
    fn run_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            page_count::<RunSummary>(
                &client,
                Service::Evidence,
                format!("/runs?limit={COUNT_PAGE}"),
                &profile,
            )
            .await
        })
    }
}

impl SimulationCounter for HttpServiceClient {
    fn simulation_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            page_count::<SimulationSummary>(
                &client,
                Service::Simulation,
                format!("/simulation/runs?limit={COUNT_PAGE}"),
                &profile,
            )
            .await
        })
    }
}

/// In-memory profile counts, for gateway tests.
#[derive(Debug, Clone, Default)]
pub struct MemoryCounts {
    runs: std::sync::Arc<std::sync::Mutex<BTreeMap<String, u64>>>,
    simulations: std::sync::Arc<std::sync::Mutex<BTreeMap<String, u64>>>,
}

impl MemoryCounts {
    /// Set one profile's run count.
    pub fn set_runs(&self, profile: &ProfileId, count: u64) {
        self.runs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(profile.as_str().to_owned(), count);
    }

    /// Set one profile's simulation count.
    pub fn set_simulations(&self, profile: &ProfileId, count: u64) {
        self.simulations
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(profile.as_str().to_owned(), count);
    }

    fn lookup(map: &std::sync::Mutex<BTreeMap<String, u64>>, profile: &ProfileId) -> u64 {
        map.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(profile.as_str())
            .copied()
            .unwrap_or(0)
    }
}

impl RunCounter for MemoryCounts {
    fn run_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        let count = Self::lookup(&self.runs, &profile);
        Box::pin(async move { Ok(count) })
    }
}

impl SimulationCounter for MemoryCounts {
    fn simulation_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        let count = Self::lookup(&self.simulations, &profile);
        Box::pin(async move { Ok(count) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Router;
    use axum::extract::State;
    use axum::routing::get;
    use std::sync::Arc;

    #[derive(Clone, Default)]
    struct Seen {
        paths: Arc<std::sync::Mutex<Vec<String>>>,
        profile: Arc<std::sync::Mutex<Option<String>>>,
    }

    fn profile(headers: &axum::http::HeaderMap) -> Option<String> {
        headers
            .get(PROFILE_HEADER)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    }

    async fn runs(
        State(seen): State<Seen>,
        headers: axum::http::HeaderMap,
    ) -> impl axum::response::IntoResponse {
        seen.paths
            .lock()
            .expect("the path lock")
            .push("/runs".to_owned());
        *seen.profile.lock().expect("the profile lock") = profile(&headers);
        let row = serde_json::json!({
            "run_id": "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "status": "queued",
            "config_id": "cfg",
            "data_version": "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "submitted_at": "2026-11-15T00:00:00Z",
        });
        axum::Json(serde_json::json!([row, row]))
    }

    async fn simulations(
        State(seen): State<Seen>,
        headers: axum::http::HeaderMap,
    ) -> impl axum::response::IntoResponse {
        seen.paths
            .lock()
            .expect("the path lock")
            .push("/simulation/runs".to_owned());
        *seen.profile.lock().expect("the profile lock") = profile(&headers);
        axum::Json(serde_json::json!([{
            "sim_id": "sim_1",
            "premise": "test",
            "status": "draft",
            "windows": 3,
            "marks": 0,
            "bundle": format!("sha256:{}", "a".repeat(64)),
            "marked_windows": 0,
        }]))
    }

    async fn start(seen: Seen) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
        let app = Router::new()
            .route("/runs", get(runs))
            .route("/simulation/runs", get(simulations))
            .with_state(seen);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let handle = tokio::spawn(async move {
            axum::serve(listener, app).await.expect("upstream");
        });
        (address, handle)
    }

    #[tokio::test]
    async fn a_count_reads_one_list_page_per_service() {
        let seen = Seen::default();
        let (address, handle) = start(seen.clone()).await;
        let evidence = HttpServiceClient::new(Service::Evidence, &format!("http://{address}"))
            .expect("evidence client");
        let simulation = HttpServiceClient::new(Service::Simulation, &format!("http://{address}"))
            .expect("simulation client");
        let profile = ProfileId::parse("alpha").expect("profile");

        assert_eq!(
            RunCounter::run_count(&evidence, profile.clone())
                .await
                .expect("runs"),
            2
        );
        assert_eq!(
            SimulationCounter::simulation_count(&simulation, profile)
                .await
                .expect("simulations"),
            1
        );
        assert_eq!(
            seen.paths.lock().expect("the path lock").as_slice(),
            ["/runs", "/simulation/runs"]
        );
        assert_eq!(
            seen.profile.lock().expect("the profile lock").as_deref(),
            Some("alpha")
        );
        handle.abort();
    }

    #[tokio::test]
    async fn the_memory_counts_are_per_profile() {
        let counts = MemoryCounts::default();
        let alpha = ProfileId::parse("alpha").expect("alpha");
        let beta = ProfileId::parse("beta").expect("beta");
        counts.set_runs(&alpha, 3);
        counts.set_simulations(&alpha, 2);
        assert_eq!(
            RunCounter::run_count(&counts, alpha.clone())
                .await
                .expect("runs"),
            3
        );
        assert_eq!(
            SimulationCounter::simulation_count(&counts, alpha)
                .await
                .expect("simulations"),
            2
        );
        assert_eq!(
            RunCounter::run_count(&counts, beta).await.expect("empty"),
            0
        );
    }

    #[derive(Clone)]
    struct Reply {
        rows: usize,
        status: u16,
        fail_first: bool,
        hits: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl Reply {
        fn new(rows: usize, status: u16) -> Self {
            Self {
                rows,
                status,
                fail_first: false,
                hits: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            }
        }
    }

    async fn reply_runs(
        State(reply): State<Reply>,
        _headers: axum::http::HeaderMap,
    ) -> axum::response::Response {
        use axum::response::IntoResponse;

        let hit = reply.hits.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if reply.fail_first && hit == 0 {
            return axum::http::StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
        let status = axum::http::StatusCode::from_u16(reply.status).expect("a test status");
        if status != axum::http::StatusCode::OK {
            return status.into_response();
        }
        let row = serde_json::json!({
            "run_id": "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "status": "queued",
            "config_id": "cfg",
            "data_version": "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "submitted_at": "2026-11-15T00:00:00Z",
        });
        let rows: Vec<_> = (0..reply.rows).map(|_| row.clone()).collect();
        axum::Json(rows).into_response()
    }

    async fn start_reply(reply: Reply) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
        let app = Router::new()
            .route("/runs", get(reply_runs))
            .with_state(reply);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let handle = tokio::spawn(async move {
            axum::serve(listener, app).await.expect("upstream");
        });
        (address, handle)
    }

    #[tokio::test]
    async fn a_full_page_is_reported_as_truncated_not_capped() {
        let (address, handle) = start_reply(Reply::new(COUNT_PAGE, 200)).await;
        let evidence = HttpServiceClient::new(Service::Evidence, &format!("http://{address}"))
            .expect("evidence client");
        let profile = ProfileId::parse("alpha").expect("profile");
        let error = RunCounter::run_count(&evidence, profile)
            .await
            .expect_err("a full page cannot be an exact count");
        match error {
            ClientError::InvalidResponse { message, .. } => {
                assert!(message.contains("truncated"), "{message}");
                assert!(message.contains(&COUNT_PAGE.to_string()), "{message}");
            }
            other => panic!("unexpected error: {other:?}"),
        }
        handle.abort();
    }

    #[tokio::test]
    async fn a_missing_count_route_fails_visibly() {
        let (address, handle) = start_reply(Reply::new(0, 404)).await;
        let evidence = HttpServiceClient::new(Service::Evidence, &format!("http://{address}"))
            .expect("evidence client");
        let profile = ProfileId::parse("alpha").expect("profile");
        let error = RunCounter::run_count(&evidence, profile)
            .await
            .expect_err("404 is not zero");
        match error {
            ClientError::Status {
                status: 404,
                message,
                ..
            } => assert!(message.contains("not a zero count"), "{message}"),
            other => panic!("unexpected error: {other:?}"),
        }
        handle.abort();
    }

    #[tokio::test]
    async fn a_transient_count_failure_is_retried() {
        let reply = Reply {
            fail_first: true,
            ..Reply::new(1, 200)
        };
        let hits = Arc::clone(&reply.hits);
        let (address, handle) = start_reply(reply).await;
        let metrics = crate::metrics::Metrics::new("gateway", "1.8.0", None);
        let (_, shutdown) = crate::shutdown::Shutdown::channel();
        let evidence = HttpServiceClient::new(Service::Evidence, &format!("http://{address}"))
            .expect("evidence client")
            .with_retry(metrics, shutdown);
        let profile = ProfileId::parse("alpha").expect("profile");
        assert_eq!(
            RunCounter::run_count(&evidence, profile)
                .await
                .expect("the second attempt answers"),
            1
        );
        assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 2);
        handle.abort();
    }
}

#[cfg(test)]
mod poison_tests {
    use super::*;

    #[test]
    fn a_poisoned_count_lock_recovers_for_updates_and_reads() {
        let counts = MemoryCounts::default();
        let runs = std::sync::Arc::clone(&counts.runs);
        let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _guard = runs.lock().expect("lock for poison");
            panic!("poison the count lock");
        }));
        assert!(poisoned.is_err());
        let profile = ProfileId::parse("default").expect("profile");
        counts.set_runs(&profile, 3);
        assert_eq!(MemoryCounts::lookup(&counts.runs, &profile), 3);
    }
}
