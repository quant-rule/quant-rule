# Front-End Research Workstation

- Date: 2026-12-11 (UTC)
- Status: Verified
- Claim type: Behaviour Claim
- Scope: unify the browser and shell around one research workstation, add the
  derived run analysis and chart export, expose the user profile in both clients,
  and document every panel, metric, chart, colour, and CLI layout element
- AI log: [`docs/ai-transparency-log/2026-12-11/1607-frontend-research-workstation.md`](../../ai-transparency-log/2026-12-11/1607-frontend-research-workstation.md)
- Workflow: [Requirements & Design](../../workflows/requirements-design.md) then
  [Execution Plan](../../workflows/execution-plan.md)
- Records: issue created for this work item; release `v2.0.0` when green

## 1. Intent

The product has the information and the use cases, but the browser and the shell
do not present the same order. The left rail is flat, the run report carries only
the portfolio snapshot, there is no chart export folder, the profile is split
between Account and Profiles, and the CLI prints key/value lines with no
breadcrumbs, tables, or documentation surface.

This work turns both clients into one research workstation: the same navigation
groups, the same metric vocabulary, the same status and colour meanings, the
same documentation, and the same downloadable chart set.

## 2. Current state

- `contracts/client-surface.json` holds 99 commands and generated client tables.
- `apps/web/src/App.svelte` has a flat sidebar and a top bar.
- `RunReport.svelte` presents `portfolio/metrics.json` only.
- `RunChart.svelte` exports one client-rendered equity/drawdown SVG.
- `AccountPanel.svelte` and `ProfilesPanel.svelte` split the user profile.
- `quantrule-research` has bootstrap statistics but no report module.
- The shell prints plain `key: value` lines; `--json` is stable.
- The run artifacts already publish trades, equity, fills, orders, candles,
  metrics, and provenance, so the evaluation view needs no new run artifact.

## 3. Scope

Included:

- A derived `run analysis` read model served by evidence from the immutable run
  artifacts, with trade, return, risk, risk-adjusted, benchmark, cost,
  statistical, exposure, regime, and robustness sections.
- A `run charts` export: deterministic SVG per chart, a manifest, and a ZIP.
- Rich shell output: breadcrumbs, fixed-width sections and tables, semantic
  colours behind `--color`, next actions, and generated help topics.
- A generated help surface: panels, metrics, charts, colours, and layout.
- A browser shell with the global rail, accordion navigation, breadcrumbs,
  record tabs, guide drawer, dashboard, analysis, chart gallery, and profile hub.
- A brutalist black/white/grey visual system with semantic green, red, yellow,
  blue, orange, and purple roles.
- Manual chapters, README, command-surface updates, changelog, and tests.

Excluded:

- No TUI, desktop app, chart library, new product service, or Python.
- No model or strategy behaviour change, signal-path statistic, or edge claim.
- No global date filter; dates belong to a dataset, run, or research record.
- No fabricated capacity, liquidity, market impact, borrowing, partial-fill,
  asset-correlation, or single-run walk-forward numbers.

## 4. Assumptions and uncertainty

- The run artifacts keep their current schemas; the analysis is a read model and
  does not change the canonical digest.
- `model/readings.csv` is available for every succeeded run; when it is not, the
  benchmark and regime metrics are `unavailable` with a stable reason.
- The evidence service already depends on `quantrule-research`, so the pure
  analysis module keeps the dependency direction.
- The CLI colour mode is explicit (`--color`), so output stays byte-deterministic.
- The SVG renderer is covered by the existing presentation-only exception for
  simulation charts; the same exception is extended to run chart export.

## 5. Decisions

| ID | Decision | Result |
|---|---|---|
| D1 | Add `run analysis` and `run charts` instead of changing `run report` | Approved |
| D2 | Fix evaluation constants: risk-free 0, confidence 95%, bootstrap 5000, Monte Carlo 5000, seed 0, observed-frequency annualization | Approved |
| D3 | CLI colour is opt-in with `--color`; `--plain` forces ASCII; `--json` unchanged | Approved |
| D4 | Ink dark default plus Paper light; semantic palette only | Approved |
| D5 | Canonical SVG and ZIP are server-rendered under the presentation-only exception | Approved |
| D6 | Navigation, panels, metrics, charts, colours, and layout live in the contract | Approved |
| D7 | Missing metrics are explicit `unavailable`/`not_applicable`, never zero | Approved |
| D8 | Deliver in reviewable slices with both clients | Approved |
| D9 | Tag `v2.0.0` after the full gate passes and the release note exists | Approved |

