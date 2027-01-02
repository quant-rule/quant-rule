//! The gateway binary.
//!
//! The gateway owns profiles, the static client, the proxy surface, and health.
//! It reads no catalog, run, research, or model schema: data, model, evidence,
//! simulation, and strategy calls go through the internal client, and the
//! public routes are proxied to `qr-data`, `qr-model`, `qr-evidence`, and
//! `qr-simulation`. The strategy service is probed only when its optional URL is
//! configured. The profile store is Postgres.

use std::sync::Arc;

use quantrule_api::AuthMode;
use quantrule_gateway::adapters::postgres::PgProfileStore;
use quantrule_gateway::adapters::postgres::auth::PgAuthStore;
use quantrule_gateway::auth::AuthState;
use quantrule_gateway::auth::mailer::from_config as mailer_from_config;
use quantrule_gateway::auth::store::AuthStore;
use quantrule_gateway::auth::token::RandomTokens;
use quantrule_gateway::config::AuthConfig;
use quantrule_gateway::profile::ProfileStore;
use quantrule_gateway::server::{self, AppState, Services};
use quantrule_gateway::token::TokenSource;
use quantrule_runtime::adapters::QueueConsumer;
use quantrule_runtime::backends::{ControlQueue, migrate_owner_database, open_service_database};
use quantrule_runtime::client::{ClientError, DataClient, HttpServiceClient, Service};
use quantrule_runtime::config::{ConfigError, migrate_only_requested};
use quantrule_runtime::metrics::{self, Metrics};
use quantrule_runtime::queue::QueueKind;
use quantrule_runtime::request_id::RequestIds;
use quantrule_runtime::{
    Config, Drain, HealthRegistry, RuntimeError, Shutdown, client_config_error, logging,
    watch_signal,
};

