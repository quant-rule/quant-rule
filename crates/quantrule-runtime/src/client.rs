//! The internal service client contract.
//!
//! A service reaches another only through this seam: a named service, a path on
//! the `quantrule.internal/v1` surface, and an opaque body. The contract is
//! bytes-only on purpose. Typed payloads belong to the service that owns the
//! endpoint, and a concrete HTTP transport lands with the first proxied route;
//! P1 freezes the seam so the gateway and the workers share one vocabulary.
//!
//! Timeouts, retries, and the 503 mapping are transport policy, not contract.
//! They are applied by the concrete client, never by a caller.

use quantrule_api::{
    ArtifactKind, ArtifactReferenceCount, ArtifactReferenceKind, ArtifactReferenceRequest,
    DatasetReferenceCount, DatasetReferenceKind, DatasetReferenceRequest, DatasetSummary, Digest,
    ProfileId, ReleaseArtifactReferenceRequest, ReleaseDatasetReferenceRequest,
};
use quantrule_service_api::{ConfigBundle, DatasetObject};
use std::collections::BTreeMap;

use crate::adapters::BoxFuture;

mod artifacts;
mod counts;
mod evidence;
mod http;
mod memory;
mod model;
mod packs;
mod stage;

pub use artifacts::{ArtifactClient, MemoryArtifacts};
pub use counts::{COUNT_PAGE, MemoryCounts, RunCounter, SimulationCounter};
pub use evidence::{EvidenceClient, MemoryEvidence};
pub(crate) use http::upstream_message;
pub use http::{
    HttpServiceClient, MAX_SIGNAL_ARTIFACT_BYTES, MODEL_COMPUTE_TIMEOUT, REQUEST_TIMEOUT,
};
pub use memory::MemoryClient;
pub use model::{MemoryModel, ModelClient};
pub use packs::{MemoryPacks, PackClient};
pub use stage::{MemoryStageClient, StageClient};

/// A service reachable on the internal network.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Service {
    /// Ingestion, the catalog, and the dataset ladder.
    Data,
    /// Model compute and model bundles.
    Model,
    /// Run records, finalization, and research memory.
    Evidence,
    /// Chart-first research.
    Simulation,
    /// The backtest worker's health endpoint; it exposes no other route.
    Backtest,
    /// The stateless signal-mode strategy compute.
    Strategy,
}

impl Service {
    /// The service name used in a health report and in an error.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::Model => "model",
            Self::Evidence => "evidence",
            Self::Simulation => "simulation",
            Self::Backtest => "backtest",
            Self::Strategy => "strategy",
        }
    }

    /// The environment variable that names its base URL.
    #[must_use]
    pub fn url_variable(self) -> &'static str {
        match self {
            Self::Data => "QR_DATA_URL",
            Self::Model => "QR_MODEL_URL",
            Self::Evidence => "QR_EVIDENCE_URL",
            Self::Simulation => "QR_SIMULATION_URL",
            Self::Backtest => "QR_BACKTEST_HEALTH_URL",
            Self::Strategy => "QR_STRATEGY_URL",
        }
    }
}

/// The HTTP method of an internal call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    /// A read.
    Get,
    /// A write or a submission.
    Post,
}

impl Method {
    /// The wire token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
        }
    }
}

/// One request on the internal surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceRequest {
    /// The method.
    pub method: Method,
    /// The path, beginning with `/`.
    pub path: String,
    /// Request headers the transport may forward. The profile header travels
    /// here; a service never invents one.
    pub headers: BTreeMap<String, String>,
    /// The body; empty for a read.
    pub body: Vec<u8>,
}

impl ServiceRequest {
    /// A read.
    #[must_use]
    pub fn get(path: impl Into<String>) -> Self {
        Self {
            method: Method::Get,
            path: path.into(),
            headers: BTreeMap::new(),
            body: Vec::new(),
        }
    }

    /// Add one request header.
    #[must_use]
    pub fn with_header(mut self, name: &str, value: impl Into<String>) -> Self {
        self.headers.insert(name.to_owned(), value.into());
        self
    }

