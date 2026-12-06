# Execution Plan — Configurable simulation charts, continuous series, and indicator-at-marks evaluation

- Date: 2026-12-06 (UTC)
- Status: Verified
- Claim type: Behaviour Claim
- Parent issue: #1557
- Leaves: #1558, #1559, #1560, #1561, #1562, #1563, #1564
- Workflow: Requirements & Design and Execution Plan
- Related: Simulation Research, command-surface, GUI reference
- Owner: Human (acceptance); Orchestrator (coordination)
- AI log: [`docs/ai-transparency-log/2026-12-06/1557-configurable-simulation-charts.md`](../../ai-transparency-log/2026-12-06/1557-configurable-simulation-charts.md)

## 1. Intent

Make the simulation chart configurable on demand and expose the
indicator-at-marks evaluation, while keeping the existing interactive SVG and
adding full CLI/GUI parity.

The 500-candle window is a marking viewport, not a data boundary. The recorded
bundle is one continuous series; the model's indicators and the price action are
computed on that continuous series. A window is a slice selected for marking,
and the chart must show enough context on each side that no indicator or price
action appears cut at the window edge. A mark near the window end must still
have its complete forward path, because the evaluation reads the continuous
bundle.

The chart must be downloadable as a numbered SVG, readable by the agent as text
and by the human as a rendered image, and every candle must carry the same bar
number the mark command accepts. The same candle data (OHLCV plus indicators)
must be available as JSON in the CLI and as a table/JSON download in the GUI.

The plan keeps the SVG and the existing simulation flow. It does not add PNG
rendering, does not resample indicators, and does not change the model or
strategy path.

## 2. Current state and gap

Implemented today:

- Deterministic window selection and marks (`quantrule-simulation/src/window.rs`,
  `marks.rs`).
- Browser SVG chart with price, volume, EMAs, one indicator panel, events,
  levels, and marks (`apps/web/src/lib/SimulationChart.svelte`, `chart/scene.ts`).
- Shell simulation series prints the series records; the browser can export SVG.
- Marks support entry/exit, good/bad/neutral, long/short; the oracle proposes
  good and bad entries.
- `meta.rs` and `review.rs` compute the indicator context and forward path but
  are not exposed.

Gaps:

| Gap | Evidence |
|---|---|
| No configurable timeframe display | `Bundle.timeframe_secs` is not in `WindowView`, the run detail, or the series; no `--timeframe`; no resampling |
| Candles per chart only partly configurable | `DEFAULT_WINDOW_BARS = 400`; the chart shows the whole window; no `--candles` |
| The window is treated as a visual start/end | The series returns only `window.start_index..end_index`; no context margin; the chart's left/right edge can cut a swing or an indicator line |
| No numbered SVG for the CLI or agent | Browser SVG export only; no `data-bar`; no server SVG endpoint; simulation series is records, not an image |
| No per-candle JSON/table parity in the GUI | The chart draws the series, but there is no candle table or JSON download in the browser |
| Meta/review not reachable | `meta.rs`/`review.rs` have no service route, command, or browser panel |
| Docs/tests reflect the SVG-only design | GUI reference says "client renders deterministic SVG"; no meta route tests |

## 3. Scope

Included:

- The run's timeframe is the chosen bundle's timeframe; it is recorded,
  displayed, and used by the chart and the meta. No hardcoded 5m default and no
  resampling.
- `window_bars` defaults to 500 for new runs; the chart has a candles display
  option (default = window).
- A continuity contract: the bundle is continuous; the 500-bar window is the
  marking viewport; the chart renders a context margin on each side; the
  indicators and price action are the published continuous values, never
  restarted at the window boundary; marks are restricted to the marking window;
  the context bars are visible but read-only.
- A pure Rust SVG renderer that draws numbered candles with `data-bar`,
  `data-absolute-bar`, `data-time`, and `data-context` attributes and a
  title/legend.
- `GET /simulation/runs/{id}/windows/{chart}/chart.svg` returning the canonical
  SVG.
