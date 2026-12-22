//! Deterministic krilla-backed PDF serialization.
//!
//! Everything is rendered in memory with embedded fonts. Metadata carries no
//! date, the document id is derived from the document identity, and krilla
//! assigns references in traversal order, so the same document always
//! serializes to the same bytes.

use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, Stroke, StrokeDash};
use krilla::text::{Font, TextDirection};
use krilla::{Data, Document as PdfDocument, SerializeSettings};

use crate::DocumentError;
use crate::document::Document;
use crate::layout::{DrawOp, PAGE_HEIGHT, PAGE_WIDTH, Page};
use crate::text::{BOLD_BYTES, REGULAR_BYTES};

fn error(message: impl Into<String>) -> DocumentError {
    DocumentError(message.into())
}

fn paint(gray: u8) -> krilla::paint::Paint {
    rgb::Color::new(gray, gray, gray).into()
}

fn fill(gray: u8) -> Fill {
    Fill {
        paint: paint(gray),
        opacity: NormalizedF32::ONE,
        rule: FillRule::NonZero,
    }
}

fn stroke(gray: u8, width: f32, dash: Option<Vec<f32>>) -> Stroke {
    Stroke {
        paint: paint(gray),
        width,
        miter_limit: 4.0,
        opacity: NormalizedF32::ONE,
        dash: dash.map(|array| StrokeDash { array, offset: 0.0 }),
        ..Stroke::default()
    }
}

pub(crate) fn render_pdf(document: &Document, pages: &[Page]) -> Result<Vec<u8>, DocumentError> {
    let settings = SerializeSettings {
        xmp_metadata: false,
        enable_tagging: false,
        ..SerializeSettings::default()
    };
    let mut pdf = PdfDocument::new_with(settings);
    let regular = Font::new(Data::from(REGULAR_BYTES), 0)
        .ok_or_else(|| error("cannot load the embedded regular font"))?;
    let bold = Font::new(Data::from(BOLD_BYTES), 0)
        .ok_or_else(|| error("cannot load the embedded bold font"))?;
    let metadata = Metadata::new()
        .title(document.title.clone())
        .creator(String::from("QuantRule"))
        .producer(String::from("quantrule-document"))
        .document_id(format!("{}:{}", document.schema, document.title))
        .language(String::from("en"));
    pdf.set_metadata(metadata);

    for page_plan in pages {
        let page_settings = PageSettings::from_wh(PAGE_WIDTH, PAGE_HEIGHT)
            .ok_or_else(|| error("invalid page size"))?;
        let mut page = pdf.start_page_with(page_settings);
        {
            let mut surface = page.surface();
            for op in &page_plan.ops {
                match op {
                    DrawOp::Text {
                        x,
                        y,
                        text,
                        size,
                        bold: is_bold,
                        gray,
                    } => {
                        if text.is_empty() {
                            continue;
                        }
                        surface.set_fill(Some(fill(*gray)));
                        surface.set_stroke(None);
                        let font = if *is_bold {
                            bold.clone()
                        } else {
                            regular.clone()
                        };
                        surface.draw_text(
                            Point::from_xy(*x, *y),
                            font,
                            *size,
                            text,
                            false,
                            TextDirection::LeftToRight,
                        );
                    }
                    DrawOp::Rect {
                        x,
                        y,
                        w,
                        h,
                        fill: fill_gray,
                        stroke: stroke_spec,
                    } => {
                        let rect = Rect::from_xywh(*x, *y, *w, *h)
                            .ok_or_else(|| error("invalid rectangle"))?;
                        let mut builder = PathBuilder::new();
                        builder.push_rect(rect);
                        let path = builder
                            .finish()
                            .ok_or_else(|| error("invalid rectangle path"))?;
                        surface.set_fill(fill_gray.map(fill));
                        surface
                            .set_stroke(stroke_spec.map(|(gray, width)| stroke(gray, width, None)));
                        surface.draw_path(&path);
                    }
                    DrawOp::Line {
                        points,
                        gray,
                        width,
                        dash,
                    } => {
                        if points.len() < 2 {
                            continue;
                        }
                        let mut builder = PathBuilder::new();
                        builder.move_to(points[0].0, points[0].1);
                        for (x, y) in &points[1..] {
                            builder.line_to(*x, *y);
                        }
                        let path = builder.finish().ok_or_else(|| error("invalid line path"))?;
                        surface.set_fill(None);
                        surface.set_stroke(Some(stroke(*gray, *width, dash.clone())));
                        surface.draw_path(&path);
                    }
                }
            }
            surface.finish();
        }
        page.finish();
    }
    pdf.finish()
        .map_err(|failure| error(format!("PDF serialization failed: {failure:?}")))
}
