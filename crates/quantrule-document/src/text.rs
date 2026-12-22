//! Fixed embedded-font metrics and deterministic text wrapping.

use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};

use crate::DocumentError;

pub(crate) static REGULAR_BYTES: &[u8] = include_bytes!("../assets/LiberationSans-Regular.ttf");
pub(crate) static BOLD_BYTES: &[u8] = include_bytes!("../assets/LiberationSans-Bold.ttf");

pub(crate) struct FontMetrics {
    regular: FontRef<'static>,
    bold: FontRef<'static>,
    regular_upem: f32,
    bold_upem: f32,
}

impl FontMetrics {
    pub(crate) fn new() -> Result<Self, DocumentError> {
        let regular = FontRef::new(REGULAR_BYTES)
            .map_err(|error| DocumentError(format!("cannot read regular font: {error}")))?;
        let bold = FontRef::new(BOLD_BYTES)
            .map_err(|error| DocumentError(format!("cannot read bold font: {error}")))?;
        let regular_upem = regular
            .metrics(Size::unscaled(), LocationRef::default())
            .units_per_em;
        let bold_upem = bold
            .metrics(Size::unscaled(), LocationRef::default())
            .units_per_em;
        if regular_upem == 0 || bold_upem == 0 {
            return Err(DocumentError(
                "embedded font has no units per em".to_owned(),
            ));
        }
        Ok(Self {
            regular,
            bold,
            regular_upem: f32::from(regular_upem),
            bold_upem: f32::from(bold_upem),
        })
    }

    pub(crate) fn width(&self, text: &str, size: f32, bold: bool) -> f32 {
        let (font, upem, fallback) = if bold {
            (&self.bold, self.bold_upem, 0.56)
        } else {
            (&self.regular, self.regular_upem, 0.52)
        };
        let charmap = font.charmap();
        let metrics = font.glyph_metrics(Size::unscaled(), LocationRef::default());
        let mut width = 0.0;
        for ch in text.chars() {
            let advance = charmap
                .map(ch)
                .and_then(|glyph| metrics.advance_width(glyph))
                .map_or(size * fallback, |value| value * size / upem);
            width += advance.max(0.0);
        }
        width
    }

    pub(crate) fn wrap(&self, text: &str, size: f32, bold: bool, max_width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        if max_width <= 0.0 {
            lines.push(text.to_owned());
            return lines;
        }
        for paragraph in text.split('\n') {
            if paragraph.is_empty() {
                lines.push(String::new());
                continue;
            }
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                let candidate = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if self.width(&candidate, size, bold) <= max_width {
                    line = candidate;
                    continue;
                }
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                let word_width = self.width(word, size, bold);
                if word_width <= max_width {
                    line.push_str(word);
                    continue;
                }
                // Break an overlong token deterministically by character.
                let mut chunk = String::new();
                for ch in word.chars() {
                    let mut next = chunk.clone();
                    next.push(ch);
                    if !chunk.is_empty() && self.width(&next, size, bold) > max_width {
                        lines.push(std::mem::take(&mut chunk));
                    }
                    chunk.push(ch);
                }
                line = chunk;
            }
            if !line.is_empty() || paragraph.is_empty() {
                lines.push(line);
            }
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        lines
    }
}
