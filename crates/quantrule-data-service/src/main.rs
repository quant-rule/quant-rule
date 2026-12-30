//! The data service binary.
//!
//! It connects to Postgres and the object store, applies only the catalog
//! migrations, and serves the routes the gateway proxies. The profile header is
//! trusted because the gateway validates and injects it.

#![forbid(unsafe_code)]

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::backends::{Objects, migrate_owner_database, open_service_database};
use quantrule_runtime::config::migrate_only_requested;
use quantrule_runtime::metrics::{self, Metrics};
use quantrule_runtime::request_id::RequestIds;
use quantrule_runtime::{
    Config, Drain, HealthRegistry, RuntimeError, Shutdown, logging, observability, serve_config,
    watch_signal,
};

use quantrule_data_service::artifacts::{
    ArtifactObjectGate, MemoryArtifactGate, PgArtifactGate, PgArtifacts,
};
use quantrule_data_service::packs::PgPacks;
use quantrule_data_service::postgres::{PgConfigStore, PgDatasetCatalog};
use quantrule_data_service::{DataServices, DataState};

/// The catalog a route handler reads.
type CatalogHandle = Arc<dyn quantrule_data_service::DatasetCatalog>;
/// The config catalog a route handler reads.
type ConfigHandle = Arc<dyn quantrule_data_service::ConfigCatalog>;
/// The pack registry a route handler reads.
type PackHandle = Arc<dyn quantrule_data_service::PackRegistry>;
/// The artifact catalog a route handler reads.
type ArtifactHandle = Arc<dyn quantrule_data_service::ArtifactCatalog>;
/// The optional stores and the artifact object gate built from one database.
type DataServicesBundle = (
    Option<CatalogHandle>,
    Option<ConfigHandle>,
    Option<PackHandle>,
    Option<ArtifactHandle>,
    Arc<dyn ArtifactObjectGate>,
    Option<sqlx::PgPool>,
);

#[tokio::main]
async fn main() -> Result<(), RuntimeError> {
    let config = Config::from_env()?;
    logging::init("data", config.image_digest.as_ref())?;

    if migrate_only_requested() {
        return migrate_owner_database(
            &config,
            "catalog",
            "catalog",
            &quantrule_data_service::migrations::available(),
        )
        .await;
    }
    if let Err(error) = quantrule_runtime::temp::sweep_stale_directories(
        &std::env::temp_dir(),
        "quantrule-upload-",
        Duration::from_secs(3_600),
        SystemTime::now(),
    ) {
        tracing::warn!(%error, "the stale upload spool sweep failed");
    }

    let (trigger, shutdown) = Shutdown::channel();
    let metrics = Metrics::new(
        "data",
        env!("CARGO_PKG_VERSION"),
        config.image_digest.as_ref().map(ToString::to_string),
    );
    let drain = Drain::new(
        shutdown.clone(),
        Some(metrics.clone()),
        config.drain_timeout_http,
    );
    metrics::start(&config, &metrics).await?;
    let mut health = HealthRegistry::named("data")
        .with_metrics(metrics.clone())
        .with_shutdown(shutdown.clone());
    let opened = open_service_database(&config, &mut health).await?;
    let (catalog, configs, packs, artifacts, artifact_object_gate, sweep_pool): DataServicesBundle =
        match opened {
            Some(database) => {
                let pool = database.pool().clone();
                let sweep_pool = pool.clone();
                (
                    Some(Arc::new(PgDatasetCatalog::new(pool.clone()))),
                    Some(Arc::new(PgConfigStore::new(pool.clone()))),
                    Some(Arc::new(PgPacks::new(pool.clone()))),
                    Some(Arc::new(PgArtifacts::new(pool.clone()))),
                    Arc::new(PgArtifactGate::new(pool)),
                    Some(sweep_pool),
                )
            }
            None => (
                None,
                None,
                None,
                None,
                Arc::new(MemoryArtifactGate::default()),
                None,
            ),
        };

    let backend = Objects::open(&config).await?;
    let objects: Arc<dyn ObjectStore> = Arc::new(backend.clone());
    health.register("object-store", move || {
        let backend = backend.clone();
        async move { backend.check().await.map_err(|error| error.to_string()) }
    });

    let state = Arc::new(DataState::with_services(
        &config,
        health,
        DataServices {
            catalog,
            configs,
            packs,
            artifacts,
            objects: Some(Arc::clone(&objects)),
            artifact_object_gate: Some(artifact_object_gate),
        },
    ));
    if let Some(artifacts) = state.artifacts.as_ref().map(Arc::clone) {
        tokio::spawn(quantrule_data_service::artifacts::retention::spawn(
            artifacts,
            Arc::clone(&objects),
            Arc::clone(&state.artifact_object_gate),
            quantrule_data_service::artifacts::retention::SWEEP_INTERVAL,
            shutdown.clone(),
        ));
    }
    if let Some(pool) = sweep_pool {
        tokio::spawn(quantrule_data_service::object_deletions::spawn(
            pool,
            Arc::clone(&objects),
            quantrule_data_service::object_deletions::SWEEP_INTERVAL,
            shutdown.clone(),
        ));
    }
    tracing::info!(bind = %config.bind, "starting data service");
    std::mem::drop(watch_signal(trigger));
    serve_config(
        &config,
        observability::instrument(
            quantrule_data_service::router(state),
            metrics,
            RequestIds::from_env("data"),
        ),
        &drain,
    )
    .await
}