- Shell `simulation chart` (download/`--stdout`) and `simulation series
  --candles`.
- Per-candle OHLCV/indicator JSON in the CLI and a matching candle table plus
  JSON download in the GUI.
- Browser candle control, download action, and numbered interactive chart.
- Service, shell, and browser exposure of the indicator-at-marks meta
  evaluation.
- Contract, command reference, GUI reference, workflow, manual, changelog,
  tests, plan, AI log.
- Board creation of one parent and seven sub-issues before implementation.

Excluded:

- PNG rendering.
- Chart-only timeframe switching or resampling indicators.
- A new database column or table for the timeframe; it is derived from the
  stored selection/bundle.
- A simulation review command separate from the meta; the meta rows carry the
  forward-path fields.
- A platform-specific `--open` command; the CLI writes a file and prints its
  path, and `--stdout` prints the SVG text.
- Model, strategy, execution, portfolio, or analytics behavior changes.

## 4. Decisions

| Decision | Alternatives | Consequence | Approval |
|---|---|---|---|
| Keep SVG; add a canonical server-rendered SVG | PNG renderer; client-only export | CLI and GUI share one downloadable chart; no new dependency | Human, this plan |
| Timeframe is the run bundle's timeframe | Chart-only timeframe switch; resample | The model's per-timeframe indicators stay valid; a new run is required to change timeframe | Human, this plan |
| No 5m default | Hardcoded 5m default | The picker shows the available `simulation-<tf>.json` bundles; the operator chooses | Human, this plan |
| `window_bars` default 500; candles display option | Keep 400; window only | New runs show 500 bars; the chart can zoom to fewer | Human, this plan |
| The bundle is continuous; a window is a marking viewport | Recompute indicators per window; treat the window as a data boundary | No indicator resets; the chart shows context; the meta forward path crosses the boundary | Human, this plan |
| Context margin on both sides of the marking window | Full-series background only; no context | The chart shows the trend and indicator line before/after the window; context bars are read-only | Architect |
| Per-candle OHLCV/indicator JSON in both clients | SVG-only; chart-only | The agent can read exact numbers; the human sees the same table; the SVG stays self-describing | Human, this plan |
| Server SVG in `quantrule-simulation/src/svg.rs` | Service-only renderer | Pure, golden-tested, reusable by the service | Architect |
| Meta route over `meta::build` | Recompute in clients | One deterministic evaluation; both clients print the same rows | Architect |
| Board first | Start code first | The parent and seven leaves exist before the first change | Human, this plan |

## 5. Assumptions and uncertainty

- The model stage publishes `simulation-<tf>.json` artifacts for the timeframes
  it supports. The picker shows what exists; no 5m default is assumed.
- The run's selection stores `timeframe_secs`; before selection, the detail can
  load the bundle to show the timeframe. If the bundle is unavailable, the field
  is unknown.
- The bundle's indicators are continuous across the whole series; a window slice
  reads the published values and never recomputes them.
- A context margin of 250 bars per side is enough for visual continuity; it is
  configurable and clamped to the bundle.
- The contract generator supports a byte-download command following the run
  fetch pattern. If it does not, the command is a local download with no
  response view and the contract is adjusted.
- The meta fixture may be underpowered; the route test asserts structure and the
  underpowered verdict, not a passing check.
- The server SVG and the client interactive chart use the same bar numbering;
  the server SVG is canonical for downloads.
- The 500 default changes existing test fixtures that assume 400; they are
  updated deliberately.

## 6. Acceptance criteria

- A run created from a 5m bundle shows `timeframe_secs = 300` in the detail,
  windows, series, shell `simulation show`, and chart title; no hardcoded 5m
  default.
- New runs default to 500 window bars; the chart and series accept `candles` and
  display the requested number (clamped to the window).
- The chart shows a context margin on each side of the marking window; the
  context bars are read-only; the indicator and price lines are continuous
  across the boundary; no indicator resets at the first marking bar.
