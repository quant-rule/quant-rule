# quantrule-document

Deterministic, domain-neutral document model and in-memory PDF renderer for
QuantRule. The crate performs no I/O, reads no clock, discovers no fonts at
runtime, and never computes a market reading.

## Pinned renderer

- `krilla = 0.8.2` — MIT OR Apache-2.0 — pure Rust PDF serialization, no
  external process, deterministic object numbering and stable content hashes.
- `skrifa = 0.42.0` — MIT OR Apache-2.0 — deterministic embedded-font metrics
  used for line wrapping and axis placement.
- Bundled font: Liberation Sans Regular and Bold 2.1.5 (SIL Open Font License
  1.1). The license text is `assets/LiberationSans-LICENSE.txt`.

PDF output disables XMP metadata, sets no creation date, derives the document
id from the document schema and title, and embeds the fonts as subsetted
resources. The golden test in `tests/fixtures/sample.pdf` pins the bytes.
