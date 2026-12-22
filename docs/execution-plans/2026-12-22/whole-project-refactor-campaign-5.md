# Whole-Project Refactor Campaign 5 Plan

- Date: 2026-12-22 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-22/whole-project-refactor.md)
- AI log: [whole-project-refactor-campaign-5.md](../../ai-transparency-log/2026-12-22/whole-project-refactor-campaign-5.md)
- Baseline commit: `805e77da` (main after PR #1818)

## Intent

Run the fifth and final bounded campaign from the 2026-12-22 whole-project refactor assessment: split the five remaining composite browser panels (`REF-2026-12-22-02`) into focused child components or controllers, one panel per cycle. Every panel drops below 600 lines, each subflow has one owner, and every command, selector, text, route, request, and browser flow remains unchanged.

## Current state

- `REF-2026-12-22-02`: five hand-maintained panels exceed the 600-line scan trigger and mix independent flows:
  - `ConfigsPanel.svelte` 906 (upload, submit/coverage, list filters/paging, detail/inspect/diff).
  - `PacksPanel.svelte` 854 (pack tab register/list/detail/download/lifecycle and signal tab filters/create/list/detail/document).
  - `SimulationChart.svelte` 846 (chart interaction/keyboard/focus, display window, SVG download/export, mark-class toolbar/form, mark/undo flow).
  - `RunDetail.svelte` 834 (header/identity/verify/copy/rerun, context analysis/config fetch, tabs, record/model-selection/provenance summary, artifact downloads, lineage/annotations).
  - `RunsPanel.svelte` 751 (polling controls, report-metric cache, filters/columns/sort/page, bulk archive/compare, table/cancel, run detail).
- Campaigns 1-4 are merged; finding `REF-2026-12-22-02` is the only open assessment finding.

## Scope

Included finding (campaign cap: five panel cycles):

| Cycle | Panel | Seam | Metric |
|---|---|---|---|
| 1 | `ConfigsPanel.svelte` | extract upload form and submit/coverage subflow into focused components/controllers; list/detail stays the panel's focus | panel below 600 lines; test ids/routes unchanged |
| 2 | `PacksPanel.svelte` | extract the pack-tab and signal-tab state/actions into focused controllers/helpers while the panel remains the tab presentation | panel below 600 lines; pack/signal flows unchanged |
| 3 | `SimulationChart.svelte` | extract chart controls/interaction and mark-capture subflows into focused child components/controllers | panel below 600 lines; pointer/keyboard/mark behavior unchanged |
| 4 | `RunDetail.svelte` | extract the context loader and record/model-selection/provenance summary into focused children | panel below 600 lines; tabs/verify/download behavior unchanged |
| 5 | `RunsPanel.svelte` | extract bulk archive/compare and report-metric caching into focused controller/child seams | panel below 600 lines; polling/table/cancel behavior unchanged |

Excluded: no behavior, text, selector, route, request, fixture, schema, API, dependency, generated-contract, or test change. Literal `data-testid` attributes required by the contract-binding test and `client-parity` checker remain in each screen component (through wrapper snippets or explicit rest-prop attributes, never by editing the checks). All five panels stay below 600 lines.

## Assumptions and uncertainty

- The human instruction `approved proceed` continues the whole-project refactor queue after PR #1818 merged.
- Svelte 5 snippet/rest-prop composition can keep contract-bound test ids literal in the original panel source while the actual element is rendered by the parent or passed to a focused child; existing `client-parity` and contract-binding checks stay unchanged.
- Moving state/actions into `.svelte.ts` controllers or child components preserves reactivity, effect timing, stale-response guards, and route state; browser unit tests plus the five relevant e2e suites are the guard.
- The original panel file remains the contract-bound component named in `screens.ts` and the generated contract; no generated contract or screen binding changes.
- Composed/HA tiers are not required; browser e2e is run locally for the five affected panels.

## Decisions

- Option A from the assessment is selected, using focused child components and small `.svelte.ts` controllers where a child would split tightly coupled interaction state.
- Cycle order follows the assessment list: configs, packs, simulation chart, run detail, runs.
- One panel per cycle keeps each extraction independently reversible and e2e-guarded.
- No new dependency, no `unsafe`, no new `#[allow]`, no new `unwrap`/`expect` in library code, and no test weakening.
- Human approval state: continuation approved by `approved proceed`; plan `In Progress` in worktree `quant-rule--whole-project-refactor-campaign-5`.

## Acceptance criteria

- Each of the five panels is at or below 600 lines, with its list/upload/detail/polling/marking/action flows owned by a focused child component or controller rather than one monolithic script.
- All existing `data-testid` values, visible text, ordering, requests, routes, and state semantics remain unchanged; the five relevant e2e suites pass and browser unit tests pass.
- Contract-binding and `client-parity` checks pass without changing the checks or `screens.ts`.
- Full `tools/gate.sh` passes; Rust inventory remains 4,948 tests; fixture manifest and `quantrule help` output hashes unchanged.

## Work breakdown

| Phase | Owner | Action | Paths / artifacts | Dependency |
|---|---|---|---|---|
| P1 | Implementer | Split `ConfigsPanel.svelte` into upload and submit/coverage subflows plus the list/detail panel | `apps/web/src/lib/ConfigsPanel.svelte`, `configs/ConfigUploadForm.svelte`, `configs/ConfigSubmitCard.svelte` (or equivalent under `apps/web/src/lib/`) | Plan |
| P2 | Implementer | Split `PacksPanel.svelte` pack and signal flows into focused controllers/helpers | `apps/web/src/lib/PacksPanel.svelte`, `packsPanel.ts`, `packsPanel.svelte.ts` (or child components) | P1 |
| P3 | Implementer | Split `SimulationChart.svelte` controls and mark-capture subflows | `apps/web/src/lib/SimulationChart.svelte`, `SimulationChartControls.svelte`, `SimulationChartMarks.svelte` / `chart/` helpers | P2 |
| P4 | Implementer | Split `RunDetail.svelte` context loader and record/provenance summary | `apps/web/src/lib/RunDetail.svelte`, `RunDetailSummary.svelte`, `RunContextLoader.svelte` | P3 |
| P5 | Implementer | Split `RunsPanel.svelte` bulk actions and report-metric cache | `apps/web/src/lib/RunsPanel.svelte`, `RunsBulkActions.svelte`, `runsPanel.svelte.ts` (or focused children/controllers) | P4 |
| P6 | Implementer | Run browser check/tests/build, five panel e2e suites, full gate; update assessment, plan, AI log, changelog | verification records, `docs/refactors/2026-12-22/whole-project-refactor.md`, `docs/ai-transparency-log/2026-12-22/whole-project-refactor-campaign-5.md`, `CHANGELOG.md` | P1-P5 |
| P7 | Reviewer / human | Independent review, commit, PR, merge, cleanup | Git/PR/board records | P6 |

## Verification

- `wc -l apps/web/src/lib/{ConfigsPanel,PacksPanel,SimulationChart,RunDetail,RunsPanel}.svelte` — every panel at or below 600 lines.
- `cd apps/web && bun run check && bun test && bun run build` — browser typecheck, unit tests, and build pass.
- `cd apps/web && bun run e2e -- e2e/configs.e2e.ts e2e/packs.e2e.ts e2e/simulation-chart.e2e.ts e2e/run-detail.e2e.ts e2e/runs.e2e.ts` — five affected e2e suites pass when Playwright is available.
- `tools/gate.sh` — full fast gate passes (fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, 43 checkers including `client-parity`, browser checks).
- `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` — 4,948 tests, unchanged.
- Fixture manifest and `quantrule help` SHA-256 — unchanged from baseline.
- Limitations: no composed/HA tier for these browser seams; e2e is run locally in chromium (CI runs cross-browser and full e2e).

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P1 configs panel | Upload and submit/coverage flows owned outside the panel; panel below 600 lines; selectors and flows unchanged | `wc -l`; `bun run check`; `bun test`; `bun run build`; source diff | panel below 600 lines; configs unit/e2e behavior unchanged | `ConfigsPanel.svelte` 468 lines; `ConfigUploadForm.svelte` 173 and `ConfigSubmitCard.svelte` 376 own the upload and submit/coverage flows; svelte-check 0 errors; unit tests 353 passed; build passed; configs e2e 4 passed | Pending |  |  |  |
| V02 | P2 packs panel | Pack and signal subflows owned by focused controllers/children; panel below 600 lines | `wc -l`; browser checks; source diff | panel below 600 lines; pack/signal behavior unchanged | `PacksPanel.svelte` 463 lines; `packsPanel.ts` 145 and `packsPanel.svelte.ts` 345 own labels/helpers and the pack/signal controllers; pack and signal behavior preserved; packs e2e 5 passed | Pending |  |  |  |
| V03 | P3 simulation chart | Chart controls and mark capture extracted; panel below 600 lines; pointer/keyboard/mark tests unchanged | `wc -l`; browser checks; source diff | panel below 600 lines; chart behavior unchanged | `SimulationChart.svelte` 580 lines; `chart/marksSession.svelte.ts`, `chart/interaction.ts`, `SimulationChartWindowControls.svelte`, and `SimulationSeriesFields.svelte` own mark capture, keyboard/window helpers, controls, and series fields; simulation-chart e2e 10 passed | Pending |  |  |  |
| V04 | P4 run detail | Context loader and summary extracted; panel below 600 lines; tabs/verify/download unchanged | `wc -l`; browser checks; source diff | panel below 600 lines; run-detail behavior unchanged | `RunDetail.svelte` 553 lines; `RunContextLoader.svelte` owns context reads and `RunDetailSummary.svelte` owns record/model-selection/provenance; run-detail e2e 22 passed | Pending |  |  |  |
| V05 | P5 runs panel | Bulk actions and report cache extracted; panel below 600 lines; polling/table/cancel unchanged | `wc -l`; browser checks; source diff | panel below 600 lines; runs behavior unchanged | `RunsPanel.svelte` 565 lines; `runsPanel.svelte.ts` owns bulk selection/archive/compare and report-metric caching; runs e2e 9 passed | Pending |  |  |  |
| V06 | P6 affected e2e | Configs, packs, simulation-chart, run-detail, runs e2e suites pass | `bun run e2e -- e2e/configs.e2e.ts e2e/packs.e2e.ts e2e/simulation-chart.e2e.ts e2e/run-detail.e2e.ts e2e/runs.e2e.ts` | pass, or explicitly recorded as unavailable | 50 chromium tests passed across the five affected suites (4 configs, 5 packs, 10 simulation-chart, 22 run-detail, 9 runs) | Pending |  |  |  |
| V07 | P6 full gate | Combined diff passes full fast gate | `tools/gate.sh` | exit 0; fmt, clippy, tests, doc, checkers incl. `client-parity`, browser pass | exit 0; 229 test-result groups, 4,889 passed, 59 ignored, 0 failed; `governance check ok` including `client-parity`; browser 353 tests across 58 files, 0 failed; fmt, clippy `-D warnings`, rustdoc `-D warnings`, and build passed | Pending |  |  |  |
| V08 | P6 equivalence | Test inventory, fixtures, and representative output unchanged | test list; fixture manifest; `quantrule help` SHA-256 | 4,948 tests; fixture `99b9c2cc…`; help `7c5d19e8…` | 4,948 Rust tests unchanged; fixture manifest `99b9c2cc2359d448a8f49ca1b90bcd0da17c9cb74d06baa7d92e9bd408bca144`; `quantrule help` SHA-256 `7c5d19e8f71bebf79d8735d67546df6848ef8ed7df56574a5580420a99fb797c`, both unchanged | Pending |  |  |  |
| V09 | P6 records | Assessment statuses, plan, AI log, and changelog updated | record inspection | findings and records match observed evidence | campaign 4 findings `Refactored`; campaign 5 finding `Refactored` with plan and PR #1819; plan, AI log, and changelog updated; assessment dated note added; all twelve findings Refactored | Pending |  |  |  |
| V10 | P7 reviewer verification | Independent reviewer checks every row and diff | reviewer record | all rows Pass or human Accepted risk |  | Pending |  |  |  |
| V11 | P7 closure | Commit, PR, merge, and worktree/branch cleanup complete | Git/PR/board records | required approvals recorded; worktree/branch removed |  | Pending |  |  |  |

## Risks and recovery

- Moving reactive state into children/controllers can change effect timing, scope-reset behavior, or stale-response guards; preserve every guard and validate with browser tests plus e2e for each panel before continuing.
- Screen-bound literal test ids can fail `client-parity` or contract-binding if they move out of the named panel; keep literal attributes in the panel (snippets/rest props) and run `bun test` plus `qr-governance check --all` each cycle.
- Moved markup can alter DOM order, class names, or accessibility attributes; copy markup verbatim and rely on e2e selectors; rollback is revert of one panel cycle.
- Full gate failure stops the campaign; no test weakening or fixture regeneration.

## Stop conditions

- A seam requires a behavior, schema, API, dependency, or contract change.
- Any panel cannot drop below 600 lines without moving contract-bound selectors out of the panel source or weakening a check.
- A test, fixture hash, help output hash, or representative artifact changes unexpectedly.
- Full gate fails outside the approved seam.
- A Git or board operation needs approval not present in the current instruction.
