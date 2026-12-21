//! The run command handlers.

use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use quantrule_api::{
    AnnotateRunRequest, Digest, ReportEmailReceipt, RunAnalysis, RunAnnotation, RunAnnotations,
    RunComparison, RunDetail, RunEquity, RunReport, RunState, RunSummary, RunTrades,
    SubmitRunRequest, SubmitRunResponse,
};
use serde_json::json;

use super::path::{safe_segments, with_query};
use crate::client::{Client, encode};
use crate::command::generated;
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

pub(super) fn run_submit(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    data_version: &str,
    config_id: &str,
    model_artifact_id: Option<&str>,
) -> Result<(), RunError> {
    let digest = Digest::parse(data_version)
        .map_err(|error| RunError::Usage(format!("data_version {error}")))?;
    let model_artifact_id = model_artifact_id
        .map(Digest::parse)
        .transpose()
        .map_err(|error| RunError::Usage(format!("model_artifact_id {error}")))?;
    let request = SubmitRunRequest {
        data_version: digest,
        config_id: config_id.to_owned(),
        model_artifact_id,
    };
    let body = serde_json::to_string(&request)
        .map_err(|error| RunError::decode("the run submission", error))?;
    let response = client.post_json("/runs", &body)?;
    let submitted: SubmitRunResponse = decode_json!(SubmitRunResponse, response, "/runs");
    output::emit(globals.json, json_view!(&submitted), stdout, |writer| {
        output::run_submit(
            writer,
            &submitted.run_id.to_string(),
            submitted.status,
            submitted.created,
        )
    })
}

pub(super) fn run_status(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
) -> Result<(), RunError> {
    let path = format!("/runs/{}", encode(run_id));
    let response = client.get(&path)?;
    let detail: RunDetail = decode_json!(RunDetail, response, &path);
    output::emit(globals.json, json_view!(&detail), stdout, |writer| {
        output::run_detail(writer, &detail)
    })
}

pub(super) fn run_report(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
) -> Result<(), RunError> {
    let path = format!("/runs/{}/report", encode(run_id));
    let response = client.get(&path)?;
    let report: RunReport = decode_json!(RunReport, response, &path);
    output::emit(globals.json, json_view!(&report), stdout, |writer| {
        output::run_report(writer, &report)
    })
}

pub(super) fn run_analysis(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
    section: Option<&str>,
    profile: &str,
) -> Result<(), RunError> {
    let path = format!("/runs/{}/analysis", encode(run_id));
    let response = client.get(&path)?;
    let analysis: RunAnalysis = decode_json!(RunAnalysis, response, &path);
    output::emit(globals.json, json_view!(&analysis), stdout, |writer| {
        output::run_analysis(writer, &analysis, globals.color, section, profile)
    })
}

