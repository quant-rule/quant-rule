//! The verified derived-ladder cache.
//!
//! A ladder is derived from one dataset's canonical bytes. The content key is
//! fixed so an erase can name it without listing the store; a small manifest
//! carries the content hash and the derivation version, and a read verifies the
//! content before serving it. A corrupt or missing cache is a miss and is
//! recomputed, never served.

use quantrule_api::Digest;
use quantrule_data::Timeframe;
use quantrule_runtime::adapters::{ObjectStore, StoreError};
use serde::{Deserialize, Serialize};

/// The ladder derivation version.
///
/// Bump this when the derivation or the canonical CSV shape changes. A new
/// version never reads an older version's cache.
pub(crate) const DERIVATION_VERSION: u32 = 1;

/// The cache manifest schema.
const CACHE_SCHEMA: &str = "quantrule.ladder-cache/v1";

/// The manifest for one cached ladder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LadderCacheManifest {
    schema: String,
    data_version: Digest,
    timeframe: String,
    sha256: Digest,
    bytes: u64,
}

/// The manifest key for one timeframe's cached ladder.
pub(crate) fn manifest_key(data_version: &Digest, timeframe: Timeframe) -> String {
    format!(
        "ladder/v{DERIVATION_VERSION}/{}/full/{}/manifest.json",
        data_version.as_hex(),
        timeframe.code()
    )
}

/// The content key for one timeframe's cached ladder.
pub(crate) fn content_key(data_version: &Digest, timeframe: Timeframe) -> String {
    format!(
        "ladder/v{DERIVATION_VERSION}/{}/full/{}/ladder.csv",
        data_version.as_hex(),
        timeframe.code()
    )
}

/// The pre-version key that older caches wrote.
pub(crate) fn legacy_key(data_version: &Digest, timeframe: Timeframe) -> String {
    format!("ladder/{}/full/{}", data_version.as_hex(), timeframe.code())
}

/// The cross-replica guard key that serialises a cache write with an erase.
pub(crate) fn guard_key(data_version: &Digest) -> String {
    format!("ladder-guard/{}", data_version.as_hex())
}

/// Every cache key one dataset may have written.
///
/// The source dataset object is not included; the caller owns that key.
pub(crate) fn object_keys(data_version: &Digest) -> Vec<String> {
    let mut keys = Vec::new();
    for timeframe in Timeframe::DERIVED {
        keys.push(manifest_key(data_version, timeframe));
        keys.push(content_key(data_version, timeframe));
        keys.push(legacy_key(data_version, timeframe));
    }
    keys
}

/// Read a cached ladder only when its manifest and content hash agree.
pub(crate) async fn load(
    objects: &dyn ObjectStore,
    data_version: &Digest,
    timeframe: Timeframe,
) -> Option<Vec<u8>> {
    let manifest_bytes = match objects.get(&manifest_key(data_version, timeframe)).await {
        Ok(bytes) => bytes,
        Err(error) if error.is_missing() => return None,
        Err(error) => {
            tracing::warn!(
                %error,
                timeframe = timeframe.code(),
                "the ladder cache manifest could not be read"
            );
            return None;
        }
    };
    let manifest: LadderCacheManifest = match serde_json::from_slice(&manifest_bytes) {
        Ok(manifest) => manifest,
        Err(error) => {
            tracing::warn!(
                %error,
                timeframe = timeframe.code(),
                "the ladder cache manifest is malformed"
            );
            return None;
        }
    };
    if manifest.schema != CACHE_SCHEMA
        || manifest.data_version != *data_version
        || manifest.timeframe != timeframe.code()
    {
        tracing::warn!(
            timeframe = timeframe.code(),
            "the ladder cache manifest belongs to another dataset or timeframe"
        );
        return None;
    }
    let content = match objects.get(&content_key(data_version, timeframe)).await {
        Ok(bytes) => bytes,
        Err(error) if error.is_missing() => return None,
        Err(error) => {
            tracing::warn!(
                %error,
                timeframe = timeframe.code(),
                "the ladder cache content could not be read"
            );
            return None;
        }
    };
    if content.len() as u64 != manifest.bytes || Digest::sha256(&content) != manifest.sha256 {
        tracing::warn!(
            timeframe = timeframe.code(),
            "the ladder cache content does not match its manifest"
        );
        return None;
    }
    Some(content)
}

/// Write a ladder cache and obsolete the pre-version key.
pub(crate) async fn store(
    objects: &dyn ObjectStore,
    data_version: &Digest,
    timeframe: Timeframe,
    content: &[u8],
) -> Result<(), StoreError> {
    let manifest = LadderCacheManifest {
        schema: CACHE_SCHEMA.to_owned(),
        data_version: data_version.clone(),
        timeframe: timeframe.code().to_owned(),
        sha256: Digest::sha256(content),
        bytes: content.len() as u64,
    };
    let manifest_bytes =
        serde_json::to_vec(&manifest).map_err(|error| StoreError(error.to_string()))?;
    objects
        .put(&content_key(data_version, timeframe), content.to_vec())
        .await?;
    // The manifest is the visible edge: a content object without it is a miss.
    objects
        .put(&manifest_key(data_version, timeframe), manifest_bytes)
        .await?;
    if let Err(error) = objects.delete(&legacy_key(data_version, timeframe)).await {
        tracing::warn!(
            %error,
            timeframe = timeframe.code(),
            "the obsolete ladder cache key was not removed"
        );
    }
    Ok(())
}

/// Remove one timeframe's manifest, content, and legacy cache key.
pub(crate) async fn remove(
    objects: &dyn ObjectStore,
    data_version: &Digest,
    timeframe: Timeframe,
) -> Result<(), StoreError> {
    objects
        .delete(&manifest_key(data_version, timeframe))
        .await?;
    objects
        .delete(&content_key(data_version, timeframe))
        .await?;
    objects.delete(&legacy_key(data_version, timeframe)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_runtime::adapters::memory::MemoryObjects;

    fn version() -> Digest {
        Digest::sha256(b"the dataset")
    }

    #[test]
    fn the_keys_are_versioned_and_distinct() {
        let version = version();
        assert!(manifest_key(&version, Timeframe::M5).starts_with("ladder/v1/"));
        assert!(content_key(&version, Timeframe::M5).ends_with("/ladder.csv"));
        assert!(legacy_key(&version, Timeframe::M5).starts_with("ladder/"));
        assert_eq!(object_keys(&version).len(), Timeframe::DERIVED.len() * 3);
    }

    #[tokio::test]
    async fn a_corrupt_content_is_a_miss() {
        let objects = MemoryObjects::default();
        let version = version();
        store(&objects, &version, Timeframe::M5, b"one,two\n")
            .await
            .expect("store");
        objects
            .put(&content_key(&version, Timeframe::M5), b"corrupt".to_vec())
            .await
            .expect("corrupt");
        assert_eq!(load(&objects, &version, Timeframe::M5).await, None);
    }

    #[tokio::test]
    async fn a_verified_cache_is_returned() {
        let objects = MemoryObjects::default();
        let version = version();
        store(&objects, &version, Timeframe::M5, b"one,two\n")
            .await
            .expect("store");
        assert_eq!(
            load(&objects, &version, Timeframe::M5).await,
            Some(b"one,two\n".to_vec())
        );
    }
}
