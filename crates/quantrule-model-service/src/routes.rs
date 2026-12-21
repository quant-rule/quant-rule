//! The model service's HTTP surface.
//!
//! The public route is the model compute the gateway proxies; the internal route
//! is the content-addressed bundle reference the backtest worker consumes. The
//! service trusts the profile header the gateway validates and injects: it owns
//! no profile store and never reads a run schema.
//!
//! The public response is unchanged from the coupled gateway route: the same
//! request deserialization, the same data reads through [`DataClient`], the same
//! compute, and the same [`ModelObject`] bytes.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::Router;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Json, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use quantrule_api::{
    Digest, ELPM_REPORT_VIEW_SCHEMA, ElpmDistributionRecord, ElpmGridMetadata, ElpmMassField,
    ElpmReportView, ErrorCode, EventBatch, EventRecord, HealthReport, ModelComputeRequest,
    ModelObject, ProfileId, VersionInfo,
};
use quantrule_app::artifact::render_report::MODEL_OBJECT_VERSION;
use quantrule_app::config::RunConfig;
use quantrule_app::pack::{ContentReference, MemoryReferences, ReferenceKind};
use quantrule_data::Timeframe;
use quantrule_model::elpm::ElpmBarOutput;
use quantrule_model::elpm_artifact::{out_of_range_field_names, pressure_field_names};
use quantrule_model::input::MarketStateConfig;
use quantrule_model::scope::ComputeScope;
use quantrule_runtime::client::{ClientError, DataClient};
use quantrule_runtime::http::{ApiFailure, failure, request_profile};
use quantrule_service_api::{ConfigBundle, ModelBundleManifest};
use serde::Deserialize;

use crate::bundle::{self, BundleError};
use crate::model::series::{series, series_with_convention};
use crate::model::{ModelConfig, ModelError, compute_sharded, load_run_config};
use crate::state::ModelState;

/// Map a data-service client failure onto the public envelope.
///
/// A transport failure is a 503 `service.unavailable`; an undecodable body is a
/// 500 `internal`. This is the same mapping the coupled gateway route used.
fn data_failure(error: ClientError) -> ApiFailure {
    match &error {
        ClientError::InvalidResponse { .. } | ClientError::InvalidBase { .. } => {
            failure(ErrorCode::Internal, error.to_string())
        }
        ClientError::Unreachable { .. }
        | ClientError::Timeout { .. }
        | ClientError::Unconfigured { .. }
        | ClientError::Interrupted { .. }
        | ClientError::Status { .. } => failure(ErrorCode::ServiceUnavailable, error.to_string()),
    }
}

/// Resolve a v5 bundle's pack and signal references once.
///
/// The model service only reads the data and model files, but the shared loader
/// validates every content reference in the run document. Resolving here keeps
/// the loader one implementation and still makes no per-bar call. A promoted
/// model artifact never reaches this route: the backtest worker consumes that
/// bundle directly.
async fn resolve_references(
    data: &dyn DataClient,
    profile: &ProfileId,
    bundle: &ConfigBundle,
) -> Result<MemoryReferences, ApiFailure> {
    let mut references = MemoryReferences::new();
    for reference in &bundle.references {
        let bytes = match reference.kind {
            ReferenceKind::ModelArtifact => {
                return Err(failure(
                    ErrorCode::ConfigInvalid,
                    "the model service cannot resolve a promoted model artifact",
                ));
            }
            ReferenceKind::SignalArtifact => data
                .signal_bytes(profile.clone(), reference.id.clone())
                .await
                .map_err(data_failure)?
                .ok_or_else(|| {
                    failure(
                        ErrorCode::ConfigInvalid,
                        format!("signal artifact {} is unknown", reference.id),
                    )
                })?,
            _ => data
                .pack_bytes(profile.clone(), reference.id.clone())
                .await
                .map_err(data_failure)?
                .ok_or_else(|| {
                    failure(
                        ErrorCode::ConfigInvalid,
                        format!("pack {} is unknown", reference.id),
                    )
                })?,
        };
        if Digest::sha256(&bytes) != reference.hash {
            return Err(failure(
                ErrorCode::ConfigInvalid,
                format!("reference {} does not match its hash", reference.id),
            ));
        }
        references.insert_at(
            reference.kind,
            ContentReference {
                id: reference.id.clone(),
                hash: reference.hash.clone(),
            },
            bytes,
        );
    }
    Ok(references)
}

