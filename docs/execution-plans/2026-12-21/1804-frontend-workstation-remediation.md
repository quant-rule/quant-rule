# Frontend Workstation Remediation — 2026-12-21

- Date: 2026-12-21 (UTC)
- Status: Verified
- Baseline: `main` at `59307c8c`
- Pull request: [#1809](https://github.com/quant-rule/quant-rule/pull/1809); merge commit `2206d7d8`
- Issue: [#1804](https://github.com/quant-rule/quant-rule/issues/1804); sub-issues [#1805](https://github.com/quant-rule/quant-rule/issues/1805), [#1806](https://github.com/quant-rule/quant-rule/issues/1806), [#1807](https://github.com/quant-rule/quant-rule/issues/1807), [#1808](https://github.com/quant-rule/quant-rule/issues/1808)
- Claim type: `Behaviour Claim`
- Workflow: Requirements & Design → Execution Plan → Verification → Recordkeeping
- AI log: [`docs/ai-transparency-log/2026-12-21/1804-frontend-workstation-remediation.md`](../../ai-transparency-log/2026-12-21/1804-frontend-workstation-remediation.md)
- Owner: Planner (plan), Implementation Agent (implementation), Test Engineer/Reviewer (verification), Human (approval and acceptance)
- Quant validation: not applicable — presentation-only change; no model, strategy, execution, portfolio, analytics, or signal output changed.

## Intent

Remediate the senior frontend diagnosis with a context-first research dashboard, one dark theme-invariant chart palette across browser charts and standalone exports, persistent run context across run-record tabs, verified responsive layouts, and discoverable simulation chart focus/shortcuts/readout, while preserving the 104-command CLI/GUI contract and brutalist design language.

## Current State

- `main` at `59307c8c`; the prior assessment branch `docs/frontend-assessment` is stale relative to `main` and was left untouched.
- Dashboard rendered 12 equal KPI tiles and buried context; ratio formatting differed from Analysis; no retry path existed.
- Chart tokens differed by theme and canonical run/simulation SVG exports, interactive exports, and the shell gallery were light or unstyled.
- Run detail did not keep period/config/model context across tabs.
- Responsive tests covered only 1280/390 with no document-overflow assertion.
- Simulation chart keyboard support existed but had no visible focus action, shortcut legend, or pointer-independent empty readout.

## Scope

### Included

- Theme-invariant dark chart tokens, chart text roles, and standalone dark exports in browser, Rust research/simulation renderers, interactive export, and shell gallery.
- Context-first dashboard sections 01–05, paired return/drawdown, four groups covering all 12 headline metrics, accessible definitions/reasons, evidence ordering, monthly returns, robustness, investigation actions, and loading/empty/error/unavailable states.
- Shared `RunContextStrip` on the dashboard and above every run-detail tab, built only from published responses with `not published` fallbacks.
- Responsive shell/dashboard/run-detail/chart fixes and no page-level horizontal overflow at 390, 768, 1024, and 1440 px.
- Simulation chart `Focus chart`, visible shortcut legend, and pointer-independent bar/date/OHLC readout.
- Contract/panel-guide/manual/design updates, generated contract refresh, changelog, and AI log.

### Excluded

- No model, strategy, execution, portfolio, analytics, metric, or backtest calculation change.
- No new API route, server read-model, schema migration, dependency, or command.
- No release, tag, deployment, external assessment, or historical-assessment rewrite.
- No merge, push, PR, or commit without the human authorization gates; worktree/branch cleanup remains pending after merge.

## Assumptions and Uncertainty

- Instrument, timeframe, strategy, and portfolio fields are shown only when existing published config/run responses carry explicit values; otherwise the strip says `not published`.
- A fully populated context for every legacy run would require a server read-model contract decision and is outside this change.
- Chromium owns visual snapshots; Firefox verifies behaviour and cross-browser e2e. Browser tests mock the gateway; Rust route tests verify real server SVG bytes.
- No new accessibility dependency was added; checks use native semantics, keyboard, contrast, and layout assertions.

## Decisions

| ID | Decision | Consequence / approval |
|---|---|---|
| D1 | Context-first numbered dashboard hierarchy. | Changes HTML, tests, docs, snapshots. Approved. |
| D2 | One theme-invariant dark chart palette across inline, server, standalone, and shell exports. | Touches Rust renderers, golden fixtures, and shell gallery; full gate. Approved. |
| D3 | Published-only context with `not published` fallback; optional reads fail independently. | Avoids inference and API expansion. Approved. |
| D4 | Four sub-issues under one parent. | Implemented together in one local worktree; separate PR split remains a review/record action. |
| D5 | No accessibility dependency; native semantics and targeted assertions. | UI-only; no dependency addition. Approved. |
| D6 | Internal horizontal scroll for charts at narrow widths with persistent readout. | No page overflow; chart labels remain legible. Approved. |

## Acceptance Criteria

- Dashboard context, paired return/drawdown, all 12 grouped metrics, definitions, reasons, evidence, and actions are present and values match Analysis.
- Every chart plot/wrapper/export/gallery is dark in both themes and exports are standalone readable.
- Shared run context persists across every run tab and missing fields are explicit.
- All 16 screens have no page-level overflow at 390/768/1024/1440; key dashboard snapshots cover four widths and two themes.
- Simulation chart focus, shortcuts, and readout are visible, keyboard accessible, and regression-tested.
- Contract, docs, changelog, AI log, tests, gates, and review/cleanup records are updated without weakening tests.

## Work Breakdown

| Phase | Work | Owner / paths | Status |
|---|---|---|---|
| P0 | Plan, issues #1804–#1808, worktree, baseline, AI log | Orchestrator; `docs/execution-plans/`, `docs/ai-transparency-log/` | Done locally |
| S1 | Dark chart tokens and exports | Implementation/Test; `app.css`, chart components, `chart/export.ts`, `quantrule-research/src/chart.rs`, `quantrule-simulation/src/svg.rs`, `dispatch/run.rs`, fixtures | Done locally |
| S2 | Context-first dashboard and shared context strip | Implementation/Test; `dashboard.ts`, `DashboardMetrics.svelte`, `RunContextStrip.svelte`, `DashboardPanel.svelte`, `RunDetail.svelte`, `RunAnalysisPanel.svelte` | Done locally |
| S3 | Responsive workstation and accessibility states | Implementation/Test; `App.svelte`, `app.css`, panels/charts, e2e visual/responsive/overflow tests | Done locally |
| S4 | Simulation chart focus/shortcut/readout discovery | Implementation/Test; `SimulationChart.svelte`, simulation e2e and manual | Done locally |
| P5 | Docs/contract/changelog/AI log and final gates | Orchestrator/Test; `contracts/`, generated clients, design/manual, `CHANGELOG.md` | In progress |

## Verification

Commands run from the task worktree unless noted. Observed on 2026-12-21:

- `cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build` — check 0 errors/warnings; 351 unit tests passed.
- `cd apps/web && bun run e2e` — 186 passed, 1 skipped (live accounts test), after fixing the help search assertion.
- `cd apps/web && bunx playwright test --project=firefox` — 169 passed, 18 skipped (existing visual/layout skips in Firefox), including new focus/context/help tests.
- `cargo test --workspace --no-fail-fast` — passed; Postgres-only integration tests remain ignored without `QR_TEST_DATABASE_URL`, as before.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` — passed.
- `cargo run --quiet -p quantrule-governance -- contract generate --write` — regenerated client contract artifacts; command count remains 104.
- `tools/gate.sh` — `gate passed: full`; `contract check` — `contract ok: 104 commands, 158 views, 49 errors`; `check --all` — `governance check ok`.
- PR #1809 CI: `plan_and_check`, `rust`, `web`, `web-e2e`, `web-cross-browser`, and `gate` all green; merged as `2206d7d8`.
- Worktree cleanup: generated artifacts removed, `qr-governance worktree check` returned `status: clean`, then the task worktree and local/remote branch were removed; issues #1804–#1808 and PR #1809 are `Done`/`Closed` with Closed date 2026-12-21.
- Verification limitations: no composed/multi-host/HA tier was run (no service/schema/deployment path changed); browser e2e mocks the gateway and does not prove live deployment behaviour. Review/verification was a sequential same-agent pass disclosed as not independent; the human approved proceeding.

## Risks and Recovery

- Chart export bytes and golden fixtures intentionally changed colour/style only; geometry and deterministic ordering remain unchanged. Restore by reverting the palette constants and regenerating fixtures deliberately.
- Optional context/config reads can fail independently; the strip shows an error and retry while the dashboard remains usable.
- Visual snapshots changed intentionally for dashboard-wide, operations-narrow, and the new eight dashboard width/theme captures; inspect diffs before merging.
- A wrong cleanup or forced branch removal is prohibited; use `qr-governance worktree check` and archive local data if reported.

## Stop Conditions

Stop and request human direction if a context field requires a new server read-model, a dependency/API/schema change appears necessary, a model/strategy result changes, a test must be weakened, or PR/merge/cleanup authorization is required. Review/merge/cleanup are not performed by this local implementation.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P0-01 | Plan and issues | Plan saved; issues #1804–#1808 created with claim type and board fields. | Files and GitHub issue links. | Records exist and match scope. | Plan saved; issues #1804–#1808 created. | Pass | Implementer | 2026-12-21 | Sequential role pass; not independent. |
| P0-02 | Dedicated worktree | Work on a branch based on fresh `main`; stale assessment worktree untouched. | `git worktree list`; branch `feat/frontend-workstation-remediation`. | Dedicated worktree exists. | Worktree `quant-rule--frontend-workstation` exists from `59307c8c`. | Pass | Implementer | 2026-12-21 | — |
| S1-01 | Chart token contract | Chart surface/text/muted/faint and series tokens are dark and identical in both themes; no chart-paper role; contract list updated. | `bun test src/lib/tokens.test.ts src/lib/chartTheme.test.ts`; governance token check. | Token tests pass; no light chart override. | 11 focused tests passed; tokens/chartTheme tests passed. | Pass | Implementer | 2026-12-21 | Contrast pairs checked in tokens suite. |
| S1-02 | Browser inline charts | Inline charts, legends, wrappers use dark chart tokens. | `bun test`; dashboard e2e computed-style assertion. | Chart surface resolves dark in both themes. | `--chart-surface` `#0f0f0f`; wrapper background `rgb(15, 15, 15)` in both themes. | Pass | Implementer | 2026-12-21 | — |
| S1-03 | Server run SVG | `quantrule-research` chart export carries dark palette and deterministic bytes. | `cargo test -p quantrule-research chart`. | Dark palette test passes; no old paper constant. | 5 chart tests passed, including dark palette. | Pass | Implementer | 2026-12-21 | — |
| S1-04 | Simulation SVG | Canonical simulation SVG embeds dark style and golden updates. | `cargo test -p quantrule-simulation svg`. | Embedded style/golden tests pass. | 7 svg tests passed including dark style. | Pass | Implementer | 2026-12-21 | Golden fixture updated deliberately. |
| S1-05 | Standalone/gallery exports | Interactive export embeds palette; shell gallery HTML dark. | `bun test src/lib/chart/export.test.ts`; shell tests. | Theme styles embedded; gallery dark. | Export theme tests passed; shell tests passed in workspace run. | Pass | Implementer | 2026-12-21 | — |
| S1-06 | Chart regression | No relevant test removed or weakened; fixtures reviewed. | `cargo test --workspace --no-fail-fast`; `bun test`. | All pass. | Workspace tests and 351 web tests passed. | Pass | Implementer | 2026-12-21 | Existing ignored Postgres-only tests unchanged. |
| S2-01 | Dashboard helpers | 12 metric IDs across 4 groups exactly once; shared formatter; published-only context extraction. | `bun test src/lib/dashboard.test.ts`. | Group/format/context tests pass. | Tests passed. | Pass | Implementer | 2026-12-21 | — |
| S2-02 | Context strip | Core and optional context render; missing fields show `not published`; optional failures isolated. | Unit tests; dashboard/run-detail e2e. | Missing fields never inferred; retries visible. | Unit and e2e assertions passed. | Pass | Implementer | 2026-12-21 | — |
| S2-03 | Dashboard hierarchy | Sections 01–05, paired return/drawdown, grouped 12 metrics, definitions, evidence order, actions. | `bunx playwright test e2e/dashboard-data.e2e.ts --project=chromium`. | All assertions pass. | Passed in Chromium and Firefox; dashboard snapshots captured 4 widths × 2 themes. | Pass | Implementer | 2026-12-21 | — |
| S2-04 | Context persistence | Context strip stays visible above all 7 run tabs. | `bunx playwright test e2e/run-detail.e2e.ts`. | Context unchanged across tabs. | New test passed in Chromium and Firefox; full run-detail suite passed. | Pass | Implementer | 2026-12-21 | — |
| S2-05 | Contract/docs | Panel specs and manual updated; generated contract refreshed; 104 commands unchanged. | `cargo run --quiet -p quantrule-governance -- contract check`; generated diff. | Contract check passes, 104 commands. | `contract ok: 104 commands, 158 views, 49 errors`. | Pass | Implementer | 2026-12-21 | Generated contract artifacts refreshed. |
| S3-01 | Responsive shell/dashboard | No page-level horizontal overflow at 390/768/1024/1440; targets visible/wrapped. | `bunx playwright test e2e/visual.e2e.ts -g "no screen pushes"`; dashboard overflow loop. | Zero unexpected overflow. | Responsive overflow test passed across all 16 screens and dashboard loop. | Pass | Implementer | 2026-12-21 | Internal chart/table scroll allowed. |
| S3-02 | Responsive visuals | Intended snapshots refreshed; dashboard four widths × two themes. | `bunx playwright test e2e/visual.e2e.ts --project=chromium`; dashboard-data snapshots. | Snapshot tests pass. | Visual suite 19 passed; dashboard-data snapshot generation/test passed. | Pass | Implementer | 2026-12-21 | Inspect snapshot diffs before merge. |
| S3-03 | Accessibility/focus | Accessible names/labels, keyboard disclosures, focus and status checks. | `bun test`; `visual.e2e.ts` accessibility test; simulation focus test. | All pass. | Accessibility suite passed; focus/readout test passed Chromium and Firefox. | Pass | Implementer | 2026-12-21 | No new accessibility dependency. |
| S4-01 | Simulation discovery | Focus chart, visible shortcut legend, pointer-independent readout. | `bunx playwright test e2e/simulation-chart.e2e.ts`. | Focus, legend, readout assertions pass; existing mark/undo tests pass. | Full simulation-chart suite passed Chromium and Firefox. | Pass | Implementer | 2026-12-21 | — |
| P5-01 | Final gates | Web typecheck/test/build, Chromium/Firefox e2e, Rust fmt/clippy/tests, governance all pass. | `tools/gate.sh`; `bun run e2e`; Firefox e2e; `contract check`; `check --all`. | All required checks green. | Full gate `gate passed: full`; Chromium 186 passed/1 skipped; Firefox 169 passed/18 skipped; contract check 104 commands/158 views/49 errors; governance check ok. | Pass | Implementer | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL`, as before. |
| P5-02 | Docs/changelog/AI log | Living docs, changelog, AI log accurate; no stale paper-chart wording in living docs. | Inspect diff; grep; governance check. | Records complete and truthful. | Changelog, plan, AI log, design/manual updated; grep found no stale living paper-chart wording; `check --all` returned `governance check ok`. | Pass | Implementer | 2026-12-21 | Historical assessments untouched. |
| P5-03 | Reviewer/human acceptance | Independent or disclosed sequential review checks full diff and rows; human accepts. | Review record; PR #1809 CI. | Every row Pass or accepted risk; no unresolved failure. | Sequential same-agent verification passed; CI green; human approved proceeding and merged PR #1809. | Pass | Implementer (sequential, not independent) | 2026-12-21 | No independent reviewer claimed. |
| P5-04 | PR/merge/cleanup | Authorized commit/PR/merge, board transitions, worktree and branch removal. | Git/worktree/board checks after authorization. | Cleanup complete; Done board items retained. | Merge commit `2206d7d8`; worktree check clean; worktree, local and remote branches removed; issues #1804–#1808 and PR #1809 Done/Closed with Closed date 2026-12-21. | Pass | Implementer | 2026-12-21 | Board history retained. |
