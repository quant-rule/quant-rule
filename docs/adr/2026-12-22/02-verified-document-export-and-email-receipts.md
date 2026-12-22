# ADR-2026-12-22-02: Verified Browser Document Exports, Structured Email Receipts, Preview, and Document Email Identity

- Date: 2026-12-22 (UTC)
- Status: Accepted by human approval of the design with five corrections and instruction `aproved proceed with the full implementation` (2026-12-22 UTC)
- Context: [`ADR-2026-12-22-01`](01-pdf-document-renderer.md), [`command-surface.md`](../../architecture/command-surface.md), [`client-conformance.md`](../../architecture/client-conformance.md), `ASSESS-2026-12-22-03`
- Claim type: ADR (Architecture Decision)

## Context

The shared deterministic PDF renderer and email attachment planner exist, but browser export verifies only PDF magic bytes and shows no receipt; browser email receipts hide per-attachment omission reasons; Print is not registered as presentation-only; no server preview or comparison/simulation self-email exists; and the renderer can draw a chart over the following block.

## Decision

1. Keep `quantrule-document` and add a measured block-layout contract: blocks report bounds, charts reserve their full area including legends, headings stay with following content, charts move to a new page when needed, tables keep headers with rows and repeat headers on continuation.
2. Browser PDF export validates HTTP success, `application/pdf`, magic bytes, expected document schema, renderer version, fixed filename, and SHA-256 (Web Crypto) before saving; a server-derived `DocumentExport` receipt separates the PDF checksum from canonical/published evidence digests.
3. Browser email receipts present every typed attachment candidate and omission reason; a repeated request renders a distinct already-accepted state and never implies zero attachments were sent.
4. Print remains browser-native and is registered in `presentation_only` contract entries; it is never a PDF renderer or shell command.
5. Preview is a read-only server operation using the same attachment planner and the same ownership, auth, verified-email, and mail-configured checks as sending; it never claims, logs, or sends.
6. On-demand document email idempotency includes document type, source id, and resolved comparison baseline; the hourly limit covers all document-email kinds. Self-email and preview are added for research comparison and simulation review only with matching CLI, GUI, contract, Help, and conformance tests. No external recipients or share links are added.
7. Tagged accessible PDFs are a later slice and must fit the pinned renderer stack; a new dependency stops for approval.

## Alternatives considered

- Browser-side PDF generation or print-to-PDF: rejected; one server renderer and identical bytes remain the contract.
- Adding preview as a client-side attachment filter: rejected; the server planner remains authoritative.
- Extending external sharing in this change: rejected; requires separate authorization/consent/expiry/revocation/audit design.
- Changing the existing `run email` meaning: rejected; preview is a separate read command.

## Consequences

- New contract commands/views and presentation-only entries require generated artifact, Help, CLI, GUI binding, and conformance updates together.
- Browser verification depends on Web Crypto; unavailable contexts fail closed.
- Preview is advisory; send replans under the same rules and the receipt is authoritative.
- Existing canonical evidence and digests are unchanged.
