# PDF Export and Report-Email Sharing — Execution Plan

- Date: 2026-12-22 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Requirements and Design](../../workflows/requirements-design.md), [Execution Plan](../../workflows/execution-plan.md)
- ADR: [ADR-2026-12-22-01](../../adr/2026-12-22/01-pdf-document-renderer.md)
- AI log: [pdf-export-email-sharing.md](../../ai-transparency-log/2026-12-22/pdf-export-email-sharing.md)
- Approval: Human instruction `aprove proceed with the full implementation` (2026-12-22 UTC) approved D1–D4 with the D1 pinned crate/font review condition and the D4 amendment; commits, pushes, pull requests, merges, releases, and cleanup remain separately gated.
- Worktree: `quant-rule--pdf-export-email-sharing`, branch `feat/pdf-export-email-sharing`, base `main` `e3ed278e50a271a83771e1221f43b7218676e2a0` (`v2.4.1`).

## 1. Intent

Provide one deterministic, server-generated PDF document per published run report, research comparison, and simulation review, with byte-identical output across browser download, shell export, and report-email attachment. Separate browser Print from PDF Download, harden print layout, and make report-email attachments auditable with explicit omissions and a final encoded-MIME cap. Preserve canonical evidence and digests; PDFs and emails remain presentation/delivery copies.

## 2. Current state

- Before this work, browser `RunReport`, `ResearchComparison`, and `SimulationRunDetail` used `window.print()` labelled `Print / PDF`; the shell had only Markdown/CSV `run export`; no PDF dependency or document crate existed.
- `run email` and automatic notifications attached config files and artifacts under a raw attachment-byte cap, without PDF, manifest for config omissions, `message_bytes`, or a typed attachment audit; `sent` was returned but documented only as "sent".
- The client contract held 104 commands and 158 views; `run export` accepted `--format markdown|csv`; there were no `research export` or `simulation export` commands.
- Generation separation, contract-first parity, one document specification, deterministic bytes, and the 10 MiB mailbox cap remain required.

## 3. Scope

Included:

- D1: pure crate `quantrule-document` with deterministic PDF serialization, embedded Liberation Sans assets/license, golden PDF fixture, determinism/edge tests; service PDF endpoints for run report, research comparison, and simulation review with document identity headers.
- D2: `DocumentExport` contract view; `run export --format pdf [--out]`, `research export`, and `simulation export` commands; shell atomic writes and receipts; existing Markdown/CSV behavior preserved.
- D3: browser Download PDF and Print split, `printDocument.ts` browser-only seam, print CSS fixes for chrome/navigation/controls/forms/pagination/chart contrast, three-surface print tests.
- D4: `ReportEmailAttachment` view; extended `ReportEmail` receipts with `message_bytes` and typed included/omitted candidates; attachment priority PDF → config files sorted → artifacts → manifest on omission; 10 MiB final encoded MIME enforcement; succeeded/failed/research notification distinction; standard non-2xx envelopes and no `relay_accepted`.
- Contract regeneration, generated tables/docs, generated TS/Rust/parity views, updated tests/fixtures, living docs, ADR, changelog, and AI transparency log.

Explicit non-goals: Stage 4 external sharing (arbitrary recipients, share links, public access, recipient authorization/audit); browser PDF rendering; any model, strategy, execution, portfolio, canonical digest, or evidence semantic change; new chart/metric logic; non-OHLCV data; release/deploy/merge/board changes.

## 4. Assumptions and uncertainty

- `krilla 0.8.2` and `skrifa 0.42.0` are available, license-compatible, MSRV-compatible with the installed toolchain, and deterministic without XMP/dates; pinned/locked with Cargo.
- Liberation Sans 2.1.5 regular/bold plus OFL license are present and bundled; no runtime font discovery.
- The same PDF bytes are the contract across browser, shell, and email; the email planner fetches the evidence document endpoint rather than re-rendering in the gateway, so the gateway keeps no document/engine dependency.
- The final encoded MIME size is the authority for the mailbox cap, not raw attachment sum; the transport's same builder is used for size checks.
- Test fixtures remain deterministic mocks; composed Postgres and browser suites are opt-in/environment-dependent and reported only when observed.

## 5. Decisions

