//! Local server-document exports for the shell.
//!
//! The shell downloads the server-generated PDF bytes and writes them
//! atomically when a local target is named. It never renders a PDF, recomputes
//! a document, or sends a local path to the gateway. The receipt comes from
//! the server's document headers and the bytes' verified hash.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use quantrule_api::{
    Digest, DocumentExport, DocumentKind, RESEARCH_COMPARISON_DOCUMENT_SCHEMA,
    RUN_REPORT_DOCUMENT_SCHEMA, SIMULATION_REVIEW_DOCUMENT_SCHEMA,
};

use crate::client::{Client, Response};
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

const SCHEMA_HEADER: &str = "x-quantrule-document-schema";
const RENDERER_HEADER: &str = "x-quantrule-renderer-version";
const SHA256_HEADER: &str = "x-quantrule-document-sha256";

const RUN_REPORT_FILENAME: &str = "run-report.pdf";
const RESEARCH_COMPARISON_FILENAME: &str = "research-comparison.pdf";
const SIMULATION_REVIEW_FILENAME: &str = "simulation-review.pdf";

/// Export one run's published report PDF.
pub(crate) fn run_export_pdf(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
    out: Option<&Path>,
) -> Result<(), RunError> {
    let path = format!("/runs/{}/report.pdf", crate::client::encode(run_id));
    export_pdf(
        client,
        globals,
        stdout,
        &path,
        DocumentKind::RunReport,
        run_id,
        RUN_REPORT_DOCUMENT_SCHEMA,
        RUN_REPORT_FILENAME,
        out,
    )
}

/// Export one improvement run's published comparison PDF.
pub(crate) fn research_export_pdf(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    improvement_id: &str,
    baseline: Option<&str>,
    out: &Path,
) -> Result<(), RunError> {
    let path = match baseline {
        Some(baseline) => format!(
            "/research/runs/{}/comparison.pdf?baseline={}",
            crate::client::encode(improvement_id),
            crate::client::encode(baseline)
        ),
        None => format!(
            "/research/runs/{}/comparison.pdf",
            crate::client::encode(improvement_id)
        ),
    };
    export_pdf(
        client,
        globals,
        stdout,
        &path,
        DocumentKind::ResearchComparison,
        improvement_id,
        RESEARCH_COMPARISON_DOCUMENT_SCHEMA,
        RESEARCH_COMPARISON_FILENAME,
        Some(out),
    )
}

/// Export one simulation run's research-plane review PDF.
pub(crate) fn simulation_export_pdf(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
    out: &Path,
) -> Result<(), RunError> {
    let path = format!(
        "/simulation/runs/{}/review.pdf",
        crate::client::encode(sim_id)
    );
    export_pdf(
        client,
        globals,
        stdout,
        &path,
        DocumentKind::SimulationReview,
        sim_id,
        SIMULATION_REVIEW_DOCUMENT_SCHEMA,
        SIMULATION_REVIEW_FILENAME,
        Some(out),
    )
}

#[allow(clippy::too_many_arguments)]
fn export_pdf(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    path: &str,
    kind: DocumentKind,
    source_id: &str,
    expected_schema: &str,
    expected_filename: &str,
    out: Option<&Path>,
) -> Result<(), RunError> {
    let response = client.get(path)?;
    let (bytes, mut receipt) = verify_response(
        response,
        path,
        kind,
        source_id,
        expected_schema,
        expected_filename,
    )?;
    if let Some(target) = out {
        atomic_write(target, &bytes)?;
        receipt.saved_to = Some(target.display().to_string());
        let value = serde_json::to_value(&receipt)
            .map_err(|error| RunError::decode("the local JSON view", error))?;
        output::emit(globals.json, value, stdout, |writer| {
            output::document_export(writer, &receipt)
        })
    } else if globals.json {
        let value = serde_json::to_value(&receipt)
            .map_err(|error| RunError::decode("the local JSON view", error))?;
        output::emit(true, value, stdout, |_| Ok(()))
    } else {
        stdout.write_all(&bytes).map_err(RunError::Output)?;
        stdout.flush().map_err(RunError::Output)
    }
}

