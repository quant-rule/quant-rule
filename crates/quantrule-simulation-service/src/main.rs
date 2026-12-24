//! The simulation service binary.
//!
//! It connects to Postgres and the object store, applies only the `simulation`
//! migration ledger, and serves the ten research routes. It runs no queue
//! consumer and no run worker; a background sweep retries pending mark-mirror
//! deletions left by an erase.

#![forbid(unsafe_code)]

use std::sync::Arc;

use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::backends::{Objects, migrate_owner_database, open_service_database};
use quantrule_runtime::config::migrate_only_requested;
use quantrule_runtime::metrics::{self, Metrics};
use quantrule_runtime::request_id::RequestIds;
use quantrule_runtime::{
    Config, Drain, HealthRegistry, RuntimeError, Shutdown, logging, observability, watch_signal,
};
use quantrule_simulation_service::postgres::PgSimulationStore;
use quantrule_simulation_service::store::SimulationStore;
use quantrule_simulation_service::{SimulationServices, SimulationState, router};

#[tokio::main]
async fn main() -> Result<(), RuntimeError> {
    let config = Config::from_env()?;
    logging::init("simulation", config.image_digest.as_ref())?;

    if migrate_only_requested() {
        return migrate_owner_database(
            &config,
            "simulation",
            "simulation",
            &quantrule_simulation_service::migrations::available(),
        )
        .await;
    }

    let (trigger, shutdown) = Shutdown::channel();
    let metrics = Metrics::new(
        "simulation",
        env!("CARGO_PKG_VERSION"),
        config.image_digest.as_ref().map(ToString::to_string),
    );
    let drain = Drain::new(
        shutdown.clone(),
        Some(metrics.clone()),
        config.drain_timeout_http,
    );
    metrics::start(&config, &metrics).await?;
    let mut health = HealthRegistry::named("simulation")
        .with_metrics(metrics.clone())
        .with_shutdown(shutdown.clone());
    let opened = open_service_database(&config, &mut health).await?;
    let pool = opened.as_ref().map(|database| database.pool().clone());
    let store: Option<Arc<dyn SimulationStore>> = pool
        .as_ref()
        .map(|pool| Arc::new(PgSimulationStore::new(pool.clone())) as Arc<dyn SimulationStore>);

    let backend = Objects::open(&config).await?;
    let objects: Arc<dyn ObjectStore> = Arc::new(backend.clone());
    health.register("object-store", move || {
        let backend = backend.clone();
        async move { backend.check().await.map_err(|error| error.to_string()) }
    });
    if let Some(pool) = pool {
        let _sweep = quantrule_simulation_service::retention::spawn(
            pool,
            Arc::clone(&objects),
            quantrule_simulation_service::retention::SWEEP_INTERVAL,
            shutdown,
        );
    }

    let state = Arc::new(SimulationState::with_services(
        &config,
        health,
        SimulationServices {
            store,
            objects: Some(objects),
        },
    ));
    tracing::info!(bind = %config.bind, "starting simulation service");
    std::mem::drop(watch_signal(trigger));
    quantrule_runtime::serve_config(
        &config,
        observability::instrument(router(state), metrics, RequestIds::from_env("simulation")),
        &drain,
    )
    .await
}
