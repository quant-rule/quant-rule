//! The stage executor seam.
//!
//! A stage worker owns the control-plane mechanics; an executor owns the engine
//! call. The seam exists so #852–#854 can add the model, strategy, and portfolio
//! executors without changing the worker, and so a worker test uses a
//! deterministic fake with no engine, dataset, or clock.
//!
//! An executor reads one [`StageRecord`] and returns file bytes. It never writes
//! an object, records a stage row, publishes a message, or names a run. The
//! worker computes the artifact identity, writes the CAS keys, and records the
//! result.

use std::path::PathBuf;
use std::sync::Arc;

use quantrule_api::{Digest, StageKind, StageState};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_service_api::StageRecord;

/// Why an executor could not produce a stage artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageExecutorError(pub String);

impl std::fmt::Display for StageExecutorError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for StageExecutorError {}

/// One file in a stage output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageFile {
    /// The relative artifact name, such as `results.json`.
    pub name: String,
    /// The bytes or a private file that owns them.
    pub content: StageFileContent,
}

/// A private directory that owns staged artifact files.
///
/// The directory is removed when the last [`StageFileContent::File`] that
/// shares this guard is dropped. The guard is what makes an executor error, a
/// worker cancellation, or a lost lease clean up the multi-gigabyte model
/// bundle instead of leaving it in the temp directory. A process that is
/// killed cannot run `Drop`; a stale-directory sweep at worker startup covers
/// that case.
#[derive(Debug, PartialEq, Eq)]
pub struct StagedDirectory {
    path: PathBuf,
}

impl StagedDirectory {
    /// Take ownership of one private directory.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Drop for StagedDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Where one stage file's bytes live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageFileContent {
    /// Bytes a small executor produced directly.
    Bytes(Vec<u8>),
    /// A file a model-stage executor streamed from the object store.
    ///
    /// The worker uploads it with `put_file`; the shared [`StagedDirectory`]
    /// guard removes the private directory when the last file is dropped. The
    /// model bundle is several gigabytes at the documented cap, so its stage
    /// copy must not become one `Vec<u8>`.
    File {
        /// The private staging path.
        path: PathBuf,
        /// The byte count the manifest recorded.
        bytes: u64,
        /// The digest the manifest recorded.
        sha256: Digest,
        /// The directory guard shared by every file in the same attempt.
        ///
        /// It removes the directory when the last file is dropped, including
        /// when the worker never reaches `publish_artifact`.
        staging: Arc<StagedDirectory>,
    },
}

impl StageFile {
    /// Build one in-memory file.
    #[must_use]
    pub fn bytes(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            content: StageFileContent::Bytes(bytes.into()),
        }
    }

    /// Build one file staged on disk.
    ///
    /// `staging` is shared with every file from the same attempt; the last
    /// dropped file removes the private directory.
    #[must_use]
    pub fn file(
        name: impl Into<String>,
        path: PathBuf,
        bytes: u64,
        sha256: Digest,
        staging: Arc<StagedDirectory>,
    ) -> Self {
        Self {
            name: name.into(),
            content: StageFileContent::File {
                path,
                bytes,
                sha256,
                staging,
            },
        }
    }

    /// The file bytes, read from the staged path when necessary.
    ///
    /// Production code uses the content variant so it can stream; tests and
    /// small in-memory executors use this accessor.
    ///
    /// # Errors
    ///
    /// Returns the file error when a staged file has disappeared.
    pub fn data(&self) -> std::io::Result<Vec<u8>> {
        match &self.content {
            StageFileContent::Bytes(bytes) => Ok(bytes.clone()),
            StageFileContent::File { path, .. } => std::fs::read(path),
        }
    }
}

/// The files one executor produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageOutput {
    /// The artifact files, in any order; the worker sorts them by name.
    pub files: Vec<StageFile>,
}

impl StageOutput {
    /// Build an output from one in-memory file.
    #[must_use]
    pub fn one(name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            files: vec![StageFile::bytes(name, bytes)],
        }
    }
}

/// Compute one stage artifact from its durable record.
///
/// The executor is pure with respect to the control plane: it reads the record
/// and returns bytes. It must be deterministic for the same record, because the
/// artifact identity is content-addressed.
pub trait StageExecutor: Send + Sync {
    /// Execute one stage.
    fn execute(&self, record: &StageRecord) -> BoxFuture<Result<StageOutput, StageExecutorError>>;
}

/// The executor per stage kind.
///
/// A kind with no executor fails the stage with a clear message instead of
/// silently succeeding. The real model, strategy, and portfolio executors are
/// installed here by #852–#854; until then a production worker has none.
#[derive(Clone, Default)]
pub struct StageDispatch {
    model: Option<Arc<dyn StageExecutor>>,
    strategy: Option<Arc<dyn StageExecutor>>,
    portfolio: Option<Arc<dyn StageExecutor>>,
}

impl std::fmt::Debug for StageDispatch {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StageDispatch")
            .field("model", &self.model.is_some())
            .field("strategy", &self.strategy.is_some())
            .field("portfolio", &self.portfolio.is_some())
            .finish()
    }
}

impl StageDispatch {
    /// An empty dispatch.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Install the executor for one kind.
    #[must_use]
    pub fn with(mut self, kind: StageKind, executor: Arc<dyn StageExecutor>) -> Self {
        match kind {
            StageKind::Model => self.model = Some(executor),
            StageKind::Strategy => self.strategy = Some(executor),
            StageKind::Portfolio => self.portfolio = Some(executor),
        }
        self
    }

    /// Install one executor for every kind, which a test uses.
    #[must_use]
    pub fn uniform(executor: Arc<dyn StageExecutor>) -> Self {
        Self {
            model: Some(Arc::clone(&executor)),
            strategy: Some(Arc::clone(&executor)),
            portfolio: Some(executor),
        }
    }

    /// The executor for one kind, or `None` when it is not installed.
    #[must_use]
    pub fn executor(&self, kind: StageKind) -> Option<&Arc<dyn StageExecutor>> {
        match kind {
            StageKind::Model => self.model.as_ref(),
            StageKind::Strategy => self.strategy.as_ref(),
            StageKind::Portfolio => self.portfolio.as_ref(),
        }
    }
}

/// Whether a record is safe to execute.
#[must_use]
pub fn is_executable(record: &StageRecord) -> bool {
    record.state == StageState::Running
}
