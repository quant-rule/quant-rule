//! The report-email attachment planner.
//!
//! One planner owns the candidate order, the final encoded MIME message cap,
//! the typed audit list, and the mandatory delivery manifest. The on-demand
//! receipt and the automatic notification send the same planned message. The
//! PDF bytes are fetched from the evidence document endpoint, so browser,
//! shell, and mailbox receive the same document.

use std::collections::BTreeMap;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use quantrule_api::{
    Digest, EMAIL_DELIVERY_MANIFEST_SCHEMA, ErrorCode, PROFILE_HEADER, ProfileId,
    ReportEmailAttachment, ReportEmailAttachmentKind, RunDetailView,
};
use quantrule_runtime::client::{Service, encode_path_segment};
use serde::Deserialize;

use crate::auth::mailer::{MailAttachment, MailMessage, encoded_message_size};
use crate::server::AppState;

/// The final encoded MIME message cap, including headers and base64 encoding.
pub(crate) const MESSAGE_CAP: usize = 10 * 1024 * 1024;

const RUN_REPORT_PDF: &str = "run-report.pdf";
const DELIVERY_MANIFEST: &str = "delivery-manifest.json";

const REASON_MESSAGE_CAP: &str = "message_cap";
const REASON_UNAVAILABLE: &str = "unavailable";
const REASON_HASH_MISMATCH: &str = "hash_mismatch";

#[derive(Debug, Deserialize)]
struct ConfigView {
    #[serde(default)]
    files: BTreeMap<String, String>,
}

struct Candidate {
    name: String,
    kind: ReportEmailAttachmentKind,
    content_type: String,
    declared_bytes: u64,
    sha256: Digest,
    bytes: Vec<u8>,
    included: bool,
    reason: Option<&'static str>,
    mandatory: bool,
}

impl Candidate {
    fn audit(&self) -> ReportEmailAttachment {
        ReportEmailAttachment {
            name: self.name.clone(),
            kind: self.kind,
            content_type: self.content_type.clone(),
            bytes: self.declared_bytes,
            sha256: self.sha256.clone(),
            included: self.included,
            reason: self
                .reason
                .or_else(|| (!self.included).then_some(REASON_MESSAGE_CAP))
                .map(str::to_owned),
        }
    }

    fn mail_attachment(&self) -> MailAttachment {
        MailAttachment {
            name: self.name.clone(),
            content_type: self.content_type.clone(),
            bytes: self.bytes.clone(),
        }
    }

    fn manifest_entry(&self) -> serde_json::Value {
        serde_json::json!({
            "name": self.name,
            "kind": self.kind.as_str(),
            "content_type": self.content_type,
            "bytes": self.declared_bytes,
            "sha256": self.sha256.to_string(),
            "included": self.included,
            "reason": self.reason.map(str::to_owned),
        })
    }
}

/// The final planned message and the audit fields for a receipt.
pub(crate) struct AttachmentPlan {
    /// The rendered message with the included attachments.
    pub(crate) message: MailMessage,
    /// Every included and omitted candidate, plus the manifest when present.
    pub(crate) audit: Vec<ReportEmailAttachment>,
    /// The final encoded MIME message size.
    pub(crate) message_bytes: u64,
}

