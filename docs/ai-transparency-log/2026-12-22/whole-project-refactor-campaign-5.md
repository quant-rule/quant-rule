# AI Transparency Log — Whole-Project Refactor Campaign 5

- Date: 2026-12-22 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Plan: [whole-project-refactor-campaign-5.md](../../execution-plans/2026-12-22/whole-project-refactor-campaign-5.md)
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-22/whole-project-refactor.md)

## Intent and boundary

Run campaign 5 of the 2026-12-22 whole-project refactor assessment: split the five remaining composite browser panels (`REF-2026-12-22-02`) — Configs, Packs, SimulationChart, RunDetail, and Runs — into focused child components/controllers, one panel per cycle, until no panel exceeds 600 lines. The work is behavior-neutral: no command, route, request, selector, text, artifact, fixture, contract, schema, API, dependency, or test changes.

## Work performed

- Split `ConfigsPanel.svelte` (906 → 468) into `ConfigUploadForm.svelte` (173) and `ConfigSubmitCard.svelte` (376), keeping the panel as the list/detail coordinator and preserving the screen-bound test ids on its child roots/inputs.
- Split `PacksPanel.svelte` (854 → 463) into `packsPanel.ts` (145: labels/formatters/download helpers) and `packsPanel.svelte.ts` (345: pack and signal tab controllers), keeping the panel as the tab shell.
- Split `SimulationChart.svelte` (846 → 580) with `chart/marksSession.svelte.ts`, `chart/interaction.ts`, `SimulationChartWindowControls.svelte`, and `SimulationSeriesFields.svelte` owning mark capture, keyboard/window helpers, display-window controls, and series fields.
- Split `RunDetail.svelte` (834 → 553) with `RunContextLoader.svelte` and `RunDetailSummary.svelte` owning context reads and record/model-selection/provenance.
- Split `RunsPanel.svelte` (751 → 565) with `runsPanel.svelte.ts` owning bulk selection/archive/compare and report-metric caching.

## Verification and evidence

- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 353 passed, 0 failed across 58 files.
- `cd apps/web && bun run build`: passed.
- `cd apps/web && bun run e2e -- e2e/configs.e2e.ts e2e/packs.e2e.ts e2e/simulation-chart.e2e.ts e2e/run-detail.e2e.ts e2e/runs.e2e.ts`: 50 chromium tests passed.
- Full post-change `tools/gate.sh`: exit 0 (`gate passed: full`); 229 test-result groups, 4,889 passed, 59 ignored, 0 failed; `governance check ok` including `client-parity`; browser 353 tests across 58 files, 0 failed; fmt, clippy `-D warnings`, rustdoc `-D warnings`, and build passed. Post-change Rust inventory remained 4,948 tests; fixture manifest `99b9c2cc2359d448a8f49ca1b90bcd0da17c9cb74d06baa7d92e9bd408bca144` and shell-help SHA-256 `7c5d19e8f71bebf79d8735d67546df6848ef8ed7df56574a5580420a99fb797c` unchanged.

## Learning

- Campaign 4 is merged (PR #1818); its findings are `Refactored` pending independent verification, and `REF-2026-12-22-02` is the final open finding.
- `screens.ts` binds many controls in these five panels to literal `data-testid` attributes in the panel component source, so extraction must preserve those literals (Svelte rest-prop attributes from parent to child roots keep them without moving the check).
- The five panels already have broad component coverage in the browser tests and dedicated e2e suites; each cycle is verified against those before moving to the next panel.
- All five panels now sit below 600 lines (468/463/580/553/565), and the five affected e2e suites passed as a single run after fixing a local test-run race where a parallel plain browser build overwrote the fixture build.
- `PacksPanel` uses class controllers in `packsPanel.svelte.ts`; Svelte 5 class `$state` fields must be declared before `$derived` fields that read them. `SimulationChart` uses a closure-based mark session so props stay reactive via getters, and `RunsPanel` uses two small controllers for reports and bulk actions without moving the bound table/poll/cancel markup.
- All 12 assessment findings have now been implemented across five merged-or-review campaigns; the without-old-assessments whole-project refactor assessment has no remaining `Open` finding after PR merge.
