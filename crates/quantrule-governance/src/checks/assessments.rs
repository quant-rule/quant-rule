//! Check expert assessment dossiers and diagnoses.
//!
//! The check validates the dated record layout, manifest structure,
//! Markdown/PDF pairing, full-file labels, and the evidence part. It is
//! read-only and does not re-hash historical snapshot files against the
//! current tree.

use std::fs;
use std::path::{Path, PathBuf};

use crate::assessment::manifest;
use crate::report::Diagnostic;

/// Check the assessment record tree.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let assessments = root.join("docs/assessments");
    let mut diagnostics = Vec::new();
    let index = assessments.join("README.md");
    if !index.is_file() {
        diagnostics.push(Diagnostic::path(
            "assessments",
            &index,
            root,
            "assessment record is missing: docs/assessments/README.md",
        ));
    }

    let mut date_dirs: Vec<(String, PathBuf)> = Vec::new();
    if let Ok(entries) = fs::read_dir(&assessments) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !manifest::is_date(name) {
                diagnostics.push(Diagnostic::path(
                    "assessments",
                    &path,
                    root,
                    format!("assessment directory {name} must be a UTC YYYY-MM-DD date folder"),
                ));
                continue;
            }
            date_dirs.push((name.to_owned(), path));
        }
    }
    date_dirs.sort_by(|left, right| left.0.cmp(&right.0));

    for (date, date_dir) in date_dirs {
        let dossier_dir = date_dir.join("dossier");
        if !dossier_dir.is_dir() {
            diagnostics.push(Diagnostic::path(
                "assessments",
                &dossier_dir,
                root,
                format!("docs/assessments/{date}/dossier is missing"),
            ));
            continue;
        }
        let diagnosis_dir = date_dir.join("diagnosis");
        if !diagnosis_dir.is_dir() {
            diagnostics.push(Diagnostic::path(
                "assessments",
                &diagnosis_dir,
                root,
                format!("docs/assessments/{date}/diagnosis is missing"),
            ));
        }

        let mut manifests = Vec::new();
        if let Ok(entries) = fs::read_dir(&dossier_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with(".manifest.json"))
                {
                    manifests.push(path);
                }
            }
        }
        manifests.sort();
        for path in manifests {
            let manifest = match manifest::load(&path) {
                Ok(manifest) => manifest,
                Err(error) => {
                    diagnostics.push(Diagnostic::path("assessments", &path, root, error));
                    continue;
                }
            };
            let expected_manifest = format!("{}.manifest.json", manifest.id);
            if path.file_name().and_then(|name| name.to_str()) != Some(expected_manifest.as_str()) {
                diagnostics.push(Diagnostic::path(
                    "assessments",
                    &path,
                    root,
                    format!(
                        "{} manifest file must be named {}",
                        manifest.id, expected_manifest
                    ),
                ));
            }
            if manifest.date != date {
                diagnostics.push(Diagnostic::path(
                    "assessments",
                    &path,
                    root,
                    format!(
                        "{} must be under docs/assessments/{}/dossier, not docs/assessments/{date}/dossier",
                        manifest.id, manifest.date
                    ),
                ));
            }
            let expected_briefing = format!(
                "docs/assessments/{}/dossier/{}.briefing.md",
                manifest.date, manifest.id
            );
            if manifest.briefing != expected_briefing {
                diagnostics.push(Diagnostic::path(
                    "assessments",
                    &path,
                    root,
                    format!(
                        "{} briefing must be recorded at {}",
                        manifest.id, expected_briefing
                    ),
                ));
            }
            let expected_md = format!(
                "docs/assessments/{}/dossier/{}.md",
                manifest.date, manifest.id
            );
            let expected_pdf = format!(
                "docs/assessments/{}/dossier/{}.pdf",
                manifest.date, manifest.id
            );
            if manifest.md_output != expected_md || manifest.pdf_output != expected_pdf {
                diagnostics.push(Diagnostic::path(
                    "assessments",
                    &path,
                    root,
                    format!(
                        "{} outputs must be {} and {}",
                        manifest.id, expected_md, expected_pdf
                    ),
                ));
            }
            let dossier_md = root.join(&manifest.md_output);
            let dossier_pdf = root.join(&manifest.pdf_output);
            let briefing = root.join(&manifest.briefing);
            for (label, file) in [
                ("dossier Markdown", &dossier_md),
                ("dossier PDF", &dossier_pdf),
                ("briefing", &briefing),
            ] {
                match fs::metadata(file) {
                    Ok(metadata) if metadata.len() > 0 => {}
                    _ => diagnostics.push(Diagnostic::path(
                        "assessments",
                        file,
                        root,
                        format!("{} is missing or empty for {}", label, manifest.id),
                    )),
                }
            }
            if !manifest
                .parts
                .iter()
                .any(|part| part.title.to_ascii_lowercase().contains("evidence"))
            {
                diagnostics.push(Diagnostic::path(
                    "assessments",
                    &path,
                    root,
                    format!("{} has no evidence part in its manifest", manifest.id),
                ));
            }
            if let Ok(text) = fs::read_to_string(&dossier_md) {
                if !text.contains("# Part 0") || !text.to_ascii_lowercase().contains("evidence") {
                    diagnostics.push(Diagnostic::path(
                        "assessments",
                        &dossier_md,
                        root,
                        format!(
                            "{} dossier is missing the briefing or evidence content",
                            manifest.id
                        ),
                    ));
                }
                for part in &manifest.parts {
                    for file in &part.files {
                        let marker = format!("## FILE: {file}\n\n_SHA-256: `");
                        if !text.contains(&marker) {
                            diagnostics.push(Diagnostic::path(
                                "assessments",
                                &dossier_md,
                                root,
                                format!("{} dossier does not include {file}", manifest.id),
                            ));
                        }
                    }
                }
            }
            let diagnosis_md = root.join(format!(
                "docs/assessments/{}/diagnosis/{}.md",
                manifest.date, manifest.id
            ));
            let diagnosis_pdf = root.join(format!(
                "docs/assessments/{}/diagnosis/{}.pdf",
                manifest.date, manifest.id
            ));
            let requires_diagnosis = matches!(manifest.status.as_str(), "answered" | "closed");
            for file in [&diagnosis_md, &diagnosis_pdf] {
                let exists = file.is_file();
                if requires_diagnosis && !exists {
                    diagnostics.push(Diagnostic::path(
                        "assessments",
                        file,
                        root,
                        format!(
                            "{} is {} and requires both diagnosis Markdown and PDF",
                            manifest.id, manifest.status
                        ),
                    ));
                } else if exists && fs::metadata(file).is_ok_and(|metadata| metadata.len() == 0) {
                    diagnostics.push(Diagnostic::path(
                        "assessments",
                        file,
                        root,
                        format!("{} diagnosis file is empty", manifest.id),
                    ));
                }
            }
            if diagnosis_md.is_file() != diagnosis_pdf.is_file() {
                diagnostics.push(Diagnostic::path(
                    "assessments",
                    &diagnosis_md,
                    root,
                    format!(
                        "{} diagnosis must exist in both Markdown and PDF",
                        manifest.id
                    ),
                ));
            }
        }
        if diagnosis_dir.is_dir()
            && let Ok(entries) = fs::read_dir(&diagnosis_dir)
        {
            for entry in entries.flatten() {
                let path = entry.path();
                let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                if name == "README.md" {
                    continue;
                }
                if let Some(stem) = name.strip_suffix(".md") {
                    let pdf = diagnosis_dir.join(format!("{stem}.pdf"));
                    if !pdf.is_file() {
                        diagnostics.push(Diagnostic::path(
                            "assessments",
                            &pdf,
                            root,
                            format!("diagnosis {stem} has no PDF"),
                        ));
                    }
                } else if let Some(stem) = name.strip_suffix(".pdf") {
                    let md = diagnosis_dir.join(format!("{stem}.md"));
                    if !md.is_file() {
                        diagnostics.push(Diagnostic::path(
                            "assessments",
                            &md,
                            root,
                            format!("diagnosis {stem} has no Markdown"),
                        ));
                    }
                }
            }
        }
    }
    diagnostics
}
