//! Expert assessment dossier builder and renderer.
//!
//! The builder reads a frozen manifest, resolves included files from the
//! recorded snapshot commit, and produces one self-contained Markdown dossier
//! and its PDF. The renderer converts a diagnosis Markdown to PDF with the same
//! deterministic HTML pipeline. It never changes model, strategy, data, or
//! runtime behaviour.

pub(crate) mod manifest;
mod markdown;
mod pdf;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use markdown::ResolvedPart;

/// Run `qr-governance assessment`.
///
/// # Errors
///
/// Returns a message for invalid arguments, a missing snapshot file, an
/// excluded path, or a write/conversion failure.
pub fn run(args: &[String]) -> Result<(), String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err("usage: qr-governance assessment <build|render> ...".to_owned());
    };
    match command {
        "build" => build(&args[1..]),
        "render" => render(&args[1..]),
        other => Err(format!("unknown assessment command {other}")),
    }
}

fn build(args: &[String]) -> Result<(), String> {
    let mut manifest_path = None;
    let mut root = PathBuf::from(".");
    let mut md_only = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--manifest" => {
                index += 1;
                manifest_path = args.get(index).cloned();
            }
            "--root" => {
                index += 1;
                root = args
                    .get(index)
                    .map(PathBuf::from)
                    .ok_or_else(|| "--root needs a value".to_owned())?;
            }
            "--md-only" | "--no-pdf" => md_only = true,
            other => return Err(format!("unknown argument {other}")),
        }
        index += 1;
    }
    let manifest_path = manifest_path.ok_or_else(|| "--manifest is required".to_owned())?;
    let manifest_path = resolve(&root, &manifest_path);
    let manifest = manifest::load(&manifest_path)?;
    let manifest_value: Value = serde_json::from_str(
        &fs::read_to_string(&manifest_path)
            .map_err(|error| format!("cannot read {}: {error}", manifest_path.display()))?,
    )
    .map_err(|error| format!("cannot parse {}: {error}", manifest_path.display()))?;
    verify_commit(&root, &manifest.snapshot_commit)?;
    let briefing_text = fs::read_to_string(resolve(&root, &manifest.briefing))
        .map_err(|error| format!("cannot read briefing {}: {error}", manifest.briefing))?;
    let briefing_sha256 = markdown::sha256_hex(briefing_text.as_bytes());
    let excluded_paths: Vec<String> = manifest
        .excluded
        .iter()
        .map(|excluded| excluded.path.trim_matches('/').to_owned())
        .collect();
    let mut resolved_parts = Vec::new();
    let mut hashes: BTreeMap<String, String> = BTreeMap::new();
    for part in &manifest.parts {
        let mut files = Vec::new();
        for path in &part.files {
            if excluded_paths
                .iter()
                .any(|excluded| path == excluded || path.starts_with(&format!("{excluded}/")))
            {
                return Err(format!("assessment file {path} is listed as excluded"));
            }
            manifest::reject_sensitive(path)?;
            let bytes = git_show(&root, &manifest.snapshot_commit, path)?;
            if bytes.contains(&0) {
                return Err(format!("assessment file {path} is binary and unsupported"));
            }
            let text = String::from_utf8(bytes.clone())
                .map_err(|_| format!("assessment file {path} is not valid UTF-8"))?;
            let sha256 = markdown::sha256_hex(&bytes);
            hashes.insert(path.clone(), sha256.clone());
            files.push(markdown::Included {
                path: path.clone(),
                bytes: bytes.len(),
                sha256,
                text,
            });
        }
        resolved_parts.push(ResolvedPart { part, files });
    }
    let markdown_text =
        markdown::compose(&manifest, &briefing_text, &briefing_sha256, &resolved_parts);
    let md_path = resolve(&root, &manifest.md_output);
    write_file(&md_path, markdown_text.as_bytes())?;
    let md_sha256 = markdown::sha256_hex(markdown_text.as_bytes());
    let mut build_record = serde_json::json!({
        "briefing_sha256": briefing_sha256,
        "included_files": hashes.len(),
        "included_sha256": hashes,
        "md_sha256": md_sha256,
        "md_bytes": markdown_text.len(),
    });
    if !md_only {
        let pdf_path = resolve(&root, &manifest.pdf_output);
        pdf::markdown_to_pdf(&markdown_text, &manifest.title, &pdf_path)?;
        let pdf_bytes = fs::metadata(&pdf_path)
            .map_err(|error| format!("cannot stat {}: {error}", pdf_path.display()))?
            .len();
        let pdf_sha256 = markdown::sha256_hex(
            &fs::read(&pdf_path)
                .map_err(|error| format!("cannot read {}: {error}", pdf_path.display()))?,
        );
        build_record["pdf_sha256"] = Value::String(pdf_sha256);
        build_record["pdf_bytes"] = Value::from(pdf_bytes);
        if let Some(pages) = pdf::pdf_page_count(&pdf_path) {
            build_record["pages"] = Value::from(pages);
        }
    }
    let mut document = manifest_value;
    if let Some(object) = document.as_object_mut() {
        object.insert("build".to_owned(), build_record);
    }
    let text = serde_json::to_string_pretty(&document)
        .map_err(|error| format!("cannot encode manifest: {error}"))?;
    write_file(&manifest_path, format!("{text}\n").as_bytes())?;
    println!("ok assessment {} -> {}", manifest.id, md_path.display());
    Ok(())
}

