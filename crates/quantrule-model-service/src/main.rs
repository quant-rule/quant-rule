//! The model service binary.
//!
//! It connects to the object store, reads the catalog references through the data
//! service, and serves the public model compute and the internal model bundle.
//! It applies no migration and owns no database schema.

#![forbid(unsafe_code)]

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::backends::Objects;
use quantrule_runtime::client::{ClientError, DataClient, HttpServiceClient, Service};
use quantrule_runtime::config::ConfigError;
use quantrule_runtime::metrics::{self, Metrics};
use quantrule_runtime::request_id::RequestIds;
use quantrule_runtime::{
    Config, Drain, HealthRegistry, RuntimeError, Shutdown, logging, observability, serve_config,
    watch_signal,
};

use quantrule_model_service::{ModelServices, ModelState};

#[tokio::main]
async fn main() -> Result<(), RuntimeError> {
    let config = Config::from_env()?;
    logging::init("model", config.image_digest.as_ref())?;
    if let Err(error) = quantrule_runtime::temp::sweep_stale_directories(
        &std::env::temp_dir(),
        "quantrule-model-bundle-",
        // A model bundle is bounded by the 900-second compute deadline; one
        // hour is safely older than any live attempt.
        Duration::from_secs(3_600),
        SystemTime::now(),
    ) {
        tracing::warn!(%error, "the stale model staging sweep failed");
    }

    let (trigger, shutdown) = Shutdown::channel();
    let metrics = Metrics::new(
        "model",
        env!("CARGO_PKG_VERSION"),
        config.image_digest.as_ref().map(ToString::to_string),
    );
    let drain = Drain::new(
        shutdown.clone(),
        Some(metrics.clone()),
        config.drain_timeout_http,
    );
    metrics::start(&config, &metrics).await?;
    let mut health = HealthRegistry::named("model")
        .with_metrics(metrics.clone())
        .with_shutdown(shutdown.clone());
    let backend = Objects::open(&config).await?;
    let objects: Arc<dyn ObjectStore> = Arc::new(backend.clone());
    health.register("object-store", move || {
        let backend = backend.clone();
        async move { backend.check().await.map_err(|error| error.to_string()) }
    });

    let data_client = HttpServiceClient::from_env(Service::Data)
        .map_err(data_config_error)?
        .with_retry(metrics.clone(), shutdown);
    register_health(&mut health, data_client.clone());
    let data: Arc<dyn DataClient> = Arc::new(data_client);
    let state = Arc::new(ModelState::with_services(
        &config,
        health,
        ModelServices {
            data: Some(data),
            objects: Some(objects),
        },
    ));
    tracing::info!(bind = %config.bind, "starting model service");
    std::mem::drop(watch_signal(trigger));
    serve_config(
        &config,
        observability::instrument(
            quantrule_model_service::router(state),
            metrics,
            RequestIds::from_env("model"),
        ),
        &drain,
    )
    .await
}

/// Register the request-time upstream probes.
///
/// The model computes through the data service, so the data service belongs in
/// the same readiness registry as the object store.
fn register_health(health: &mut HealthRegistry, data: HttpServiceClient) {
    quantrule_runtime::health::register_upstream(health, "data", data, Service::Data);
}

/// Name the missing or invalid `QR_DATA_URL` at startup.
fn data_config_error(error: ClientError) -> RuntimeError {
    let name = Service::Data.url_variable();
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
    use quantrule_model_service::router;
    use tower::ServiceExt;

    #[tokio::test]
    async fn a_down_data_dependency_makes_ready_return_503() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
        let address = listener.local_addr().expect("address");
        drop(listener);

        let mut health = HealthRegistry::named("model");
        register_health(
            &mut health,
            HttpServiceClient::new(Service::Data, &format!("http://{address}")).expect("client"),
        );
        let state = Arc::new(ModelState::with_services(
            &Config::default(),
            health,
            ModelServices::default(),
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
        assert_eq!(report.services.len(), 1);
        assert_eq!(report.services[0].name, "data");
        assert_eq!(report.services[0].state, quantrule_api::ServiceState::Down);
    }
}