| ID | Decision | Status |
|---|---|---|
| D1 | Pure `quantrule-document` crate; `krilla = 0.8.2`, `skrifa = 0.42.0`, Liberation Sans 2.1.5 (OFL 1.1) embedded; no external process/clock/network/runtime font lookup; PDF metadata deterministic; schema tokens in `quantrule-api`; renderer version `quantrule.pdf-renderer/v1` | Approved with the human's condition; exact crate/font recorded in ADR-2026-12-22-01 and crate README |
| D2 | Extend `run export <run_id> --format <markdown|csv|pdf> [--out]`; add `research export <improvement_id> --format pdf --out <file> [--baseline <id>]` and `simulation export <sim_id> --format pdf --out <file>`; PDF `--json` prints `DocumentExport`; local `--out` atomic, never sent to gateway; Markdown/CSV stdout and `--json` raw `RunReport` unchanged | Approved |
| D3 | Separate Download PDF (server bytes, unchanged) from Print (browser-native via `printDocument.ts`); no browser PDF renderer; print stylesheet hides chrome/nav/controls/forms, shows printed headers, controls pagination/table headers, and switches chart tokens to high-contrast light palette | Approved |
| D4 | Keep standard non-2xx error envelopes; never HTTP 200 for failure; no `relay_accepted`; keep `sent` documented as configured transport acceptance (not delivery/read); preserve `reason`; add `message_bytes` and typed `attachments`; include included/omitted candidates with reasons; PDF/config-sorted/artifact/manifest priority; final encoded 10 MiB cap; PDF and needed manifest fail closed; succeeded auto email attaches PDF, failed omits with note, research stays text-only | Approved as amended |

## 6. Acceptance criteria

- The document crate renders deterministic, byte-identical PDFs from the same document across repeated runs/threads; golden fixture passes; empty/long/unavailable cases are covered; no clock/IO/unsafe/external process.
- The three service PDF endpoints return `application/pdf`, fixed filename, schema, renderer version, SHA-256, and content length; simulation review prominently shows `Research plane — never evidence.` and invents no run id or canonical digest.
- Browser Download PDF, CLI export, and email attachment use the same source document and identical bytes; CLI `--out` leaves no partial file; receipts match `DocumentExport`.
- Browser Print invokes only the browser print dialog; print CSS hides chrome/navigation/buttons/forms, shows the printed header for each surface, avoids page breaks inside blocks/tables, repeats table headers, and maintains >=4.5 contrast chart tokens on white in print; independent Chromium tests cover all three surfaces.
- Email receipt preserves legacy fields and adds `message_bytes` + typed `attachments` with included/omitted reasons; priority order is PDF, sorted configs, artifacts, manifest; omitted candidates produce a deterministic manifest; final encoded MIME <= 10 MiB; PDF or mandatory manifest over cap fails closed with no message sent; failed notifications omit PDF with note; research emails are text-only; repeated requests remain idempotent.
- Generated contract reports 106 commands / 160 views / 50 errors and all governance checks pass; counts and fixtures updated deliberately without weakening tests.
- Diff has no unrelated changes; changelog and AI transparency log updated; no canonical digest/evidence change.

## 7. Work breakdown

| Phase | Owner (sequential) | Work | Paths |
|---|---|---|---|
| W1 | Implementer | D1 crate: Cargo member, assets/license, document model, layout/PDF renderer, golden fixture, tests; evidence/simulation document builders and PDF routes | `Cargo.toml`, `Cargo.lock`, `crates/quantrule-document/**`, `crates/quantrule-api/src/{document.rs,lib.rs,run.rs}`, `crates/quantrule-evidence-service/**`, `crates/quantrule-simulation-service/**` |
| W2 | Implementer | D3 browser print/download seam, print CSS and independent print/download tests | `apps/web/src/lib/{printDocument.ts,documentExport.ts,RunReport.svelte,ResearchComparison.svelte,SimulationRunDetail.svelte}`, `apps/web/src/app.css`, `apps/web/e2e/print.e2e.ts`, unit tests |
| W3 | Planner + Implementer | Contract D2/D4 views/commands, regenerate Rust/TS/hash/tables/parity, shell new commands/parsing/dispatch/atomic receipts | `contracts/client-surface.json`, generated artifacts, `crates/quantrule-shell/**` |
| W4 | Implementer | D4 receipt/attachment planner, manifest, MIME cap, gateway/mailer tests, browser email receipt/label | `crates/quantrule-gateway/**`, `apps/web/src/lib/{reportEmail.ts,ReportEmailAction.svelte}`, e2e tests |
| W5 | Implementer | Docs, ADR, plan, AI log, changelog, command counts/docs updates | `README.md`, `docs/**`, `CHANGELOG.md`, `apps/web/README.md` |
| W6 | Verifier | Format, clippy, workspace tests, governance contract/checks, web check/test/build, Chromium/Firefox e2e, composed tier where configured | commands in verification table |

