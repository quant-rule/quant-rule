//! What the data routes need.
//!
//! The service state is narrower than the gateway's: a catalog, a config
//! catalog, the object store, the read-only config mount, and the upload cap.
//! It holds no profile store and no run store, so the data service cannot read
//! another service's schema.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use quantrule_api::{ProfileId, VersionInfo};
use quantrule_runtime::Config;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::health::HealthRegistry;

use crate::artifacts::{ArtifactCatalog, ArtifactObjectGate, MemoryArtifactGate};
use crate::catalog::DatasetCatalog;
use crate::configs::ConfigCatalog;
use crate::packs::PackRegistry;

/// The profiles whose read-only config mount has been scanned in this process.
///
/// The mount is read-only and does not change under a running service, so a
/// profile is scanned once and later reads come from the catalog. This is a
/// process-local fast path, not a catalog authority: a second replica scans its
/// own mount and upserts the same content by id.
#[derive(Debug, Default)]
pub(crate) struct ConfigScanCache {
    warm: BTreeSet<String>,
}

impl ConfigScanCache {
    /// Whether this process already scanned the mount for a profile.
    pub(crate) fn is_warm(&self, profile: &ProfileId) -> bool {
        self.warm.contains(profile.as_str())
    }

    /// Record that the mount was scanned for a profile.
    pub(crate) fn mark_warm(&mut self, profile: &ProfileId) {
        self.warm.insert(profile.as_str().to_owned());
    }
}

/// The backing services the data routes call.
#[derive(Default)]
pub struct DataServices {
    /// Where datasets are catalogued.
    pub catalog: Option<Arc<dyn DatasetCatalog>>,
    /// Where run configs are catalogued.
    pub configs: Option<Arc<dyn ConfigCatalog>>,
    /// Where research packs are catalogued.
    pub packs: Option<Arc<dyn PackRegistry>>,
    /// Where computed research artifacts are catalogued.
    pub artifacts: Option<Arc<dyn ArtifactCatalog>>,
    /// Where dataset bytes live.
    pub objects: Option<Arc<dyn ObjectStore>>,
    /// The cross-replica gate shared by artifact registration and collection.
    pub artifact_object_gate: Option<Arc<dyn ArtifactObjectGate>>,
}

/// What a data handler needs.
pub struct DataState {
    /// Product and contract versions.
    pub version: VersionInfo,
    /// The dependency probes.
    pub health: HealthRegistry,
    /// Where datasets are catalogued; absent when no database is configured.
    pub catalog: Option<Arc<dyn DatasetCatalog>>,
    /// Where run configs are catalogued; absent when no database is configured.
    pub configs: Option<Arc<dyn ConfigCatalog>>,
    /// Where research packs are catalogued; absent when no database is configured.
    pub packs: Option<Arc<dyn PackRegistry>>,
    /// Where computed research artifacts are catalogued; absent when no
    /// database is configured.
    pub artifacts: Option<Arc<dyn ArtifactCatalog>>,
    /// Where dataset bytes live; absent when no object store is configured.
    pub objects: Option<Arc<dyn ObjectStore>>,
    /// Where the read-only run-config mount lives.
    pub config_root: PathBuf,
    /// Which profiles have had the mount scanned in this process.
    ///
    /// The scan is the expensive part of a config read, so it runs once per
    /// profile. The catalog rows remain the authority for every later read.
    pub(crate) config_scans: tokio::sync::Mutex<ConfigScanCache>,
    /// The largest upload the service accepts, in bytes.
    pub max_upload: u64,
    /// Serialises dataset insert, archive, and erase inside this process.
    ///
    /// The catalog row and the object store cannot share a transaction. Across
    /// replicas the catalog's object guard orders the upload and erase; this
    /// gate is a local fast path and is never the cross-replica authority.
    pub dataset_gate: Arc<tokio::sync::Mutex<()>>,
    /// Bounds parse work that holds one canonical upload copy in memory.
    ///
    /// The body is already spooled to disk; one permit keeps concurrent
    /// uploads from each materializing a canonical copy at the same time.
    pub ingest_gate: Arc<tokio::sync::Semaphore>,
    /// Serialises pack registration and lifecycle inside this process.
    ///
    /// Across replicas the unique pack and label keys are the authority; this
    /// gate only keeps one process's object and row writes in a local order.
    pub pack_gate: Arc<tokio::sync::Mutex<()>>,
    /// Serialises artifact registration, reference changes, and collection
    /// inside this process. The artifact row locks are the cross-replica
    /// authority for references.
    pub artifact_gate: Arc<tokio::sync::Mutex<()>>,
    /// Orders artifact registration and collection across data replicas.
    pub artifact_object_gate: Arc<dyn ArtifactObjectGate>,
}

impl std::fmt::Debug for DataState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DataState")
            .field("version", &self.version)
            .field("health", &self.health)
            .field("catalog", &self.catalog.is_some())
            .field("configs", &self.configs.is_some())
            .field("packs", &self.packs.is_some())
            .field("artifacts", &self.artifacts.is_some())
            .field("objects", &self.objects.is_some())
            .field("config_root", &self.config_root)
            .field("config_scans", &"process-local")
            .field("max_upload", &self.max_upload)
            .field("dataset_gate", &Arc::strong_count(&self.dataset_gate))
            .field("ingest_gate", &self.ingest_gate.available_permits())
            .field("pack_gate", &Arc::strong_count(&self.pack_gate))
            .field("artifact_gate", &Arc::strong_count(&self.artifact_gate))
            .field("artifact_object_gate", &"configured")
            .finish()
    }
}

impl DataState {
    /// Build the state with whatever backing services are configured.
    #[must_use]
    pub fn with_services(config: &Config, health: HealthRegistry, services: DataServices) -> Self {
        Self {
            version: VersionInfo::current(env!("CARGO_PKG_VERSION"), config.image_digest.clone()),
            health,
            catalog: services.catalog,
            configs: services.configs,
            packs: services.packs,
            artifacts: services.artifacts,
            objects: services.objects,
            config_root: config.config_root.clone(),
            config_scans: tokio::sync::Mutex::new(ConfigScanCache::default()),
            max_upload: config.upload_limit_bytes,
            dataset_gate: Arc::new(tokio::sync::Mutex::new(())),
            ingest_gate: Arc::new(tokio::sync::Semaphore::new(1)),
            pack_gate: Arc::new(tokio::sync::Mutex::new(())),
            artifact_gate: Arc::new(tokio::sync::Mutex::new(())),
            artifact_object_gate: services
                .artifact_object_gate
                .unwrap_or_else(|| Arc::new(MemoryArtifactGate::default())),
        }
    }
}
