//! The run lifecycle contract.
//!
//! A run is the full pipeline. Its identity is content-derived, so resubmitting
//! the same inputs is a lookup rather than new work.

use crate::stage::ModelSelectionManifest;
use serde::{Deserialize, Serialize};

use crate::action::ActionId;
use crate::digest::Digest;
use crate::document::ReportEmailAttachment;

/// The content-derived identity of a run.
///
/// Computed as `sha256(data_version ‖ config_hash ‖ model_version ‖
/// image_digest)`. The value is supplied by the server; a client never invents
/// one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RunId(pub Digest);

impl RunId {
    /// The digest behind the id.
    #[must_use]
    pub fn digest(&self) -> &Digest {
        &self.0
    }
}

impl StageName {
    /// The wire and storage token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::Model => "model",
            Self::Backtest => "backtest",
            Self::Evidence => "evidence",
        }
    }

    /// Parse a stored token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "data" => Some(Self::Data),
            "model" => Some(Self::Model),
            "backtest" => Some(Self::Backtest),
            "evidence" => Some(Self::Evidence),
            _ => None,
        }
    }
}

impl std::fmt::Display for RunId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The lifecycle state of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    /// Accepted and durable, not started.
    Queued,
    /// A worker holds the message.
    Running,
    /// The artifact set is complete and the digest is recorded.
    Succeeded,
    /// A stage failed, or the retry budget was exhausted.
    Failed,
    /// The operator cancelled before completion.
    Cancelled,
}

impl RunState {
    /// The wire and storage token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    /// Parse a stored token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "queued" => Some(Self::Queued),
            "running" => Some(Self::Running),
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Whether the state is terminal.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }

    /// Whether a cancel request is meaningful.
    #[must_use]
    pub fn is_cancellable(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }
}

/// The canonical digest of one run.
///
/// The digest is present once the run has succeeded; a run that is queued,
/// running, failed, or cancelled has none yet. The run itself is still known, so
/// the answer is a value with an absent digest rather than a missing resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunDigest {
    /// The run the digest belongs to.
    pub run_id: RunId,
    /// The canonical digest over the data artifacts, once complete.
    pub digest: Option<Digest>,
}

/// One step of the data plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageName {
    /// Ingestion and the timeframe ladder.
    Data,
    /// Readings, states, events, progression, report.
    Model,
    /// Strategy, execution, portfolio.
    Backtest,
    /// Provenance and the canonical digest.
    Evidence,
}

/// The state of one stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    /// Not started.
    Pending,
    /// In progress.
    Running,
    /// Finished successfully.
    Done,
    /// Failed.
    Failed,
    /// Not run because a later condition was already decided.
    Skipped,
}

impl StageStatus {
    /// The wire and storage token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
        }
    }

    /// Parse a stored token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "running" => Some(Self::Running),
            "done" => Some(Self::Done),
            "failed" => Some(Self::Failed),
            "skipped" => Some(Self::Skipped),
            _ => None,
        }
    }
}

/// A stage and its progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageProgress {
    /// Which stage.
    pub name: StageName,
    /// Its state.
    pub state: StageStatus,
    /// Elapsed milliseconds, control-plane metadata only.
    ///
    /// Never written into an artifact: a duration is not part of the result.
    pub elapsed_ms: Option<u64>,
}

/// What produced a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    /// The dataset consumed.
    pub data_version: Digest,
    /// The canonical configuration hash, absent on a legacy row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_hash: Option<Digest>,
    /// Why the config hash is unavailable, when it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_hash_unavailable: Option<String>,
    /// The model identity from the run configuration's `model_id`, such as
    /// `model:price-core@2026-12-12`. The model bundle manifest records the same
    /// identity in its `model_version`; the object key segment carries the
    /// registry version, which is not an identity.
    pub model_version: String,
    /// The image digest that executed the run, absent on a legacy row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_digest: Option<Digest>,
    /// Why the image digest is unavailable, when it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_digest_unavailable: Option<String>,
}

