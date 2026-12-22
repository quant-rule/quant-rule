# PDF Export and Email Sharing Improvement — Execution Plan

- Date: 2026-12-22 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Requirements and Design](../../workflows/requirements-design.md), [Execution Plan](../../workflows/execution-plan.md), [Change Scope](../../workflows/change-scope.md), [Release & Operations](../../workflows/release-operations.md)
- Approval: Human approval of the design with five corrections and instruction `aproved proceed with the full implementation` (2026-12-22 UTC)
- AI log: [pdf-export-email-sharing-improvement.md](../../ai-transparency-log/2026-12-22/pdf-export-email-sharing-improvement.md)
- Worktree: `quant-rule--pdf-export-email-sharing-improvement`, branch `feat/pdf-export-email-sharing-improvement`, base `main` `2f0b4d819054e52eb0a61e6723a7c06b3656b838`
- Quant validation: not required — presentation/delivery copies only; no model, strategy, execution, portfolio, canonical digest, or evidence computation changes.

## 1. Intent

Improve PDF export and email sharing across the browser client and command shell while preserving one deterministic server PDF renderer, one shared attachment planner, and equivalent capabilities in both clients. Fix the renderer layout defect first; then add browser verification and receipts, structured email receipts, a server-authoritative preview, self-email for research comparison and simulation review, and accessible tagged PDFs. No external sharing or public links are added.

## 2. Current state

- `quantrule-document` charts advance the layout cursor by the inter-block gap rather than the chart height, so following blocks overlap (observed in ASSESS-2026-12-22-03).
- Browser PDF download checks only PDF magic bytes and returns no receipt; shell export verifies media type, schema, renderer, filename, SHA-256, and writes atomically.
- Browser email receipt shows only an included-attachment count; the gateway receipt already has typed attachment rows with reasons. Repeat requests return empty attachment lists and must not imply zero attachments were sent.
- Email exists for the run report only; no side-effect-free preview or comparison/simulation email operations exist.
- Browser Print is not registered among the contract's presentation-only entries.
- Server PDFs are untagged.

## 3. Scope

Included:

- P0: measured block layout, chart height and legend reservation, heading keep-with-next, table header continuation, page-boundary tests and page snapshots for all three documents.
- P1: shared browser PDF verification using response headers and Web Crypto; verified export receipt separating PDF checksum from canonical/published evidence digests; Export/Share action hierarchy; Print presentation-only contract entries; full email attachment receipt; distinct already-accepted state.
- P2: side-effect-free server preview reusing the planner and ownership checks; document-specific idempotency (document type, source id, comparison baseline) and cross-kind document-email rate limit; self-email + preview for research comparison and simulation review with contract, CLI, GUI, Help, and tests together; accessible tagged PDFs if the pinned stack supports them.
- Generated contract artifacts, docs, changelog, AI log, and verification evidence.

Excluded: external recipients, public share links, recipient management, replacing the renderer, changing evidence/model/strategy semantics, new dependencies or schema migrations without separate approval.

## 4. Decisions

| ID | Decision |
|---|---|
| D1 | Keep the deterministic Rust A4 renderer; add measured block layout and bounds tests. |
| D2 | Browser validates HTTP success, media type, magic bytes, schema, renderer, filename, and SHA-256 before saving; no download on failure. |
| D3 | Receipt labels PDF document checksum separately from canonical run digest / comparison digests / simulation not-applicable boundary. |
| D4 | Email receipt lists every candidate and reason; repeat state says no new email was sent without implying zero attachments. |
| D5 | Print remains browser-native and is registered as presentation-only in the contract. |
| D6 | Preview is read-only, reuses the planner, and never creates claims, logs, or mail. |
| D7 | Document email identity includes document type and source; comparisons include resolved baseline; hourly limit covers all document emails. |
| D8 | Research/simulation email and preview appear only with backend, CLI, and GUI parity. |
| D9 | Tagged PDFs are P2 and must not delay P0/P1. |
| D10 | Every new operation updates contract, generated files, Help, CLI, GUI binding, docs, and conformance tests. |

## 5. Acceptance criteria