    /// A write with a body.
    #[must_use]
    pub fn post(path: impl Into<String>, body: impl Into<Vec<u8>>) -> Self {
        Self {
            method: Method::Post,
            path: path.into(),
            headers: BTreeMap::new(),
            body: body.into(),
        }
    }
}

/// One internal response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceResponse {
    /// The HTTP status.
    pub status: u16,
    /// The content type, when the service set one.
    pub content_type: Option<String>,
    /// The entity tag, when the service set one.
    pub etag: Option<String>,
    /// The body bytes; a reference or a small envelope, never a candle series.
    pub body: Vec<u8>,
}

impl ServiceResponse {
    /// A successful JSON response.
    #[must_use]
    pub fn json(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            content_type: Some("application/json".to_owned()),
            etag: None,
            body: body.into(),
        }
    }
}

/// Why an internal call did not produce a response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientError {
    /// The service could not be reached.
    Unreachable {
        /// Which service.
        service: Service,
        /// The transport message.
        message: String,
    },
    /// The call exceeded its deadline.
    Timeout {
        /// Which service.
        service: Service,
    },
    /// The service has no URL configured.
    Unconfigured {
        /// Which service.
        service: Service,
    },
    /// The service answered with a status the caller must handle.
    Status {
        /// Which service.
        service: Service,
        /// The HTTP status.
        status: u16,
        /// The upstream message, when it carried one.
        message: String,
    },
    /// The service answered with bytes the contract cannot decode.
    InvalidResponse {
        /// Which service.
        service: Service,
        /// What was wrong.
        message: String,
    },
    /// The configured base URL is not an absolute HTTP URL.
    InvalidBase {
        /// Which service.
        service: Service,
        /// What was wrong.
        message: String,
    },
    /// The call stopped because the process began draining.
    Interrupted {
        /// Which service.
        service: Service,
    },
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable { service, message } => {
                write!(formatter, "{} is unreachable: {message}", service.name())
            }
            Self::Timeout { service } => {
                write!(formatter, "{} did not answer in time", service.name())
            }
            Self::Unconfigured { service } => write!(
                formatter,
                "{} is not configured; set {}",
                service.name(),
                service.url_variable()
            ),
            Self::Status {
                service,
                status,
                message,
            } => write!(formatter, "{} answered {status}: {message}", service.name()),
            Self::InvalidResponse { service, message } => {
                write!(
                    formatter,
                    "{} answered an invalid body: {message}",
                    service.name()
                )
            }
            Self::InvalidBase { service, message } => {
                write!(
                    formatter,
                    "the {} base URL is invalid: {message}",
                    service.name()
                )
            }
            Self::Interrupted { service } => write!(
                formatter,
                "the {} call stopped because the process is draining",
                service.name()
            ),
        }
    }
}

impl std::error::Error for ClientError {}

impl ClientError {
    /// A client-safe description: stable service and status, no transport
    /// message, upstream body, or internal URL.
    #[must_use]
    pub fn public_message(&self) -> String {
        match self {
            Self::Unreachable { service, .. } => {
                format!("the {} service is unreachable", service.name())
            }
            Self::Timeout { service } => {
                format!("the {} service did not answer in time", service.name())
            }
            Self::Unconfigured { service } => {
                format!("the {} service is not configured", service.name())
            }
            Self::Status {
                service, status, ..
            } => format!("the {} service answered HTTP {status}", service.name()),
            Self::InvalidResponse { service, .. } => {
                format!(
                    "the {} service returned an invalid response",
                    service.name()
                )
            }
            Self::InvalidBase { service, .. } => {
                format!("the {} service is misconfigured", service.name())
            }
            Self::Interrupted { service } => {
                format!("the {} call was interrupted by shutdown", service.name())
            }
        }
    }
}

/// Percent-encode one identifier as a single URL path segment.
///
/// Every byte outside the RFC 3986 unreserved set is encoded. A dot is kept
/// only between alphanumerics, so `..`, a leading dot, and path-like dot
/// segments never become traversal segments while an ordinary `.json` name
/// stays readable to its route.
#[must_use]
pub fn encode_path_segment(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut encoded = String::with_capacity(value.len());
    for (index, &byte) in bytes.iter().enumerate() {
        let safe_dot = byte == b'.'
            && index > 0
            && index + 1 < bytes.len()
            && bytes[index - 1].is_ascii_alphanumeric()
            && bytes[index + 1].is_ascii_alphanumeric();
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'~') || safe_dot {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push_str(&format!("{byte:02X}"));
        }
    }
    encoded
}

