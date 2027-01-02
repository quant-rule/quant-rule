//! The gateway HTTP surface.
//!
//! The gateway serves `/health`, `/version`, and profiles. The data, model,
//! evidence, simulation, and strategy surfaces are proxied: `/catalog/*`,
//! `/datasets/*`, `/inspect/*`, `/model/*`, `/runs/*`, `/signals`,
//! `/stages/*`, `/hypotheses/*`, `/research/*`, `/operations`, and
//! `/simulation/*` are forwarded to their service with the validated profile
//! header, the method, the path, the query, and a streamed body. The one
//! rewritten route is `/inspect/events`: inspection computes a model, so the
//! gateway forwards it to the model service's internal event-batch route instead
//! of the data service. `/signals` splits by method: a read goes to data, and a
//! create is rewritten to the strategy service's internal signal route.
//! The gateway has no dataset, config, inspection, model, run, stage, research,
//! operations, signal, or simulation handler. `/stages` is a distinct prefix from
//! `/runs`: a diagnostic stage path is forwarded unchanged and is never
//! rewritten into a run path.
//!
//! Every API route passes through the bearer seam when `QR_BEARER_TOKEN_FILE` is set;
//! the static client is served by the fallback outside that layer.
//!
//! The surface is split along its seams: the route table and router live in
//! `routes`, the health probes in `probe`, the shared profile, envelope, and
//! header helpers in `http`, and one module per upstream in `proxy`. A proxy
//! module owns only its path allowlist and forwarder.

mod http;
mod probe;
mod proxy;
mod routes;

use std::path::PathBuf;
use std::sync::Arc;

use quantrule_api::{AuthMode, VersionInfo};
use quantrule_runtime::Drain;
use quantrule_runtime::client::{DataClient, HttpServiceClient, RunCounter, SimulationCounter};
use quantrule_runtime::config::Config;
use quantrule_runtime::error::RuntimeError;
use quantrule_runtime::health::HealthRegistry;
use quantrule_runtime::metrics::Metrics;
use quantrule_runtime::request_id::RequestIds;
use quantrule_runtime::shutdown::Shutdown;

use crate::auth::AuthState;
use crate::profile::ProfileStore;
use crate::token::TokenSource;

pub(crate) use http::{
    ApiFailure, failure, proxy_request_headers, proxy_response, request_profile, request_user,
    service_failure,
};
pub(crate) use proxy::LONG_REQUEST_TIMEOUT;
pub use routes::router;

/// The services a gateway can reach.
#[derive(Default)]
pub struct Services {
    /// Which profiles exist.
    pub profiles: Option<Arc<dyn ProfileStore>>,
    /// The data service's typed reads.
    pub data: Option<Arc<dyn DataClient>>,
    /// The data service's HTTP transport, for the proxy.
    pub upstream: Option<Arc<HttpServiceClient>>,
    /// The model service's HTTP transport, for the proxy.
    pub model_upstream: Option<Arc<HttpServiceClient>>,
    /// The evidence service's HTTP transport, for the proxy.
    pub evidence_upstream: Option<Arc<HttpServiceClient>>,
    /// The simulation service's HTTP transport, for the proxy.
    pub simulation_upstream: Option<Arc<HttpServiceClient>>,
    /// The strategy service's HTTP transport, for the readiness probe.
    pub strategy_upstream: Option<Arc<HttpServiceClient>>,
    /// The backtest worker's internal health transport, for the readiness probe.
    pub backtest_upstream: Option<Arc<HttpServiceClient>>,
    /// The evidence service's profile run count.
    pub runs: Option<Arc<dyn RunCounter>>,
    /// The simulation service's profile simulation count.
    pub simulations: Option<Arc<dyn SimulationCounter>>,
    /// The bearer-token source; absent keeps the unauthenticated profile.
    pub token_source: Option<TokenSource>,
    /// The active authentication mode.
    pub auth_mode: AuthMode,
    /// The account services, present in accounts mode.
    pub auth: Option<Arc<AuthState>>,
    /// Optional concurrent-request admission cap; absent uses the default.
    pub max_inflight_requests: Option<usize>,
}

/// What a handler needs.
pub struct AppState {
    /// Product and contract versions.
    pub version: VersionInfo,
    /// The dependency probes.
    pub health: HealthRegistry,
    /// Which profiles exist; absent when no database is configured.
    pub profiles: Option<Arc<dyn ProfileStore>>,
    /// Where the built client lives; absent in a client-less test or probe.
    pub static_dir: Option<PathBuf>,
    /// The data service's typed reads; absent in a test that does not use them.
    pub data: Option<Arc<dyn DataClient>>,
    /// The data service's HTTP transport; absent in a test that does not proxy.
    pub upstream: Option<Arc<HttpServiceClient>>,
    /// The model service's HTTP transport; absent in a test that does not proxy.
    pub model_upstream: Option<Arc<HttpServiceClient>>,
    /// The evidence service's HTTP transport; absent in a test that does not proxy.
    pub evidence_upstream: Option<Arc<HttpServiceClient>>,
    /// The simulation service's HTTP transport; absent in a test that does not proxy.
    pub simulation_upstream: Option<Arc<HttpServiceClient>>,
    /// The strategy service's HTTP transport; optional so v2 starts without it.
    pub strategy_upstream: Option<Arc<HttpServiceClient>>,
    /// The backtest worker's internal health transport; optional when no worker
    /// health URL is configured.
    pub backtest_upstream: Option<Arc<HttpServiceClient>>,
    /// The evidence service's profile run count; absent in a test that does not use it.
    pub runs: Option<Arc<dyn RunCounter>>,
    /// The simulation service's profile count; absent in a test that does not use it.
    pub simulations: Option<Arc<dyn SimulationCounter>>,
    /// The bearer-token source the gateway requires, when one is configured.
    pub token_source: Option<TokenSource>,
    /// The active authentication mode.
    pub auth_mode: AuthMode,
    /// The account services, present in accounts mode.
    pub auth: Option<Arc<AuthState>>,
    /// Concurrent in-flight request permits for bounded admission.
    pub(crate) inflight: Arc<tokio::sync::Semaphore>,
    /// The gateway's own metrics registry.
    pub metrics: Metrics,
    /// The gateway's request identifier source.
    pub request_ids: RequestIds,
    /// The gateway's drain state, shared with `/ready` and the server.
    pub drain: Drain,
    /// The coalesced readiness answer and the instant it was computed.
    pub(crate) readiness: tokio::sync::Mutex<
        Option<(
            std::time::Instant,
            axum::http::StatusCode,
            quantrule_api::HealthReport,
        )>,
    >,
}