/// The routes before state is attached.
fn routes() -> Router<Arc<ModelState>> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/version", get(version))
        .route("/model/compute", post(compute_model))
        .route("/model/elpm/report", get(elpm_report))
        .route("/internal/v1/events", get(event_batch))
        .route("/internal/v1/model/bundle", post(compute_bundle))
}

/// Build the service router.
///
/// The gateway forwards the client path unchanged, so the public route answers at
/// the root and under `/api/v1`. `/internal/v1` is service-to-service only and is
/// never proxied by the gateway.
pub fn router(state: Arc<ModelState>) -> Router {
    Router::new()
        .merge(routes())
        .nest("/api/v1", routes())
        .with_state(state)
}

async fn health(State(state): State<Arc<ModelState>>) -> Json<HealthReport> {
    let digest = state.version.image_digest.clone();
    Json(state.health.report(digest).await)
}

async fn ready(State(state): State<Arc<ModelState>>) -> (StatusCode, Json<HealthReport>) {
    let digest = state.version.image_digest.clone();
    let (ready, report) = state.health.readiness(digest).await;
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(report))
}

async fn version(State(state): State<Arc<ModelState>>) -> Json<VersionInfo> {
    Json(state.version.clone())
}

/// The model inputs resolved from the data service and the object store.
struct ModelInputs {
    data_version: Digest,
    config_id: String,
    config_hash: Digest,
    config: RunConfig,
    model: ModelConfig,
    bytes: Vec<u8>,
}

/// Resolve the dataset and config references, then materialize the run config.
async fn load_inputs(
    state: &ModelState,
    profile: ProfileId,
    data_version: Digest,
    config_id: String,
) -> Result<ModelInputs, ApiFailure> {
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let dataset = data
        .dataset_object(profile.clone(), data_version.to_string())
        .await
        .map_err(data_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::DatasetNotFound,
                format!("dataset {data_version} is unknown"),
            )
        })?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let bytes = objects
        .get(&dataset.object_key)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if Digest::sha256(&bytes) != dataset.sha256 {
        return Err(failure(
            ErrorCode::Internal,
            "the stored object does not match the catalog",
        ));
    }

    let config = data
        .config_bundle(profile.clone(), config_id.clone())
        .await
        .map_err(data_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                format!("config {config_id} is unknown"),
            )
        })?;
    if !config.valid {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            config
                .message
                .unwrap_or_else(|| "the config is invalid".to_owned()),
        ));
    }
    let config_hash = config
        .config_hash
        .clone()
        .ok_or_else(|| failure(ErrorCode::ConfigInvalid, "a valid config carries no hash"))?;
    let references = resolve_references(data.as_ref(), &profile, &config).await?;
    let files = config.files.clone();
    let run = tokio::task::spawn_blocking(move || {
        load_run_config(&files, &references, &std::env::temp_dir())
    })
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    .map_err(|error| failure(ErrorCode::ConfigInvalid, error.to_string()))?;
    let model = ModelConfig::from_run(&run);

    Ok(ModelInputs {
        data_version,
        config_id,
        config_hash,
        config: run,
        model,
        bytes,
    })
}

/// Parse a requested ladder, or `None` for the configured one.
fn parse_timeframes(values: Option<Vec<String>>) -> Result<Option<Vec<Timeframe>>, ApiFailure> {
    let Some(values) = values else {
        return Ok(None);
    };
    if values.is_empty() {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            "the model ladder is empty",
        ));
    }
    let mut parsed = Vec::with_capacity(values.len());
    for value in values {
        let timeframe = Timeframe::from_code(&value).ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                format!("unknown timeframe {value}"),
            )
        })?;
        parsed.push(timeframe);
    }
    Ok(Some(parsed))
}

