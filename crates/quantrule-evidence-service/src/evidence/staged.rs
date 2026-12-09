//! Streamed artifact verification and staging.
//!
//! The evidence service must verify and serve a multi-gigabyte artifact without
//! holding it in a `Vec<u8>`. The object-store `hash` and `get_file` methods
//! stream the body; this module owns the temporary file and the legacy-key
//! fallback so the run finalizer and the download routes share one path.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use quantrule_api::Digest;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_service_api::RunManifest;

use crate::evidence::EvidenceError;

/// A counter that keeps two temporary directories in one process distinct.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// One verified artifact on a private temporary file.
///
/// Dropping the value removes the directory and the file. A download response
/// owns the value until its body finishes, so a client that disconnects still
/// removes it.
#[derive(Debug)]
pub(crate) struct StagedFile {
    directory: PathBuf,
}

impl StagedFile {
    /// The verified file path.
    pub(crate) fn path(&self) -> PathBuf {
        self.directory.join("artifact")
    }

    /// Open the verified file for a streamed response.
    pub(crate) async fn open(&self) -> std::io::Result<tokio::fs::File> {
        tokio::fs::File::open(self.path()).await
    }
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// Verify one artifact by streaming it through the object store's hasher.
///
/// The evidence-owned key is tried first and the legacy shared key is the
/// documented fallback. A key that exists but disagrees with the recorded size
/// or digest is corrupt; the fallback is not read, because a second key must
/// not mask a changed artifact.
pub(crate) async fn verify_blob(
    objects: &Arc<dyn ObjectStore>,
    sha256: &Digest,
    name: &str,
    bytes: u64,
) -> Result<(), EvidenceError> {
    let mut store_error = None;
    for key in RunManifest::blob_keys(sha256) {
        match objects.hash(&key).await {
            Ok((actual_bytes, actual_sha256)) => {
                if actual_bytes != bytes || actual_sha256 != *sha256 {
                    return Err(EvidenceError::Changed(name.to_owned()));
                }
                return Ok(());
            }
            Err(error) if error.is_missing() => continue,
            Err(error) => store_error = Some(error.to_string()),
        }
    }
    match store_error {
        Some(error) => Err(EvidenceError::Store(error)),
        None => Err(EvidenceError::Missing(name.to_owned())),
    }
}

/// Stream one artifact into a private temporary file and verify it.
///
/// The file is created with `create_new` under a directory created for this
/// attempt, so a pre-created path cannot redirect the write. The returned value
/// removes the directory on drop.
pub(crate) async fn stage_blob(
    objects: &Arc<dyn ObjectStore>,
    sha256: &Digest,
    name: &str,
    bytes: u64,
) -> Result<StagedFile, EvidenceError> {
    stage_blob_keys(
        objects,
        &RunManifest::blob_keys(sha256),
        sha256,
        name,
        bytes,
    )
    .await
}

/// Stage one stage artifact by its stage blob key.
///
/// A stage bundle has its own `stages/blobs/` namespace; it must not fall back
/// to the run namespace, because stage retention deletes that namespace
/// independently.
pub(crate) async fn stage_stage_blob(
    objects: &Arc<dyn ObjectStore>,
    sha256: &Digest,
    name: &str,
    bytes: u64,
) -> Result<StagedFile, EvidenceError> {
    stage_blob_keys(
        objects,
        &[quantrule_service_api::StageManifest::blob_key(sha256)],
        sha256,
        name,
        bytes,
    )
    .await
}

async fn stage_blob_keys(
    objects: &Arc<dyn ObjectStore>,
    keys: &[String],
    sha256: &Digest,
    name: &str,
    bytes: u64,
) -> Result<StagedFile, EvidenceError> {
    let directory = unique_directory();
    std::fs::create_dir(&directory).map_err(|error| {
        EvidenceError::Store(format!(
            "cannot create the artifact staging directory {}: {error}",
            directory.display()
        ))
    })?;
    let staged = StagedFile { directory };
    let path = staged.path();
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|error| {
            EvidenceError::Store(format!(
                "cannot create the artifact staging file {}: {error}",
                path.display()
            ))
        })?;
    let mut store_error = None;
    for key in keys {
        match objects.get_file(key, &path).await {
            Ok((actual_bytes, actual_sha256)) => {
                if actual_bytes != bytes || actual_sha256 != *sha256 {
                    return Err(EvidenceError::Changed(name.to_owned()));
                }
                return Ok(staged);
            }
            Err(error) if error.is_missing() => continue,
            Err(error) => store_error = Some(error.to_string()),
        }
    }
    match store_error {
        Some(error) => Err(EvidenceError::Store(error)),
        None => Err(EvidenceError::Missing(name.to_owned())),
    }
}