/// Validate one client-supplied reference identifier before it enters an
/// internal path or a lookup.
///
/// A reference is a short opaque token, never a path: empty values, path
/// separators, parent segments, whitespace, control characters, and lengths
/// above 256 bytes are refused.
///
/// # Errors
///
/// Returns a stable reason when the value is not a reference identifier.
pub fn validate_reference_id(value: &str) -> Result<(), &'static str> {
    if value.is_empty() || value.len() > 256 {
        return Err("must be 1 to 256 bytes");
    }
    if value.bytes().any(|byte| {
        byte.is_ascii_control() || byte.is_ascii_whitespace() || matches!(byte, b'/' | b'\\')
    }) {
        return Err("must not contain paths or whitespace");
    }
    if value == ".." || value.contains("..") || value.starts_with('.') {
        return Err("must not contain a parent path segment");
    }
    Ok(())
}

/// The one seam through which a service calls another.
pub trait ServiceClient: Send + Sync {
    /// Send one request to one service.
    fn send(
        &self,
        service: Service,
        request: ServiceRequest,
    ) -> BoxFuture<Result<ServiceResponse, ClientError>>;
}

/// The data service's internal reads, as the gateway and the worker use them.
///
/// The trait carries references only: a config bundle, a dataset object, and a
/// count. A fake implements it without a socket, so a route or a worker hop is
/// tested against the contract rather than a live service.
pub trait DataClient: Send + Sync {
    /// Read one config bundle, or `None` when the profile holds no such config.
    fn config_bundle(
        &self,
        profile: ProfileId,
        config_id: String,
    ) -> BoxFuture<Result<Option<ConfigBundle>, ClientError>>;

    /// Read one dataset object, or `None` when the profile holds no such dataset.
    fn dataset_object(
        &self,
        profile: ProfileId,
        data_version: String,
    ) -> BoxFuture<Result<Option<DatasetObject>, ClientError>>;

