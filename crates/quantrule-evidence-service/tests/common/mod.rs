//! Shared in-memory services and request helpers for the evidence tests.
//!
//! Each integration target compiles this module separately, and a target need
//! not use every helper, so unused helpers are allowed here.

#![allow(dead_code)]

use quantrule_api::ProfileId;

/// The in-memory object store from `quantrule_runtime`.
// Each integration target compiles this module separately, and not every
// target exercises the object store.
#[allow(unused_imports)]
pub use quantrule_runtime::adapters::memory::MemoryObjects;

/// An object store that refuses the whole-file `get` and exposes only the
/// streaming methods the evidence download path is allowed to use.
#[derive(Clone)]
pub struct NoGetObjects {
    inner: MemoryObjects,
}

impl NoGetObjects {
    /// Wrap one in-memory store.
    #[must_use]
    pub fn new(inner: &MemoryObjects) -> Self {
        Self {
            inner: inner.clone(),
        }
    }
}

impl quantrule_runtime::adapters::ObjectStore for NoGetObjects {
    fn backend(&self) -> quantrule_runtime::adapters::Backend {
        quantrule_runtime::adapters::Backend::Filesystem
    }

    fn put(
        &self,
        key: &str,
        bytes: Vec<u8>,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<(), quantrule_runtime::adapters::StoreError>>
    {
        self.inner.put(key, bytes)
    }

    fn get(
        &self,
        key: &str,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<Vec<u8>, quantrule_runtime::adapters::StoreError>,
    > {
        // The manifest is a small control-plane document; only a bundle
        // artifact is forbidden from the whole-file path.
        if key.contains("manifest") && key.ends_with(".json") {
            return self.inner.get(key);
        }
        panic!("the evidence download must not read a whole artifact")
    }

    fn hash(
        &self,
        key: &str,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<(u64, quantrule_api::Digest), quantrule_runtime::adapters::StoreError>,
    > {
        let key = key.to_owned();
        let bytes = match self.inner.read(&key) {
            Some(bytes) => bytes,
            None => {
                return Box::pin(async move {
                    Err(quantrule_runtime::adapters::StoreError::missing(&key))
                });
            }
        };
        Box::pin(async move { Ok((bytes.len() as u64, quantrule_api::Digest::sha256(&bytes))) })
    }

    fn get_file(
        &self,
        key: &str,
        path: &std::path::Path,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<(u64, quantrule_api::Digest), quantrule_runtime::adapters::StoreError>,
    > {
        let key = key.to_owned();
        let bytes = match self.inner.read(&key) {
            Some(bytes) => bytes,
            None => {
                return Box::pin(async move {
                    Err(quantrule_runtime::adapters::StoreError::missing(&key))
                });
            }
        };
        let path = path.to_owned();
        Box::pin(async move {
            std::fs::write(&path, &bytes)
                .map_err(|error| quantrule_runtime::adapters::StoreError(error.to_string()))?;
            Ok((bytes.len() as u64, quantrule_api::Digest::sha256(&bytes)))
        })
    }

    fn exists(
        &self,
        key: &str,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<bool, quantrule_runtime::adapters::StoreError>>
    {
        self.inner.exists(key)
    }

    fn delete(
        &self,
        key: &str,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<(), quantrule_runtime::adapters::StoreError>>
    {
        self.inner.delete(key)
    }
}

/// A profile id, failing loudly on a bad fixture.
pub fn profile(name: &str) -> ProfileId {
    ProfileId::parse(name).expect("profile")
}

pub async fn body_bytes(response: axum::response::Response) -> Vec<u8> {
    axum::body::to_bytes(response.into_body(), 65_536)
        .await
        .expect("body")
        .to_vec()
}
