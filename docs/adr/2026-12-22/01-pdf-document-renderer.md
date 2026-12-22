# ADR-2026-12-22-01: Deterministic Shared PDF Documents and Report-Email Attachments

- Date: 2026-12-22 (UTC)
- Status: Accepted; approving human instruction `aprove proceed with the full implementation` (2026-12-22 UTC) with D1–D4 conditions and the D4 amendment recorded below
- Context: [`docs/model/`](../../model/) publication boundary, [`command-surface.md`](../../architecture/command-surface.md), [`client-conformance.md`](../../architecture/client-conformance.md)
- Claim type: ADR (Architecture Decision)

## Context

The browser could only use `window.print()` for a run report, research comparison, or simulation review, so no shared server-rendered document existed and the shell had no PDF export. The report email attached config files and artifacts subject to a byte cap, with no PDF, no manifest for config omissions, and a receipt that did not expose encoded message size or the included/omitted candidates. One published source must produce one document specification and one renderer, with byte-identical PDFs across browser download, shell export, and email attachment, without weakening the canonical run record or digest.

## Decision

### D1 — Pure in-memory document crate

Add `crates/quantrule-document`, a domain-neutral pure Rust crate (no I/O, clock, randomness, runtime font discovery, services, or trading logic). It owns a small document model (fields, sections, paragraphs, notices, tables, charts, page breaks) and deterministic A4 pagination/PDF serialization. Pin:

- `krilla = 0.8.2` (MIT OR Apache-2.0; pure Rust, no external process, stable object IDs and content hashes) with `default-features = false` and `simple-text`;
- `skrifa = 0.42.0` (MIT OR Apache-2.0) for embedded font metrics used by wrapping and axes;
- Liberation Sans Regular/Bold 2.1.5 (SIL Open Font License 1.1), bundled as `assets/LiberationSans-{Regular,Bold}.ttf` with `LiberationSans-LICENSE.txt`.

PDF serialization disables XMP metadata, writes no creation date, derives a stable document ID from schema and title, and embeds subsetted fonts. Document schema tokens live in `quantrule-api`; renderer version is `quantrule.pdf-renderer/v1`. A checked-in golden PDF fixture and determinism tests pin bytes.

The evidence and simulation services compose documents from the same published read models as their JSON endpoints and return the PDF bytes with `Content-Type: application/pdf`, fixed `Content-Disposition`, `Content-Length`, and `X-QuantRule-Document-{Schema,Sha256}` plus `X-QuantRule-Renderer-Version`. The simulation review document prominently states `Research plane — never evidence.` and never invents a run id or canonical digest.

### D2 — Shell export contract

- Extend `run export <run_id> --format <markdown|csv|pdf> [--out <file>]`; keep Markdown/CSV stdout behavior unchanged and `--json` raw `RunReport` for those formats. PDF without `--out` streams raw bytes (unless `--json`, which returns the receipt with null `saved_to`); with `--out` it writes atomically. `--out` is local-only and never sent to the gateway.
- Add `research export <improvement_id> --format pdf --out <file> [--baseline <id>]` and `simulation export <sim_id> --format pdf --out <file>`.
- PDF receipts are `DocumentExport`: `kind`, `source_id`, `document_schema`, `renderer_version`, `sha256`, `bytes`, `filename`, nullable `saved_to`. The shell verifies schema, renderer, filename, and hash against the bytes before writing atomically.

### D3 — Browser controls and print boundary

Replace `Print / PDF` with separate **Download PDF** (server bytes saved unchanged; never rendered in the browser) and **Print** (browser-native only via `printDocument.ts`, which must never become a PDF renderer). Print styling hides chrome, navigation, controls, forms, and transient banners; shows surface print headers; avoids splitting tables/figures/rows; repeats table headers; and switches chart tokens to a light high-contrast palette. Browser bindings are `run-report-pdf`, `research-export-pdf`, and `simulation-export-pdf`; the email action label becomes **Email report to me**.

### D4 — Email attachments and receipt (amended)

Keep standard non-2xx error envelopes; never turn a failure into HTTP 200. Do not add `relay_accepted`. Keep `sent` for compatibility and document it as configured transport acceptance, not delivery or read. Preserve `reason`. Add nullable `message_bytes` and typed `attachments` (`name`, `kind`, `content_type`, `bytes`, `sha256`, `included`, `reason`) including both included and omitted candidates with explicit reasons (`message_cap`, `unavailable`, `hash_mismatch`).

Attachment priority is the server run-report PDF (`run-report.pdf`), config files sorted by name, run artifacts in recorded order, then `delivery-manifest.json` (`quantrule.email-delivery-manifest/v1`) when any candidate is omitted. A succeeded automatic notification attaches the PDF; a failed notification omits it with a body note; research decisions remain text-only. The final encoded MIME message must fit the 10 MiB cap through the transport's own message builder; the PDF and a needed manifest are mandatory and fail closed rather than being partially sent. Stage 4 external sharing (arbitrary recipients, share links, public access, recipient authorization/audit) is excluded.

## Alternatives considered

- Headless Chromium, LibreOffice, or runtime font discovery: rejected for non-determinism, external processes, runtime dependencies, and image size.
- Client-side JavaScript PDF generation or browser `window.print()` as the export: rejected because the bytes would differ from the shell/email and the browser would render a second document.
- HTML-to-PDF service: rejected as a second document specification and a heavier runtime path.
- Partial email with only a byte cap over attachment bodies: rejected because encoded MIME overhead, config omissions, and PDF/manifest enforcement need one final-message cap and typed audit.

## Consequences

- One renderer and one document specification serve all three surfaces; PDFs and emails remain presentation/delivery copies and never alter canonical evidence or digests.
- New pure dependencies and bundled font assets require license notices and supply-chain tracking; the crate is internal, unpublished, and forbidden `unsafe`.
- Shell and browser parity now includes server document download and atomic local writes; Print remains a browser-only affordance.
- Future document schema changes require a schema token and golden fixture update; future attachment changes must update the manifest and receipt audit together.