/// One artifact of a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactRef {
    /// File name, relative to the bundle root.
    pub name: String,
    /// Size in bytes.
    pub bytes: u64,
    /// Content hash.
    pub sha256: Digest,
}

/// A run in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSummary {
    /// The run id.
    pub run_id: RunId,
    /// Its state.
    pub status: RunState,
    /// The configuration it used.
    pub config_id: String,
    /// The dataset it consumed.
    pub data_version: Digest,
    /// Server-assigned submission time, RFC 3339 UTC.
    pub submitted_at: String,
    /// Elapsed milliseconds once finished.
    pub elapsed_ms: Option<u64>,
    /// When the profile archived the run, RFC 3339 UTC. Absent while active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
}

/// A run in detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunDetail {
    /// The run id.
    pub run_id: RunId,
    /// Its state.
    pub status: RunState,
    /// The single principal that submitted it.
    pub owner: String,
    /// The catalog configuration the run consumed. A legacy row may be empty.
    #[serde(default)]
    pub config_id: String,
    /// Per-stage progress.
    pub stages: Vec<StageProgress>,
    /// The frozen model artifact the run reused, when it is a promoted run.
    #[serde(default)]
    pub model_artifact_id: Option<Digest>,
    /// The reference-only model selection manifest for a multi-model run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_selection: Option<ModelSelectionManifest>,
    /// What produced the run.
    pub provenance: Provenance,
    /// The artifact set, once complete.
    pub artifacts: Vec<ArtifactRef>,
    /// The canonical digest over the data artifacts.
    pub digest: Option<Digest>,
    /// The failure, when the state is `failed`.
    pub error: Option<String>,
}

/// A submission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubmitRunRequest {
    /// The dataset to consume.
    pub data_version: Digest,
    /// The configuration to apply.
    pub config_id: String,
    /// The frozen model artifact to reuse, when this is a promoted run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_artifact_id: Option<Digest>,
}

/// The response to a submission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmitRunResponse {
    /// The run id.
    pub run_id: RunId,
    /// `queued` for new work; the existing state for a lookup.
    pub status: RunState,
    /// Whether this submission created the run.
    pub created: bool,
}

/// A run summary with the actions its state allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSummaryView {
    /// The summary fields at the top level.
    #[serde(flatten)]
    pub run: RunSummary,
    /// Actions this record currently allows.
    #[serde(default)]
    pub allowed_actions: Vec<ActionId>,
}

/// A run detail with the actions its state allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunDetailView {
    /// The detail fields at the top level.
    #[serde(flatten)]
    pub run: RunDetail,
    /// Actions this record currently allows.
    #[serde(default)]
    pub allowed_actions: Vec<ActionId>,
}

/// The receipt for one on-demand report email.
///
/// A repeated request for the same run is idempotent: it returns `sent: false`
/// with a reason instead of sending a second copy. `sent: true` means the
/// configured mail transport accepted the rendered message; it is not proof
/// of delivery or read. The run record remains the canonical copy; the email
/// is a convenience copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportEmailReceipt {
    /// Whether the configured mail transport accepted a new message for
    /// delivery. It is not a delivery or read receipt.
    pub sent: bool,
    /// The recipient address, the signed-in account's verified email.
    pub recipient: String,
    /// The email-log identity, present only when this request sent.
    pub email_id: Option<String>,
    /// The send time in UTC, present only when this request sent.
    pub sent_at: Option<String>,
    /// Why nothing was sent, absent when `sent` is true.
    pub reason: Option<String>,
    /// The final encoded MIME message size, present when this request sent.
    pub message_bytes: Option<u64>,
    /// Every included and omitted attachment candidate, in delivery order.
    pub attachments: Vec<ReportEmailAttachment>,
}

