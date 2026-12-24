//! Shared model-service input resolution and error mapping.
//!
//! The public compute route, ELPM report, event batch, and internal bundle
//! share one data/config resolution path and one client-error mapping.

use quantrule_api::{Digest, ErrorCode, ProfileId};
use quantrule_app::config::RunConfig;
use quantrule_app::pack::{ContentReference, MemoryReferences, ReferenceKind};
use quantrule_data::Timeframe;
use quantrule_runtime::client::{ClientError, DataClient};
use quantrule_runtime::http::{ApiFailure, failure};
use quantrule_service_api::ConfigBundle;

use crate::model::{ModelConfig, load_run_config};
use crate::state::ModelState;

/// Map a data-service client failure onto the public envelope.
///
/// A transport failure is a 503 `service.unavailable`; an undecodable body is a
/// 500 `internal`. This is the same mapping the coupled gateway route used.
pub(super) fn data_failure(error: ClientError) -> ApiFailure {
    match &error {
        ClientError::InvalidResponse { .. } | ClientError::InvalidBase { .. } => {
            failure(ErrorCode::Internal, error.public_message())
        }
        ClientError::Unreachable { .. }
        | ClientError::Timeout { .. }
        | ClientError::Unconfigured { .. }
        | ClientError::Interrupted { .. }
        | ClientError::Status { .. } => {
            failure(ErrorCode::ServiceUnavailable, error.public_message())
        }
    }
}

/// Resolve a v5 bundle's pack and signal references once.
///
/// The model service only reads the data and model files, but the shared loader
/// validates every content reference in the run document. Resolving here keeps
/// the loader one implementation and still makes no per-bar call. A promoted
/// model artifact never reaches this route: the backtest worker consumes that
/// bundle directly.
pub(super) async fn resolve_references(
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

/// The model inputs resolved from the data service and the object store.
pub(super) struct ModelInputs {
    pub(super) data_version: Digest,
    pub(super) config_id: String,
    pub(super) config_hash: Digest,
    pub(super) config: RunConfig,
    pub(super) model: ModelConfig,
    pub(super) bytes: Vec<u8>,
}

/// Resolve the dataset and config references, then materialize the run config.
pub(super) async fn load_inputs(
    state: &ModelState,
    profile: ProfileId,
    data_version: Digest,
    config_id: String,
) -> Result<ModelInputs, ApiFailure> {
    quantrule_runtime::client::validate_reference_id(&config_id)
        .map_err(|reason| failure(ErrorCode::ConfigInvalid, format!("the config id {reason}")))?;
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
pub(super) fn parse_timeframes(
    values: Option<Vec<String>>,
) -> Result<Option<Vec<Timeframe>>, ApiFailure> {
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