/// Compute the model for a dataset and config, then store one JSON object.
async fn compute_model(
    State(state): State<Arc<ModelState>>,
    headers: HeaderMap,
    payload: Result<Json<ModelComputeRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ModelObject>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload
        .map_err(|_| failure(ErrorCode::ConfigInvalid, "the body is not a model request"))?;
    let ModelComputeRequest {
        data_version,
        config_id,
        timeframes,
    } = request;

    let inputs = load_inputs(&state, profile, data_version, config_id).await?;
    let requested = parse_timeframes(timeframes)?;

    let ModelInputs {
        data_version,
        config_id,
        config_hash,
        config,
        model,
        bytes,
    } = inputs;
    let limit = model.data.max_candles;
    let convention = config
        .data
        .canonical_metadata()
        .map_err(|error| failure(ErrorCode::ConfigInvalid, error.to_string()))?
        .timestamp_convention;
    let set =
        tokio::task::spawn_blocking(move || series_with_convention(&bytes, limit, convention))
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
            .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;
    let label = data_version.to_string();
    let computed = tokio::task::spawn_blocking(move || {
        compute_sharded(&set, &model, requested.as_deref(), &label)
    })
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    .map_err(|error| match error {
        ModelError::UnsupportedTimeframe(_) | ModelError::EmptyLadder | ModelError::Config(_) => {
            failure(ErrorCode::ConfigInvalid, error.to_string())
        }
        ModelError::Output(_) => failure(ErrorCode::Internal, error.to_string()),
    })?;

    let model_version = config
        .model_id
        .clone()
        .unwrap_or_else(|| "unknown".to_owned());
    let registry_version = crate::bundle::MODEL_REGISTRY_VERSION;
    let codes: Vec<String> = computed
        .timeframes
        .iter()
        .map(|timeframe| timeframe.code().to_owned())
        .collect();
    let ladder = codes.join("-");
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    // The object bytes carry the compiled package version. The key therefore
    // includes that package identity and the image digest, so an upgrade cannot
    // resolve to bytes written by an older build. The registry version alone is
    // not enough: it changes only when a reading changes.
    let image = state
        .version
        .image_digest
        .as_ref()
        .map_or("no-image", quantrule_api::Digest::as_hex);
    let key = format!(
        "model/{}/{}/{}/{}/{}/{}.json",
        data_version.as_hex(),
        config_hash.as_hex(),
        registry_version,
        MODEL_OBJECT_VERSION,
        image,
        ladder
    );
    let present = objects
        .exists(&key)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if present {
        // A content-addressed reference must resolve to the bytes the response
        // names. The key is fully derived from the inputs, so a mismatch means a
        // corrupted or collision-stale object; replace it with the computed one.
        let stored = objects
            .get(&key)
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
        if Digest::sha256(&stored) != Digest::sha256(&computed.bytes) {
            objects
                .put(&key, computed.bytes.clone())
                .await
                .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
        }
    } else {
        objects
            .put(&key, computed.bytes.clone())
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    }

    Ok((
        StatusCode::OK,
        Json(ModelObject {
            data_version,
            config_id,
            config_hash,
            model_version,
            timeframes: codes,
            object_key: key,
            sha256: Digest::sha256(&computed.bytes),
            bytes: computed.bytes.len() as u64,
        }),
    ))
}

/// The query on the shared ELPM diagnostic report route.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ElpmReportQuery {
    data_version: Digest,
    config_id: String,
    timeframe: String,
    #[serde(default)]
    bar: Option<usize>,
}

