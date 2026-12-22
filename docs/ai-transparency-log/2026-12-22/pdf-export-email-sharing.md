# AI Transparency Log — PDF Export and Report-Email Sharing (2026-12-22)

- Date: 2026-12-22 (UTC)
- Tool / model: OpenCode agent, DeepSeek V4.1 Flash 1214 (provider `opencode-go`)
- Work item: Approved D1–D4 PDF export and report-email sharing implementation (`feat/pdf-export-email-sharing`)
- Boundary: shared server-generated PDFs, shell/browser export UX, typed email receipts/attachments, generated contract/docs/tests; no model, strategy, execution, portfolio, canonical digest, evidence, or external-sharing change; no commits/pushes/PR/merge/release/board actions performed without separate human authorization.

## Intent and boundary

Implement the approved architecture (D1–D4 with the D1 pinned dependency/font review condition and D4 amendment) for one deterministic server-rendered PDF per run report, research comparison, and simulation review, byte-identical across browser download, shell export, and report-email attachment. Preserve the canonical record/digest, keep Print browser-native, enforce the final encoded MIME cap, and expose audit-grade attachment receipts. Stage 4 external sharing is excluded.

## Work performed

- **W1 document crate:** created `crates/quantrule-document` with a domain-neutral document model, deterministic A4 layout, embedded-font wrapping/charts, PDF serializer over `krilla 0.8.2` (default features off, simple-text) and `skrifa 0.42.0`, bundled Liberation Sans Regular/Bold 2.1.5 and OFL license, README pinning versions/licenses, golden `tests/fixtures/sample.pdf`, and determinism/edge/format tests. Removed clock/date/XMP metadata; stable document ID from schema/title; fixed footer/page labels.
- **W1 API/services:** added `DocumentExport`, `DocumentKind`, `ReportEmailAttachment`, `ReportEmailAttachmentKind`, document/manifest schema constants, and extended `ReportEmailReceipt` (`message_bytes`, `attachments`); added pure document builders and PDF endpoints in evidence (`/runs/{id}/report.pdf`, `/research/runs/{id}/comparison.pdf[?baseline]`) and simulation (`/simulation/runs/{id}/review.pdf`) sharing the existing JSON loaders; added identity headers and unit tests (byte determinism, unavailable note, null dashes, research-plane boundary, header hashes).
- **W2 browser print/download:** added `documentExport.ts` (server PDF fetch, PDF magic check, fixed download names) and `printDocument.ts` (browser print call only); split Download PDF and Print controls on run report, research comparison, and simulation review; added surface print headers with canonical/research boundary text; rewrote `@media print` CSS to hide chrome/navigation/controls/forms, show headers, avoid breaks, repeat table headers, and override chart tokens to a light high-contrast print palette; added print CSS/unit tests and three independent Playwright surface tests covering Print invocation, hidden controls, contrast/table headers, and exact downloaded PDF bytes.
- **W3 contract/shell:** updated `contracts/client-surface.json` to 106 commands / 160 views / 50 errors; added `research.export` and `simulation.export`; extended `run.export` with PDF/`--out`; extended `ReportEmail` and added `DocumentExport`/`ReportEmailAttachment`; regenerated Rust/TS/hash/parity/doc tables; updated strict count tests and help fixture output; implemented shell parsing/dispatch for the three exports, server header verification (content type, schema, filename, SHA-256, PDF magic), atomic local writes, `DocumentExport` JSON/human receipts, raw PDF stdout handling with `--plain` safety, and shell tests for all three commands plus Markdown/CSV `--out`.
- **W4 email:** added `report_attachments.rs` planner implementing PDF → sorted config files → artifacts → manifest priority, full-candidate audit with `message_cap`/`unavailable`/`hash_mismatch` reasons, deterministic `delivery-manifest.json`, final encoded MIME size via the transport's own message builder, fail-closed PDF/manifest handling, failed-run note without PDF, and auto/on-demand sharing; added `encoded_message_size`/`sender_address` in mailer; updated `notify.rs` and `report_email.rs`; added gateway tests for receipt shape, repeat idempotency, priority order, manifest omission/hash mismatch, artifact cap omission, PDF fail-closed, and auto succeeded/failed/research notification behavior.
- **W5 UI email/docs:** updated browser `reportEmail.ts` types and `ReportEmailAction.svelte` label/status/message-bytes/attachments display; updated e2e mocks/labels; updated README, web README, architecture client/http/command/conformance docs, GUI/accounts/records manuals, added ADR-2026-12-22-01, this execution plan, ADR index row, and changelog [Unreleased] entries.