#[tokio::main]
async fn main() -> Result<(), RuntimeError> {
    if std::env::args().nth(1).as_deref() == Some("--healthcheck") {
        std::process::exit(quantrule_gateway::healthcheck::run(
            std::env::args().skip(2),
        ));
    }
    let config = Config::from_env()?;
    logging::init("gateway", config.image_digest.as_ref())?;

    if migrate_only_requested() {
        return migrate_owner_database(
            &config,
            "gateway",
            "gateway",
            &quantrule_gateway::migrations::gateway(),
        )
        .await;
    }

    let (trigger, shutdown) = Shutdown::channel();
    let metrics = Metrics::new(
        "gateway",
        env!("CARGO_PKG_VERSION"),
        config.image_digest.as_ref().map(ToString::to_string),
    );
    let drain = Drain::new(
        shutdown.clone(),
        Some(metrics.clone()),
        config.drain_timeout_http,
    );
    metrics::start(&config, &metrics).await?;
    tracing::info!("starting gateway");

    let bearer_configured = config.bearer_token.is_some() || config.bearer_token_file.is_some();
    let auth_config = AuthConfig::from_env(bearer_configured)?;
    let max_inflight_requests = quantrule_gateway::config::admission_limit_from_env()?;
    // A container binds 0.0.0.0 and publishes a host loopback port. The
    // Compose file declares that host bind and the container marker; a direct
    // binary is checked against its real bind and cannot use the override.
    let override_bind = std::env::var("QR_AUTH_PUBLIC_BIND").ok();
    let container_published =
        std::env::var("QR_CONTAINER_PUBLISHED_BIND").is_ok_and(|value| value == "1");
    let public_bind = quantrule_gateway::config::resolve_public_bind(
        &config.bind,
        override_bind.as_deref(),
        container_published,
    )?;
    quantrule_gateway::config::validate_auth_bind(auth_config.mode, &public_bind)?;
    quantrule_gateway::config::validate_accounts_bind(
        auth_config.mode,
        auth_config.public_url.as_deref(),
        &public_bind,
    )?;
    let auth_mode = auth_config.mode;
    let token_source = if auth_mode == AuthMode::Token {
        match TokenSource::start(&config, metrics.clone())? {
            Some(source) => Some(source),
            None => {
                return Err(RuntimeError::Config(ConfigError::Missing {
                    name: "QR_BEARER_TOKEN_FILE",
                }));
            }
        }
    } else {
        None
    };
    if let Some(source) = &token_source {
        let _reload = source.spawn_reload(shutdown.clone());
        tracing::info!("gateway bearer token rotation is armed");
    }

    let mut health = HealthRegistry::named("gateway").with_shutdown(shutdown.clone());
    let database = open_service_database(&config, &mut health).await?;
    let pool = database.as_ref().map(|database| database.pool().clone());
    let profiles: Option<Arc<dyn ProfileStore>> = pool
        .as_ref()
        .map(|pool| Arc::new(PgProfileStore::new(pool.clone())) as Arc<dyn ProfileStore>);
    let auth_store: Option<Arc<dyn AuthStore>> = pool
        .as_ref()
        .map(|pool| Arc::new(PgAuthStore::new(pool.clone())) as Arc<dyn AuthStore>);
    let auth = match auth_mode {
        AuthMode::Accounts => {
            let Some(store) = auth_store else {
                return Err(RuntimeError::Config(ConfigError::Missing {
                    name: "QR_DATABASE_URL_FILE",
                }));
            };
            Some(Arc::new(AuthState {
                store,
                mailer: mailer_from_config(&auth_config.mail),
                config: auth_config,
                tokens: Arc::new(RandomTokens),
                verify_limiter: Arc::new(
                    quantrule_gateway::auth::limiter::AttemptLimiter::default(),
                ),
            }))
        }
        AuthMode::Open | AuthMode::Token => None,
    };

    let data_upstream = HttpServiceClient::from_env(Service::Data)
        .map_err(client_config_error)?
        .with_retry(metrics.clone(), shutdown.clone());
    let data: Arc<dyn DataClient> = Arc::new(data_upstream.clone());
    let data_upstream = Arc::new(data_upstream);
    let model_upstream = HttpServiceClient::from_env(Service::Model)
        .map_err(client_config_error)?
        .with_retry(metrics.clone(), shutdown.clone());
    let evidence_upstream = Arc::new(
        HttpServiceClient::from_env(Service::Evidence)
            .map_err(client_config_error)?
            .with_retry(metrics.clone(), shutdown.clone()),
    );
    let simulation_upstream = Arc::new(
        HttpServiceClient::from_env(Service::Simulation)
            .map_err(client_config_error)?
            .with_retry(metrics.clone(), shutdown.clone()),
    );
    // The strategy service is the seventh unit. A v2 profile does not deploy it
    // and leaves the URL absent, so the gateway starts and skips its probe.
    let strategy_upstream = match HttpServiceClient::from_env(Service::Strategy) {
        Ok(client) => Some(Arc::new(
            client.with_retry(metrics.clone(), shutdown.clone()),
        )),
        Err(ClientError::Unconfigured { .. }) => None,
        Err(error) => return Err(client_config_error(error)),
    };
    let backtest_upstream = match HttpServiceClient::from_env(Service::Backtest) {
        Ok(client) => Some(Arc::new(
            client.with_retry(metrics.clone(), shutdown.clone()),
        )),
        Err(ClientError::Unconfigured { .. }) => None,
        Err(error) => return Err(client_config_error(error)),
    };

    let state = Arc::new(AppState::with_observability(
        &config,
        health,
        metrics,
        RequestIds::from_env("gateway"),
        Services {
            profiles,
            data: Some(data),
            upstream: Some(data_upstream),
            model_upstream: Some(Arc::new(model_upstream)),
            evidence_upstream: Some(evidence_upstream.clone()),
            simulation_upstream: Some(simulation_upstream.clone()),
            strategy_upstream,
            backtest_upstream,
            runs: Some(evidence_upstream),
            simulations: Some(simulation_upstream),
            token_source,
            auth_mode,
            auth,
            max_inflight_requests: Some(max_inflight_requests),
        },
        drain,
    ));

    if auth_mode == AuthMode::Accounts {
        if let Some(auth) = state.auth.as_ref() {
            let _retention = tokio::spawn(quantrule_gateway::auth::retention::sweep(
                Arc::clone(&auth.store),
                shutdown.clone(),
            ));
        }
        match ControlQueue::open(&config).await {
            Ok(queue) => {
                let names = queue.names().clone();
                let queue_name = names.name(QueueKind::Notify).to_owned();
                let consumer: Arc<dyn QueueConsumer> = Arc::new(queue);
                let _notify = quantrule_gateway::notify::spawn(
                    Arc::clone(&state),
                    consumer,
                    queue_name,
                    shutdown.clone(),
                    Some(state.metrics.clone()),
                );
                tracing::info!("gateway result-email consumer is armed");
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "the result-email consumer is disabled; login still works"
                );
            }
        }
    }
    std::mem::drop(watch_signal(trigger));
    tracing::info!(bind = %config.bind, "starting gateway");
    server::serve(&config, state).await
}
