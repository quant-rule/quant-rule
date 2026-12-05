//! Metadata-only computed-artifact registration.
//!
//! The signal writer stores canonical bytes directly in the object store, then
//! asks the data service to record the catalog row. The request carries the byte
//! count only; the data service reads and hashes the object before it publishes
//! a row, so the catalog never points at unverified bytes.
//!
//! This is deliberately separate from the compatibility body PUT route. A
//! signal artifact can exceed the 64 MiB request cap, and sending it over HTTP
//! would make the transport, not the object store, the byte authority.

use quantrule_api::{ArtifactRecord, Digest};
use serde::{Deserialize, Serialize};

/// The object key of a data-owned computed artifact.
#[must_use]
pub fn data_artifact_key(id: &Digest) -> String {
    format!("data/artifacts/{}", id.as_hex())
}

/// The legacy shared artifact key, kept readable for history.
#[must_use]
pub fn legacy_artifact_key(id: &Digest) -> String {
    format!("artifacts/{}", id.as_hex())
}

/// Whether a key is in the legacy shared namespace.
///
/// The data retention reads such a key but never deletes it: an evidence run
/// artifact with identical bytes may still own it.
#[must_use]
pub fn is_legacy_artifact_key(key: &str) -> bool {
    key.starts_with("artifacts/")
}

/// One metadata-only artifact registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRegistrationRequest {
    /// The byte count of the object already stored at the data artifact key.
    pub bytes: u64,
}

/// The stored artifact row and whether this call created it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRegistration {
    /// The stored catalog row.
    pub record: ArtifactRecord,
    /// Whether this call created the row.
    pub created: bool,
}

/// What kind of consumer cites a diagnostic stage artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageArtifactReferenceKind {
    /// A coupled pipeline run.
    Run,
    /// A computed signal artifact.
    Signal,
}

impl StageArtifactReferenceKind {
    /// The stable wire and storage token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Signal => "signal",
        }
    }

    /// Parse a stored token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "run" => Some(Self::Run),
            "signal" => Some(Self::Signal),
            _ => None,
        }
    }
}

/// One consumer reference to a diagnostic stage artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageArtifactReferenceRequest {
    /// Stable identity of the consumer record.
    pub reference_id: String,
    /// What kind of record holds the reference.
    pub kind: StageArtifactReferenceKind,
}

/// The number of references a stage artifact still has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageArtifactReferenceCount {
    /// Registered references, across every consumer kind.
    pub references: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::{ArtifactKind, ArtifactSummary, Digest};

    #[test]
    fn the_registration_request_round_trips_and_rejects_unknown_fields() {
        let request = ArtifactRegistrationRequest { bytes: 128 };
        let text = serde_json::to_string(&request).expect("encode");
        assert_eq!(
            serde_json::from_str::<ArtifactRegistrationRequest>(&text).expect("decode"),
            request
        );
        assert!(
            serde_json::from_str::<ArtifactRegistrationRequest>(r#"{"bytes":1,"id":"x"}"#).is_err()
        );
    }

    #[test]
    fn data_artifact_keys_are_owner_scoped_and_legacy_is_readable() {
        let id = Digest::sha256(b"signal");
        assert_eq!(
            data_artifact_key(&id),
            format!("data/artifacts/{}", id.as_hex())
        );
        assert_eq!(
            legacy_artifact_key(&id),
            format!("artifacts/{}", id.as_hex())
        );
        assert!(is_legacy_artifact_key("artifacts/abc"));
        assert!(!is_legacy_artifact_key("data/artifacts/abc"));
        assert!(!is_legacy_artifact_key("evidence/artifacts/abc"));
    }

    #[test]
    fn the_registration_response_round_trips() {
        let id = Digest::sha256(b"signal");
        let response = ArtifactRegistration {
            record: ArtifactRecord {
                summary: ArtifactSummary {
                    artifact_id: id.clone(),
                    kind: ArtifactKind::Signal,
                    bytes: 128,
                    created_at: "2026-11-22T00:00:00Z".to_owned(),
                },
                object_key: data_artifact_key(&id),
                sha256: id,
            },
            created: false,
        };
        let text = serde_json::to_string(&response).expect("encode");
        assert_eq!(
            serde_json::from_str::<ArtifactRegistration>(&text).expect("decode"),
            response
        );
    }
}
