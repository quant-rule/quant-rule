//! The run artifact manifest.
//!
//! The manifest is the atomic publish point for a run's artifact set. Artifact
//! bytes live under their own SHA-256, so a retry reuses them; nothing is part
//! of the run until this one object exists.
//!
//! The definition lives in the internal contract so the worker that writes the
//! manifest and the evidence service that verifies it cannot drift.

use quantrule_api::{ArtifactRef, Digest};

/// The manifest schema version.
pub const SCHEMA: &str = "quantrule.run-manifest/v1";

/// One artifact entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ManifestArtifact {
    /// The path inside the run bundle.
    pub name: String,
    /// The number of bytes.
    pub bytes: u64,
    /// The SHA-256 of the bytes.
    pub sha256: Digest,
}

/// The complete artifact set of one run.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RunManifest {
    /// The schema token.
    pub schema: String,
    /// The run it belongs to.
    pub run_id: String,
    /// The canonical digest over the canonical artifacts.
    pub digest: Digest,
    /// The entries, sorted by name.
    pub artifacts: Vec<ManifestArtifact>,
}

/// Why a manifest could not be decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError(pub String);

impl std::fmt::Display for ManifestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ManifestError {}

impl RunManifest {
    /// Build a manifest from a run's artifact references.
    ///
    /// # Errors
    ///
    /// Returns [`ManifestError`] when two artifacts share one name.
    pub fn from_artifacts(run_id: &str, artifacts: &[ArtifactRef]) -> Result<Self, ManifestError> {
        let mut sorted = artifacts.to_vec();
        sorted.sort_by(|left, right| left.name.cmp(&right.name));
        if let Some(pair) = sorted.windows(2).find(|pair| pair[0].name == pair[1].name) {
            return Err(ManifestError(format!(
                "the manifest has a duplicate artifact name: {}",
                pair[0].name
            )));
        }
        let entries: Vec<ManifestArtifact> = sorted
            .iter()
            .map(|artifact| ManifestArtifact {
                name: artifact.name.clone(),
                bytes: artifact.bytes,
                sha256: artifact.sha256.clone(),
            })
            .collect();
        Ok(Self {
            schema: SCHEMA.to_owned(),
            run_id: run_id.to_owned(),
            digest: canonical_digest(&sorted),
            artifacts: entries,
        })
    }

    /// Decode and validate a manifest.
    ///
    /// # Errors
    ///
    /// Returns [`ManifestError`] when the bytes are not JSON, the schema is not
    /// the current one, the entries are not sorted or contain a duplicate, the
    /// digest does not match the entries, or a run id is empty.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ManifestError> {
        let manifest: Self = serde_json::from_slice(bytes)
            .map_err(|error| ManifestError(format!("the manifest is not JSON: {error}")))?;
        if manifest.schema != SCHEMA {
            return Err(ManifestError(format!(
                "the manifest schema is {}, not {SCHEMA}",
                manifest.schema
            )));
        }
        if manifest.run_id.is_empty() {
            return Err(ManifestError("the manifest has no run id".to_owned()));
        }
        if manifest
            .artifacts
            .windows(2)
            .any(|pair| pair[0].name == pair[1].name)
        {
            return Err(ManifestError(
                "the manifest has a duplicate artifact name".to_owned(),
            ));
        }
        if manifest
            .artifacts
            .windows(2)
            .any(|pair| pair[0].name > pair[1].name)
        {
            return Err(ManifestError(
                "the manifest entries are not sorted by name".to_owned(),
            ));
        }
        if manifest.digest != manifest.computed_digest() {
            return Err(ManifestError(
                "the manifest digest does not match its canonical artifacts".to_owned(),
            ));
        }
        Ok(manifest)
    }

    /// Encode the manifest deterministically.
    ///
    /// # Errors
    ///
    /// Returns [`ManifestError`] when serialization fails.
    pub fn to_bytes(&self) -> Result<Vec<u8>, ManifestError> {
        serde_json::to_vec(self).map_err(|error| ManifestError(error.to_string()))
    }

    /// The object key of the manifest for a run.
    #[must_use]
    pub fn key(run_id: &str) -> String {
        format!("runs/{run_id}/manifest.json")
    }

    /// The object key of one attempt's manifest.
    ///
    /// A worker writes only its own lease term's key. The finalizer reads the
    /// term recorded on the run, so a stale attempt cannot replace the live
    /// attempt's manifest.
    #[must_use]
    pub fn term_key(run_id: &str, term: u64) -> String {
        format!("runs/{run_id}/manifest-{term}.json")
    }

    /// The object key of one evidence-owned content-addressed blob.
    ///
    /// Run artifacts live in the evidence namespace. A data signal artifact
    /// with identical bytes is stored under `data/artifacts/{sha256}` instead,
    /// so the two services never share a deletion boundary.
    #[must_use]
    pub fn blob_key(sha256: &Digest) -> String {
        format!("evidence/artifacts/{}", sha256.as_hex())
    }

    /// The legacy shared artifact key, kept readable for history.
    ///
    /// The pre-separation namespace mixed evidence and data bytes. A reader
    /// falls back here for an older run; neither service deletes it.
    #[must_use]
    pub fn legacy_blob_key(sha256: &Digest) -> String {
        format!("artifacts/{}", sha256.as_hex())
    }

    /// The current key first, then the legacy readable key.
    #[must_use]
    pub fn blob_keys(sha256: &Digest) -> [String; 2] {
        [Self::blob_key(sha256), Self::legacy_blob_key(sha256)]
    }

    /// Every manifest key one run can own, legacy first and then each term.
    ///
    /// A run may be claimed more than once; each attempt writes only its own
    /// term key, and the legacy `manifest.json` is kept for history. An erase
    /// must name all of them, because the deferred sweep can only remove the
    /// keys the retention event records.
    #[must_use]
    pub fn keys(run_id: &str, lease_term: u64) -> Vec<String> {
        let mut keys = Vec::new();
        keys.push(Self::key(run_id));
        for term in 1..=lease_term {
            keys.push(Self::term_key(run_id, term));
        }
        keys
    }

    /// The artifact references in the manifest.
    #[must_use]
    pub fn refs(&self) -> Vec<ArtifactRef> {
        self.artifacts
            .iter()
            .map(|artifact| ArtifactRef {
                name: artifact.name.clone(),
                bytes: artifact.bytes,
                sha256: artifact.sha256.clone(),
            })
            .collect()
    }

    /// Whether the entries equal exactly these artifact references.
    #[must_use]
    pub fn matches(&self, artifacts: &[ArtifactRef]) -> bool {
        let mut sorted = artifacts.to_vec();
        sorted.sort_by(|left, right| left.name.cmp(&right.name));
        self.artifacts.len() == sorted.len()
            && self
                .artifacts
                .iter()
                .zip(sorted.iter())
                .all(|(entry, artifact)| {
                    entry.name == artifact.name
                        && entry.bytes == artifact.bytes
                        && entry.sha256 == artifact.sha256
                })
    }

    /// The canonical digest recomputed from the entries.
    #[must_use]
    pub fn computed_digest(&self) -> Digest {
        let entries: Vec<(String, Digest)> = self
            .artifacts
            .iter()
            .filter(|artifact| canonical(&artifact.name))
            .map(|artifact| (artifact.name.clone(), artifact.sha256.clone()))
            .collect();
        Digest::canonical(&entries)
    }
}