/// Read one ELPM reporting view for one dataset, config, timeframe, and bar.
async fn elpm_report(
    State(state): State<Arc<ModelState>>,
    headers: HeaderMap,
    query: Result<Query<ElpmReportQuery>, QueryRejection>,
) -> Result<Json<ElpmReportView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::ConfigInvalid,
            "the query needs data_version, config_id, and timeframe",
        )
    })?;
    let timeframe = Timeframe::from_code(&query.timeframe).ok_or_else(|| {
        failure(
            ErrorCode::ConfigInvalid,
            format!("unknown timeframe {}", query.timeframe),
        )
    })?;
    let inputs = load_inputs(&state, profile, query.data_version.clone(), query.config_id).await?;
    let ModelInputs {
        data_version,
        config,
        model,
        bytes,
        ..
    } = inputs;
    let model_version = config
        .model_id
        .clone()
        .ok_or_else(|| failure(ErrorCode::ConfigInvalid, "the config has no model_id"))?;
    let identity = quantrule_api::Identity::parse(&model_version)
        .map_err(|error| failure(ErrorCode::ConfigInvalid, error.reason().to_owned()))?;
    if identity.kind() != quantrule_api::IdentityKind::Model
        || identity.line() != "liquidation-pressure"
    {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            "the ELPM report requires model:liquidation-pressure",
        ));
    }
    if !model.ladder.contains(&timeframe) {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            format!(
                "the timeframe {} is not in the model ladder",
                timeframe.code()
            ),
        ));
    }
    let settings = model
        .model
        .elpm()
        .ok_or_else(|| failure(ErrorCode::ConfigInvalid, "the ELPM configuration is absent"))?;
    let lookback = settings
        .lookback(u64::from(timeframe.seconds()))
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                format!("no ELPM lookback for timeframe {}", timeframe.code()),
            )
        })?;
    let grid = quantrule_app::artifact::elpm::grid_identity(settings)
        .map_err(|message| failure(ErrorCode::Internal, message))?;
    let grid_hash = grid.metadata["grid"]["hash"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let boundary_count = grid.metadata["grid"]["boundary_count"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or_default();
    let bin_count = grid.metadata["grid"]["bin_count"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or_default();
    let limit = model.data.max_candles;
    let convention = model
        .data
        .canonical_metadata()
        .map_err(|error| failure(ErrorCode::ConfigInvalid, error.to_string()))?
        .timestamp_convention;
    let set =
        tokio::task::spawn_blocking(move || series_with_convention(&bytes, limit, convention))
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
            .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;
    let scope = ComputeScope::for_model("liquidation-pressure").ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            "the liquidation-pressure model scope is missing",
        )
    })?;
    let timeframe_secs = u64::from(timeframe.seconds());
    let run = tokio::task::spawn_blocking(move || {
        quantrule_app::pipeline::model_run_from_set_with_ladder_scoped(
            &set,
            &[timeframe],
            &model.model,
            &scope,
        )
    })
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let timeframe_model = run.timeframe(timeframe_secs).ok_or_else(|| {
        failure(
            ErrorCode::DatasetInvalid,
            format!("the {} timeframe has no complete bar", timeframe.code()),
        )
    })?;
    let outputs = timeframe_model.elpm_outputs().ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            "the liquidation-pressure run produced no ELPM output",
        )
    })?;
    let as_of = query.bar.unwrap_or_else(|| outputs.len().saturating_sub(1));
    let output = outputs.get(as_of).ok_or_else(|| {
        failure(
            ErrorCode::ConfigInvalid,
            format!("bar {as_of} is outside the {} timeframe", timeframe.code()),
        )
    })?;
    let candle = timeframe_model.candle(as_of).ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            format!("the {} bar {as_of} has no candle", timeframe.code()),
        )
    })?;
    let reading_names = pressure_field_names();
    let accounting_names = out_of_range_field_names();
    let (
        available,
        unavailable_reason_code,
        distribution_coverage_code,
        reference_close,
        window_start_bar_index,
        window_end_bar_index,
        readings,
        out_of_range,
        distribution,
    ) = match output {
        ElpmBarOutput::Unavailable(reason) => (
            false,
            Some(reason.code()),
            None,
            None,
            None,
            None,
            reading_names
                .iter()
                .map(|name| ElpmMassField {
                    name: name.clone(),
                    mass_units: None,
                })
                .collect::<Vec<_>>(),
            accounting_names
                .iter()
                .map(|name| ElpmMassField {
                    name: name.clone(),
                    mass_units: None,
                })
                .collect::<Vec<_>>(),
            Vec::new(),
        ),
        ElpmBarOutput::Available(result) => {
            let readings = reading_names
                .iter()
                .enumerate()
                .map(|(index, name)| ElpmMassField {
                    name: name.clone(),
                    mass_units: Some(result.pressure.readings[index].to_string()),
                })
                .collect::<Vec<_>>();
            let out_of_range = accounting_names
                .iter()
                .enumerate()
                .map(|(index, name)| ElpmMassField {
                    name: name.clone(),
                    mass_units: Some(result.pressure.out_of_range[index].to_string()),
                })
                .collect::<Vec<_>>();
            let distribution = quantrule_model::elpm_artifact::distribution_rows(as_of, output)
                .into_iter()
                .map(|row| ElpmDistributionRecord {
                    side_code: match row.side {
                        quantrule_model::elpm::Side::Long => 1,
                        quantrule_model::elpm::Side::Short => 2,
                    },
                    leverage_scenario_id: leverage_label(row.scenario_index).to_owned(),
                    price_bin_index: row.price_bin_index,
                    pressure_mass_units: row.pressure_mass_units.to_string(),
                })
                .collect::<Vec<_>>();
            (
                true,
                None,
                Some(result.pressure.coverage.code()),
                Some(result.reference_close),
                Some(result.window_start_bar_index),
                Some(result.window_end_bar_index),
                readings,
                out_of_range,
                distribution,
            )
        }
    };
    Ok(Json(ElpmReportView {
        schema: ELPM_REPORT_VIEW_SCHEMA.to_owned(),
        model_version,
        data_version,
        timeframe: timeframe.code().to_owned(),
        timeframe_secs,
        as_of_bar_index: as_of,
        as_of_timestamp: candle.timestamp(),
        available,
        unavailable_reason_code,
        distribution_coverage_code,
        reference_close,
        window_start_bar_index,
        window_end_bar_index,
        lookback,
        grid: ElpmGridMetadata {
            k_min: settings.k_min(),
            k_max: settings.k_max(),
            anchor: settings.anchor(),
            multiplier: settings.multiplier(),
            price_scale: settings.price_scale(),
            mass_scale: settings.mass_scale(),
            boundary_count,
            bin_count,
            grid_hash,
        },
        readings,
        out_of_range,
        distribution,
        distribution_schema: quantrule_app::artifact::elpm::ELPM_DISTRIBUTION_SCHEMA.to_owned(),
    }))
}

