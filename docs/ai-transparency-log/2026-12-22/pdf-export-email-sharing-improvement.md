# AI Transparency Log — PDF Export and Email Sharing Improvement (2026-12-22)

- Date: 2026-12-22 (UTC)
- Tool / model: OpenCode agent, DeepSeek V4.1 Flash 1214 (provider `opencode-go`)
- Work item: Approved PDF export and email-sharing improvement (`feat/pdf-export-email-sharing-improvement`)
- Boundary: presentation/delivery improvements only; no model, strategy, execution, portfolio, canonical digest, evidence, external-sharing, or migration change; no commit/push/PR/merge performed without separate human authorization.
- Records: [execution plan](../../execution-plans/2026-12-22/pdf-export-email-sharing-improvement.md), [ADR-2026-12-22-02](../../adr/2026-12-22/02-verified-document-export-and-email-receipts.md), [ADR-2026-12-22-01](../../adr/2026-12-22/01-pdf-document-renderer.md)

## Intent and boundary

Implement the human-approved design and P0/P1/P2 sequence at snapshot `2f0b4d81`: fix the Rust document chart/layout contract, add browser PDF verification and server-derived receipts with separate document/evidence hashes, show complete email attachment receipts with a distinct already-accepted state, register Print as browser-native presentation-only, add read-only server preview with full CLI/GUI parity, add self-email and preview for research comparison and simulation review with document-specific idempotency, and add tagged accessible PDFs using the pinned renderer stack. No external recipient, public link, canonical evidence, model, strategy, or schema change was introduced.

## Work performed (implemented and verified)

### P0 — document layout, snapshots, and tagged PDFs

- Reworked `crates/quantrule-document/src/layout.rs` to track measured `BlockSpan` bounds and draw-op ranges, reserve full chart panel height including wrapped legend rows (extracted to `chart_legend.rs`), move charts to a new page when needed, keep section headings with following content, repeat table headers on continuation pages without stranding headers, and keep every block inside the content area.
- Added deterministic `plan_snapshot` output in `plan.rs` and golden page-plan fixtures for all three reference documents: `run-report.pageplan.txt`, `research-comparison.pageplan.txt`, and `simulation-review.pageplan.txt`. Rendered the reference PDFs and rasterized five PNG pages into `docs/execution-plans/2026-12-22/raster/` with `pdftoppm`.
- Enabled krilla tagging (`enable_tagging: true`, language `en`), tagged headings/paragraphs/tables, artifacts for untagged chrome, and regenerated `sample.pdf`. `pdfinfo` reports `Tagged: yes`, A4, and 1–2 pages for all three reference PDFs; `pdftotext` shows logical reading order.

### P1 — browser verification, receipts, action hierarchy, Print boundary

- Split `api.ts` into `fetchBytesResponse` plus existing `fetchBytes`; `documentExport.ts` verifies HTTP status, `application/pdf`, PDF magic, expected schema, renderer version, fixed filename, and SHA-256 with Web Crypto before returning bytes. The receipt renders server-derived values with the PDF checksum separate from canonical/published evidence digests.
- Added `DocumentExportAction.svelte` and `DocumentExportReceipt.svelte`, restructured Run report, Research comparison, and Simulation review into Export and Share action groups, and registered the three browser Print actions in contract `presentation_only` (governance `PRESENTATION_ONLY`).
- Added `ReportEmailReceipt.svelte`, `EmailAttachmentTable.svelte`, and `emailLabels.ts` so every server attachment candidate shows its kind, size, included/omitted state, and reason; repeated requests render a distinct already-accepted receipt without implying zero attachments were sent. Shell receipt output now says `attachments: not returned (no new message)` on repeat.

### P2 — preview, research/simulation self-email, idempotency, limits