fn unique_directory() -> PathBuf {
    std::env::temp_dir().join(format!(
        "quantrule-evidence-artifact-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use quantrule_api::Digest;
    use quantrule_runtime::adapters::memory::MemoryObjects;
    use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, StoreError};
    use quantrule_service_api::RunManifest;

    use super::{stage_blob, verify_blob};

    /// A store that refuses the whole-file API and implements only the
    /// streaming methods the evidence service is allowed to use.
    struct NoGetStore(MemoryObjects);

    impl ObjectStore for NoGetStore {
        fn backend(&self) -> Backend {
            Backend::Filesystem
        }

        fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
            self.0.put(key, bytes)
        }

        fn get(&self, _key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
            panic!("the evidence service must not read a whole artifact")
        }

        fn hash(&self, key: &str) -> BoxFuture<Result<(u64, Digest), StoreError>> {
            let key = key.to_owned();
            let bytes = match self.0.read(&key) {
                Some(bytes) => bytes,
                None => return Box::pin(async move { Err(StoreError::missing(&key)) }),
            };
            Box::pin(async move { Ok((bytes.len() as u64, Digest::sha256(&bytes))) })
        }

        fn get_file(
            &self,
            key: &str,
            path: &std::path::Path,
        ) -> BoxFuture<Result<(u64, Digest), StoreError>> {
            let key = key.to_owned();
            let bytes = match self.0.read(&key) {
                Some(bytes) => bytes,
                None => return Box::pin(async move { Err(StoreError::missing(&key)) }),
            };
            let path = path.to_owned();
            Box::pin(async move {
                std::fs::write(&path, &bytes).map_err(|error| StoreError(error.to_string()))?;
                Ok((bytes.len() as u64, Digest::sha256(&bytes)))
            })
        }

        fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
            self.0.exists(key)
        }

        fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
            self.0.delete(key)
        }
    }

    fn object(bytes: &[u8]) -> (Digest, u64) {
        (Digest::sha256(bytes), bytes.len() as u64)
    }

    #[tokio::test]
    async fn verification_uses_hash_and_the_legacy_key_fallback() {
        let inner = Arc::new(NoGetStore(MemoryObjects::default()));
        let store: Arc<dyn ObjectStore> = inner.clone();
        let bytes = b"verified";
        let (digest, length) = object(bytes);
        inner
            .0
            .put(&RunManifest::blob_key(&digest), bytes.to_vec())
            .await
            .expect("put");
        verify_blob(&store, &digest, "artifact", length)
            .await
            .expect("the evidence key verifies");

        let legacy_inner = Arc::new(NoGetStore(MemoryObjects::default()));
        let legacy: Arc<dyn ObjectStore> = legacy_inner.clone();
        let (legacy_digest, length) = object(bytes);
        legacy_inner
            .0
            .put(
                &RunManifest::legacy_blob_key(&legacy_digest),
                bytes.to_vec(),
            )
            .await
            .expect("legacy put");
        verify_blob(&legacy, &legacy_digest, "artifact", length)
            .await
            .expect("the legacy key verifies");
    }

    #[tokio::test]
    async fn staging_uses_get_file_and_removes_the_directory() {
        let inner = Arc::new(NoGetStore(MemoryObjects::default()));
        let store: Arc<dyn ObjectStore> = inner.clone();
        let bytes = b"staged";
        let (digest, length) = object(bytes);
        inner
            .0
            .put(&RunManifest::blob_key(&digest), bytes.to_vec())
            .await
            .expect("put");
        let staged = stage_blob(&store, &digest, "artifact", length)
            .await
            .expect("the artifact stages");
        assert_eq!(
            std::fs::read(staged.path()).expect("the staged bytes"),
            bytes
        );
        let directory = staged.path().parent().expect("the directory").to_path_buf();
        drop(staged);
        assert!(!directory.exists(), "the staged directory was not removed");
    }

    #[tokio::test]
    async fn a_missing_artifact_is_reported_missing() {
        let inner = Arc::new(NoGetStore(MemoryObjects::default()));
        let store: Arc<dyn ObjectStore> = inner;
        let digest = Digest::sha256(b"absent");
        let error = stage_blob(&store, &digest, "absent", 6)
            .await
            .expect_err("the artifact is absent");
        assert!(matches!(
            error,
            crate::evidence::EvidenceError::Missing(name) if name == "absent"
        ));
    }
}