fn leverage_label(index: usize) -> &'static str {
    match index {
        0 => "5x",
        1 => "10x",
        2 => "20x",
        3 => "50x",
        4 => "100x",
        _ => "unknown",
    }
}

/// The query on the internal event-batch route.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EventsQuery {
    data_version: Digest,
    timeframe: String,
}

/// Read one stored dataset by reference and verify its bytes.
async fn dataset_bytes(
    state: &ModelState,
    profile: ProfileId,
    data_version: &Digest,
) -> Result<Vec<u8>, ApiFailure> {
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let dataset = data
        .dataset_object(profile, data_version.to_string())
        .await
        .map_err(data_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::DatasetNotFound,
                format!("dataset {data_version} is unknown"),
            )
        })?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let bytes = objects
        .get(&dataset.object_key)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if Digest::sha256(&bytes) != dataset.sha256 {
        return Err(failure(
            ErrorCode::Internal,
            "the stored object does not match the catalog",
        ));
    }
    Ok(bytes)
}

/// Publish one engine event record in the API shape.
fn published(record: &quantrule_model::events::EventRecord) -> EventRecord {
    EventRecord {
        event_code: record.event_code,
        event_type: record.event_type.code(),
        event_subtype: record.event_subtype_code,
        source: record.source_code,
        occurred_bar: u64::try_from(record.occurred_bar_index).unwrap_or(u64::MAX),
        available_bar: u64::try_from(record.available_bar_index).unwrap_or(u64::MAX),
        direction: record.direction_code,
        reference_code: record.reference_code,
        primary_value: record.primary_value,
        reference_value: record.reference_value,
    }
}

