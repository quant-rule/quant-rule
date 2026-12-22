# AI Transparency Log — Frontend UX Evolution Backlog and Implementation (2026-12-22)

- Date: 2026-12-22 (UTC)
- Tool / model: OpenCode agent, DeepSeek V4.1 Flash 1214 (provider `opencode-go`)
- Work item: Frontend UX evolution backlog and implementation from the `ASSESS-2026-12-22-01` diagnosis
- Boundary: presentation-only browser UX changes, docs, tests, and visual baselines; no command, option, view, error, schema, numeric, model, strategy, portfolio, or evidence semantics change; no new dependency; local commit authorized 2026-12-22; no push, PR, merge, issue/board update, release, or deployment.

## Intent and boundary

Turn the supplied expert diagnosis of `ASSESS-2026-12-22-01` into a screen-by-screen implementation backlog and implement the approved four-phase UX evolution while preserving the existing architecture, single contract, 104-command CLI surface, generated bindings, semantic tokens, server-owned actions, and contract gate. The work adds hierarchy, compact navigation/density, progressive disclosure, chart/CLI discovery, dense-page visual captures, and a task journey without adding live-trading capabilities, client-side calculations, new server fields, or unapproved presentation-only exceptions.

## Work performed

- Recorded the human-supplied diagnosis in `docs/assessments/2026-12-22/diagnosis/ASSESS-2026-12-22-01.md` and `.pdf`; set the assessment manifest status to `answered`; updated the diagnosis README and `docs/assessments/README.md`.
- Drafted `docs/execution-plans/2026-12-22/frontend-ux-evolution.md` with the screen-by-screen backlog mapped to Svelte components/controls/test ids and exact CLI commands, then implemented the approved backlog locally.
- **W1:** added `ResearchDesk.svelte` over published overview fields with six workflow steps and source-visible states; prioritized failed runs/pending decisions in `OverviewPanel`; moved next action before counts; added compact horizontally scrollable narrow navigation with active-destination reveal and account-menu actions for guide/commands/theme/density; added persisted `density-toggle` compact/comfortable table density; raised small-text tokens; updated design/manual/changelog.
- **W2:** added Dashboard `dashboard-decision-band` (period, sample, published cost assumptions, assumptions) using optional existing report read; added `run-report-lead`, moved report provenance after published results/costs; added Analysis metric-family buttons and unavailable summary; added Charts `chart-source-<id>` CLI discovery; added Trades emphasis; added Equity summary; added Compare comparability context and run-context links.
- **W3:** made `CommandPreview` optionally collapsible and used it in form previews while keeping confirmation dialogs visible; grouped Config upload and advanced diff in disclosures; moved Research preflight before the form, grouped advanced seed/baseline/analytics behind a disclosure; added Workbench `stage-pipeline`; Inspect `inspect-modes`/`inspect-mode-*`; Datasets `dataset-quality-warning`; Programme `programme-summary`; Simulation `simulation-cli-source`; History `history-search`; Help task-intention cards `help-intentions`; pack lifecycle sequence text; Operations moved connection remedy before diagnostics.
- **W4:** added five dense narrow (390 px) visual regression baselines for Configs, Research, Workbench, Runs, and Run detail; added `tasks.e2e.ts` journey covering dataset inspection → config/backtest submission → report → trade inspection → comparison; added targeted e2e assertions for the new UX; regenerated intentional visual snapshots.
- Updated `docs/design.md` (within 330-line cap), `docs/manual/10-gui-reference.md`, and `CHANGELOG.md` [Unreleased] Changed.

## Verification and evidence

| Command | Observed result |
|---|---|
| `cd apps/web && bun run check` | 0 errors, 0 warnings |
| `cd apps/web && bun test` | 353 passed, 0 failed across 58 files; 9,284 `expect()` calls |
| `VITE_FIXTURE_HOST=1 bun run build` | succeeded (414 modules; chunk-size warning only) |
| `bunx playwright test --project=chromium` | 192 passed, 1 skipped |
| `bunx playwright test --project=firefox` | 174 passed, 19 skipped |
| `qr-governance contract check` | `contract ok: 104 commands, 158 views, 50 errors` |
| `qr-governance check --all` | `governance check ok` |
| `tools/gate.sh` | `gate passed: full with CARGO_TARGET_DIR=.../target/gate` (fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, all governance checkers, web check/test/build) |
| `git diff --check` | clean |

Additional evidence: dense visual baselines created for `dense-{configs,research,workbench,runs,run-detail}-390.png`; task journey `tasks.e2e.ts` passes Chromium and Firefox; no test removed, skipped, or weakened; visual snapshot updates are deliberate because typography/density/layout changed. The contract files were not modified. No product behavior outside presentation changed.

Snapshot lineage: assessment snapshot `8a00ddfae278bdb461e98ae2763938fc90c7730f`; assessment, implementation, tests, baselines, and records are committed locally on branch `docs/assess-2026-12-22-01` under the human's 2026-12-22 `approved proceed` commit authorization. No push, PR, merge, deployment, or external send was performed. Composed/multi-host/HA/live tiers were not run; browser evidence uses deterministic fixtures only.

## CI follow-up on PR #1821

- The PR's `web-e2e` and `web-cross-browser` jobs failed in `workstation.e2e.ts` ("narrow navigation scrolls the active destination into view and keeps compact actions in the menu"): the reveal effect ran before `authReady` mounted the navigation, so the active Research destination was never scrolled into view when the shell appeared on a slower bootstrap.
- Fixed `App.svelte` to gate and track the reveal effect on `authReady` and the bound navigation elements, compute visibility from `getBoundingClientRect`, and re-reveal on resize with listener cleanup.
- Strengthened the regression test by holding `/api/v1/profiles` for 150 ms so the header mounts after the initial effect flush; the destination still scrolls into view. No product semantics or contract behavior changed.
- Re-verified after the fix: `bun run check` 0 errors/warnings; `bun test` 353/0; build succeeded; targeted workstation test 5/5 in Chromium and 5/5 in Firefox; full Chromium 192 passed/1 skipped; full Firefox 174 passed/19 skipped; `tools/gate.sh` passed; `qr-governance check --all` passed.

The follow-up commit updates the PR branch; push/merge remain under the human gate.

## Learning and rejected alternatives

- Kept the Research Desk strictly derived from published overview fields; did not add a readiness endpoint or infer missing counts from clock/client state.
- Rejected exposing hidden fields through closed disclosures where tests require interaction; disclosures are open-by-default where an existing control sits inside, and only genuinely optional advanced fields (seed/baseline/analytics) start collapsed in Research.
- Kept chart interactions and CLI source hints presentation-only; no chart computed a new metric or altered strategy/fills.
- Initial concurrent Playwright runs collided on the preview server, producing false `ERR_CONNECTION_REFUSED` failures; reran sequentially and updated snapshots cleanly.
- Initial Help intention text omitted the `quantrule` prefix and the Inspect aria-label collided with `getByLabel("Inspection")`; both were corrected without changing behavior.
- Full gate runs with `CARGO_TARGET_DIR=target/gate` to preserve worktree isolation per AGENTS section 4.