/// Plan one report email's attachments and render the final message.
///
/// Candidate priority is the run report PDF, configuration files sorted by
/// name, run artifacts in recorded order, then the mandatory delivery manifest
/// when any candidate is omitted. The final message must fit the cap through
/// the same MIME builder the transport uses; the PDF and a needed manifest fail
/// closed rather than being omitted.
pub(crate) async fn plan_run_attachments<F>(
    state: &AppState,
    profile: &ProfileId,
    run_id: &str,
    status: &str,
    detail: &RunDetailView,
    from: &str,
    build: F,
) -> Result<AttachmentPlan, String>
where
    F: Fn(&[MailAttachment], Option<&str>) -> MailMessage,
{
    let mut availability_notes = Vec::new();
    let config: Option<ConfigView> = if detail.run.config_id.is_empty() {
        None
    } else {
        match data_json_optional(
            state,
            profile,
            &format!(
                "/internal/v1/configs/{}",
                encode_path_segment(&detail.run.config_id)
            ),
        )
        .await
        {
            Ok(Some(config)) => Some(config),
            Ok(None) => {
                availability_notes.push(format!(
                    "Config files: unavailable (no config bundle was found for {}).",
                    detail.run.config_id
                ));
                None
            }
            Err(error) => {
                return Err(format!("the run config bundle is unavailable: {error}"));
            }
        }
    };
    let mut candidates = Vec::new();
    if status == "succeeded" {
        let pdf = evidence_bytes(
            state,
            profile,
            &format!("/runs/{}/report.pdf", encode_path_segment(run_id)),
        )
        .await
        .map_err(|error| format!("the run report PDF is unavailable: {error}"))?;
        if !pdf.starts_with(b"%PDF-") {
            return Err("the run report endpoint returned no PDF document".to_owned());
        }
        let digest = Digest::sha256(&pdf);
        let bytes = pdf.len() as u64;
        candidates.push(Candidate {
            name: RUN_REPORT_PDF.to_owned(),
            kind: ReportEmailAttachmentKind::RunReportPdf,
            content_type: "application/pdf".to_owned(),
            declared_bytes: bytes,
            sha256: digest,
            bytes: pdf,
            included: true,
            reason: None,
            mandatory: true,
        });
    }
    if let Some(config) = config {
        for (name, body) in &config.files {
            let bytes = body.as_bytes().to_vec();
            let digest = Digest::sha256(&bytes);
            let length = bytes.len() as u64;
            candidates.push(Candidate {
                name: format!("config/{name}"),
                kind: ReportEmailAttachmentKind::ConfigFile,
                content_type: content_type(name).to_owned(),
                declared_bytes: length,
                sha256: digest,
                bytes,
                included: true,
                reason: None,
                mandatory: false,
            });
        }
    }
    for artifact in &detail.run.artifacts {
        let size = usize::try_from(artifact.bytes).unwrap_or(usize::MAX);
        if size > MESSAGE_CAP {
            candidates.push(Candidate {
                name: artifact.name.clone(),
                kind: ReportEmailAttachmentKind::RunArtifact,
                content_type: content_type(&artifact.name).to_owned(),
                declared_bytes: artifact.bytes,
                sha256: artifact.sha256.clone(),
                bytes: Vec::new(),
                included: false,
                reason: Some(REASON_MESSAGE_CAP),
                mandatory: false,
            });
            continue;
        }
        match evidence_bytes(
            state,
            profile,
            &format!(
                "/runs/{}/artifacts/{}",
                encode_path_segment(run_id),
                artifact
                    .name
                    .split('/')
                    .map(encode_path_segment)
                    .collect::<Vec<_>>()
                    .join("/")
            ),
        )
        .await
        {
            Ok(bytes) => {
                let digest = Digest::sha256(&bytes);
                let matches = bytes.len() as u64 == artifact.bytes && digest == artifact.sha256;
                let reason = (!matches).then_some(REASON_HASH_MISMATCH);
                candidates.push(Candidate {
                    name: artifact.name.clone(),
                    kind: ReportEmailAttachmentKind::RunArtifact,
                    content_type: content_type(&artifact.name).to_owned(),
                    declared_bytes: artifact.bytes,
                    sha256: artifact.sha256.clone(),
                    bytes: if matches { bytes } else { Vec::new() },
                    included: matches,
                    reason,
                    mandatory: false,
                });
            }
            Err(_) => {
                candidates.push(Candidate {
                    name: artifact.name.clone(),
                    kind: ReportEmailAttachmentKind::RunArtifact,
                    content_type: content_type(&artifact.name).to_owned(),
                    declared_bytes: artifact.bytes,
                    sha256: artifact.sha256.clone(),
                    bytes: Vec::new(),
                    included: false,
                    reason: Some(REASON_UNAVAILABLE),
                    mandatory: false,
                });
            }
        }
    }
    let failed_note =
        (status != "succeeded").then_some("The report PDF is attached only when the run succeeds.");
    let base_note = {
        let mut parts = Vec::new();
        if let Some(failed_note) = failed_note {
            parts.push(failed_note.to_owned());
        }
        parts.extend(availability_notes);
        (!parts.is_empty()).then(|| parts.join(" "))
    };

    loop {
        let omitted = candidates
            .iter()
            .filter(|candidate| !candidate.mandatory && !candidate.included)
            .count();
        let note = compose_note(base_note.as_deref(), omitted);
        let manifest = (omitted > 0).then(|| manifest_bytes(run_id, &candidates));
        let mut attachments: Vec<MailAttachment> = candidates
            .iter()
            .filter(|candidate| candidate.included)
            .map(Candidate::mail_attachment)
            .collect();
        if let Some(manifest) = &manifest {
            attachments.push(MailAttachment {
                name: DELIVERY_MANIFEST.to_owned(),
                content_type: "application/json".to_owned(),
                bytes: manifest.clone(),
            });
        }
        let message = build(&attachments, note.as_deref());
        let size = encoded_message_size(from, &message)
            .map_err(|error| format!("the report message cannot be encoded: {error}"))?;
        if size <= MESSAGE_CAP {
            let mut audit: Vec<ReportEmailAttachment> =
                candidates.iter().map(Candidate::audit).collect();
            if let Some(manifest) = manifest {
                audit.push(ReportEmailAttachment {
                    name: DELIVERY_MANIFEST.to_owned(),
                    kind: ReportEmailAttachmentKind::DeliveryManifest,
                    content_type: "application/json".to_owned(),
                    bytes: manifest.len() as u64,
                    sha256: Digest::sha256(&manifest),
                    included: true,
                    reason: None,
                });
            }
            return Ok(AttachmentPlan {
                message,
                audit,
                message_bytes: size as u64,
            });
        }
        let Some(last) = candidates
            .iter_mut()
            .rev()
            .find(|candidate| candidate.included && !candidate.mandatory)
        else {
            return Err(format!(
                "the mandatory report PDF and delivery manifest cannot fit the 10 MiB message cap ({size} bytes)"
            ));
        };
        last.included = false;
        last.reason = Some(REASON_MESSAGE_CAP);
    }
}