    /// List a profile's datasets, newest first by last bar.
    fn dataset_summaries(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<DatasetSummary>, ClientError>>;

    /// Read one pack's canonical bytes, or `None` when the pack is unknown.
    fn pack_bytes(
        &self,
        profile: ProfileId,
        pack_id: Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>>;

    /// Read one signal artifact's canonical bytes, or `None` when it is unknown.
    fn signal_bytes(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>>;

    /// How many datasets a profile holds.
    fn dataset_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>>;

    /// Register one consumer reference to a dataset.
    fn register_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: quantrule_api::Digest,
        reference_id: String,
        kind: DatasetReferenceKind,
    ) -> BoxFuture<Result<DatasetReferenceCount, ClientError>>;

    /// Release one consumer reference to a dataset.
    fn release_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: quantrule_api::Digest,
        reference_id: String,
    ) -> BoxFuture<Result<DatasetReferenceCount, ClientError>>;

    /// Register one consumer reference to a computed artifact.
    fn add_artifact_reference(
        &self,
        profile: ProfileId,
        kind: ArtifactKind,
        artifact_id: Digest,
        reference_id: String,
        reference_kind: ArtifactReferenceKind,
    ) -> BoxFuture<Result<ArtifactReferenceCount, ClientError>>;

    /// Release one consumer reference to a computed artifact.
    fn release_artifact_reference(
        &self,
        profile: ProfileId,
        kind: ArtifactKind,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<ArtifactReferenceCount, ClientError>>;
}

impl DataClient for HttpServiceClient {
    fn config_bundle(
        &self,
        profile: ProfileId,
        config_id: String,
    ) -> BoxFuture<Result<Option<ConfigBundle>, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            client
                .get_config_json(
                    Service::Data,
                    Some(&profile),
                    format!("/internal/v1/configs/{}", encode_path_segment(&config_id)),
                )
                .await
        })
    }

    fn dataset_object(
        &self,
        profile: ProfileId,
        data_version: String,
    ) -> BoxFuture<Result<Option<DatasetObject>, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            client
                .get_json(
                    Service::Data,
                    Some(&profile),
                    format!(
                        "/internal/v1/datasets/{}",
                        encode_path_segment(&data_version)
                    ),
                )
                .await
        })
    }

    fn dataset_summaries(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<DatasetSummary>, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            client
                .get_json(
                    Service::Data,
                    Some(&profile),
                    "/internal/v1/datasets".to_owned(),
                )
                .await?
                .ok_or(ClientError::InvalidResponse {
                    service: Service::Data,
                    message: "the dataset list is missing".to_owned(),
                })
        })
    }

    fn pack_bytes(
        &self,
        profile: ProfileId,
        pack_id: Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            client
                .get_bytes(
                    Service::Data,
                    Some(&profile),
                    format!(
                        "/internal/v1/packs/{}/bytes",
                        encode_path_segment(&pack_id.to_string())
                    ),
                )
                .await
        })
    }

    fn signal_bytes(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            client
                .get_signal_bytes(
                    Service::Data,
                    Some(&profile),
                    format!(
                        "/internal/v1/artifacts/signal/{}/bytes",
                        encode_path_segment(&artifact_id.to_string())
                    ),
                )
                .await
        })
    }

    fn dataset_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            client
                .get_json(
                    Service::Data,
                    Some(&profile),
                    "/internal/v1/profile/datasets/count".to_owned(),
                )
                .await?
                .ok_or(ClientError::InvalidResponse {
                    service: Service::Data,
                    message: "the dataset count is missing".to_owned(),
                })
        })
    }

    fn register_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: quantrule_api::Digest,
        reference_id: String,
        kind: DatasetReferenceKind,
    ) -> BoxFuture<Result<DatasetReferenceCount, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            let request = DatasetReferenceRequest { reference_id, kind };
            client
                .post_json_for_retryable(
                    Service::Data,
                    &profile,
                    format!(
                        "/internal/v1/datasets/{}/references",
                        encode_path_segment(&data_version.to_string())
                    ),
                    &request,
                )
                .await
        })
    }

    fn release_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: quantrule_api::Digest,
        reference_id: String,
    ) -> BoxFuture<Result<DatasetReferenceCount, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            let request = ReleaseDatasetReferenceRequest { reference_id };
            client
                .post_json_for_retryable(
                    Service::Data,
                    &profile,
                    format!(
                        "/internal/v1/datasets/{}/references/release",
                        encode_path_segment(&data_version.to_string())
                    ),
                    &request,
                )
                .await
        })
    }

    fn add_artifact_reference(
        &self,
        profile: ProfileId,
        kind: ArtifactKind,
        artifact_id: Digest,
        reference_id: String,
        reference_kind: ArtifactReferenceKind,
    ) -> BoxFuture<Result<ArtifactReferenceCount, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            let request = ArtifactReferenceRequest {
                reference_id,
                kind: reference_kind,
            };
            client
                .post_json_for_retryable(
                    Service::Data,
                    &profile,
                    format!(
                        "/internal/v1/artifacts/{}/{}/references",
                        kind.code(),
                        encode_path_segment(&artifact_id.to_string())
                    ),
                    &request,
                )
                .await
        })
    }

    fn release_artifact_reference(
        &self,
        profile: ProfileId,
        kind: ArtifactKind,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<ArtifactReferenceCount, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            let request = ReleaseArtifactReferenceRequest { reference_id };
            client
                .post_json_for_retryable(
                    Service::Data,
                    &profile,
                    format!(
                        "/internal/v1/artifacts/{}/{}/references/release",
                        kind.code(),
                        encode_path_segment(&artifact_id.to_string())
                    ),
                    &request,
                )
                .await
        })
    }
}

type DatasetReferenceMap = BTreeMap<(String, String), std::collections::BTreeSet<String>>;
type ArtifactReferenceMap = BTreeMap<(String, String, String), std::collections::BTreeSet<String>>;

type ContentBytes = std::sync::Arc<std::sync::Mutex<BTreeMap<(String, String), Vec<u8>>>>;