- A mark at the first or last marking bar still has its complete forward path in
  the meta evaluation; the evaluation uses the continuous bundle.
- `simulation series --json` returns every candle's OHLCV, EMAs, panel value,
  absolute bar, time, window bar, context flag, and markable flag; the human
  output prints the same as a numbered table.
- The GUI shows the same candle table and offers the same JSON download; the CLI
  and GUI candle data match.
- `simulation chart` downloads the SVG, prints its path/timeframe/bar range, and
  `--stdout` prints the SVG; the SVG contains `data-bar`, `data-absolute-bar`,
  `data-time`, and `data-context` for every candle, plus readable bar-number
  labels.
- The browser chart shows the same numbers, offers the same candle control, and
  downloads the same SVG.
- `simulation meta` and the browser meta panel show the rows, cells, candidate,
  and check; the shell and GUI values agree.
- The contract, docs, and tests agree; the full gate, contract check, governance
  checks, Chromium, and Firefox pass.
- The board has the parent and seven linked leaves with Behaviour Claim and Todo
  before implementation starts.

## 7. Issue breakdown

| ID | Issue | Scope | Done when | Depends on |
|---|---|---|---|---|
| P | #1557 | Programme container | All seven leaves Done; both clients reach the chart and meta; full gate, contract, governance green | — |
| 1 | #1558 | Derive the timeframe from the selection/bundle; add it to `SimulationDetailView`, `WindowView`, `SeriesView`, shell output, browser detail, picker labels; no 5m default | A 5m run displays 300s everywhere; the picker labels the available timeframes; tests/docs | P |
| 2 | #1559 | `DEFAULT_WINDOW_BARS = 500`; criteria editor/default; candles display slice; context margin; continuity contract; update fixtures and tests | New runs default to 500; a criteria override works; the chart shows context; a shared bar has identical values across windows; no indicator reset | P |
| 3 | #1560 | Pure Rust SVG renderer; price/volume/EMA/panel/events/levels/marks; data attributes; bar labels; title/legend; context drawing; golden determinism | The same spec yields the same bytes; every candle is numbered; the marking window and context are visually distinct; edge cases pass | 1, 2 |
| 4 | #1561 | `chart.svg` route; shell `simulation chart --out/--stdout`; `simulation series --candles --json`; browser candle control/table/JSON/SVG; parity tests | CLI and GUI request the same spec and get the same SVG; both show the same per-candle numbers | 3 |
| 5 | #1562 | API view, service route over `meta::build`, label/check windows, human/all origin, unmatched marks; forward path across the boundary; tests | The route returns rows, cells, candidate, check; an edge mark has a complete forward path; the boundary is documented | 1 |
| 6 | #1563 | `simulation meta` printed output/JSON; `SimulationMetaPanel.svelte`; jump-to-bar; Chromium/Firefox e2e | Both clients show the same rows, cells, candidate, check | 5 |
| 7 | #1564 | Workflow, command surface, GUI reference, manual, contract counts, changelog, plan/AI log; continuity contract; candle JSON | The docs match the commands, options, numbering, continuity, and meta boundary; contract/governance pass | 1–6 |

## 8. Work breakdown

### Step 0 — Board

1. Create the parent issue with the container goal.
2. Create leaves 1–7 in dependency order.
3. Link each leaf to the parent; set the fields; verify
   `gh issue view <leaf> --json projectItems` shows Todo, Issue, Behaviour Claim.
4. Do not start implementation until the parent and all leaves exist.

### Step 1 — Timeframe

- Add `timeframe_secs` to `SimulationDetailView`, `WindowView`, and `SeriesView`
  (derived from the stored selection; if absent, load the bundle).
- Add the timeframe to the shell `simulation show`, `simulation windows`, and
  `simulation series` output; add the timeframe badge to the browser detail and
  window navigator.
- Label the bundle picker with the artifact file name/timeframe; do not hardcode
  5m.
- Update the contract views and the GUI/command docs.
- Tests: detail/windows/series include the timeframe; a run without a selection
  shows unknown; the picker label.