fn verify_response(
    response: Response,
    path: &str,
    kind: DocumentKind,
    source_id: &str,
    expected_schema: &str,
    expected_filename: &str,
) -> Result<(Vec<u8>, DocumentExport), RunError> {
    if !response.body.starts_with(b"%PDF-") {
        return Err(RunError::decode(
            path,
            "the response body is not a PDF document",
        ));
    }
    let content_type = response
        .header("content-type")
        .ok_or_else(|| RunError::decode(path, "the response has no content type"))?;
    if !content_type
        .split(';')
        .next()
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/pdf"))
    {
        return Err(RunError::decode(
            path,
            "the response content type is not application/pdf",
        ));
    }
    let schema = response
        .header(SCHEMA_HEADER)
        .ok_or_else(|| RunError::decode(path, "the response has no document schema"))?;
    if schema != expected_schema {
        return Err(RunError::decode(
            path,
            "the response document schema does not match the command",
        ));
    }
    let renderer_version = response
        .header(RENDERER_HEADER)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| RunError::decode(path, "the response has no renderer version"))?;
    let header_digest = response
        .header(SHA256_HEADER)
        .ok_or_else(|| RunError::decode(path, "the response has no document sha256"))?;
    let computed = Digest::sha256(&response.body);
    if header_digest != computed.to_string() {
        return Err(RunError::decode(
            path,
            "the document sha256 header does not match the PDF bytes",
        ));
    }
    let disposition = response
        .header("content-disposition")
        .ok_or_else(|| RunError::decode(path, "the response has no content disposition"))?;
    let filename = disposition_filename(disposition)
        .ok_or_else(|| RunError::decode(path, "the content disposition has no filename"))?;
    if filename != expected_filename {
        return Err(RunError::decode(
            path,
            "the content disposition filename does not match the command",
        ));
    }
    let receipt = DocumentExport {
        kind,
        source_id: source_id.to_owned(),
        document_schema: schema.to_owned(),
        renderer_version: renderer_version.to_owned(),
        sha256: computed,
        bytes: u64::try_from(response.body.len()).unwrap_or(u64::MAX),
        filename,
        saved_to: None,
    };
    Ok((response.body, receipt))
}

fn disposition_filename(value: &str) -> Option<String> {
    let value = value.trim();
    let rest = value.strip_prefix("attachment;")?.trim();
    let rest = rest.strip_prefix("filename=\"")?;
    let name = rest.strip_suffix('"')?;
    if name.is_empty() || name.contains('/') || name.contains('\\') {
        return None;
    }
    Some(name.to_owned())
}