pub(super) fn run_charts(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
    directory: &Path,
    profile: &str,
) -> Result<(), RunError> {
    validate_chart_target(directory)?;
    let path = format!("/runs/{}/charts.zip", encode(run_id));
    let response = client.get(&path)?;
    // Extract beside the target and rename only after the index is written, so
    // a refused archive or a failed write never leaves a partial chart folder.
    let parent = directory.parent().unwrap_or_else(|| Path::new("."));
    let name = directory
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("charts");
    let staging = create_staging_directory(parent, name)?;
    let prepared = (|| -> Result<Vec<super::zip::Extracted>, RunError> {
        let mut files = super::zip::extract(&response.body, &staging)?;
        let index = chart_index(run_id, &files);
        fs::write(staging.join("index.html"), index.as_bytes())
            .map_err(|error| RunError::file(staging.join("index.html").display(), error))?;
        files.push(super::zip::Extracted {
            name: "index.html".to_owned(),
            bytes: index.len() as u64,
        });
        Ok(files)
    })();
    let files = match prepared {
        Ok(files) => files,
        Err(error) => {
            let _ = fs::remove_dir_all(&staging);
            return Err(error);
        }
    };
    if let Err(error) =
        validate_chart_target(directory).and_then(|()| remove_empty_target(directory))
    {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    fs::rename(&staging, directory).map_err(|error| {
        let _ = fs::remove_dir_all(&staging);
        RunError::file(directory.display(), error)
    })?;
    let view = json!({
        "run_id": run_id,
        "directory": directory.display().to_string(),
        "files": files.iter().map(|file| json!({
            "name": file.name,
            "bytes": file.bytes,
        })).collect::<Vec<_>>(),
    });
    output::emit(globals.json, view, stdout, |writer| {
        output::run_charts(
            writer,
            run_id,
            &directory.display().to_string(),
            &files
                .iter()
                .map(|file| (file.name.clone(), file.bytes))
                .collect::<Vec<_>>(),
            globals.color,
            profile,
        )
    })
}

/// Refuse targets that could overwrite unrelated files or escape the working
/// directory. A target may be absent or an empty directory.
fn validate_chart_target(directory: &Path) -> Result<(), RunError> {
    let mut has_name = false;
    for component in directory.components() {
        match component {
            Component::Normal(_) => has_name = true,
            Component::CurDir => {}
            Component::ParentDir => {
                return Err(RunError::Usage(format!(
                    "chart directory {} must not contain '..'",
                    directory.display()
                )));
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(RunError::Usage(format!(
                    "chart directory {} must be a relative path",
                    directory.display()
                )));
            }
        }
    }
    if !has_name {
        return Err(RunError::Usage(format!(
            "chart directory {} must name a folder",
            directory.display()
        )));
    }
    match fs::symlink_metadata(directory) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() {
                return Err(RunError::Usage(format!(
                    "chart directory {} must not be a symbolic link",
                    directory.display()
                )));
            }
            if !metadata.is_dir() {
                return Err(RunError::Usage(format!(
                    "chart directory {} already exists and is not a directory",
                    directory.display()
                )));
            }
            let mut entries = fs::read_dir(directory)
                .map_err(|error| RunError::file(directory.display(), error))?;
            if entries.next().is_some() {
                return Err(RunError::Usage(format!(
                    "chart directory {} already exists and is not empty",
                    directory.display()
                )));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(RunError::file(directory.display(), error)),
    }
    Ok(())
}

/// Create a fresh staging directory without deleting an older one.
fn create_staging_directory(parent: &Path, name: &str) -> Result<PathBuf, RunError> {
    if !parent.as_os_str().is_empty() {
        fs::create_dir_all(parent).map_err(|error| RunError::file(parent.display(), error))?;
    }
    let pid = std::process::id();
    for attempt in 0..100u32 {
        let staging = if attempt == 0 {
            parent.join(format!(".{name}.charts-{pid}"))
        } else {
            parent.join(format!(".{name}.charts-{pid}-{attempt}"))
        };
        match fs::create_dir(&staging) {
            Ok(()) => return Ok(staging),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(RunError::file(staging.display(), error)),
        }
    }
    Err(RunError::Usage(format!(
        "cannot create a staging directory beside {}",
        parent.display()
    )))
}

/// Remove an empty target directory so the staging directory can be renamed
/// into place. A non-empty target is refused by `validate_chart_target`.
fn remove_empty_target(directory: &Path) -> Result<(), RunError> {
    match fs::symlink_metadata(directory) {
        Ok(metadata) if metadata.is_dir() => {
            fs::remove_dir(directory).map_err(|error| RunError::file(directory.display(), error))
        }
        Ok(_) => Err(RunError::Usage(format!(
            "chart directory {} already exists",
            directory.display()
        ))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(RunError::file(directory.display(), error)),
    }
}

pub(super) fn run_email(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
) -> Result<(), RunError> {
    let path = format!("/runs/{}/email", encode(run_id));
    let response = client.post_empty(&path)?;
    let receipt: ReportEmailReceipt = decode_json!(ReportEmailReceipt, response, &path);
    output::emit(globals.json, json_view!(&receipt), stdout, |writer| {
        output::run_email(writer, &receipt)
    })
}

pub(super) fn run_trades(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
    limit: Option<usize>,
) -> Result<(), RunError> {
    let mut query = Vec::new();
    if let Some(limit) = limit {
        query.push(format!("limit={limit}"));
    }
    let path = with_query(&format!("/runs/{}/trades", encode(run_id)), &query);
    let response = client.get(&path)?;
    let trades: RunTrades = decode_json!(RunTrades, response, &path);
    output::emit(globals.json, json_view!(&trades), stdout, |writer| {
        output::run_trades(writer, &trades)
    })
}

pub(super) fn run_equity(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
) -> Result<(), RunError> {
    let path = format!("/runs/{}/equity", encode(run_id));
    let response = client.get(&path)?;
    let equity: RunEquity = decode_json!(RunEquity, response, &path);
    output::emit(globals.json, json_view!(&equity), stdout, |writer| {
        output::run_equity(writer, &equity)
    })
}

pub(super) fn run_compare(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    candidate_run_id: &str,
    baseline_run_id: &str,
) -> Result<(), RunError> {
    let path = format!(
        "/runs/{}/compare?baseline={}",
        encode(candidate_run_id),
        encode(baseline_run_id)
    );
    let response = client.get(&path)?;
    let comparison: RunComparison = decode_json!(RunComparison, response, &path);
    output::emit(globals.json, json_view!(&comparison), stdout, |writer| {
        output::run_compare(writer, &comparison)
    })
}

/// Append a run note and tags.
pub(super) fn run_annotate(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
    note: Option<&str>,
    tags: &[String],
) -> Result<(), RunError> {
    let request = AnnotateRunRequest {
        note: note.unwrap_or_default().to_owned(),
        tags: tags.to_vec(),
    };
    let body = serde_json::to_string(&request)
        .map_err(|error| RunError::decode("the annotation request", error))?;
    let path = format!("/runs/{}/annotations", encode(run_id));
    let response = client.post_json(&path, &body)?;
    let annotation: RunAnnotation = decode_json!(RunAnnotation, response, &path);
    output::emit(globals.json, json!(&annotation), stdout, |writer| {
        output::run_annotation(writer, &annotation)
    })
}

/// Read a run annotation history.
pub(super) fn run_annotations(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
) -> Result<(), RunError> {
    let path = format!("/runs/{}/annotations", encode(run_id));
    let response = client.get(&path)?;
    let annotations: RunAnnotations = decode_json!(RunAnnotations, response, &path);
    output::emit(globals.json, json!(&annotations), stdout, |writer| {
        output::run_annotations(writer, &annotations)
    })
}

pub(super) fn run_list(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    status: Option<RunState>,
    limit: Option<usize>,
) -> Result<(), RunError> {
    let mut query = Vec::new();
    if let Some(status) = status {
        query.push(format!("status={}", status.as_str()));
    }
    if let Some(limit) = limit {
        query.push(format!("limit={limit}"));
    }
    let path = with_query("/runs", &query);
    let response = client.get(&path)?;
    let rows: Vec<RunSummary> = decode_json!(Vec<RunSummary>, response, &path);
    output::emit(globals.json, json_view!(&rows), stdout, |writer| {
        output::run_list(writer, &rows)
    })
}

pub(super) fn run_fetch(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
    directory: &Path,
) -> Result<(), RunError> {
    let detail_path = format!("/runs/{}", encode(run_id));
    let response = client.get(&detail_path)?;
    let detail: RunDetail = decode_json!(RunDetail, response, &detail_path);

    fs::create_dir_all(directory).map_err(|error| RunError::file(directory.display(), error))?;
    let mut written = Vec::with_capacity(detail.artifacts.len());
    for artifact in &detail.artifacts {
        let segments = safe_segments(&artifact.name)?;
        let encoded: Vec<String> = segments.iter().map(|segment| encode(segment)).collect();
        let path = format!("/runs/{}/artifacts/{}", encode(run_id), encoded.join("/"));
        let target = segments
            .iter()
            .fold(directory.to_path_buf(), |path, segment| path.join(segment));
        client.download(
            &path,
            &target,
            artifact.bytes,
            &artifact.sha256,
            &artifact.name,
        )?;
        written.push((
            artifact.name.clone(),
            artifact.bytes,
            artifact.sha256.to_string(),
            target.display().to_string(),
        ));
    }

    let view = json!({
        "run_id": detail.run_id.to_string(),
        "directory": directory.display().to_string(),
        "artifacts": written
            .iter()
            .map(|(name, bytes, digest, path)| json!({
                "name": name,
                "bytes": bytes,
                "sha256": digest,
                "path": path,
            }))
            .collect::<Vec<_>>(),
    });
    output::emit(globals.json, view, stdout, |writer| {
        output::fetched(
            writer,
            &detail.run_id.to_string(),
            &directory.display().to_string(),
            &written,
        )
    })
}

/// One deterministic gallery for the extracted chart folder.
fn chart_index(run_id: &str, files: &[super::zip::Extracted]) -> String {
    let mut html = String::from(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>QuantRule charts</title>         <style>body{background:#0f0f0f;color:#f2f2f0;font:14px/1.5 ui-monospace,monospace;margin:2rem}         h1{font-size:1.1rem;text-transform:uppercase;letter-spacing:.08em;border-bottom:2px solid #f2f2f0;padding-bottom:.5rem}         a{color:#6ea8ff;text-decoration:none}a:hover{text-decoration:underline}         li{margin:.35rem 0}small{color:#a3a3a0}</style>         <h1>QuantRule chart export</h1><p><small>run <span>",
    );
    html.push_str(&escape_html(run_id));
    html.push_str("</span></small></p><ul>");
    for file in files {
        if file.name.ends_with(".svg") {
            let id = file.name.trim_end_matches(".svg");
            let chart = generated::CHARTS.iter().find(|chart| chart.id == id);
            html.push_str("<li><a href=\"");
            html.push_str(&escape_html(&file.name));
            html.push_str("\">");
            html.push_str(&escape_html(chart.map_or(id, |chart| chart.title)));
            html.push_str("</a>");
            if let Some(chart) = chart {
                html.push_str("<br><small>");
                html.push_str(&escape_html(chart.definition));
                html.push_str("</small>");
            }
            html.push_str("</li>");
        }
    }
    html.push_str("</ul><p><small>Presentation only. Source values remain in the run artifacts and analysis.</small></p></html>\n");
    html
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub(super) fn run_cancel(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
) -> Result<(), RunError> {
    let path = format!("/runs/{}/cancel", encode(run_id));
    let response = client.post_empty(&path)?;
    let detail: RunDetail = decode_json!(RunDetail, response, &path);
    output::emit(globals.json, json_view!(&detail), stdout, |writer| {
        output::run_detail(writer, &detail)
    })
}