## 8. Verification

Commands run in the task worktree (no shared Cargo target across worktrees):

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test -p quantrule-document -p quantrule-api -p quantrule-evidence-service -p quantrule-simulation-service -p quantrule-gateway -p quantrule-shell -p quantrule-governance`
- `cargo run --quiet -p quantrule-governance -- contract check`
- `cargo run --quiet -p quantrule-governance -- check --all`
- `cd apps/web && bun run check && bun test && bun run build`
- Playwright Chromium and Firefox e2e (at least `print.e2e.ts` and the contract/print surfaces; full suite where environment permits)
- `tools/gate.sh` (worktree-local target) when available
- Composed Postgres tier only if `QR_TEST_DATABASE_URL`/stack configured; otherwise state not run.

Observed results:

| Command | Observed |
|---|---|
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `tools/gate.sh` | `gate passed: full with CARGO_TARGET_DIR=.../target/gate`; workspace tests, rustdoc `-D warnings`, all governance checkers, web check/test/build passed |
| `cargo test -p quantrule-document` | 7 passed, 0 failed (golden PDF + determinism/edge/formats) |
| `cargo test -p quantrule-api --lib` | 148 passed, 0 failed |
| `cargo test -p quantrule-evidence-service -p quantrule-simulation-service --lib` | 138 + 37 passed, 0 failed |
| `cargo test -p quantrule-gateway --lib --test report_email --test service_boundary --test surface` | 73 lib (+ integration) passed; 12 report_email, 14 service_boundary, and surface tests passed |
| `cargo test -p quantrule-shell --test http_commands --test client_parity --test command_surface` | 139 + 5 + 4 passed, 0 failed |
| `cargo run --quiet -p quantrule-governance -- contract check` | `contract ok: 106 commands, 160 views, 50 errors` |
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| `cd apps/web && bun run check` | 0 errors, 0 warnings |
| `cd apps/web && bun test` | 358 passed, 0 failed, 9,452 expect calls across 61 files |
| `bunx playwright test --project=chromium` | 195 passed, 1 skipped (includes print.e2e 3/3) |
| `bunx playwright test --project=firefox` | 177 passed, 19 skipped (includes print.e2e 3/3) |
| `tools/test_tiers.sh composed` | Not run: no running stack at `127.0.0.1:8080` and `QR_TEST_DATABASE_URL` is unset; opt-in composed/release tier remains for the stack-backed review/release gate |

Limitations: browser e2e uses deterministic mocked API routes; composed/multi-host/HA/live-service tiers were not run. Visual baselines: only the two Help screen snapshots (`help-wide`, `help-narrow`) were deliberately regenerated because the generated Help table now lists 106 commands instead of 104; all other visual baselines are unchanged.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | W1 document crate | Deterministic golden/edge/determinism tests pass; no clock/IO/unsafe | `cargo test -p quantrule-document`; clippy | Tests pass, golden PDF matches | 7 passed, 0 failed; golden sample.pdf matches; determinism/thread/empty/long-token tests pass | Pass | Implementer; sequential same-agent check | 2026-12-22 | Pure crate; pinned krilla/skrifa/Liberation Sans OFL assets |
| V02 | W1 service PDF endpoints | Headers/bytes correct; simulation boundary enforced; JSON/PDF same loader | `cargo test -p quantrule-evidence-service -p quantrule-simulation-service --lib` | Document builder/header tests pass | 138 + 37 lib tests passed, 0 failed; header hash/content/disposition, unavailable note, null dash, boundary tests pass | Pass | Implementer; sequential same-agent check | 2026-12-22 | Shares report/comparison/review loaders |
| V03 | W3 contract + shell | Contract 106/160/50; shell exports atomic, receipts, unchanged Markdown/CSV | `qr-governance contract check`; `cargo test -p quantrule-shell --test http_commands --test client_parity --test command_surface` | Contract ok; shell tests pass | `contract ok: 106 commands, 160 views, 50 errors`; 139 + 5 + 4 integration tests passed; header verification/rejection and atomic-write tests pass; shell unit 114 passed | Pass | Implementer; sequential same-agent check | 2026-12-22 | Counts/help fixture/parity view updated deliberately |
| V04 | W2 browser print/download | Independent tests for run report, research comparison, simulation review: Print calls browser print; print CSS/chart contrast/header; Download PDF saves server bytes | `bunx playwright test e2e/print.e2e.ts --project=chromium` and Firefox; full suites | 3 tests pass per browser; downloads byte-identical | Chromium print.e2e 3/3 and Firefox 3/3; full Chromium 195 passed/1 skipped; Firefox 177 passed/19 skipped; download bytes equal server bodies | Pass | Implementer; sequential same-agent check | 2026-12-22 | Print never renders PDF; help snapshots regenerated intentionally |
| V05 | W4 email attachment/receipt | Priority/order, manifest, reasons, encoded MIME cap/fail closed, legacy fields/idempotency, failed/research notes, auto notification | `cargo test -p quantrule-gateway --lib --test report_email` | All planner/email/auto tests pass | 73 lib + 12 report_email passed; priority, manifest, hash_mismatch/unavailable/message_cap, >cap PDF fail-closed, repeat idempotency, auto succeeded/failed/research tests pass | Pass | Implementer; sequential same-agent check | 2026-12-22 | Fail closed tested with >cap PDF and 11 MiB artifact |
| V06 | W4 browser email UI | Label `Email report to me`; transport-acceptance wording; receipt fields visible; e2e updated | `bun run check`, `bun test`, Chromium/Firefox e2e | Unit + e2e pass | svelte-check 0/0; 358 tests passed; run-detail/research e2e pass both browsers | Pass | Implementer; sequential same-agent check | 2026-12-22 | Browser receipt shows message bytes and attachment audit |
| V07 | W5 docs/governance | Counts/docs/ADR/changelog/AI log current; governance all pass | `qr-governance check --all` | `governance check ok` | `governance check ok`; contract check 106/160/50; doc caps/current release/living docs/tutorial invocations pass | Pass | Implementer; sequential same-agent check | 2026-12-22 | ADR-2026-12-22-01 recorded; no Quant Validator record required (no model/strategy change) |
| V08 | W6 full gate | Full workspace gate and web check/test/build pass | `tools/gate.sh`; web commands | Full gate passes | `gate passed: full with CARGO_TARGET_DIR=.../target/gate`; Rust fmt/clippy/workspace tests/rustdoc, governance all, web check/test/build pass | Pass | Implementer; sequential same-agent check | 2026-12-22 | Sequential same-agent verification, not independent |
| V09 | W6 optional composed tier | Opt-in composed tier when stack configured | `tools/test_tiers.sh composed` | Stack healthy + composed suite passes | Not run: no stack at 127.0.0.1:8080 and QR_TEST_DATABASE_URL unset | Pending | Implementer | 2026-12-22 | Opt-in; required before a release, not by the fast gate |
| V10 | Closure | Commit/push/PR/merge/board/cleanup | git status/diff review; human authorization | Only after separate human authorization | Not authorized; worktree contains the reviewed implementation only | Pending | Human | 2026-12-22 | Implementation approval does not authorize git writes |

## 10. Risks and recovery

- Determinism regression in PDF serialization (metadata, IDs, iteration order): pinned dependency/version, no XMP/date, golden fixture; rollback by reverting the crate/routes while leaving canonical evidence untouched.
- Email delivery loop on oversized PDF/manifest: fail closed with explicit error and existing claim lease/retry bounds; no partial success recorded as sent.
- Contract/parity drift: generated artifacts, parity fixtures, documentation counts regenerated together; contract check fails stale artifacts.
- Browser print layout regression: dedicated print CSS tests and three-surface e2e; Print remains isolated from PDF generation so a print defect cannot corrupt PDF bytes.
- Local atomic writes: sibling temp file + rename and cleanup on all failure paths; no partial target.

## 11. Stop conditions

- Any requirement to change canonical evidence, run digest semantics, model/strategy/execution/portfolio calculations, or external sharing scope.
- Any unapproved dependency/font/license change or need to spawn external processes/runtime font lookup.
- Any test that would need weakening, skipping, or removal to pass.
- Any git commit/push/PR/merge/release/board/cleanup request without separate explicit human authorization.