/// One single-PDF document email specification.
pub(crate) struct SingleDocument<'a> {
    pub(crate) service: Service,
    pub(crate) pdf_path: &'a str,
    pub(crate) filename: &'a str,
    pub(crate) kind: ReportEmailAttachmentKind,
    pub(crate) from: &'a str,
}

/// Plan one single-PDF document email (research comparison or simulation
/// review). The PDF is mandatory and fails closed under the same encoded MIME
/// cap; no run configs or artifacts are attached to these documents.
pub(crate) async fn plan_single_document<F>(
    state: &AppState,
    profile: &ProfileId,
    document: SingleDocument<'_>,
    build: F,
) -> Result<AttachmentPlan, String>
where
    F: Fn(&[MailAttachment]) -> MailMessage,
{
    let bytes = upstream_bytes(state, document.service, profile, document.pdf_path).await?;
    if !bytes.starts_with(b"%PDF-") {
        return Err("the document endpoint returned no PDF document".to_owned());
    }
    let candidate = Candidate {
        name: document.filename.to_owned(),
        kind: document.kind,
        content_type: "application/pdf".to_owned(),
        declared_bytes: bytes.len() as u64,
        sha256: Digest::sha256(&bytes),
        bytes,
        included: true,
        reason: None,
        mandatory: true,
    };
    let attachment = candidate.mail_attachment();
    let message = build(std::slice::from_ref(&attachment));
    let size = encoded_message_size(document.from, &message)
        .map_err(|error| format!("the document message cannot be encoded: {error}"))?;
    if size > MESSAGE_CAP {
        return Err(format!(
            "the mandatory document PDF cannot fit the 10 MiB message cap ({size} bytes)"
        ));
    }
    Ok(AttachmentPlan {
        message,
        audit: vec![candidate.audit()],
        message_bytes: size as u64,
    })
}

async fn upstream_bytes(
    state: &AppState,
    service: Service,
    profile: &ProfileId,
    path: &str,
) -> Result<Vec<u8>, String> {
    let upstream = match service {
        Service::Evidence => state.evidence_upstream.as_ref(),
        Service::Simulation => state.simulation_upstream.as_ref(),
        _ => None,
    }
    .ok_or_else(|| format!("the {} service is not configured", service.name()))?;
    let request = Request::builder()
        .method(Method::GET)
        .uri(path)
        .header(PROFILE_HEADER, profile.as_str())
        .body(Body::empty())
        .map_err(|error| error.to_string())?;
    let response = upstream
        .forward_with_deadline(service, request, std::time::Duration::from_secs(30))
        .await
        .map_err(|error| error.public_message())?;
    if !response.status().is_success() {
        return Err(format!(
            "the {} document service answered {}",
            service.name(),
            response.status()
        ));
    }
    axum::body::to_bytes(response.into_body(), MESSAGE_CAP)
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|error| error.to_string())
}