/// Compute one timeframe's event batch for a stored dataset.
///
/// Inspection is outside the run and writes nothing. The batch is the one the
/// `events` command publishes: the registry's default configuration over the
/// requested timeframe alone. A timeframe's events do not depend on the other
/// members of the ladder, so the single-timeframe shard is the full answer.
async fn event_batch(
    State(state): State<Arc<ModelState>>,
    headers: HeaderMap,
    query: Result<Query<EventsQuery>, QueryRejection>,
) -> Result<Json<EventBatch>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::DatasetInvalid,
            "the query names no data_version and timeframe",
        )
    })?;
    let timeframe = Timeframe::from_code(&query.timeframe).ok_or_else(|| {
        failure(
            ErrorCode::DatasetInvalid,
            format!("unknown timeframe {}", query.timeframe),
        )
    })?;
    let bytes = dataset_bytes(&state, profile, &query.data_version).await?;
    let code = timeframe.code().to_owned();
    let events = tokio::task::spawn_blocking(move || {
        let set = series(&bytes, quantrule_data::MAX_SERIES)
            .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;
        let run = quantrule_app::pipeline::model_run_from_set_with_ladder(
            &set,
            &[timeframe],
            &MarketStateConfig::default(),
        );
        let model = run
            .timeframe(u64::from(timeframe.seconds()))
            .ok_or_else(|| {
                failure(
                    ErrorCode::DatasetInvalid,
                    format!("the {} timeframe has no complete bar", timeframe.code()),
                )
            })?;
        Ok::<_, ApiFailure>(model.all_events().iter().map(published).collect())
    })
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))??;
    Ok(Json(EventBatch {
        data_version: query.data_version,
        timeframe: code,
        events,
    }))
}

/// One internal model-bundle request.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelBundleRequest {
    data_version: Digest,
    config_id: String,
    #[serde(default)]
    model_id: Option<String>,
}

/// Compute the model once, store the bundle artifacts, and return the manifest.
async fn compute_bundle(
    State(state): State<Arc<ModelState>>,
    headers: HeaderMap,
    payload: Result<Json<ModelBundleRequest>, JsonRejection>,
) -> Result<Json<ModelBundleManifest>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::ConfigInvalid,
            "the body is not a model bundle request",
        )
    })?;
    let inputs = load_inputs(&state, profile, request.data_version, request.config_id).await?;
    let ModelInputs {
        data_version,
        config_id,
        config_hash,
        mut config,
        mut model,
        bytes,
    } = inputs;
    if let Some(model_id) = request.model_id {
        let identity = quantrule_api::Identity::parse(&model_id)
            .map_err(|error| failure(ErrorCode::ConfigInvalid, error.reason().to_owned()))?;
        if identity.kind() != quantrule_api::IdentityKind::Model
            || quantrule_model::candidate_model(identity.line()).is_none()
            || !quantrule_model::is_executable_model(identity.line())
        {
            return Err(failure(
                ErrorCode::ConfigInvalid,
                format!("{model_id} is not an executable candidate domain model"),
            ));
        }
        if identity.line() == "liquidation-pressure" && config.model.elpm().is_none() {
            return Err(failure(
                ErrorCode::ConfigInvalid,
                "the liquidation-pressure model requires an elpm configuration block",
            ));
        }
        config.model_id = Some(model_id.clone());
        model.model_id = Some(model_id);
    }

    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let ladder = bundle::ladder_codes(&model);
    let model_version = config
        .model_id
        .clone()
        .unwrap_or_else(|| "unknown".to_owned());
    let registry_token = bundle::registry_token(&config);
    let manifest_key = bundle::manifest_key_for(
        &data_version,
        &config_hash,
        state.version.image_digest.as_ref(),
        &ladder,
        &registry_token,
    );
    if let Some(manifest) = bundle::cached_manifest(
        objects.as_ref(),
        &manifest_key,
        &data_version,
        &config_id,
        &config_hash,
        &model_version,
        &ladder,
    )
    .await
    .map_err(bundle_failure)?
    {
        return Ok(Json(manifest));
    }

    let build_version = data_version.clone();
    let build_hash = config_hash.clone();
    let build_image = state.version.image_digest.clone();
    // A dropped request means the caller is gone; the guard tells the blocking
    // compute to stop between timeframes. It stays alive through publication so
    // a disconnect during the upload stops the next artifact too.
    let cancelled = Arc::new(AtomicBool::new(false));
    let _cancel_guard = CancelOnDrop(Arc::clone(&cancelled));
    let cancel_for_build = Arc::clone(&cancelled);
    let built = tokio::task::spawn_blocking(move || {
        bundle::build(
            &config,
            &model,
            &bytes,
            &build_version,
            &build_hash,
            build_image.as_ref(),
            &|| cancel_for_build.load(Ordering::SeqCst),
        )
    })
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    .map_err(bundle_failure)?;

    let manifest = bundle::publish(
        objects.as_ref(),
        &built,
        data_version,
        config_id,
        config_hash,
        Arc::clone(&cancelled),
    )
    .await
    .map_err(bundle_failure)?;
    Ok(Json(manifest))
}