/// Lock an in-memory test-double map, mapping poison to a client error so one
/// panicked test cannot cascade into another.
fn lock_data<T>(lock: &std::sync::Mutex<T>) -> Result<std::sync::MutexGuard<'_, T>, ClientError> {
    lock.lock().map_err(|_| ClientError::InvalidResponse {
        service: Service::Data,
        message: "the data lock is poisoned".to_owned(),
    })
}

/// An in-memory data client, for route and worker tests.
#[derive(Debug, Clone, Default)]
pub struct MemoryDataClient {
    configs: std::sync::Arc<std::sync::Mutex<BTreeMap<(String, String), ConfigBundle>>>,
    datasets: std::sync::Arc<std::sync::Mutex<BTreeMap<(String, String), DatasetObject>>>,
    packs: ContentBytes,
    signals: ContentBytes,
    references: std::sync::Arc<std::sync::Mutex<DatasetReferenceMap>>,
    artifact_references: std::sync::Arc<std::sync::Mutex<ArtifactReferenceMap>>,
}

impl MemoryDataClient {
    /// Add one config for a profile.
    pub fn add_config(&self, profile: &ProfileId, bundle: ConfigBundle) {
        self.configs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(
                (profile.as_str().to_owned(), bundle.config_id.clone()),
                bundle,
            );
    }

    /// Add one dataset for a profile.
    pub fn add_dataset(&self, profile: &ProfileId, object: DatasetObject) {
        self.datasets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(
                (profile.as_str().to_owned(), object.data_version.to_string()),
                object,
            );
    }

    /// Add one pack's canonical bytes for a profile.
    pub fn add_pack_bytes(&self, profile: &ProfileId, pack_id: &Digest, bytes: Vec<u8>) {
        self.packs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert((profile.as_str().to_owned(), pack_id.to_string()), bytes);
    }

    /// Add one signal artifact's canonical bytes for a profile.
    pub fn add_signal_bytes(&self, profile: &ProfileId, artifact_id: &Digest, bytes: Vec<u8>) {
        self.signals
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(
                (profile.as_str().to_owned(), artifact_id.to_string()),
                bytes,
            );
    }

    /// The reference ids registered for one dataset, in identity order.
    #[must_use]
    pub fn reference_ids(&self, profile: &ProfileId, data_version: &str) -> Vec<String> {
        self.references
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&(profile.as_str().to_owned(), data_version.to_owned()))
            .map(|ids| ids.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// The reference ids registered for one computed artifact, in identity order.
    #[must_use]
    pub fn artifact_reference_ids(
        &self,
        profile: &ProfileId,
        kind: ArtifactKind,
        artifact_id: &Digest,
    ) -> Vec<String> {
        self.artifact_references
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&(
                profile.as_str().to_owned(),
                kind.code().to_owned(),
                artifact_id.to_string(),
            ))
            .map(|ids| ids.iter().cloned().collect())
            .unwrap_or_default()
    }
}

impl DataClient for MemoryDataClient {
    fn config_bundle(
        &self,
        profile: ProfileId,
        config_id: String,
    ) -> BoxFuture<Result<Option<ConfigBundle>, ClientError>> {
        let configs = std::sync::Arc::clone(&self.configs);
        Box::pin(async move {
            let configs = lock_data(&configs)?;
            Ok(configs
                .get(&(profile.as_str().to_owned(), config_id))
                .cloned())
        })
    }

    fn dataset_object(
        &self,
        profile: ProfileId,
        data_version: String,
    ) -> BoxFuture<Result<Option<DatasetObject>, ClientError>> {
        let datasets = std::sync::Arc::clone(&self.datasets);
        Box::pin(async move {
            let datasets = lock_data(&datasets)?;
            Ok(datasets
                .get(&(profile.as_str().to_owned(), data_version))
                .cloned())
        })
    }