fn compose_note(failed_note: Option<&str>, omitted: usize) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(failed_note) = failed_note {
        parts.push(failed_note.to_owned());
    }
    if omitted > 0 {
        parts.push(format!(
            "{omitted} attachment candidate(s) were omitted; {DELIVERY_MANIFEST} records every candidate and the run record holds the canonical bytes."
        ));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

fn manifest_bytes(run_id: &str, candidates: &[Candidate]) -> Vec<u8> {
    let entries: Vec<serde_json::Value> =
        candidates.iter().map(Candidate::manifest_entry).collect();
    serde_json::to_vec_pretty(&serde_json::json!({
        "schema": EMAIL_DELIVERY_MANIFEST_SCHEMA,
        "run_id": run_id,
        "attachments": entries,
    }))
    .unwrap_or_default()
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit('.').next() {
        Some("pdf") => "application/pdf",
        Some("json") => "application/json",
        Some("csv") => "text/csv",
        Some("ndjson") => "application/x-ndjson",
        Some("txt" | "log") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

async fn data_json_optional<T: serde::de::DeserializeOwned>(
    state: &AppState,
    profile: &ProfileId,
    path: &str,
) -> Result<Option<T>, String> {
    let upstream = state
        .upstream
        .as_ref()
        .ok_or_else(|| "the data service is not configured".to_owned())?;
    let request = Request::builder()
        .method(Method::GET)
        .uri(path)
        .header(PROFILE_HEADER, profile.as_str())
        .body(Body::empty())
        .map_err(|error| error.to_string())?;
    let response = upstream
        .forward_with_deadline(Service::Data, request, std::time::Duration::from_secs(30))
        .await
        .map_err(|error| error.public_message())?;
    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(format!("the data service answered {}", response.status()));
    }
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| error.to_string())
}

async fn evidence_bytes(
    state: &AppState,
    profile: &ProfileId,
    path: &str,
) -> Result<Vec<u8>, String> {
    let upstream = state
        .evidence_upstream
        .as_ref()
        .ok_or_else(|| "the evidence service is not configured".to_owned())?;
    let request = Request::builder()
        .method(Method::GET)
        .uri(path)
        .header(PROFILE_HEADER, profile.as_str())
        .body(Body::empty())
        .map_err(|error| error.to_string())?;
    let response = upstream
        .forward_with_deadline(
            Service::Evidence,
            request,
            std::time::Duration::from_secs(30),
        )
        .await
        .map_err(|error| error.public_message())?;
    if !response.status().is_success() {
        let status = response.status();
        let code = match status.as_u16() {
            404 => ErrorCode::RunNotFound.as_str(),
            _ => ErrorCode::ServiceUnavailable.as_str(),
        };
        return Err(format!("{code}: the evidence service answered {status}"));
    }
    axum::body::to_bytes(response.into_body(), MESSAGE_CAP)
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_candidate_audit_keeps_omitted_reasons_explicit() {
        let candidate = Candidate {
            name: "results.json".to_owned(),
            kind: ReportEmailAttachmentKind::RunArtifact,
            content_type: "application/json".to_owned(),
            declared_bytes: 10,
            sha256: Digest::sha256(b"results"),
            bytes: Vec::new(),
            included: false,
            reason: Some(REASON_UNAVAILABLE),
            mandatory: false,
        };
        let audit = candidate.audit();
        assert!(!audit.included);
        assert_eq!(audit.reason.as_deref(), Some("unavailable"));
        assert_eq!(audit.kind, ReportEmailAttachmentKind::RunArtifact);
    }

    #[test]
    fn the_manifest_is_deterministic_and_lists_every_candidate() {
        let candidates = vec![
            Candidate {
                name: "run-report.pdf".to_owned(),
                kind: ReportEmailAttachmentKind::RunReportPdf,
                content_type: "application/pdf".to_owned(),
                declared_bytes: 5,
                sha256: Digest::sha256(b"%PDF-"),
                bytes: b"%PDF-".to_vec(),
                included: true,
                reason: None,
                mandatory: true,
            },
            Candidate {
                name: "config/run.json".to_owned(),
                kind: ReportEmailAttachmentKind::ConfigFile,
                content_type: "application/json".to_owned(),
                declared_bytes: 2,
                sha256: Digest::sha256(b"{}"),
                bytes: b"{}".to_vec(),
                included: false,
                reason: Some(REASON_MESSAGE_CAP),
                mandatory: false,
            },
        ];
        let first = manifest_bytes("run-1", &candidates);
        let second = manifest_bytes("run-1", &candidates);
        assert_eq!(first, second);
        let value: serde_json::Value = serde_json::from_slice(&first).expect("manifest JSON");
        assert_eq!(value["schema"], EMAIL_DELIVERY_MANIFEST_SCHEMA);
        assert_eq!(value["attachments"].as_array().map(Vec::len), Some(2));
        assert_eq!(value["attachments"][1]["included"], false);
        assert_eq!(value["attachments"][1]["reason"], "message_cap");
    }

    #[test]
    fn omission_notes_are_composed_without_hiding_failure_context() {
        assert_eq!(compose_note(None, 0), None);
        assert_eq!(
            compose_note(Some("failed note"), 0).as_deref(),
            Some("failed note")
        );
        let note = compose_note(None, 2).expect("note");
        assert!(note.contains("2 attachment candidate(s) were omitted"));
        assert!(note.contains("delivery-manifest.json"));
    }
}