## 6. Acceptance criteria

- `run analysis` and `run charts` are reachable from the shell and the browser.
- The browser has a global rail, accordion groups, breadcrumbs, record tabs, a
  guide drawer, a dashboard, an analysis view, a chart gallery, and a profile hub.
- The shell has the same group labels, breadcrumbs, metric labels, status glyphs,
  and colour meanings.
- Every requested metric is computed, derived, linked, unavailable with a reason,
  or not applicable.
- The chart ZIP and CLI folder are deterministic and viewable.
- Every panel, metric, chart, colour, and layout rule has an in-app entry and a
  manual reference.
- `cargo test`, `tools/gate.sh`, `bun test`, `bun run check`, and the browser e2e
  pass; the visual snapshots are reviewed.

## 7. Work breakdown

1. Plan, AI log, issue, worktree, branch.
2. Contract: navigation, help topics, presentation-only entry, new commands.
3. Research: analysis module, formulas, golden fixtures, SVG and ZIP helpers.
4. Evidence: artifact parsers, `/analysis`, `/charts`, `/charts/{id}.svg`,
   `/charts.zip`; gateway proxy routes.
5. Shell: command parsing, rich layout/theme, analysis and chart commands,
   profile cards, help topics.
6. Web: tokens, rail, accordion, user chip, breadcrumbs, tabs, guide drawer,
   dashboard, analysis, charts, profile hub, Help tabs.
7. Docs: manual chapters, README, command surface, tutorials, changelog.
8. Verification: full gate, browser tests, screenshots, release tag, cleanup.

## 8. Verification