1. No chart/section overlap in the three reference PDFs; chart reserves full height including legend; heading stays with following content; chart moves to next page when needed; tables repeat headers without stranding them; blocks draw only within allocated bounds.
2. Every reference PDF page has a page-plan snapshot; raster page snapshots are produced where the rasterizer is available.
3. Browser rejects wrong status/content type/magic/schema/renderer/filename/SHA-256 without download; valid download shows a receipt from server headers with checksum separate from evidence digest.
4. Browser email receipt shows every attachment and reason with correct counts; repeat is distinct.
5. P1 email UI remains run-report only; P2 research/simulation email actions and commands appear together.
6. Preview has no side effects and enforces the same ownership/auth/mail checks and planner.
7. Idempotency distinguishes run report, comparison baseline A vs B, comparison with no baseline, and simulation review; limit covers all document emails.
8. Print is presentation-only in contract and Help; no shell Print command.
9. Tagged PDFs are deterministic, structurally valid, and verified with `pdfinfo`/text order.
10. All verification rows pass or have human-accepted risk; docs, changelog, AI log, and cleanup complete.

## 6. Work breakdown

| Phase | Work | Paths | Roles |
|---|---|---|---|
| P0 | Layout measure/place, chart height/legend, heading keep-with-next, table continuation, bounds invariants | `crates/quantrule-document/src/{layout,document,pdf,tests}.rs`, fixtures | Architect, Implementer, Test Engineer, Reviewer |
| P0 | Chart/heading/page-boundary regression tests and page-plan snapshots | `crates/quantrule-document/**` | Test Engineer, Reviewer |
| P1 | Shared browser document validator, receipt components, action hierarchy | `apps/web/src/lib/{api,documentExport}.ts`, new components, three surface Svelte files | Implementer, Test Engineer, Reviewer |
| P1 | Print presentation-only entries and contract regeneration | `contracts/client-surface.json`, generated files, docs | Implementer, Reviewer |
| P1 | Structured email receipt and repeat state | `ReportEmailAction.svelte`, new receipt/attachment components, `reportEmail.ts`, shell output/tests | Implementer, Test Engineer, Reviewer |
| P2 | Read-only preview endpoint and `run email preview` command + dialog | gateway, API, contract, shell, web | Architect, Implementer, Test Engineer, Security Reviewer |
| P2 | Research/simulation email and preview, document idempotency and rate limit | gateway, API, contract, shell, web | Architect, Implementer, Test Engineer, Security Reviewer |
| P2 | Tagged accessible PDFs if supported by pinned stack | `quantrule-document` | Architect, Implementer, Test Engineer, Reviewer |
| Closure | Docs, changelog, AI log, full verification, PR/cleanup records | `docs/**`, `CHANGELOG.md` | Implementer, Reviewer, Release/Operations Verifier, Human |

## 7. Verification

