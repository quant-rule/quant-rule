# Export & Sharing UX Remediation — Execution Plan

- Date: 2026-12-23 (UTC)
- Status: Verified
- Claim type: Problem Claim
- Workflow: [Requirements and Design](../../workflows/requirements-design.md), [Execution Plan](../../workflows/execution-plan.md), [Change Scope](../../workflows/change-scope.md), [Release and Operations](../../workflows/release-operations.md), [Recordkeeping](../../workflows/recordkeeping.md)
- Supersedes/reconciles: [2026-12-22 export-sharing refinement plan](../2026-12-22/export-sharing-ux-refinement.md)
- Baseline: `bfb6a5c3dd7ae43b1226d68dcc3db3a5e84549b0` (main after PR #1827)
- Worktree: `/home/zantgo/Proyectos/quant-rule--export-sharing-ux-remediation`
- Branch: `fix/export-sharing-ux-remediation`
- AI log: [export-sharing-ux-remediation.md](../../ai-transparency-log/2026-12-23/export-sharing-ux-remediation.md)
- Quant validation: not required — presentation/workflow refinement and verification only; no model, strategy, execution, portfolio, analytics, canonical digest, or evidence computing changes.
- Human approval: 2026-12-23 UTC instruction `aprove proceed full implementsation` approved this remediation plan and implementation.

## 1. Intent

Close the gaps left by the merged 2026-12-22 export/sharing refinement: duplicate dialog IDs, missing 44 px target enforcement on every export/email control, conflated and hidden email errors, missing error/retry test coverage, and unexecuted composed/SMTP release gates. Keep all changes presentation/test/documentation/verification-scoped; preserve backend, contract, APIs, dependencies, and evidence semantics.

## 2. Current state (at baseline `bfb6a5c3`)

- Phase 1 mockup and most Phase 2 UI exist; PR #1827 is merged.
- Previous plan was stale (`In Review`, V13 `Pending`) while its worktrees/branches were gone.
- `Dialog.svelte` hardcoded `id="dialog-title"` and `aria-labelledby="dialog-title"`; multiple dialogs coexist.
- Only main action buttons had 44 px targets; retries, dialog Close/Cancel/Send, receipt Copy, and disclosure summaries did not.
- `DocumentEmailAction.svelte` conflated preview/send failures and rendered send failures behind the open modal; send failures offered a preview retry.
- `ReportEmailReceipt.svelte` labelled the accepted notification `Email delivery receipt` although the semantics are transport acceptance only.
- `export-sharing.e2e.ts` had 5 cases and lacked error/retry, already-sent preview, SHA details, recipient fallback, unique-dialog-ID, and all-three-surface coverage.
- Compose composed and accounts/Mailpit live delivery gates were not run; `make accounts-seed ARGS=--with-runs` also did not forward `ARGS`.

## 3. Scope

Included: unique dialog title IDs; scoped 44×44 px targets for `.document-output` and `dialog.wide` controls/summaries; phase-separated preview/send errors with visible in-dialog send recovery; transport-acceptance receipt label; expanded e2e coverage; strengthened live Mailpit test; docs/changelog/AI log; old-plan reconciliation; actual Postgres/Compose/accounts-Mailpit verification.

Excluded: backend/API/contract/renderer/verification/planner/idempotency/rate-limit changes; arbitrary recipients/share links/telemetry; dependencies/tokens/fonts; test weakening; release tag/deploy; assessment worktree changes; invented issues/board items.

## 4. Decisions

- D1: Reconcile the 2026-12-22 plan as `Superseded` with forward link; preserve historical blocked facts and add dated corrective notes.
- D2: Use Svelte 5 `$props.id()` for unique `Dialog` title IDs; preserve default/wide API.
- D3: Add scoped target rules in `app.css` for `.document-output` and `dialog.wide` buttons/summaries; preserve disclosure markers and print rules.
- D4: Split email failures by phase: preview error outside dialog (`data-phase="preview"`, `Preview not available.`, `Try preview again`), send error inside open dialog (`data-phase="send"`, `Email not accepted.`, footer `Send email` retry); direct send error outside dialog offers `Try sending again`. Preserve `report-email-error`, `report-email-retry`, and all container ids.
- D5: Accepted receipt accessible name uses transport-acceptance wording.
- D6: Expand `export-sharing.e2e.ts`; update existing e2e only for deliberate copy/structure changes; strengthen `accounts-live.e2e.ts`.
- D7: Run worktree Compose/accounts gates with `ALLOW_WORKTREE_STACK=1`; seed directly with `./tools/accounts/seed.sh --with-runs`; stop task stacks before cleanup. Report Blocked honestly if environment is unavailable.
- D8: Sequential same-agent implementation/review passes are disclosed; no independent-agent claim.

## 5. Work breakdown

- W0: Preflight, worktree, commit plan, AI log, reconcile prior record.
- W1: `Dialog.svelte` unique IDs and focus restoration.
- W2: `app.css` 44 px targets for export/email surfaces and wide dialogs.
- W3: `DocumentEmailAction.svelte` / `EmailPreviewDialog.svelte` phase-specific errors and in-dialog send failure; `DocumentExportReceipt.svelte` error text stable codes; `ReportEmailReceipt.svelte` transport wording.
- W4: Expand `export-sharing.e2e.ts`, `accounts-live.e2e.ts`, and only deliberate updates elsewhere.
- W5: Docs, changelog, AI log, prior-plan reconciliation.
- W6: Run web/governance/gate/Postgres/Compose/accounts-Mailpit verification; record actual results.
- W7: Review, handoff, acceptance, authorized merge, cleanup, plan verification.

## 6. Verification

Commands and observed results are recorded in `docs/ai-transparency-log/2026-12-23/export-sharing-ux-remediation.md` and the verification table below.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | W0 plan/worktree | Approved plan committed in task worktree from recorded baseline; assessment worktrees untouched | `git log`, `git status`, `git worktree list` | Clean task worktree; plan commit exists | Plan and AI log committed as `db21b812`; worktree from `bfb6a5c3`; assessment worktrees untouched | Pass | Implementer; sequential review | 2026-12-23 | `d3d8b114`, `468234b7` follow implementation |
| V02 | W1 dialog IDs | Unique `$props.id()` title id; no duplicate dialog title ids; open dialog accessible name matches title; focus returns to trigger | `bun run check`; e2e DOM assertions | Unique ids; correct accessible name; focus restored | `Dialog.svelte` uses `$props.id()`; e2e finds unique labels/duplicate-free IDs in run/research/simulation views and focus returns to preview trigger after Escape | Pass | Implementer; sequential review | 2026-12-23 | Chromium + Firefox |
| V03 | W2 targets | Every button and details summary in `.document-output` / open `dialog.wide` ≥44×44 px at 1440/768/390/320 including retries/Close/Copy/summaries | `export-sharing.e2e.ts` computed size assertions | All pass; zero overflow | Scoped `app.css` rules; e2e computed sizes pass at 320/390/768/1440 including dialog controls and summaries | Pass | Implementer; sequential review | 2026-12-23 | Chromium + Firefox |
| V04 | W3 preview error | Preview failure shows outside alert `data-phase="preview"`, `Preview not available.`, code, `Try preview again`; no dialog/receipt; retry succeeds | e2e preview-failure test | Correct phase/copy/retry; no false success | Preview failure test passes: outside alert, code `mail.transport_unavailable`, retry opens dialog with no send call | Pass | Implementer; sequential review | 2026-12-23 | No receipt on failure |
| V05 | W3 send error | Send failure keeps dialog open with inside-dialog alert `data-phase="send"`, `Email not accepted.`, no receipt; footer `Send email` re-enabled retry succeeds once; direct send failure outside with `Try sending again` | e2e send-failure tests + call count | Error visible in dialog; retry closes to accepted receipt; no duplicate dispatch | Both inside-dialog send failure and direct-send failure tests pass; one error element, no receipt until retry; send call count increments only on retry and succeeds once | Pass | Implementer; sequential review | 2026-12-23 | Fixes hidden error defect |
| V06 | W3 already-sent/receipt semantics | Already-sent warning and disabled `Already accepted` send; accepted receipt accessible label uses transport-acceptance wording | e2e already-sent and receipt assertions | Correct states and labels | Warning visible; Send disabled with `Already accepted`; receipt region named `Email transport acceptance receipt`; zero send calls | Pass | Implementer; sequential review | 2026-12-23 | Preserved existing ids |
| V07 | W3 attachment audit/fallback | Counts, rows, omission reasons, SHA details disclosure, size/10 MiB, collapsible body, read-only copy; verified recipient and fallback copy | `export-sharing.e2e.ts` | All fields/ids present; fallback works; no API change | Counts, 4 rows, omission reason, SHA-256 details, size, body, read-only copy and fallback wording all asserted; no `reportEmail.ts` API change | Pass | Implementer; sequential review | 2026-12-23 | No recipient field added |
| V08 | W4 all surfaces/print | All three document surfaces share surface hierarchy and preview/send behavior; print remains clean for all three; visual snapshots deliberate | Expanded e2e + print tests + visual | All pass; no leaked chrome/actions | Run report, research comparison, simulation review surface tests pass; print suite 5 passed Chromium+Firefox; visual passes with no snapshot updates | Pass | Implementer; sequential review | 2026-12-23 | Visual unchanged |
| V09 | W4 keyboard/a11y | Dialog role/name, Escape/Close/Cancel, focus returns to trigger, no unnamed buttons/positive tabindex | e2e a11y tests | All pass | Dialog accessible name verified, Escape closes and focus returns; buttons named; full visual a11y test passes | Pass | Implementer; sequential review | 2026-12-23 | Unique IDs checked in all views |
| V10 | W4 responsive/scroll | 1440/768/390/320 zero page/surface/dialog overflow; short viewport keeps header/footer visible while body scrolls | e2e viewport/scroll tests | All pass | Viewport tests pass at 320/390/768/1440 in Chromium and Firefox; 390×520 short-viewport scroll keeps footer fixed and header visible | Pass | Implementer; sequential review | 2026-12-23 | — |
| V11 | W4 live test code | Live test asserts preview no-dispatch, one PDF-attached Mailpit message, repeat no new message; direct seed `--with-runs` | Code review + live gate run | Assertions pass in live gate | `accounts-live.e2e.ts` serialized with cooldown retry; preview no-dispatch, one fresh PDF-attached message, repeat unchanged; direct `seed.sh --with-runs` used | Pass | Implementer; sequential review | 2026-12-23 | Fresh accounts stack |
| V12 | W5 docs/records | Manual 10/17, architecture client, README, changelog, AI log, prior plan `Superseded` note current | Diff + `governance check --all` | Docs accurate; records honest | Docs/manual/architecture/README/changelog/AI log updated; prior plan marked `Superseded` with reconciliation note; `governance check ok` | Pass | Implementer; sequential review | 2026-12-23 | No stale copy found |
| V13 | W6 web checks | `bun install --frozen-lockfile`, `bun run check`, `bun test`, `bun run build` pass | Commands | Zero errors/warnings; all unit tests pass; build succeeds | Frozen install okay; svelte-check 0 errors/0 warnings; 364 tests pass (9,678 expects); build succeeded (chunk warning only) | Pass | Implementer; sequential review | 2026-12-23 | No dependency/lock change |
| V14 | W6 e2e/visual | Targeted Chromium+Firefox suites and visual suite pass | Playwright commands | All pass; expected skips only | Chromium export-sharing 14 pass; targeted Chromium suites 71 pass; Firefox targeted 65 pass; full Chromium gate 212 pass, 2 accounts-live skipped without env; visual included | Pass | Implementer; sequential review | 2026-12-23 | Accounts live run separately |
| V15 | W6 contract/gate | Contract/parity/governance pass; counts unchanged; scoped gate passes web mode; diff has only approved files | contract check, check --all, parity tests, gate plan, gate.sh, git diff | All pass; no contract/backend/dependency change | `contract ok: 111 commands, 161 views, 50 errors`; governance ok; shell client_parity 5 pass + command_surface 4 pass; gate plan web; `tools/gate.sh --changed bfb6a5c3..HEAD` web passed; diff only approved web/docs files | Pass | Implementer; sequential review | 2026-12-23 | Contract unchanged |
| V16 | W6 Postgres gate | `tools/postgres_composed.sh` passes 17 targets + role checks | Script output | Pass | `postgres tier: 17 targets passed against a disposable Postgres`; four-database role checks pass | Pass | Implementer; sequential review | 2026-12-23 | Disposable Postgres |
| V17 | W6 composed gate | Compose stack starts safely; `tools/test_tiers.sh composed` passes; stack stopped | `ALLOW_WORKTREE_STACK=1 make up`, `tools/test_tiers.sh composed`, `make down` | Gateway/version/queue/quorum/v4/v5 pass; output recorded | First up failed on stale main volume credential mismatch; reset disposable `quantrule` project volumes, `make up` reached `QuantRule v2.4.1 ready`; composed passed gateway health, queue isolation, quorum/DLQ, v4/v5 parity; `make down` cleared stack | Pass | Implementer; sequential review | 2026-12-23 | Dev volumes reset; stack cleaned |
| V18 | W6 SMTP/Mailpit gate | Accounts stack + direct `seed.sh --with-runs` + smoke + `make accounts-e2e`; live test passes with one PDF message and no duplicate; stack stopped | Section 8 accounts commands | Pass; Mailpit count +1 then unchanged | Reset disposable accounts volumes; `make accounts` reachable; direct seed --with-runs; smoke 17/0; auth e2e 7 pass; live accounts 2 pass; Mailpit query showed 1 report message for alice, 3 sign-in messages, no duplicate; `accounts-down` cleared stack | Pass | Implementer; sequential review | 2026-12-23 | No fake pass |
| V19 | W6 security/scope review | No new recipient/API/PII/logging; preview read-only; transport wording; errors expose no secrets; scope exact | Sequential reviewer pass + diff/grep | No open findings | Sequential same-agent review: presentation/test/docs only; no new API/recipient/telemetry; preview read-only; receipt wording transport-only; errors show stable code/message; no secrets | Pass | Sequential same-agent review | 2026-12-23 | Not independent-agent review |
| V20 | W7 closure | Every row Pass or human Accepted risk; human acceptance recorded; worktree check and cleanup complete if merged; plan Verified | Checklist, git/worktree evidence | Complete and honest | PR #1828 merged as `5666f6b9`; human approval `aprove proceed` accepted; task worktree `quant-rule--export-sharing-ux-remediation` had generated blockers removed, `worktree check` reported clean with no containers, then worktree and local/remote `fix/export-sharing-ux-remediation` branches were removed; no board item existed; closure recorded on main | Pass | Human acceptance; implementer closure | 2026-12-23 | Cleanup complete before closure record |

## Final green criteria

Complete only when every required row is `Pass` (or human-approved `Accepted risk` not covering an unrun release gate), docs/records are current, and authorized merge/cleanup is complete. `Blocked` gates remain visible and prevent claiming full completion.