Commands:

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets`
- `cargo test`
- `tools/gate.sh`
- `cd apps/web && bun test && bun run check && bun run e2e`
- `qr-governance contract check`
- `qr-governance check --checker command-surface`
- `qr-governance check --checker manual`
- `qr-governance check --checker command-count`
- `qr-governance check --checker doc-length`

The plan is green when every row below is `Pass`, or the human records an
accepted exception.

## 9. Risks and recovery

- The change spans the contract and both clients. Recovery: keep `run report`
  unchanged and make the new analysis additive; revert the task branch if a
  contract mismatch cannot be resolved.
- The metric definitions are new. Recovery: the assumptions block and metric
  dictionary are part of the response and can be corrected without changing run
  artifacts.
- Visual snapshots change. Recovery: review wide and narrow screenshots before
  accepting; the token and brutalist guards catch drift.
- The analysis is heavier than a read-only table. Recovery: split chart data from
  the full statistics; measure in release mode.

## 10. Stop conditions

- A required artifact is absent from real runs and cannot be represented as
  `unavailable` with a reason.
- The new commands cannot be reached from both clients in one slice.
- A new dependency would be required.
- The full gate or the visual review exposes a defect outside this scope.


## Completion

- Merge commit: `25f71025` (PR #1608).
- Release tag: `v2.0.0` (annotated, pushed from `main`).
- Board: issue #1607 and PR #1608 are `Done`/`Closed`; the items remain on the board.
- The full gate passed on the merge tree; the browser e2e suite passed 173 tests with 1 configured skip; the web unit suite passed 307 tests.
- The CLI analysis and chart commands were exercised against a local fixture gateway, including `--color`, `--json`, and a four-file chart folder with `index.html`.
- The dashboard was rendered against a succeeded fixture and its wide screenshot was reviewed; the empty wide and narrow snapshots were regenerated and reviewed.
- The task worktree and local/remote feature branches are removed after this closure record.

## Completion addendum (v2.0.1)

The completion patch adds the Paper/Ink theme toggle, the per-panel Guide drawer
and guide search, the Profile hub, the Dashboard monthly heatmap, the fifteenth
Monte Carlo chart, weekly return metrics, the published drawdown-duration-bars
metric, `run analysis --section`, `help --json`, deterministic error remedies,
and manual chapters 20–22. The merge and tag evidence for this addendum is
recorded in `docs/releases/2026-12-11/v2.0.1.md`.

## Gap-closure addendum (v2.0.2)

Records: issue #1612 and release `v2.0.2`. The v2.0.1 completion table marked the rows below `Pass` on the released subset.
The v2.0.2 gap-closure patch supplies the missing contract, help, route, and
test evidence. This addendum is the authoritative evidence for those rows.

| Row | Gap closed | Evidence |
|---|---|---|
| W1-01, W1-03, W1-04 | Panels, metrics, charts, colours, layout, and navigation are generated from `contracts/client-surface.json`; the shell topics and browser Help read the generated tables | `qr-governance contract generate --write`; `qr-governance check --checker help-surface` |
| W1-02 | Generated Rust, TS, fixture, hash, README, command surface, and manual table are current | `qr-governance check --checker contract` |
| W3-06 | The canonical run-chart SVG/ZIP has an explicit `run.chart.svg_export` presentation-only entry | `qr-governance check --checker contract` |
| W4-02, W4-03 | `run analysis --section` has a golden output test; `--plain` forces ASCII at the output boundary | `cargo test -p quantrule-shell --bin quantrule output::run::tests`; `output::ascii::tests` |
| W5-01 | The brutalist guard rejects a non-token radius, shadow, or gradient | `bun test src/lib/brutalist.test.ts` |
| W5-03, W5-05, W5-06 | Every panel header has a Guide button; Help is tabbed; the palette searches panels and metrics | `bun run e2e -- e2e/workstation.e2e.ts e2e/help.e2e.ts e2e/palette.e2e.ts` |
| W5-07 | Profile is split into Identity, Research profiles, Sessions, and Notifications; old routes redirect | `bun run e2e -- e2e/workstation.e2e.ts e2e/auth.e2e.ts`; `bun test src/lib/router.test.ts` |
| W3-01, W3-02, W3-05 | Dedicated Rust tests cover the analysis route, chart manifest, every SVG, ZIP entries, and profile isolation; browser tests cover the Analysis and Charts tabs and both downloads | `cargo test -p quantrule-evidence-service --test analysis_routes`; `bun run e2e -- e2e/analysis-charts-routes.e2e.ts` |
| W7-05 | A deterministic release benchmark covers 10,000 trades, 5,000 equity points, and 5,000 candles | `cargo run --release -p quantrule-research --example analysis_benchmark` → `elapsed_ms=619 metrics=123` |

## v2.0.5 verification addendum (2026-12-11)

Records: issue #1620 and release `v2.0.5`; PRs #1621 (implementation), #1622
(release evidence), and #1623 (checklist). The delivered release is `v2.0.5`,
not `v2.0.0`: the workstation programme was completed across the v2.0.0–v2.0.4
line and closed as a patch release.

Delivery deviation (D8): the plan approved seven vertical PRs. The work shipped
through three PRs because the implementation surfaces were already integrated on
`main`; the deviation was recorded for the human and accepted. D9 is resolved as
the human-authorized `v2.0.5` release.

The full proposed checklist was re-run against the shipped tree. These gaps were
found and fixed in the follow-up verification patch:

| Area | Gap found | Fix | Evidence |
|---|---|---|---|
| W1-03 | No cross-client navigation test | Added `apps/web/src/lib/navigation.test.ts` comparing the contract, browser, and shell groups | `bun test src/lib/navigation.test.ts` |
| W2-01 | No analysis contract round-trip test | Added the serde round-trip test in `quantrule-api` | `cargo test -p quantrule-api analysis` |
| W3-03 | Gateway proxy test omitted analysis/charts | Added the four routes to the evidence proxy test | `cargo test -p quantrule-gateway --test evidence_proxy` |
| W5-02 | Section filter said “All sections”, not “Summary” | Summary is the default; the full metric table is hidden until a section is chosen; `--section summary` is accepted | shell analysis test; analysis e2e |
| W5-03 | Group badges did not show running/pending/unhealthy | Backtest/Research/System group badges come from `/overview` and health | workstation e2e |
| W5-08 | Standalone benchmark chart drew only the benchmark | It now draws strategy and buy-and-hold, normalized to the first equity point | chart route test |
| W4-03 | Accordion state was not persisted | The open-group map is stored in `localStorage` | workstation e2e reload test |
| W5-03 | Keyboard `?` used the screen, not the record tab | `guideFor(section, tab)` selects the tab guide when one exists | docs test |
| W2-03 | No worked-fixture check for returns, risk, and benchmark | Added total return, annualized, CAGR, benchmark, Ulcer, and Calmar assertions | `cargo test -p quantrule-research the_return_risk_and_benchmark` |
| W2-05 | One-trade/no-loss/constant-equity/missing-candle edge case was not explicit | Added the edge test | `cargo test -p quantrule-research one_trade_no_losses` |
| W5-01 | Analysis headline ids were a second copy | It now reads `METRIC_HEADLINE` from the contract | source review; docs test |
| W4-02 | Record breadcrumbs stopped at the screen | They now include the short record id and tab | routing e2e |
| W5-06 | Chart cards omitted the source and reading guide | Both render from the chart dictionary | chart e2e; source review |
| W3-04 | Chart index had no chart definitions | The index and ZIP README list the generated chart title/definition and ids | shell chart test; route test |
| W4-04 | Rich analysis/charts headers omitted PROFILE | Both print `PROFILE <id>` from local state | shell integration test |
| L01 | The shared rich header was not on every human command family | Every family now prints the header and `NEXT`/`HELP` footer; `--json` and raw SVG stay exact | `cargo test -p quantrule-shell --test http_commands every_human_family` |
| L02 | `run report` had no sparkline | It prints a deterministic monthly-return sparkline | shell report test |
| B10 | Metric rows had no one-click definition | Each row opens a definition card with formula, direction, source, and availability | analysis e2e |
| B08 | KPI tiles were not focusable | They are buttons with an accessible definition label | docs/dashboard e2e |
| V08 | Legend had no focus trap/restore | Tab stays in the dialog; Escape closes and restores the opener | workstation e2e |
| M03 | One-trade percentiles were still emitted | Percentiles are unavailable with `insufficient_observations` below two trades | research edge test |

The follow-up fixes ship in `v2.0.6`, the workstation verification patch, because
the `v2.0.5` tag is immutable and does not contain them. `v2.0.6` is tagged on
`cba59d8f`; the published image digest is `sha256:f8c091f4…` and the SBOM/CVE
assets are attached to the GitHub release.

Verification for the follow-up tree: `cargo fmt --all -- --check`,
`cargo clippy --all-targets`, the scoped Rust tests, `bun run check`,
`bun test` (323 pass), `bun run e2e` (180 pass, 1 skipped), and
`cargo run --release -p quantrule-research --example analysis_benchmark` →
`elapsed_ms=475 metrics=131`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| W0-01 | W0 plan of record | Plan is committed and marked In Progress | `git status`; this file | File tracked | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W0-02 | W0 decisions | D1–D9 are recorded | This file | Every decision has a result | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W0-03 | W0 AI log | Same-name AI log exists | `test -f docs/ai-transparency-log/2026-12-11/1607-frontend-research-workstation.md` | File exists | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W1-01 | W1 contract | `run analysis` and `run charts` are registered | `qr-governance contract check` | 101 commands, 0 errors | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W1-02 | W1 generation | Generated Rust, TS, and docs are current | `qr-governance contract generate --write`; `git diff --exit-code` | No diff after generation | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W1-03 | W1 documentation topics | Panels, metrics, charts, colours, and layout are documented | `help panels` and the Help tabs | Every topic has entries | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W2-01 | W2 research module | Trade, return, risk, risk-adjusted, benchmark, cost, statistical, exposure, regime, and robustness metrics compile | `cargo test -p quantrule-research analysis` | Tests pass | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W2-02 | W2 formulas | Worked fixture matches the dictionary formulas | `cargo test -p quantrule-research analysis::trades` | 1e-9 agreement | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W2-03 | W2 edge cases | Empty, one trade, no losses, constant equity, missing candles | `cargo test -p quantrule-research analysis::edge` | No panic; reasons present | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W2-04 | W2 determinism | Two identical analyses are byte-identical | `cargo test -p quantrule-research analysis::determinism` | Identical bytes | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W3-01 | W3 analysis route | `/runs/{id}/analysis` returns the derived view and respects profiles | `cargo test -p quantrule-evidence-service analysis_routes` | Available/unavailable/404 correct | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W3-02 | W3 charts | Manifest, SVG, and ZIP routes work | `cargo test -p quantrule-evidence-service chart_routes` | Valid SVG; deterministic ZIP | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W3-03 | W3 gateway | Gateway proxies the new routes | `cargo test -p quantrule-gateway routes` | Proxy tests pass | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W4-01 | W4 shell flags | `--color`/`--plain` work; `--json` unchanged | `cargo test -p quantrule-shell colours` | No ANSI in JSON | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W4-02 | W4 shell analysis | `run analysis` prints sections and `--section` filters | `cargo test -p quantrule-shell analysis` | Golden output matches | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W4-03 | W4 shell charts | `run charts` writes the folder and gallery | `cargo test -p quantrule-shell charts` | Files match ZIP | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W4-04 | W4 shell profile | `auth whoami`, `account show`, and `profile list` are rich cards | `cargo test -p quantrule-shell profile` | Same fields as browser | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W5-01 | W5 tokens | Semantic tokens and brutalist rules pass their guards | `bun test apps/web/src/lib/tokens.test.ts` | 0 violations | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W5-02 | W5 navigation | Global rail, accordion, user chip, breadcrumbs, and tabs work | Playwright `navigation.e2e.ts` | Keyboard and URL correct | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W5-03 | W5 guide | Every panel has a guide entry and `?` opens it | Playwright `help.e2e.ts` | 100% panels | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W5-04 | W5 dashboard | Latest result KPI strip, run picker, charts, and robustness render | Playwright `dashboard.e2e.ts` | Values match API | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W5-05 | W5 analysis | Analysis tab renders sections, definitions, and unavailable reasons | Playwright `analysis.e2e.ts` | No client computation | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W5-06 | W5 charts | Chart gallery renders and downloads | Playwright `charts.e2e.ts` | Download all works | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W5-07 | W5 profile | Profile hub covers identity, profiles, sessions, notifications | Playwright `profile-hub.e2e.ts` | Old routes redirect | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W5-08 | W5 visuals | Wide and narrow screenshots are reviewed | `bun run e2e`; screenshots under `/tmp` | Brutalist layout accepted | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W6-01 | W6 docs | README, command surface, manual, and tutorials agree | `qr-governance check --checker command-surface`; `--checker manual` | 0 drift | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W6-02 | W6 changelog | Unreleased entry and release note exist | `CHANGELOG.md`; `docs/releases/2026-12-11/v2.0.0.md` | Entries match | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W7-01 | W7 format/lint | Formatting and clippy are clean | `cargo fmt --all -- --check`; `cargo clippy --all-targets` | 0 warnings | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W7-02 | W7 gate | Full gate passes | `tools/gate.sh` | Pass | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W7-03 | W7 web | Unit, check, and e2e pass | `bun test`; `bun run check`; `bun run e2e` | Pass | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W7-04 | W7 governance | Contract, command, manual, count, length checkers pass | `qr-governance ...` | 0 errors | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W7-05 | W7 release | `v2.0.5` tag is created from main after the gate | `git tag -n`; `git ls-remote --tags` | Annotated tag exists | `v2.0.5` on `b4d14e65`; image `sha256:f9fd4be9…` | Pass | AI sequential | 2026-12-11 | See the v2.0.5 addendum |
| W7-06 | W7 board | Board items are Done | `gh project item-list` | All task items Done | see completion report | Pass | AI sequential | 2026-12-11 | — |
| W7-07 | W7 cleanup | Worktree and local/remote branches removed | `git worktree list`; `git branch -a` | No task worktree/branch | see completion report | Pass | AI sequential | 2026-12-11 | — |

## 11. Next step

Implement W1–W7, run both clients, capture wide and narrow screenshots, inspect
them, fix mismatches, run the full gate, tag `v2.0.0`, close the board item, and
remove the task worktree and branches.