/// Set a cancellation flag when the request future is dropped.
struct CancelOnDrop(Arc<AtomicBool>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// Map a bundle failure onto the public envelope.
fn bundle_failure(error: BundleError) -> ApiFailure {
    match error {
        BundleError::EmptyLadder => failure(ErrorCode::ConfigInvalid, error.to_string()),
        BundleError::EmptyPeriod | BundleError::Series(_) => {
            failure(ErrorCode::DatasetInvalid, error.to_string())
        }
        BundleError::Output(_) | BundleError::Store(_) => {
            failure(ErrorCode::Internal, error.to_string())
        }
        BundleError::Cancelled => failure(ErrorCode::ServiceUnavailable, error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::RunArtifactReference;
    use quantrule_runtime::client::MemoryDataClient;

    fn bundle(id: Digest, hash: Digest) -> ConfigBundle {
        ConfigBundle {
            config_id: "cfg_v5".to_owned(),
            references: vec![RunArtifactReference {
                kind: ReferenceKind::StrategyPack,
                id,
                hash,
                pack: None,
            }],
            files: std::collections::BTreeMap::new(),
            valid: true,
            message: None,
            config_hash: None,
        }
    }

    #[tokio::test]
    async fn a_pack_reference_is_resolved_from_the_data_service() {
        let data = MemoryDataClient::default();
        let profile = ProfileId::parse("default").expect("profile");
        let bytes = b"canonical pack".to_vec();
        let id = Digest::sha256(&bytes);
        data.add_pack_bytes(&profile, &id, bytes.clone());
        let resolved = resolve_references(&data, &profile, &bundle(id.clone(), id.clone()))
            .await
            .expect("the pack resolves");
        assert_eq!(
            resolved.get(
                ReferenceKind::StrategyPack,
                &ContentReference {
                    id: id.clone(),
                    hash: id
                }
            ),
            Some(bytes.as_slice())
        );
    }

    #[tokio::test]
    async fn a_missing_pack_is_refused() {
        let data = MemoryDataClient::default();
        let profile = ProfileId::parse("default").expect("profile");
        let id = Digest::sha256(b"missing");
        let error = resolve_references(&data, &profile, &bundle(id.clone(), id))
            .await
            .expect_err("the pack is missing");
        assert_eq!(error.0, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn a_tampered_pack_is_refused() {
        let data = MemoryDataClient::default();
        let profile = ProfileId::parse("default").expect("profile");
        let id = Digest::sha256(b"expected");
        data.add_pack_bytes(&profile, &id, b"tampered".to_vec());
        let error = resolve_references(&data, &profile, &bundle(id.clone(), id))
            .await
            .expect_err("the bytes do not match");
        assert_eq!(error.0, StatusCode::BAD_REQUEST);
    }
}