/// Write one local export file atomically through a sibling part file.
///
/// The part file is removed on every failure path, so the target is either
/// the previous complete file or the new complete file, never a partial one.
pub(crate) fn atomic_write(target: &Path, bytes: &[u8]) -> Result<(), RunError> {
    let name = target
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            RunError::Usage(format!(
                "the export target {} must name a file",
                target.display()
            ))
        })?;
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|error| RunError::file(parent.display(), error))?;
    let mut temporary: Option<PathBuf> = None;
    for attempt in 0..100u32 {
        let candidate = parent.join(format!(".{name}.part-{}-{attempt}", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                let write_result = file.write_all(bytes).and_then(|()| file.flush());
                drop(file);
                if let Err(error) = write_result {
                    let _ = fs::remove_file(&candidate);
                    return Err(RunError::file(candidate.display(), error));
                }
                temporary = Some(candidate);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(RunError::file(candidate.display(), error)),
        }
    }
    let Some(part) = temporary else {
        return Err(RunError::Usage(format!(
            "cannot allocate a temporary file beside {}",
            target.display()
        )));
    };
    #[cfg(windows)]
    {
        let _ = fs::remove_file(target);
    }
    if let Err(error) = fs::rename(&part, target) {
        let _ = fs::remove_file(&part);
        return Err(RunError::file(target.display(), error));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disposition_filename_is_parsed_and_traversal_is_refused() {
        assert_eq!(
            disposition_filename("attachment; filename=\"run-report.pdf\""),
            Some("run-report.pdf".to_owned())
        );
        assert_eq!(
            disposition_filename("attachment; filename=\"../secret\""),
            None
        );
        assert_eq!(disposition_filename("inline"), None);
    }

    #[test]
    fn response_headers_are_verified_before_any_document_is_written() {
        use crate::client::Response;
        use std::collections::BTreeMap;
        let body = b"%PDF-1.7\nfixture\n".to_vec();
        let digest = Digest::sha256(&body).to_string();
        let headers = BTreeMap::from([
            ("content-type".to_owned(), "application/pdf".to_owned()),
            (
                "content-disposition".to_owned(),
                "attachment; filename=\"run-report.pdf\"".to_owned(),
            ),
            (
                SCHEMA_HEADER.to_owned(),
                RUN_REPORT_DOCUMENT_SCHEMA.to_owned(),
            ),
            (
                RENDERER_HEADER.to_owned(),
                "quantrule.pdf-renderer/v1".to_owned(),
            ),
            (SHA256_HEADER.to_owned(), digest.clone()),
        ]);
        let response = Response {
            status: 200,
            headers: headers.clone(),
            body: body.clone(),
        };
        let (bytes, receipt) = verify_response(
            response,
            "/runs/run/report.pdf",
            DocumentKind::RunReport,
            "run-id",
            RUN_REPORT_DOCUMENT_SCHEMA,
            "run-report.pdf",
        )
        .expect("valid response");
        assert_eq!(bytes, body);
        assert_eq!(receipt.sha256.to_string(), digest);
        assert_eq!(receipt.saved_to, None);

        let mut tampered = BTreeMap::from([
            ("content-type".to_owned(), "application/pdf".to_owned()),
            (
                "content-disposition".to_owned(),
                "attachment; filename=\"run-report.pdf\"".to_owned(),
            ),
            (
                SCHEMA_HEADER.to_owned(),
                RUN_REPORT_DOCUMENT_SCHEMA.to_owned(),
            ),
            (
                RENDERER_HEADER.to_owned(),
                "quantrule.pdf-renderer/v1".to_owned(),
            ),
            (
                SHA256_HEADER.to_owned(),
                Digest::sha256(b"different").to_string(),
            ),
        ]);
        let rejected = verify_response(
            Response {
                status: 200,
                headers: tampered.clone(),
                body: body.clone(),
            },
            "/runs/run/report.pdf",
            DocumentKind::RunReport,
            "run-id",
            RUN_REPORT_DOCUMENT_SCHEMA,
            "run-report.pdf",
        );
        assert!(rejected.is_err(), "a mismatched hash must be refused");

        tampered.insert(SHA256_HEADER.to_owned(), Digest::sha256(&body).to_string());
        tampered.insert(
            SCHEMA_HEADER.to_owned(),
            RESEARCH_COMPARISON_DOCUMENT_SCHEMA.to_owned(),
        );
        let rejected = verify_response(
            Response {
                status: 200,
                headers: tampered,
                body: body.clone(),
            },
            "/runs/run/report.pdf",
            DocumentKind::RunReport,
            "run-id",
            RUN_REPORT_DOCUMENT_SCHEMA,
            "run-report.pdf",
        );
        assert!(rejected.is_err(), "a mismatched schema must be refused");
        assert!(
            verify_response(
                Response {
                    status: 200,
                    headers,
                    body: b"not a PDF".to_vec(),
                },
                "/runs/run/report.pdf",
                DocumentKind::RunReport,
                "run-id",
                RUN_REPORT_DOCUMENT_SCHEMA,
                "run-report.pdf",
            )
            .is_err(),
            "a non-PDF body must be refused"
        );
    }

    #[test]
    fn atomic_write_leaves_no_partial_or_part_file() {
        let directory = std::env::temp_dir().join(format!(
            "qr-doc-export-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |duration| duration.as_nanos())
        ));
        let target = directory.join("report.pdf");
        atomic_write(&target, b"%PDF-one").expect("write");
        atomic_write(&target, b"%PDF-two").expect("overwrite");
        assert_eq!(std::fs::read(&target).expect("read"), b"%PDF-two");
        let entries: Vec<_> = std::fs::read_dir(&directory)
            .expect("dir")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0], "report.pdf");
        let _ = std::fs::remove_dir_all(&directory);
    }
}