impl std::fmt::Debug for AppState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AppState")
            .field("version", &self.version)
            .field("health", &self.health)
            .field("profiles", &self.profiles.is_some())
            .field("static_dir", &self.static_dir)
            .field("data", &self.data.is_some())
            .field("upstream", &self.upstream.is_some())
            .field("model_upstream", &self.model_upstream.is_some())
            .field("evidence_upstream", &self.evidence_upstream.is_some())
            .field("simulation_upstream", &self.simulation_upstream.is_some())
            .field("strategy_upstream", &self.strategy_upstream.is_some())
            .field("backtest_upstream", &self.backtest_upstream.is_some())
            .field("runs", &self.runs.is_some())
            .field("simulations", &self.simulations.is_some())
            .field("token_source", &self.token_source.is_some())
            .field("auth_mode", &self.auth_mode)
            .field("auth", &self.auth.is_some())
            .field("inflight", &self.inflight.available_permits())
            .field("metrics", &self.metrics)
            .field("request_ids", &self.request_ids)
            .field("drain", &self.drain)
            .finish()
    }
}

impl AppState {
    /// Build the state without any backing service.
    #[must_use]
    pub fn new(config: &Config, health: HealthRegistry) -> Self {
        Self::with_services(config, health, Services::default())
    }

    /// Build the state with whatever backing services are configured.
    #[must_use]
    pub fn with_services(config: &Config, health: HealthRegistry, services: Services) -> Self {
        let metrics = Metrics::new(
            "gateway",
            env!("CARGO_PKG_VERSION"),
            config.image_digest.as_ref().map(ToString::to_string),
        );
        let (_, shutdown) = Shutdown::channel();
        let drain = Drain::new(shutdown, Some(metrics.clone()), config.drain_timeout_http);
        Self::with_observability(
            config,
            health,
            metrics,
            RequestIds::new("gateway"),
            services,
            drain,
        )
    }

    /// Build the state with an explicit registry, identifier source and drain.
    ///
    /// The gateway binary supplies the process instance and starts the internal
    /// listener from the same registry. Tests use the deterministic default from
    /// [`Self::with_services`].
    #[must_use]
    pub fn with_observability(
        config: &Config,
        health: HealthRegistry,
        metrics: Metrics,
        request_ids: RequestIds,
        services: Services,
        drain: Drain,
    ) -> Self {
        let health = health
            .with_metrics(metrics.clone())
            .with_shutdown(drain.shutdown());
        let token_source = services.token_source.or_else(|| {
            config
                .bearer_token
                .as_deref()
                .map(TokenSource::from_trusted)
        });
        let auth_mode = if services.auth_mode == AuthMode::Open && token_source.is_some() {
            AuthMode::Token
        } else {
            services.auth_mode
        };
        let max_inflight_requests = services
            .max_inflight_requests
            .unwrap_or(crate::config::DEFAULT_MAX_INFLIGHT_REQUESTS)
            .max(1);
        let inflight = Arc::new(tokio::sync::Semaphore::new(max_inflight_requests));
        Self {
            version: VersionInfo::current(env!("CARGO_PKG_VERSION"), config.image_digest.clone()),
            health,
            profiles: services.profiles,
            static_dir: config.static_dir.clone(),
            data: services.data,
            upstream: services.upstream,
            model_upstream: services.model_upstream,
            evidence_upstream: services.evidence_upstream,
            simulation_upstream: services.simulation_upstream,
            strategy_upstream: services.strategy_upstream,
            backtest_upstream: services.backtest_upstream,
            runs: services.runs,
            simulations: services.simulations,
            token_source,
            auth_mode,
            auth: services.auth,
            inflight,
            metrics,
            request_ids,
            drain,
            readiness: tokio::sync::Mutex::new(None),
        }
    }
}

/// Bind and serve until a termination signal arrives.
///
/// # Errors
///
/// Returns [`RuntimeError::Serve`] when the address cannot be bound or the
/// server fails.
pub async fn serve(config: &Config, state: Arc<AppState>) -> Result<(), RuntimeError> {
    quantrule_runtime::serve(&config.bind, router(Arc::clone(&state)), &state.drain).await
}

#[cfg(test)]
mod tests;
