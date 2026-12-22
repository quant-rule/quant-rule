//! Deterministic textual snapshot of the paginated layout plan.
//!
//! Golden page plans make pagination, block bounds, and draw geometry
//! reviewable for documents built outside this crate without rasterizing PDFs.

use crate::layout::{self, DrawOp};
use crate::{Document, DocumentError};

fn push(out: &mut String, arguments: std::fmt::Arguments<'_>) {
    out.push_str(&arguments.to_string());
    out.push('\n');
}

fn push_op(out: &mut String, index: usize, op: &DrawOp) {
    match op {
        DrawOp::Text {
            x,
            y,
            text,
            size,
            bold,
            gray,
        } => push(
            out,
            format_args!(
                "  op {index} text x={x:.2} y={y:.2} size={size:.2} bold={bold} gray={gray} {text:?}"
            ),
        ),
        DrawOp::Rect {
            x,
            y,
            w,
            h,
            fill,
            stroke,
        } => push(
            out,
            format_args!(
                "  op {index} rect x={x:.2} y={y:.2} w={w:.2} h={h:.2} fill={fill:?} stroke={stroke:?}"
            ),
        ),
        DrawOp::Line {
            points,
            gray,
            width,
            dash,
        } => {
            let points_text = points
                .iter()
                .map(|(x, y)| format!("({x:.2},{y:.2})"))
                .collect::<Vec<_>>()
                .join(" ");
            push(
                out,
                format_args!(
                    "  op {index} line gray={gray} width={width:.2} dash={dash:?} points=[{points_text}]"
                ),
            );
        }
    }
}

/// Return a deterministic textual snapshot of the paginated layout plan.
///
/// The snapshot lists every page, block span, and draw operation with rounded
/// geometry. Golden tests compare this text for built-in reference documents;
/// [`crate::render`] serializes the same layout plan.
///
/// # Errors
///
/// Returns [`DocumentError`] when the embedded fonts cannot be loaded or the
/// document cannot be paginated.
///
/// ```
/// use quantrule_document::{plan_snapshot, Block, Document};
///
/// let document = Document {
///     schema: "quantrule.test/v1".to_owned(),
///     title: "Example".to_owned(),
///     subtitle: None,
///     fields: Vec::new(),
///     blocks: vec![Block::Paragraph("Published value.".to_owned())],
///     footer: "footer".to_owned(),
/// };
/// let snapshot = plan_snapshot(&document).expect("layout");
/// assert!(snapshot.contains("page 1"));
/// ```
pub fn plan_snapshot(document: &Document) -> Result<String, DocumentError> {
    let pages = layout::layout(document)?;
    let mut out = String::new();
    push(&mut out, format_args!("schema: {}", document.schema));
    push(&mut out, format_args!("title: {}", document.title));
    push(&mut out, format_args!("pages: {}", pages.len()));
    for (page_index, page) in pages.iter().enumerate() {
        push(&mut out, format_args!("page {}", page_index + 1));
        for span in &page.spans {
            push(
                &mut out,
                format_args!(
                    "  span {} top={:.2} bottom={:.2} ops={}..{}",
                    span.kind, span.top, span.bottom, span.op_start, span.op_end
                ),
            );
        }
        for (op_index, op) in page.ops.iter().enumerate() {
            push_op(&mut out, op_index, op);
        }
    }
    Ok(out)
}
