//! HTML document shell and local LibreOffice PDF conversion.
//!
//! The PDF is always generated from the assessment Markdown. LibreOffice is a
//! local document converter, not a product, CI, or gate dependency.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::markdown;

const CSS: &str = r#"
@page { size: A4; margin: 18mm 15mm 18mm 15mm; }
body { font-family: "DejaVu Sans", Helvetica, Arial, sans-serif; font-size: 9.6pt; line-height: 1.38; color: #111; }
h1 { font-size: 18pt; color: #12304d; border-bottom: 2.2pt solid #12304d; padding-bottom: 4pt; margin-top: 0; page-break-before: always; }
h2 { font-size: 13.5pt; color: #12304d; margin-top: 16pt; page-break-after: avoid; }
h3 { font-size: 11.5pt; color: #1f4a6b; margin-top: 12pt; page-break-after: avoid; }
h4, h5, h6 { font-size: 10.5pt; color: #1f4a6b; margin-top: 10pt; page-break-after: avoid; }
p { margin: 5pt 0; text-align: justify; }
ul, ol { margin: 4pt 0 6pt 16pt; }
li { margin: 2pt 0; }
code { font-family: "DejaVu Sans Mono", monospace; font-size: 8.2pt; background: #eef2f5; padding: 0 1.5pt; }
pre { font-family: "DejaVu Sans Mono", monospace; font-size: 7.2pt; line-height: 1.25; white-space: pre-wrap; word-wrap: break-word; background: #f6f8fa; border-left: 3pt solid #9fb6c9; padding: 5pt 6pt; margin: 5pt 0; }
pre.code { font-size: 6.5pt; line-height: 1.18; }
table { border-collapse: collapse; width: 100%; margin: 6pt 0 8pt 0; table-layout: fixed; }
th, td { border: 0.6pt solid #9aa9b5; padding: 2.5pt 3pt; font-size: 8.2pt; vertical-align: top; word-wrap: break-word; overflow-wrap: break-word; }
th { background: #e4edf4; text-align: left; }
tr { page-break-inside: avoid; }
blockquote { margin: 6pt 12pt; padding-left: 8pt; border-left: 2pt solid #9fb6c9; color: #334; }
hr { border: none; border-top: 1pt solid #9fb6c9; margin: 12pt 0; }
a { color: #12304d; text-decoration: none; }
"#;

pub(crate) fn html_document(title: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>{}</title><style>{}</style></head><body>{}</body></html>",
        escape(title),
        CSS,
        body
    )
}

pub(crate) fn markdown_to_pdf(markdown: &str, title: &str, pdf_path: &Path) -> Result<(), String> {
    let html = html_document(title, &markdown::to_html(markdown));
    convert_html_to_pdf(&html, pdf_path)
}

pub(crate) fn convert_html_to_pdf(html: &str, pdf_path: &Path) -> Result<(), String> {
    let parent = pdf_path
        .parent()
        .ok_or_else(|| format!("PDF path {} has no parent directory", pdf_path.display()))?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    let stem = pdf_path
        .file_stem()
        .and_then(|value| value.to_str())
        .ok_or_else(|| format!("PDF path {} has no usable stem", pdf_path.display()))?;
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let temp_dir = std::env::temp_dir().join(format!(
        "qr-assessment-pdf-{}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
        stem
    ));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir)
        .map_err(|error| format!("cannot create {}: {error}", temp_dir.display()))?;
    let html_path = temp_dir.join(format!("{stem}.html"));
    fs::write(&html_path, html)
        .map_err(|error| format!("cannot write {}: {error}", html_path.display()))?;
    let output = Command::new("libreoffice")
        .env("SOURCE_DATE_EPOCH", "0")
        .args(["--headless", "--convert-to", "pdf", "--outdir"])
        .arg(&temp_dir)
        .arg(&html_path)
        .output()
        .map_err(|error| {
            format!("cannot start libreoffice (local PDF converter is required): {error}")
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let _ = fs::remove_dir_all(&temp_dir);
        return Err(format!(
            "libreoffice PDF conversion failed: {}",
            stderr.trim()
        ));
    }
    let generated = temp_dir.join(format!("{stem}.pdf"));
    if !generated.is_file() {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err(format!(
            "libreoffice did not produce {}",
            generated.display()
        ));
    }
    fs::copy(&generated, pdf_path)
        .map_err(|error| format!("cannot write {}: {error}", pdf_path.display()))?;
    let _ = fs::remove_dir_all(&temp_dir);
    Ok(())
}

pub(crate) fn pdf_page_count(pdf_path: &Path) -> Option<u64> {
    let output = Command::new("pdfinfo").arg(pdf_path).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Pages:") {
            return rest.trim().parse().ok();
        }
    }
    None
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
