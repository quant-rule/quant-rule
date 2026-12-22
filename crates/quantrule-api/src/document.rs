//! The document-export receipt and the report-email attachment audit record.
//!
//! A PDF is a presentation copy of one published source. The receipt names
//! the document schema, the renderer version, and the SHA-256 of the bytes the
//! server returned; it never replaces the canonical run digest.

use serde::{Deserialize, Serialize};

use crate::Digest;

/// The document schema of one run report PDF.
pub const RUN_REPORT_DOCUMENT_SCHEMA: &str = "quantrule.run-report-document/v1";

/// The document schema of one research comparison PDF.
pub const RESEARCH_COMPARISON_DOCUMENT_SCHEMA: &str = "quantrule.research-comparison-document/v1";

/// The document schema of one simulation review PDF.
pub const SIMULATION_REVIEW_DOCUMENT_SCHEMA: &str = "quantrule.simulation-review-document/v1";

/// The schema of the email delivery manifest attached when anything is omitted.
pub const EMAIL_DELIVERY_MANIFEST_SCHEMA: &str = "quantrule.email-delivery-manifest/v1";

/// Which published source one document presents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    /// One run's published portfolio report.
    RunReport,
    /// One improvement run's published-number comparison.
    ResearchComparison,
    /// One simulation run's research-plane review.
    SimulationReview,
}

impl DocumentKind {
    /// The stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RunReport => "run_report",
            Self::ResearchComparison => "research_comparison",
            Self::SimulationReview => "simulation_review",
        }
    }
}

/// The receipt for one server-generated PDF export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentExport {
    /// Which published source the document presents.
    pub kind: DocumentKind,
    /// The source record id: run id, improvement id, or simulation id.
    pub source_id: String,
    /// The document schema token.
    pub document_schema: String,
    /// The pinned renderer version token.
    pub renderer_version: String,
    /// The SHA-256 of the PDF bytes.
    pub sha256: Digest,
    /// The PDF byte length.
    pub bytes: u64,
    /// The fixed download filename.
    pub filename: String,
    /// The local path written by the CLI, or `None` for a JSON read or HTTP caller.
    pub saved_to: Option<String>,
}

/// Which candidate an email attachment audit row describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportEmailAttachmentKind {
    /// The server-generated run report PDF.
    RunReportPdf,
    /// One configuration file from the run's config bundle.
    ConfigFile,
    /// One published run artifact.
    RunArtifact,
    /// The delivery manifest attached when any candidate was omitted.
    DeliveryManifest,
    /// The server-generated research comparison PDF.
    ResearchComparisonPdf,
    /// The server-generated simulation review PDF.
    SimulationReviewPdf,
}

impl ReportEmailAttachmentKind {
    /// The stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RunReportPdf => "run_report_pdf",
            Self::ConfigFile => "config_file",
            Self::RunArtifact => "run_artifact",
            Self::DeliveryManifest => "delivery_manifest",
            Self::ResearchComparisonPdf => "research_comparison_pdf",
            Self::SimulationReviewPdf => "simulation_review_pdf",
        }
    }
}

/// One candidate file considered for a report email.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportEmailAttachment {
    /// The mailbox attachment filename.
    pub name: String,
    /// The candidate kind.
    pub kind: ReportEmailAttachmentKind,
    /// The MIME content type.
    pub content_type: String,
    /// The attachment byte length.
    pub bytes: u64,
    /// The SHA-256 of the candidate bytes, or the recorded artifact hash when
    /// the candidate was unavailable or mismatched.
    pub sha256: Digest,
    /// Whether the candidate is attached to the rendered message.
    pub included: bool,
    /// Why the candidate is omitted, or `None` when included.
    pub reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_kinds_use_snake_case_tokens() {
        for (kind, token) in [
            (DocumentKind::RunReport, "run_report"),
            (DocumentKind::ResearchComparison, "research_comparison"),
            (DocumentKind::SimulationReview, "simulation_review"),
        ] {
            assert_eq!(kind.as_str(), token);
            assert_eq!(
                serde_json::to_string(&kind).expect("encode"),
                format!("\"{token}\"")
            );
        }
    }

    #[test]
    fn attachment_kinds_use_snake_case_tokens() {
        for (kind, token) in [
            (ReportEmailAttachmentKind::RunReportPdf, "run_report_pdf"),
            (ReportEmailAttachmentKind::ConfigFile, "config_file"),
            (ReportEmailAttachmentKind::RunArtifact, "run_artifact"),
            (
                ReportEmailAttachmentKind::DeliveryManifest,
                "delivery_manifest",
            ),
        ] {
            assert_eq!(kind.as_str(), token);
            assert_eq!(
                serde_json::to_string(&kind).expect("encode"),
                format!("\"{token}\"")
            );
        }
    }
}