/// The canonical digest over the data artifacts in a set.
///
/// The legacy `results.json` when present, every `metrics.json`, `*.csv`, and
/// `*.ndjson` are included. Provenance, manifests, logs, and any file that
/// records where or when the run happened are excluded. The current model
/// writes `model/result.json`, not `results.json`, so that report is excluded
/// by design.
#[must_use]
pub fn canonical_digest(artifacts: &[ArtifactRef]) -> Digest {
    let entries: Vec<(String, Digest)> = artifacts
        .iter()
        .filter(|artifact| canonical(&artifact.name))
        .map(|artifact| (artifact.name.clone(), artifact.sha256.clone()))
        .collect();
    Digest::canonical(&entries)
}

fn canonical(name: &str) -> bool {
    name == "results.json"
        || name
            .rsplit('/')
            .next()
            .is_some_and(|file| file == "metrics.json")
        || name.ends_with(".csv")
        || name.ends_with(".ndjson")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artifact_keys_are_owner_scoped_and_legacy_is_readable() {
        let sha = Digest::sha256(b"bytes");
        assert_eq!(
            RunManifest::blob_key(&sha),
            format!("evidence/artifacts/{}", sha.as_hex())
        );
        assert_eq!(
            RunManifest::legacy_blob_key(&sha),
            format!("artifacts/{}", sha.as_hex())
        );
        assert_eq!(
            RunManifest::blob_keys(&sha),
            [
                RunManifest::blob_key(&sha),
                RunManifest::legacy_blob_key(&sha)
            ]
        );
    }

    #[test]
    fn a_term_key_is_term_scoped() {
        assert_eq!(
            RunManifest::term_key("sha256:run", 3),
            "runs/sha256:run/manifest-3.json"
        );
    }

    #[test]
    fn every_manifest_key_includes_the_legacy_key_and_each_term() {
        assert_eq!(
            RunManifest::keys("sha256:run", 3),
            vec![
                "runs/sha256:run/manifest.json".to_owned(),
                "runs/sha256:run/manifest-1.json".to_owned(),
                "runs/sha256:run/manifest-2.json".to_owned(),
                "runs/sha256:run/manifest-3.json".to_owned(),
            ]
        );
        assert_eq!(
            RunManifest::keys("sha256:run", 0),
            vec!["runs/sha256:run/manifest.json".to_owned()]
        );
    }

    fn artifact(name: &str, bytes: &[u8]) -> ArtifactRef {
        ArtifactRef {
            name: name.to_owned(),
            bytes: bytes.len() as u64,
            sha256: Digest::sha256(bytes),
        }
    }

    #[test]
    fn the_manifest_round_trips_and_ignores_input_order() {
        let a = artifact("results.json", b"a");
        let b = artifact("trades.csv", b"b");
        let first = RunManifest::from_artifacts("run", &[a.clone(), b.clone()]).expect("manifest");
        let second = RunManifest::from_artifacts("run", &[b, a]).expect("manifest");
        assert_eq!(first, second);
        let decoded = RunManifest::from_bytes(&first.to_bytes().expect("bytes")).expect("decode");
        assert_eq!(decoded, first);
        assert_eq!(decoded.computed_digest(), first.digest);
    }

    #[test]
    fn provenance_and_logs_are_not_in_the_digest() {
        let results = artifact("results.json", b"a");
        let provenance = artifact("provenance.json", b"b");
        assert_eq!(
            canonical_digest(std::slice::from_ref(&results)),
            canonical_digest(&[results, provenance])
        );
    }

    #[test]
    fn research_references_and_input_payloads_are_not_in_the_digest() {
        let results = artifact("results.json", b"a");
        let provenance = artifact(
            "provenance.json",
            b"{\"references\":{\"strategy_pack\":\"sha256:aa\"}}",
        );
        let strategy_pack = artifact("inputs/strategy-pack.json", b"{\"kind\":\"strategy\"}");
        let signal = artifact("inputs/signal-artifact.json", b"{\"rows\":[]}");
        assert_eq!(
            canonical_digest(std::slice::from_ref(&results)),
            canonical_digest(&[results, provenance, strategy_pack, signal])
        );
    }

    #[test]
    fn a_metrics_change_changes_the_digest() {
        let results = artifact("results.json", b"a");
        let metrics = artifact("portfolio/metrics.json", b"{}");
        let changed = artifact("portfolio/metrics.json", b"{\"profit_factor\":2}");
        let base = canonical_digest(&[results.clone(), metrics.clone()]);
        assert_ne!(base, canonical_digest(&[results.clone(), changed]));
        assert_eq!(base, canonical_digest(&[metrics, results]));
    }

    #[test]
    fn a_mismatched_entry_is_rejected() {
        let results = artifact("results.json", b"a");
        let manifest =
            RunManifest::from_artifacts("run", std::slice::from_ref(&results)).expect("manifest");
        assert!(manifest.matches(&[results]));
        assert!(!manifest.matches(&[artifact("results.json", b"changed")]));
        assert!(!manifest.matches(&[artifact("other.csv", b"a")]));
    }

    #[test]
    fn an_unsorted_or_wrong_schema_manifest_is_rejected() {
        let results = artifact("results.json", b"a");
        let mut manifest = RunManifest::from_artifacts("run", &[results]).expect("manifest");
        manifest.schema = "quantrule.run-manifest/v2".to_owned();
        assert!(RunManifest::from_bytes(&manifest.to_bytes().expect("bytes")).is_err());
    }

    #[test]
    fn the_digest_is_stable_across_runs() {
        let results = artifact("results.json", b"a");
        let trades = artifact("trades.csv", b"b");
        let first = RunManifest::from_artifacts("run", &[results.clone(), trades.clone()])
            .expect("manifest");
        let second = RunManifest::from_artifacts("run", &[trades, results]).expect("manifest");
        assert_eq!(
            first.to_bytes().expect("bytes"),
            second.to_bytes().expect("bytes")
        );
    }

    #[test]
    fn duplicate_artifact_names_are_rejected_by_builder_and_decoder() {
        let first = artifact("results.json", b"a");
        let second = artifact("results.json", b"b");
        let error = RunManifest::from_artifacts("run", &[first, second])
            .expect_err("duplicate names are refused");
        assert!(error.to_string().contains("duplicate"), "{error}");

        let results = artifact("results.json", b"a");
        let manifest =
            RunManifest::from_artifacts("run", std::slice::from_ref(&results)).expect("manifest");
        let mut value = serde_json::to_value(&manifest).expect("JSON");
        value["artifacts"] = serde_json::json!([
            {
                "name": results.name,
                "bytes": results.bytes,
                "sha256": results.sha256,
            },
            {
                "name": "results.json",
                "bytes": results.bytes,
                "sha256": results.sha256,
            }
        ]);
        assert!(RunManifest::from_bytes(&serde_json::to_vec(&value).expect("bytes")).is_err());
    }

    #[test]
    fn a_tampered_manifest_digest_is_rejected() {
        let results = artifact("results.json", b"a");
        let mut manifest =
            RunManifest::from_artifacts("run", std::slice::from_ref(&results)).expect("manifest");
        manifest.digest = Digest::sha256(b"tampered");
        let error = RunManifest::from_bytes(&manifest.to_bytes().expect("bytes"))
            .expect_err("the digest must match the entries");
        assert!(error.to_string().contains("digest"), "{error}");
    }
}
