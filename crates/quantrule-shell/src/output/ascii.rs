//! The `--plain` ASCII boundary.
//!
//! The shell's human output uses a small set of status glyphs and typographic
//! punctuation. `--plain` promises ASCII, so this writer maps those characters
//! once, at the boundary, instead of teaching every renderer a second alphabet.
//! JSON is never wrapped: `--json` stays the gateway's bytes.

use std::io::{self, Write};

/// A writer that transliterates the shell's glyphs to ASCII.
pub(crate) struct AsciiWriter<'a, W: Write + ?Sized> {
    inner: &'a mut W,
}

impl<'a, W: Write + ?Sized> AsciiWriter<'a, W> {
    /// Wrap one writer.
    pub(crate) fn new(inner: &'a mut W) -> Self {
        Self { inner }
    }
}

impl<W: Write + ?Sized> Write for AsciiWriter<'_, W> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let text = String::from_utf8_lossy(buffer);
        let ascii = to_ascii(&text);
        self.inner.write_all(ascii.as_bytes())?;
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// Map the shell's non-ASCII presentation characters to stable ASCII.
fn to_ascii(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '✓' => out.push_str("OK"),
            '✗' => out.push('X'),
            '●' => out.push('*'),
            '·' => out.push('.'),
            '×' => out.push('x'),
            '—' | '–' => out.push('-'),
            '→' => out.push_str("->"),
            '←' => out.push_str("<-"),
            '↑' => out.push('^'),
            '↓' => out.push('v'),
            '…' => out.push_str("..."),
            '─' => out.push('-'),
            '▁' => out.push('_'),
            '▂' => out.push('.'),
            '▃' => out.push('-'),
            '▄' => out.push('='),
            '▅' => out.push('+'),
            '▆' => out.push('*'),
            '▇' => out.push('#'),
            '“' | '”' => out.push('"'),
            '‘' | '’' => out.push('\''),
            other if other.is_ascii() => out.push(other),
            _ => out.push('?'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_the_status_glyphs_and_punctuation() {
        assert_eq!(
            to_ascii("✓ succeeded · ✗ failed — → …"),
            "OK succeeded . X failed - -> ..."
        );
    }

    #[test]
    fn every_output_byte_is_ascii() {
        let text = "QUANTRULE / RESULTS / RUN ✓ ● · × — → …";
        assert!(to_ascii(text).is_ascii());
    }
}