### Step 2 — 500-candle default, candles, and continuity

- Change `DEFAULT_WINDOW_BARS` to 500; update the criteria tests and fixtures.
- Add `candles` to the series/chart request; default = `window_bars`; validate
  `1..=window_bars`; slice the marking window centered on the candidate when
  `candles < window_bars`.
- Add a context margin (`context_bars`, default 250) to the series/chart
  request; the returned slice is
  `max(0, marking_start - context)..min(bundle_len, marking_end + context)`; the
  marking window is highlighted.
- Add `SeriesView` metadata: `marking_start`, `marking_end`, `timeframe_secs`,
  `context_bars`, `window_bars`.
- Each candle gets `absolute_bar` (bundle identity), `time`, `window_bar` (the
  marking window position, None for context), `context` (bool), `markable`
  (bool).
- The indicators/panel values are the bundle's published continuous values; no
  recomputation at the window boundary.
- Tests: default 500; a 100-candle request returns 100 marking bars; context bars
  are present and not markable; a bar shared by two overlapping windows has
  identical OHLCV/EMA/panel values and the same absolute bar/time; the first
  marking bar's indicator equals the full-series value.

### Step 3 — SVG renderer and route

- `crates/quantrule-simulation/src/svg.rs`: `ChartSpec`, `ChartData`, `render`.
- Draw price, volume, EMAs, panel, events, levels, marks; the marking window and
  context are visually distinct; `data-bar` (window position),
  `data-absolute-bar`, `data-time`, `data-context`; bar labels every N bars;
  title/legend with run, window, timeframe, marking range, context range, candle
  count.
- Determinism: sorted events/levels/marks, fixed float formatting, no
  clock/random/HashMap order.
- Golden tests: a fixture series/marks → expected SVG bytes; edge cases (empty,
  single candle, gap, zero volume, equal high/low, no marks, context at the
  bundle edge).
- Service
  `GET /simulation/runs/{id}/windows/{chart}/chart.svg?candles=&context_bars=&origin=`;
  load run/bundle/series/marks; validate; return `image/svg+xml`.
- Tests: content type, profile scope, 404, determinism, marks filter, context at
  the bundle edge.

### Step 4 — CLI and GUI download plus candle JSON

- Contract `simulation chart <sim_id> --chart <n> [--candles <n>]
  [--context-bars <n>] [--origin human|oracle|all] --out <file.svg> [--stdout]`.
- Shell handler downloads bytes (following `run fetch`), writes `--out` or
  prints `--stdout`; prints path, timeframe, marking range, context range.
- `simulation series` adds `--candles`, `--context-bars`, and `--json`; the JSON
  includes candles (OHLCV), `ema_fast`/`ema_mid`/`ema_slow`, panel, events,
  levels, `marking_start`/`end`, `timeframe_secs`, and per-candle `absolute_bar`,
  `time`, `window_bar`, `context`, `markable`; the human output prints a numbered
  table with the same fields.
- Browser: candle/context controls, apply, candle table, JSON download, SVG
  download; the interactive chart gets bar labels and
  `data-bar`/`data-absolute-bar`/`data-time`/`data-context` attributes.
- Parity test: the option reaches the request; the CLI and GUI SVG bytes match
  for the same spec; the CLI and GUI candle JSON/table match.
- Tests: shell printed output, file bytes, stdout; browser e2e.

### Step 5 — Meta route

- API types: `SimulationMeta`, `SimulationMetaRow`, `SimulationMetaCell`,
  `SimulationMetaCheck`, `SimulationMetaWindow`, claim.
- Service `GET /simulation/runs/{id}/meta?origin=human|all`; build `meta::Config`
  from the selection/check windows, horizon 20, min cell 30; map `MetaResult`.
- Include the forward-path fields per row; the unmatched marks; the cells; the
  candidate; the check.
- The meta reads the continuous bundle; a mark near the window edge uses the
  later bars for its forward path; the window boundary is not a data boundary.