/// A side-effect-free preview of one on-demand document email.
///
/// The preview uses the same attachment planner and ownership checks as the
/// send; it never creates a claim, writes the email log, or dispatches mail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportEmailPreview {
    /// The document type: `run_report`, `research_comparison`, or `simulation_review`.
    pub document_kind: String,
    /// The source record id.
    pub source_id: String,
    /// The resolved comparison baseline id, only for research comparisons.
    pub baseline_id: Option<String>,
    /// The recipient address, the signed-in account's verified email.
    pub recipient: String,
    /// The subject the send would use.
    pub subject: String,
    /// The plain-text body the send would use.
    pub body_text: String,
    /// The final encoded MIME message size.
    pub message_bytes: u64,
    /// Every included and omitted attachment candidate, in delivery order.
    pub attachments: Vec<ReportEmailAttachment>,
    /// Whether an earlier request for this document was already accepted.
    pub already_sent: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest() -> Digest {
        Digest::parse(&"a".repeat(64)).expect("fixture")
    }

    #[test]
    fn only_three_states_are_terminal() {
        let terminal = [RunState::Succeeded, RunState::Failed, RunState::Cancelled];
        for state in terminal {
            assert!(state.is_terminal(), "{state:?}");
        }
        assert!(!RunState::Queued.is_terminal());
        assert!(!RunState::Running.is_terminal());
    }

    #[test]
    fn only_active_states_are_cancellable() {
        assert!(RunState::Queued.is_cancellable());
        assert!(RunState::Running.is_cancellable());
        for state in [RunState::Succeeded, RunState::Failed, RunState::Cancelled] {
            assert!(!state.is_cancellable(), "{state:?}");
        }
    }

    #[test]
    fn states_serialize_in_snake_case() {
        assert_eq!(
            serde_json::to_string(&RunState::Succeeded).expect("encode"),
            "\"succeeded\""
        );
        assert_eq!(
            serde_json::to_string(&StageName::Backtest).expect("encode"),
            "\"backtest\""
        );
    }

    #[test]
    fn a_run_summary_view_flattens_the_actions() {
        let summary = RunSummary {
            run_id: RunId(digest()),
            status: RunState::Queued,
            config_id: "cfg".to_owned(),
            data_version: digest(),
            submitted_at: "2026-12-01T00:00:00Z".to_owned(),
            elapsed_ms: None,
            archived_at: None,
        };
        let view = RunSummaryView {
            run: summary,
            allowed_actions: vec![ActionId::Cancel, ActionId::Fetch],
        };
        let value = serde_json::to_value(&view).expect("encode");
        assert!(value.get("run_id").is_some());
        assert!(value.get("allowed_actions").is_some());
        assert_eq!(
            value["allowed_actions"],
            serde_json::json!(["cancel", "fetch"])
        );
    }

    #[test]
    fn a_submission_rejects_an_unknown_field() {
        let text = format!(
            "{{\"data_version\":\"sha256:{}\",\"config_id\":\"cfg\",\"path\":\"/tmp\"}}",
            "a".repeat(64)
        );
        let error = serde_json::from_str::<SubmitRunRequest>(&text).expect_err("must reject");
        assert!(error.to_string().contains("unknown field"), "{error}");
    }

    #[test]
    fn a_submission_accepts_an_optional_model_artifact() {
        let data = "a".repeat(64);
        let old = format!("{{\"data_version\":\"sha256:{data}\",\"config_id\":\"cfg\"}}");
        let request: SubmitRunRequest = serde_json::from_str(&old).expect("old body");
        assert_eq!(request.model_artifact_id, None);
        let new = format!(
            "{{\"data_version\":\"sha256:{data}\",\"config_id\":\"cfg\",\
             \"model_artifact_id\":\"sha256:{data}\"}}"
        );
        let request: SubmitRunRequest = serde_json::from_str(&new).expect("new body");
        assert_eq!(request.model_artifact_id, Some(digest()));
    }

    #[test]
    fn provenance_rejects_an_unknown_field() {
        let text = format!(
            "{{\"data_version\":\"sha256:{d}\",\"config_hash\":\"sha256:{d}\",\
             \"model_version\":\"model:price-core@2026-12-12\",\"image_digest\":\"sha256:{d}\",\"host\":\"x\"}}",
            d = "a".repeat(64)
        );
        assert!(serde_json::from_str::<Provenance>(&text).is_err());
    }

    #[test]
    fn a_run_digest_round_trips_with_and_without_a_value() {
        let run_id = RunId(digest());
        for value in [
            RunDigest {
                run_id: run_id.clone(),
                digest: Some(digest()),
            },
            RunDigest {
                run_id,
                digest: None,
            },
        ] {
            let text = serde_json::to_string(&value).expect("encode");
            assert_eq!(
                serde_json::from_str::<RunDigest>(&text).expect("decode"),
                value
            );
        }
    }

    #[test]
    fn a_run_detail_round_trips() {
        let detail = RunDetail {
            run_id: RunId(digest()),
            status: RunState::Succeeded,
            owner: "operator".to_owned(),
            config_id: "cfg".to_owned(),
            stages: vec![StageProgress {
                name: StageName::Model,
                state: StageStatus::Done,
                elapsed_ms: Some(1_200),
            }],
            model_artifact_id: None,
            model_selection: None,
            provenance: Provenance {
                data_version: digest(),
                config_hash: Some(digest()),
                config_hash_unavailable: None,
                model_version: "model:price-core@2026-12-12".to_owned(),
                image_digest: Some(digest()),
                image_digest_unavailable: None,
            },
            artifacts: vec![ArtifactRef {
                name: "results.json".to_owned(),
                bytes: 42,
                sha256: digest(),
            }],
            digest: Some(digest()),
            error: None,
        };
        let text = serde_json::to_string(&detail).expect("encode");
        let back: RunDetail = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, detail);
    }

    #[test]
    fn a_legacy_detail_omits_the_identity_and_names_the_reason() {
        let detail = Provenance {
            data_version: digest(),
            config_hash: None,
            config_hash_unavailable: Some("a legacy row has no config hash".to_owned()),
            model_version: "unknown".to_owned(),
            image_digest: None,
            image_digest_unavailable: Some("a legacy row has no image digest".to_owned()),
        };
        let value = serde_json::to_value(&detail).expect("encode");
        assert!(value.get("config_hash").is_none());
        assert!(value.get("image_digest").is_none());
        assert_eq!(
            value["config_hash_unavailable"],
            "a legacy row has no config hash"
        );
    }

    #[test]
    fn a_report_email_receipt_round_trips_both_outcomes() {
        let sent = ReportEmailReceipt {
            sent: true,
            recipient: "operator@quantrule.test".to_owned(),
            email_id: Some("email-1".to_owned()),
            sent_at: Some("2026-12-06T12:00:00Z".to_owned()),
            reason: None,
            message_bytes: Some(2048),
            attachments: vec![ReportEmailAttachment {
                name: "run-report.pdf".to_owned(),
                kind: crate::document::ReportEmailAttachmentKind::RunReportPdf,
                content_type: "application/pdf".to_owned(),
                bytes: 1024,
                sha256: digest(),
                included: true,
                reason: None,
            }],
        };
        let text = serde_json::to_string(&sent).expect("encode");
        assert!(text.contains("\"message_bytes\":2048"));
        assert!(text.contains("\"kind\":\"run_report_pdf\""));
        let back: ReportEmailReceipt = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, sent);

        let repeat = ReportEmailReceipt {
            sent: false,
            recipient: "operator@quantrule.test".to_owned(),
            email_id: None,
            sent_at: None,
            reason: Some("already_sent".to_owned()),
            message_bytes: None,
            attachments: Vec::new(),
        };
        let text = serde_json::to_string(&repeat).expect("encode");
        assert!(text.contains("\"email_id\":null"));
        assert!(text.contains("\"message_bytes\":null"));
        assert!(text.contains("\"attachments\":[]"));
        let back: ReportEmailReceipt = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, repeat);
    }
}