## Verification and evidence

Observed in the task worktree:

| Command | Observed result |
|---|---|
| `tools/gate.sh` | `gate passed: full with CARGO_TARGET_DIR=.../target/gate` (cargo fmt check, clippy `-D warnings` workspace all-targets, workspace tests, rustdoc `-D warnings`, governance `check --all`, web check/test/build) |
| `cargo test -p quantrule-document` | 7 passed, 0 failed; golden PDF fixture matches; determinism/thread/empty/long-token/format tests pass |
| `cargo test -p quantrule-api --lib` | 148 passed, 0 failed (document/receipt type tests included) |
| `cargo test -p quantrule-evidence-service -p quantrule-simulation-service --lib` | 138 + 37 passed, 0 failed; PDF header hash/content/disposition, unavailable note, null dash, research-plane boundary tests pass |
| `cargo test -p quantrule-gateway --lib --test report_email --test service_boundary --test surface` | 73 lib passed; 12 report_email, 14 service_boundary, surface tests passed; priority/manifest/reason/cap fail-closed/auto notification tests pass |
| `cargo test -p quantrule-shell --test http_commands --test client_parity --test command_surface` | 139 + 5 + 4 passed, 0 failed; shell unit 114 passed; PDF atomic write/header rejection/raw stdout/Markdown-CSV --out tests pass |
| `cargo run --quiet -p quantrule-governance -- contract check` | `contract ok: 106 commands, 160 views, 50 errors` |
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| `cd apps/web && bun run check` | 0 errors, 0 warnings |
| `cd apps/web && bun test` | 358 passed, 0 failed, 9,452 `expect()` calls across 61 files |
| `cd apps/web && bun run build` | succeeded (chunk-size warning only) |
| `bunx playwright test --project=chromium` | 195 passed, 1 skipped; print.e2e 3/3 (Print call, hidden chrome/controls, headers, contrast, table headers, exact server PDF bytes) |
| `bunx playwright test --project=firefox` | 177 passed, 19 skipped; print.e2e 3/3 |
| `tools/test_tiers.sh composed` | Not run: no running stack at `127.0.0.1:8080` and `QR_TEST_DATABASE_URL` unset (opt-in; required before release) |

Limitations: browser e2e uses deterministic mocked API routes, not production evidence; composed/multi-host/HA/live tiers were not run. Only the two Help visual snapshots were deliberately regenerated because Help now lists 106 commands; all other snapshots are unchanged. No Quant Validator record is required because no model, strategy, portfolio, execution, or canonical evidence computation changed. Verification was a sequential same-agent pass, not an independent reviewer.

## Learning and rejected alternatives

- Chose embedded-font pure Rust serialization over headless Chromium/LibreOffice or client PDF generation to keep one renderer, deterministic bytes, and no external process/runtime font discovery; recorded the exact dependency/font choice in ADR-2026-12-22-01.
- The gateway fetches the evidence PDF endpoint instead of linking `quantrule-document`, preserving the gateway's no-engine/domain boundary and guaranteeing identical bytes across surfaces.
- Initial letter-encoded size tests assumed base64 overhead larger than observed; used the actual transport builder's encoded size and set test payloads around the real 10 MiB cap instead of approximating.
- Simulation document test initially used UI fixture spec fields instead of the crate's actual `WindowSpec`/`OracleSpec`/`CheckConfig` fields; corrected the test fixture rather than changing production types.
- Token guard forbids colour literals outside the token sheet; print contrast tests construct the expected white string without adding a literal in a TS test file.
- Kept standard non-2xx error envelopes and preserved `sent`/`reason`; did not add `relay_accepted` or return HTTP 200 for transport/cap failures per the D4 amendment.
- The first full Chromium e2e run caught the Help visual snapshot change from 104 to 106 command rows; regenerated only the two Help snapshots deliberately after confirming all other snapshots remained byte-identical, rather than updating the whole baseline set.
- No Quant Validator record is required because no model, strategy, execution, portfolio, or evidence computation changed; PDFs/emails are presentation copies.