- Tests: rows/cells/candidate/check; underpowered; human/all; 404/unknown; a mark
  near the edge has a complete forward path; no signal-path input.

### Step 6 — Shell meta and browser panel

- `simulation meta <sim_id> [--origin human|all] [--json]`; print the windows,
  rows, cells, candidate, check.
- `SimulationMetaPanel.svelte`: rows table, cells table, candidate, check,
  jump-to-bar; embedded in the run detail.
- Tests: shell printed output/JSON; browser e2e Chromium/Firefox; the panel and
  command agree.

### Step 7 — Docs and records

- Update the workflow stage 4/5, command surface, GUI reference, manual, contract
  views/counts, changelog.
- Document the continuity contract: the bundle is continuous; the 500 window is
  a marking viewport; the context margin is read-only; indicators never reset;
  the meta forward path crosses the boundary.
- Document the per-candle JSON/table in both clients.
- Update the execution plan and AI transparency log with the evidence.
- Regenerate the contract; update the counts and the visual baseline if the help
  table changes.
- Run the full gate and web suites.

### Step 8 — Verification, PR, merge, cleanup

- Run the verification table below.
- Commit/push/open the PR; the human authorizes the merge.
- Move the issues to In Review when the checks are green; Done after merge and
  cleanup.
- Remove the worktree and branches; verify the parent and board.