- Added `ReportEmailPreview` and attachment kinds `research_comparison_pdf` and `simulation_review_pdf` to the API/contract, with read-only preview endpoints `GET /runs/{id}/email/preview`, `GET /research/runs/{id}/email/preview`, and `GET /simulation/runs/{id}/email/preview`.
- Added send endpoints `POST /research/runs/{id}/email` and `POST /simulation/runs/{id}/email` plus shared `document_email.rs` logic. Previews and sends share ownership, verified-email, mailer, and attachment-planner checks; previews create no claim, log, or mail. `plan_single_document` ensures comparison/review emails attach only their own PDF under the encoded 10 MiB cap.
- Added `email_accepted` to the memory and Postgres auth stores. Idempotency keys distinguish document type, source id, and resolved comparison baseline while preserving the legacy run key `("report", run_id)`; all document emails share the existing `report` hourly cap. Added `run email preview`, `research email`, `research email preview`, `simulation email`, and `simulation email preview` across contract, generated Help/bindings, shell, and browser, plus shared `DocumentEmailAction.svelte` and `EmailPreviewDialog.svelte`.
- Updated docs, changelog, ADR index, manual/architecture pages, command reference, client parity fixtures, and refreshed the Help visual baseline for the five new command rows.

## Verification and evidence (observed)

| Check | Observed result |
|---|---|
| `cargo test -p quantrule-document --lib` and `--doc` | 14 unit tests passed; `plan_snapshot` doctest passed |
| Reference page-plan snapshots | 2 evidence-service + 1 simulation-service tests passed; raster PNGs in `docs/execution-plans/2026-12-22/raster/` |
| `pdfinfo` / `pdftotext` on reference PDFs | Tagged: yes; A4; 2/1/2 pages; readable text order |
| `cargo test -p quantrule-gateway --test document_email` | 5 integration tests passed (preview read-only, send/repeat, baseline identity, cross-type identity, ownership/mail/planner checks, cross-document cap) |
| `cargo test -p quantrule-gateway --test report_email` (earlier run) | 13 integration tests passed including preview read-only and existing attachment/repeat/rate-limit tests |
| `cargo test -p quantrule-shell --test http_commands --test client_parity --test command_surface` | 142 + 5 + 4 tests passed, including three new printed-output command tests |
| `cargo run --quiet -p quantrule-governance -- contract check` | `contract ok: 111 commands, 161 views, 50 errors` |
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `tools/gate.sh` | `gate passed: full` (fmt, clippy, workspace tests, docs with `-D warnings`, governance checks, web check/test/build) |
| `cd apps/web && bun run check && bun test && bun run build` | 0 svelte errors/warnings; 363 pass across 61 files; build succeeded |
| `bunx playwright test --project=chromium` | 198 passed, 1 skipped (accounts-live opt-in) |
| `bunx playwright test --project=firefox` | 180 passed, 19 skipped (Chromium-only visual baselines and accounts-live) |
| `bunx playwright test e2e/print.e2e.ts --project=chromium --project=firefox` after final assertions | 10 passed |
| `tools/postgres_composed.sh` | 17 targets passed against a disposable Postgres, including `quantrule-gateway email_claim` with new `email_accepted` assertions and four-database bootstrap/role checks |

## Learning

- The first page-plan pass covered only the generic sample document. The acceptance criterion required all three reference documents, so I added a deterministic `plan_snapshot` helper and golden fixtures in the owning service crates, then rendered raster evidence where `pdftoppm` was available.
- Clippy caught genuinely structural issues in the new layout code (`too_many_arguments`, collapsible `if`, excessive float precision). I introduced `TableStyle` and `SingleDocument` structs and removed the precision excess rather than adding lint suppressions.
- The browser visual baseline for Help legitimately changed because Help renders every command from the contract; I refreshed only the Help snapshots after verifying the cause was the five added command rows and reran the full suite.
- I rejected adding a browser PDF renderer, a client-side preview attachment filter, or external sharing/recipient fields. I also removed an unused `previewTestId` prop rather than keeping a dead interface.
- Verification was performed sequentially by the same agent; no independent human or independent-agent review is claimed. No test was weakened or removed.

## Limitations and open gates

- Human instruction `aproved proceed` authorized commit, push, pull request, merge, and mandatory post-merge cleanup of the verified worktree; no deployment or release was performed.
- The full Compose stack and Mailpit/SMTP delivery path were not run in this worktree (no running gateway/accounts stack or local secrets configured); the Postgres conformance tier passed 17 targets separately, and V26 records the blocked composed/mail scope.
- Browser verification depends on Web Crypto; contexts without subtle crypto fail closed. Preview is advisory; the send receipt is authoritative.
- The existing residual risk that a retry after relay acceptance can duplicate one email remains governed by the documented claim lease, unique log key, and five-attempt cap; no new sharing or delivery guarantee was added.
- Platform verification was Linux only; Windows browser/CLI behavior was not exercised locally.