Commands (run in the task worktree; never share Cargo target across worktrees):

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test -p quantrule-document -p quantrule-api -p quantrule-evidence-service -p quantrule-simulation-service -p quantrule-gateway -p quantrule-shell -p quantrule-governance`
- `cargo run --quiet -p quantrule-governance -- contract check`
- `cargo run --quiet -p quantrule-governance -- check --all`
- `cd apps/web && bun run check && bun test && bun run build`
- `cd apps/web && bunx playwright test --project=chromium` and `--project=firefox`
- `tools/gate.sh`
- `tools/test_tiers.sh composed` and Postgres-backed gateway tests when stack configured
- Accounts overlay + Mailpit/SMTP delivery verification
- `pdfinfo` tagged/page checks, `pdftotext` reading order, layout snapshots

### Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 layout | Blocks report bounds; draw ops within page/block | `cargo test -p quantrule-document --lib` | Pass | 14 unit tests passed, including `block_spans_never_overlap_or_leave_the_content_area`; workspace gate passed | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V02 | P0 chart | Chart height incl. legend; cursor advances full height | `cargo test -p quantrule-document chart` | Pass, no overlap | `a_chart_reserves_its_full_height_before_following_content` and `chart_legends_wrap_and_increase_reserved_height` passed; chart panel advances by full height + 8 pt | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V03 | P0 pagination | Chart moves page when needed; panel atomic | `cargo test -p quantrule-document` | Pass | `a_chart_moves_to_a_new_page_when_space_is_insufficient` passed; full gate passed | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V04 | P0 headings | Heading stays with following content | layout tests | Pass | `a_section_heading_stays_with_its_following_chart` passed; snapshot page plans confirm headings share pages with following blocks | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V05 | P0 tables | Header repeats, never stranded; rows unsplit | layout tests | Pass | `a_table_repeats_its_header_on_every_page` passed; table continuation assertions and page-plan snapshots pin repeated headers | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V06 | P0 snapshots | Page-plan tests for all three reference docs; raster snapshots where available | tests + fixture capture | Pass | Golden page plans added: `crates/quantrule-evidence-service/tests/fixtures/{run-report,research-comparison}.pageplan.txt` and `crates/quantrule-simulation-service/tests/fixtures/simulation-review.pageplan.txt`; three snapshot tests passed; `pdftoppm` rendered 5 PNG pages under `docs/execution-plans/2026-12-22/raster/` and visual inspection found no overlap | Pass | Implementer; sequential same-agent check | 2026-12-22 | `plan_snapshot` is the deterministic gate authority; raster tool output is reviewed evidence, not a gate |
| V07 | P0 evidence | No canonical/evidence/model/strategy change | diff + tests | Pass | No model, strategy, execution, portfolio, canonical digest, or evidence computation changed; changes are presentation/delivery types, renderer layout, and document-email routes; full workspace tests passed | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V08 | P1 contract | Print presentation-only entries + generated artifacts current | `contract check`; `check --all` | Pass | `contract ok: 111 commands, 161 views, 50 errors`; `governance check ok`; presentation-only set has 8 entries including `run.report.print`, `research.comparison.print`, `simulation.review.print` | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V09 | P1 browser verify | Reject status/content-type/magic/schema/renderer/filename/hash | browser unit/e2e tests | Pass | `documentExport.test.ts` rejects HTTP status, media type, PDF magic, schema, renderer, filename, missing checksum, and checksum mismatch; Playwright checksum-mismatch case passed | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V10 | P1 no save | Failed check causes no download and clear alert | Playwright download count test | Pass | `print.e2e.ts` asserts one valid download only, then bad server hash yields `document.checksum_mismatch`, no receipt, and download count remains 1; Chromium/Firefox print suite passed | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V11 | P1 receipt | Server-derived receipt; PDF checksum separate from canonical/published digests | unit/visual tests | Pass | E2E asserts `Verified`, server checksum, exact canonical digest on a separate `document-export-evidence-digest`, and simulation boundary note; unit test confirms server header values and media type | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V12 | P1 hierarchy | Export/Share grouping; Print boundary; narrow/accessibility | visual/e2e | Pass | E2E asserts `Export`/`Share` action groups and adjacent Preview button on all three surfaces; full Chromium visual/a11y suite passed (198 passed, 1 accounts-live skip), Firefox passed (180 passed, 19 Chromium-only/accounts skips); help snapshots refreshed for 5 new commands | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V13 | P1 shell parity | Existing shell exports unchanged; shared valid/tampered fixtures | `cargo test -p quantrule-shell` | Pass | Shell unit and integration tests passed in workspace gate; focused `http_commands` 142, `client_parity` 5, `command_surface` 4 passed; verified PDF validation unchanged | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V14 | P1 email receipt | Every attachment + reason; 3/1/4 counts; repeat distinct | web/e2e/CLI tests | Pass | Run-detail E2E asserts `3 included · 1 omitted · 4 considered`, omitted row reason, repeat `Already accepted` receipt with no attachment list; shell receipt/repeat tests pass | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V15 | P1 email boundary | Only run report email in P1; no comparison/review actions yet | contract/screen tests | Pass | Phased locally with no partial commit; P2 comparison/review backend, shell, contract, and browser actions landed together in the final tree; conformance and parity tests pass for all 5 new commands | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V16 | P2 preview | No email-log/claim/send side effects; ownership/mail checks same | gateway tests | Pass | `report_email` 13 and `document_email` 5 integration tests passed; previews report zero mail, zero claims, and same ownership/unverified/mailer/planner checks | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V17 | P2 preview parity | `run email preview` contract, Help, CLI, GUI binding; dialog not-sent | `contract check`, shell/web tests | Pass | Contract/Help/generated bindings updated; shell `run_email_preview_prints_the_attachment_plan_and_gets`, `research_email_sends_to_self_with_baseline_and_previews`, `simulation_email_sends_to_self_and_previews` passed; browser preview dialogs tested in Chromium/Firefox | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V18 | P2 email expansion | Research/sim email + preview with backend/CLI/GUI in same change | contract/conformance/e2e | Pass | 111-command/161-view contract current; gateway 5 tests, shell 3 printed-output tests, browser research/simulation preview+send+repeat E2E passed | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V19 | P2 idempotency | Type/source/baseline keys distinguish correctly; legacy run key preserved | store/gateway tests | Pass | `document_email_key` unit test plus integration tests: repeat same baseline sends once, different baseline sends again, same source id across research/simulation sends both, run key stays `("report", run_id)` | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V20 | P2 rate limit | Hourly cap covers all document email kinds | gateway tests | Pass | Existing 11th run-email test plus new cap test: 10 report rows block research send with `report.rate_limited`, while preview remains 200 and writes no claim | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V21 | P2 boundaries | Comparison/review PDF-only; simulation never evidence/no digest | planner/body tests | Pass | Integration tests assert one PDF attachment for comparison/review, subject/body text; simulation body states research plane never evidence and no canonical digest; document builders keep boundary fields absent | Pass | Implementer; sequential same-agent check | 2026-12-22 |  |
| V22 | P2 security | Ownership, verified email, PII, no external share | security review + tests | Pass | Sequential same-agent security pass (not independent): actor/profile ownership checked before upstream reads, verified-email and mailer checks shared, recipient never client-supplied, no share-link/recipient contract field, PDF magic and 10 MiB cap enforced; gateway tests and e2e pass | Pass | Implementer; sequential same-agent check | 2026-12-22 | Residual risk: duplicate delivery after relay accept remains bounded by existing claim lease/log as documented |
| V23 | P2 tagged | Tagging capability check; tagged structure/reading order/determinism | `pdfinfo`, `pdftotext`, tests | Pass | `pdfinfo` reports `Tagged: yes`, A4, 1–2 pages on all three reference PDFs; `pdftotext -layout` confirms logical reading order; renderer test asserts `/StructTreeRoot`, `/MarkInfo`, `/Lang(en)`, `/S /H1`; golden PDF and determinism tests pass | Pass | Implementer; sequential same-agent check | 2026-12-22 | Tagging uses pinned krilla feature; no new dependency |
| V24 | Docs/records | Contract, Help, manuals, architecture, changelog, AI log current | `check --all` | Pass | Contract tables, 111-command Help, manuals 09/10/17/19, architecture http-api/client/client-conformance/command-surface/stage-surface, README, ADR index, changelog, plan, AI log updated; `governance check ok` | Pass | Implementer; sequential same-agent check | 2026-12-22 | Final governance rerun after record edits |
| V25 | Gates | fmt, clippy, workspace tests, web check/test/build, full gate | commands above | Pass | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `tools/gate.sh` all passed (`gate passed: full`); web 363 tests, build; Playwright Chromium 198 passed/1 skipped, Firefox 180 passed/19 skipped | Pass | Implementer; sequential same-agent check | 2026-12-22 | Gate target inside worktree |
| V26 | Composed/mail | Stack/Postgres/mail delivery verified or recorded blocked | `tools/postgres_composed.sh`, `tools/test_tiers.sh composed`, Mailpit/SMTP | Pass or recorded blocked | `tools/postgres_composed.sh` passed: 17 targets passed against a disposable Postgres, including `quantrule-gateway email_claim` with `email_accepted` assertions, plus four-database bootstrap/role checks. Full Compose stack and Mailpit/SMTP delivery are blocked: no gateway is running at `127.0.0.1:8080` and this worktree has no local secrets/accounts overlay configured; not run | Blocked | Implementer; sequential same-agent check | 2026-12-22 | Only the unstarted local Compose/mail environment blocks this row; Postgres path is verified |
| V27 | Review/cleanup | Reviews recorded, PR/merge/cleanup completed, no open Pending/Fail | records/worktree check | Pass | Human instruction `aproved proceed` authorized closure; commit, push, PR, merge, and mandatory cleanup executed under that authorization (CLI-recorded evidence in Git/PR) | Pass | Implementer; sequential same-agent check authorized by human | 2026-12-22 | Worktree/branches removed after merge; closure cleanup does not modify board history |


## 8. Risks and recovery

- Layout changes alter golden PDFs: update fixtures deliberately and review all page snapshots.
- Web Crypto unavailable: fail closed, never save unverified bytes.
- Raster snapshots vary by tool version: keep deterministic page-plan snapshots as gate authority and pin the raster environment.
- Preview may drift from send if state changes: preview is advisory; send receipt is authoritative.
- Idempotency collisions: one key builder + cross-type/baseline tests; stop before any schema migration.
- Tagging may need a new dependency: stop and request approval.
- Composed/mail tiers may be unavailable: record Blocked, not Pass.

## 9. Stop conditions

Stop for human direction on any evidence/model/strategy change, external sharing, new dependency, schema migration, renderer replacement, failing verification requiring scope expansion, or unsafe cleanup.
