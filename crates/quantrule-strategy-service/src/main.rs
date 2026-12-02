//! The strategy service binary.
//!
//! It connects to the object store, reads packs and registers artifacts through
//! the data service, and asks the model service for a frozen bundle reference.
//! It applies no migration, owns no database, and declares no queue.

#![forbid(unsafe_code)]

use std::sync::Arc;

use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::backends::Objects;
use quantrule_runtime::client::{
    ArtifactClient, ClientError, EvidenceClient, HttpServiceClient, ModelClient, PackClient,
    Service,
};
use quantrule_runtime::config::ConfigError;
use quantrule_runtime::metrics::{self, Metrics};
use quantrule_runtime::request_id::RequestIds;
use quantrule_runtime::{
    Config, Drain, HealthRegistry, RuntimeError, Shutdown, logging, observability, serve_config,
    watch_signal,
};
use quantrule_strategy_service::{StrategyServices, StrategyState};

#[tokio::main]
async fn main() -> Result<(), RuntimeError> {
    let config = Config::from_env()?;
    logging::init("strategy", config.image_digest.as_ref())?;

    let (trigger, shutdown) = Shutdown::channel();
    let metrics = Metrics::new(
        "strategy",
        env!("CARGO_PKG_VERSION"),
        config.image_digest.as_ref().map(ToString::to_string),
    );
    let drain = Drain::new(
        shutdown.clone(),
        Some(metrics.clone()),
        config.drain_timeout_http,
    );
    metrics::start(&config, &metrics).await?;
    let mut health = HealthRegistry::named("strategy")
        .with_metrics(metrics.clone())
        .with_shutdown(shutdown.clone());
    let backend = Objects::open(&config).await?;
    let objects: Arc<dyn ObjectStore> = Arc::new(backend.clone());
    health.register("object-store", move || {
        let backend = backend.clone();
        async move { backend.check().await.map_err(|error| error.to_string()) }
    });

    let data = HttpServiceClient::from_env(Service::Data)
        .map_err(data_config_error)?
        .with_retry(metrics.clone(), shutdown.clone());
    let model = HttpServiceClient::from_env(Service::Model)
        .map_err(data_config_error)?
        .with_retry(metrics.clone(), shutdown.clone());
    let evidence = HttpServiceClient::from_env(Service::Evidence)
        .map_err(data_config_error)?
        .with_retry(metrics.clone(), shutdown);
    register_health(&mut health, data.clone(), model.clone(), evidence.clone());
    let packs: Arc<dyn PackClient> = Arc::new(data.clone());
    let artifacts: Arc<dyn ArtifactClient> = Arc::new(data);
    let model: Arc<dyn ModelClient> = Arc::new(model);
    let evidence: Arc<dyn EvidenceClient> = Arc::new(evidence);
    let state = Arc::new(StrategyState::with_services(
        &config,
        health,
        StrategyServices {
            packs: Some(packs),
            model: Some(model),
            artifacts: Some(artifacts),
            evidence: Some(evidence),
            objects: Some(objects),
        },
    ));
    if let Some(index) = std::env::args().position(|arg| arg == "--backfill-signal-refs") {
        let name = std::env::args().nth(index + 1).ok_or_else(|| {
            RuntimeError::Internal("--backfill-signal-refs needs a profile".to_owned())
        })?;
        let profile = quantrule_api::ProfileId::parse(&name).map_err(|error| {
            RuntimeError::Internal(format!("invalid profile {name:?}: {error}"))
        })?;
        let count = quantrule_strategy_service::backfill_signal_references(&state, profile)
            .await
            .map_err(|error| RuntimeError::Internal(error.to_string()))?;
        println!("backfilled {count} signal references");
        return Ok(());
    }
    tracing::info!(bind = %config.bind, "starting strategy service");
    std::mem::drop(watch_signal(trigger));
    serve_config(
        &config,
        observability::instrument(
            quantrule_strategy_service::router(state),
            metrics,
            RequestIds::from_env("strategy"),
        ),
        &drain,
    )
    .await
}

/// Register every request-time upstream probe.
///
/// A signal create resolves packs through data, the frozen bundle through model,
/// and the artifact reference through evidence. All three belong in the
/// readiness registry with the object store.
fn register_health(
    health: &mut HealthRegistry,
    data: HttpServiceClient,
    model: HttpServiceClient,
    evidence: HttpServiceClient,
) {
    quantrule_runtime::health::register_upstream(health, "data", data, Service::Data);
    quantrule_runtime::health::register_upstream(health, "model", model, Service::Model);
    quantrule_runtime::health::register_upstream(health, "evidence", evidence, Service::Evidence);
}

/// Name the missing or invalid service URL at startup.
fn data_config_error(error: ClientError) -> RuntimeError {
    let service = match &error {
        ClientError::Unconfigured { service }
        | ClientError::Unreachable { service, .. }
        | ClientError::Timeout { service }
        | ClientError::Status { service, .. }
        | ClientError::InvalidResponse { service, .. }
        | ClientError::InvalidBase { service, .. }
        | ClientError::Interrupted { service } => *service,
    };
    let name = service.url_variable();
    RuntimeError::Config(match error {
        ClientError::Unconfigured { .. } => ConfigError::Missing { name },
        _ => ConfigError::Invalid {
            name,
            value: "<invalid>".to_owned(),
            reason: "must be an absolute HTTP URL",
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use quantrule_strategy_service::router;
    use tower::ServiceExt;

    #[tokio::test]
    async fn a_down_signal_dependency_makes_ready_return_503() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
        let address = listener.local_addr().expect("address");
        drop(listener);
        let base = format!("http://{address}");
        let client = |service: Service| HttpServiceClient::new(service, &base).expect("client");

        let mut health = HealthRegistry::named("strategy");
        register_health(
            &mut health,
            client(Service::Data),
            client(Service::Model),
            client(Service::Evidence),
        );
        let state = Arc::new(StrategyState::with_services(
            &Config::default(),
            health,
            StrategyServices::default(),
        ));
        let response = router(state)
            .oneshot(Request::get("/ready").body(Body::empty()).expect("request"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let report: quantrule_api::HealthReport = serde_json::from_slice(
            &axum::body::to_bytes(response.into_body(), 65_536)
                .await
                .expect("body"),
        )
        .expect("report");
        assert_eq!(
            report.state,
            quantrule_api::ServiceState::Down,
            "{report:?}"
        );
        let names: Vec<&str> = report
            .services
            .iter()
            .map(|service| service.name.as_str())
            .collect();
        assert_eq!(names, ["data", "model", "evidence"]);
    }
}
