//! Deterministic document model and in-memory PDF rendering.
//!
//! The crate is domain-neutral: callers supply already-published values as a
//! [`Document`], and [`render`] returns deterministic PDF bytes. It performs no
//! I/O, clock access, randomness, runtime font discovery, or trading
//! computation.

#![forbid(unsafe_code)]

mod chart_legend;
pub mod charts;
pub mod document;
pub mod format;
mod layout;
mod pdf;
mod plan;
#[cfg(test)]
mod tests;
mod text;

pub use document::{
    Block, Chart, ChartBlock, ChartMark, ChartPanel, ChartSeries, ChartTone, Document, Field,
    NoticeTone, Table, Unit,
};
pub use plan::plan_snapshot;

/// Version token embedded in PDF metadata and export receipts.
pub const PDF_RENDERER_VERSION: &str = "quantrule.pdf-renderer/v1";

/// Rendering failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentError(pub String);

impl std::fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for DocumentError {}

/// Render one document as deterministic PDF bytes.
///
/// # Errors
///
/// Returns [`DocumentError`] when the embedded fonts cannot be loaded, when a
/// page cannot be constructed, or when the PDF serializer rejects the
/// document.
pub fn render(document: &Document) -> Result<Vec<u8>, DocumentError> {
    let pages = layout::layout(document)?;
    pdf::render_pdf(document, &pages)
}