Delivery note: the seven leaves share one contract generation and one
verification run, so they were delivered in one parent pull request (#1565)
that closes all eight issues. The board transitions and cleanup are recorded in
V25.

## 9. Agentic roles and gates

| Role | Responsibility |
|---|---|
| Orchestrator | Board, scope, gates, evidence, final report |
| Architect | SVG/server boundary, chart spec, continuity contract, meta route, CLI/GUI parity |
| Implementation | One leaf at a time; code, tests, docs |
| Test Engineer | Golden SVG, continuity, candle JSON parity, service/shell/web, edge cases |
| Code Reviewer | Full diff, boundary, no drift, no test weakening |
| Security | Not required: no new auth/secret surface; the routes inherit the gateway's profile/auth and are read-only |
| Quant | Not required: no model/strategy change; the meta is descriptive and never feeds the signal path |
| Human | Plan approval, board, merge, acceptance |

Gates:

- Plan approval before the board.
- Board creation before implementation.
- One leaf In Progress at a time; the parent stays In Progress.
- Commits, pushes, PRs, merges, and destructive Git operations need explicit
  human authorization.
- Full gate for engine/shared changes; web suites for client changes.
- Cleanup is mandatory after merge.

## 10. Risks and recovery

| Risk | Recovery |
|---|---|
| Server SVG and client chart drift | Shared spec and bar numbering; the server SVG is canonical for downloads; parity test |
| A window is mistaken for a data boundary | The continuity contract and context margin; a shared-bar test; the meta forward-path test |
| The context margin hides the marking window | The SVG/table mark the marking range and the context; the context is faded and read-only |
| The candle JSON and SVG numbering diverge | Both derive from the same SeriesView; the parity test compares window_bar/absolute_bar |
| 500 default breaks fixtures | Update the fixtures deliberately; the golden/expected values are reviewed |
| Meta fixture is underpowered | Assert the structure and the underpowered verdict; the domain math is covered by PORT-001 |
| Timeframe is mistaken for a chart toggle | The UI labels it read-only; the docs say a new run is required |
| Contract generator rejects a byte-download command | Follow `run fetch`; if unsupported, use a local download with no view and adjust the contract |
| CLI `--out` path is mistaken for a server path | The shell writes locally; the server never receives a path |
| GraphQL rate limit blocks board fields | Create issues with REST; retry the field edits; verify the board before starting |
| Existing simulation commands regress | Run the existing service/shell/web suites; PORT-001 unchanged |

## 11. Stop conditions

Stop and report when:

- The board parent or a leaf cannot be created or linked.
- The model stage has no bundle for the chosen timeframe and the picker cannot
  show the available set.
- The continuity contract cannot be upheld without recomputing indicators or
  changing the model.
- The contract generator cannot represent the byte download and a human
  decision is needed.
- The meta evaluation would require a model, strategy, or signal-path change.
- The server SVG requires a new dependency.
- A test must be weakened to pass.
- A merge or destructive Git operation is requested without authorization.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Board | Parent and seven leaves exist, linked, Todo, Issue, Behaviour Claim | `gh issue view <parent> --json subIssues`; `gh issue view <leaf> --json projectItems` | 7 children; fields set | Parent #1557 + leaves #1558-#1564; 7 sub-issues; fields set; parent In Progress by container rule, leaf 1 In Progress, leaves 2-7 Todo | Pass | Orchestrator | 2026-12-06 | Step 0 |
| V02 | Timeframe | Detail/windows/series/show/picker show the bundle timeframe; no 5m default | `cargo test -p quantrule-simulation-service timeframe`; shell test; e2e | 300s for a 5m bundle; unknown before selection | Service timeframe test; shell show; browser e2e; 900s and unknown-before-load covered | Pass | Test Engineer | 2026-12-06 | Issue 1 |
| V03 | 500 default | New runs default to 500 window bars; override works | `cargo test -p quantrule-simulation-service window`; criteria test | 500; override respected | DEFAULT_WINDOW_BARS=500; criteria unit test; service series window_bars=500 | Pass | Test Engineer | 2026-12-06 | Issue 2 |
| V04 | Candles option | `candles` returns the requested marking count, clamped to the window | service/shell tests; e2e | 100 requested → 100 marking bars; 0/too large refused | 100 marking bars; 9999 clamped to 500; 0 refused; shell query tests | Pass | Test Engineer | 2026-12-06 | Issue 2/4 |
| V05 | Continuity data | A bar shared by two windows has identical OHLCV/EMA/panel and the same absolute bar/time; no indicator reset | `cargo test -p quantrule-simulation-service continuity`; domain test | identical values; first marking bar warmed | Shared bar OHLCV/EMA/panel equal across candle views; golden window fixture | Pass | Test Engineer | 2026-12-06 | Issue 2 |
| V06 | Context margin | The series/SVG includes context bars; context is not markable; marks stay in the marking window | service/shell/web tests | context present; markable false; mark refused outside | Context present and markable=false; mark outside the window refused; SVG context bands | Pass | Test Engineer | 2026-12-06 | Issue 2/3 |
| V07 | SVG renderer | Pure, deterministic, numbered | `cargo test -p quantrule-simulation svg`; golden hash | same bytes; data-bar per candle | 6 svg tests incl. checked-in chart.golden.svg; repeated bytes equal | Pass | Test Engineer | 2026-12-06 | Issue 3 |
| V08 | SVG edge cases | Empty, single candle, gap, zero volume, equal high/low, no marks, context at bundle edge | `cargo test -p quantrule-simulation svg` | renders without panic; labels correct | Empty, single candle, zero volume, equal high/low, no marks, context edge | Pass | Test Engineer | 2026-12-06 | Issue 3 |
| V09 | SVG route | Profile-scoped, correct content type, 404, determinism | service test | image/svg+xml; 404 unknown | image/svg+xml; profile 404; deterministic bytes | Pass | Test Engineer | 2026-12-06 | Issue 3 |
| V10 | SVG numbering | `data-bar`, `data-absolute-bar`, `data-time`, `data-context`; labels show marking and context | SVG golden/parse test | every candle has all four; labels readable | Golden and route parse every candle; e2e data-bar/context and labels | Pass | Test Engineer | 2026-12-06 | Issue 3 |
| V11 | CLI chart | Downloads to `--out`, prints path/timeframe/ranges; `--stdout` prints SVG | `cargo test -p quantrule-shell simulation_chart` | file bytes equal the route; path printed | 15 shell tests; file bytes equal the fixture; path/ranges printed; --stdout | Pass | Test Engineer | 2026-12-06 | Issue 4 |
| V12 | CLI candle JSON | `simulation series --json` has OHLCV/EMAs/panel/absolute bar/time/window bar/context/markable | `cargo test -p quantrule-shell simulation_series` | every candle complete; numbers match the SVG | Numbered table and shared candle JSON; e2e table and download | Pass | Test Engineer | 2026-12-06 | Issue 4 |
| V13 | GUI candle data | Candle table and JSON download match the CLI | `bun run e2e` Chromium/Firefox | same values/bar numbers | shared simulation-candles.json read by shell fixture and web unit; e2e table | Pass | Test Engineer | 2026-12-06 | Issue 4 |
| V14 | GUI chart | Candle/context controls, download, numbered chart | `bun run e2e` Chromium/Firefox | same spec/SVG as CLI | e2e candle/context apply, SVG download, numbered overlay; Chromium/Firefox | Pass | Test Engineer | 2026-12-06 | Issue 4 |
| V15 | Parity | Both clients send the same options; same SVG bytes; same candle data | option-parity test; e2e | same request/bytes/data | Same series/chart query strings in shell and web tests; shared JSON/SVG fixtures | Pass | Test Engineer | 2026-12-06 | Issue 4 |
| V16 | Meta route | Rows, cells, candidate, check, unmatched, origin | `cargo test -p quantrule-simulation-service meta` | structure; underpowered path | Service meta test rows/cells/unmatched/underpowered; 404/origin | Pass | Test Engineer | 2026-12-06 | Issue 5 |
| V17 | Meta continuity | A mark near the window edge has a complete forward path from the continuous bundle | service/domain test | forward path crosses the boundary; complete | 200-bar window mark at the last marking bar has finite return/MFE/MAE | Pass | Test Engineer | 2026-12-06 | Issue 5 |
| V18 | Meta math | Domain meta/review unchanged; PORT-001 green | `cargo test -p quantrule-simulation --test port_parity` | 6 passed | PORT-001 6 passed | Pass | Quant Validator (sequential) | 2026-12-06 | Issue 5 |
| V19 | Shell meta | Printed rows/cells/candidate/check; `--json` | `cargo test -p quantrule-shell simulation_meta` | values match the route | Shell meta printed rows/cells/candidate/check | Pass | Test Engineer | 2026-12-06 | Issue 6 |
| V20 | Browser meta | Panel rows/cells/candidate/check; jump-to-bar | Chromium/Firefox e2e | same values as shell | Chromium/Firefox meta panel and jump-to-bar | Pass | Test Engineer | 2026-12-06 | Issue 6 |
| V21 | Contract/docs | Commands/views/counts/docs agree; continuity and candle JSON documented | contract check; `check --all` | ok | contract ok: 98 commands, 131 views, 48 errors; governance check ok | Pass | Orchestrator | 2026-12-06 | Issue 7 |
| V22 | Full gate | Workspace tests, clippy, fmt, doc | `tools/gate.sh` | gate passed: full | gate passed: full | Pass | Orchestrator | 2026-12-06 | All |
| V23 | Web suites | Check, test, build, Chromium, Firefox | `bun run check && bun test && bun run build && bun run e2e`; Firefox | green | check 0; bun test 297; build; Chromium 160 pass/1 skip; Firefox 144 pass/17 visual skips | Pass | Test Engineer | 2026-12-06 | All |
| V24 | Regression | Existing simulation commands and PORT-001 unchanged | `cargo test -p quantrule-simulation-service -p quantrule-shell`; `bun test` | green | Full gate workspace tests; simulation service, shell, and web suites green | Pass | Code Reviewer | 2026-12-06 | All |
| V25 | Records/cleanup | Changelog, plan, AI log, board, worktree/branches | `git diff`; board read; `qr-governance worktree check` | complete; Done | PR #1565 merged at c90c3733; #1557-#1564 are Done and Closed on 2026-12-07; the main task worktree was removed and its local and remote branch deleted | Pass | Orchestrator | 2026-12-07 | Step 8 |