    fn dataset_summaries(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<DatasetSummary>, ClientError>> {
        let datasets = std::sync::Arc::clone(&self.datasets);
        Box::pin(async move {
            let datasets = lock_data(&datasets)?;
            let mut rows: Vec<DatasetSummary> = datasets
                .iter()
                .filter(|((owner, _), _)| owner == profile.as_str())
                .map(|(_, object)| DatasetSummary {
                    data_version: object.data_version.clone(),
                    name: format!("dataset {}", &object.data_version.as_hex()[..8]),
                    candles: object.candles,
                    first_bar: object.first_bar,
                    last_bar: object.last_bar,
                    bytes: object.bytes,
                    archived_at: None,
                })
                .collect();
            rows.sort_by(|left, right| {
                right.last_bar.cmp(&left.last_bar).then_with(|| {
                    left.data_version
                        .to_string()
                        .cmp(&right.data_version.to_string())
                })
            });
            Ok(rows)
        })
    }

    fn pack_bytes(
        &self,
        profile: ProfileId,
        pack_id: Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>> {
        let packs = std::sync::Arc::clone(&self.packs);
        Box::pin(async move {
            let packs = lock_data(&packs)?;
            Ok(packs
                .get(&(profile.as_str().to_owned(), pack_id.to_string()))
                .cloned())
        })
    }

    fn signal_bytes(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>> {
        let signals = std::sync::Arc::clone(&self.signals);
        Box::pin(async move {
            let signals = lock_data(&signals)?;
            Ok(signals
                .get(&(profile.as_str().to_owned(), artifact_id.to_string()))
                .cloned())
        })
    }

    fn dataset_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        let datasets = std::sync::Arc::clone(&self.datasets);
        Box::pin(async move {
            let datasets = lock_data(&datasets)?;
            Ok(datasets
                .keys()
                .filter(|(owner, _)| owner.as_str() == profile.as_str())
                .count() as u64)
        })
    }

    fn register_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: quantrule_api::Digest,
        reference_id: String,
        _kind: DatasetReferenceKind,
    ) -> BoxFuture<Result<DatasetReferenceCount, ClientError>> {
        let references = std::sync::Arc::clone(&self.references);
        Box::pin(async move {
            let mut map = lock_data(&references)?;
            let ids = map
                .entry((profile.as_str().to_owned(), data_version.to_string()))
                .or_default();
            ids.insert(reference_id);
            Ok(DatasetReferenceCount {
                references: ids.len() as u64,
            })
        })
    }

    fn release_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: quantrule_api::Digest,
        reference_id: String,
    ) -> BoxFuture<Result<DatasetReferenceCount, ClientError>> {
        let references = std::sync::Arc::clone(&self.references);
        Box::pin(async move {
            let mut map = lock_data(&references)?;
            let key = (profile.as_str().to_owned(), data_version.to_string());
            let count = if let Some(ids) = map.get_mut(&key) {
                ids.remove(&reference_id);
                ids.len() as u64
            } else {
                0
            };
            Ok(DatasetReferenceCount { references: count })
        })
    }

    fn add_artifact_reference(
        &self,
        profile: ProfileId,
        kind: ArtifactKind,
        artifact_id: Digest,
        reference_id: String,
        _reference_kind: ArtifactReferenceKind,
    ) -> BoxFuture<Result<ArtifactReferenceCount, ClientError>> {
        let references = std::sync::Arc::clone(&self.artifact_references);
        Box::pin(async move {
            let mut map = lock_data(&references)?;
            let ids = map
                .entry((
                    profile.as_str().to_owned(),
                    kind.code().to_owned(),
                    artifact_id.to_string(),
                ))
                .or_default();
            ids.insert(reference_id);
            Ok(ArtifactReferenceCount {
                references: ids.len() as u64,
            })
        })
    }

    fn release_artifact_reference(
        &self,
        profile: ProfileId,
        kind: ArtifactKind,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<ArtifactReferenceCount, ClientError>> {
        let references = std::sync::Arc::clone(&self.artifact_references);
        Box::pin(async move {
            let mut map = lock_data(&references)?;
            let key = (
                profile.as_str().to_owned(),
                kind.code().to_owned(),
                artifact_id.to_string(),
            );
            let count = if let Some(ids) = map.get_mut(&key) {
                ids.remove(&reference_id);
                ids.len() as u64
            } else {
                0
            };
            Ok(ArtifactReferenceCount { references: count })
        })
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod poison_tests;