fn render(args: &[String]) -> Result<(), String> {
    let mut md = None;
    let mut pdf_out = None;
    let mut root = PathBuf::from(".");
    let mut allow_outside = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--md" => {
                index += 1;
                md = args.get(index).cloned();
            }
            "--pdf" => {
                index += 1;
                pdf_out = args.get(index).cloned();
            }
            "--root" => {
                index += 1;
                root = args
                    .get(index)
                    .map(PathBuf::from)
                    .ok_or_else(|| "--root needs a value".to_owned())?;
            }
            "--allow-outside" => allow_outside = true,
            other => return Err(format!("unknown argument {other}")),
        }
        index += 1;
    }
    let md = resolve(&root, &md.ok_or_else(|| "--md is required".to_owned())?);
    let pdf_out = resolve(
        &root,
        &pdf_out.ok_or_else(|| "--pdf is required".to_owned())?,
    );
    if !allow_outside && !is_diagnosis_output(&root, &pdf_out) {
        return Err(format!(
            "diagnosis PDF {} must be under docs/assessments/<YYYY-MM-DD>/diagnosis (use --allow-outside to override)",
            pdf_out.display()
        ));
    }
    let text = fs::read_to_string(&md)
        .map_err(|error| format!("cannot read {}: {error}", md.display()))?;
    let title = text
        .lines()
        .find_map(|line| line.strip_prefix("# ").map(str::trim))
        .unwrap_or("Expert Assessment Diagnosis");
    pdf::markdown_to_pdf(&text, title, &pdf_out)?;
    println!("ok diagnosis -> {}", pdf_out.display());
    Ok(())
}

fn is_diagnosis_output(root: &Path, path: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(root.join("docs/assessments")) else {
        return false;
    };
    let components: Vec<_> = relative.components().collect();
    components.len() == 3
        && components[0]
            .as_os_str()
            .to_str()
            .is_some_and(manifest::is_date)
        && components[1].as_os_str().to_str() == Some("diagnosis")
        && components[2]
            .as_os_str()
            .to_str()
            .is_some_and(|name| name.ends_with(".pdf"))
}

fn resolve(root: &Path, path: &str) -> PathBuf {
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    }
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn verify_commit(root: &Path, commit: &str) -> Result<(), String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "--verify", &format!("{commit}^{{commit}}")])
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "snapshot commit {commit} is not in this repository"
        ));
    }
    Ok(())
}

fn git_show(root: &Path, commit: &str, path: &str) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["show", &format!("{commit}:{path}")])
        .output()
        .map_err(|error| format!("cannot run git show for {path}: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "snapshot file {path} is missing at {commit}: {}",
            stderr.trim()
        ));
    }
    Ok(output.stdout)
}
