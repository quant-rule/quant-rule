# AI Transparency Log — configurable simulation charts and meta evaluation

- Date: 2026-12-06 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash)
- Work item: #1557 and leaves #1558–#1564
- Execution plan: [`docs/execution-plans/2026-12-06/1557-configurable-simulation-charts.md`](../../execution-plans/2026-12-06/1557-configurable-simulation-charts.md)

## Intent and boundary

The agent implemented the approved plan: a continuous simulation series with a
500-bar marking default, a context margin, a pure numbered SVG renderer, the
server SVG and meta routes, the shell chart/series/meta surfaces, the browser
candle table and meta panel, and the contract/docs/test updates.

The boundary stayed as approved: no model, strategy, execution, portfolio, or
analytics behavior changed; no PNG renderer, resampling, new database column, or
new dependency was added. No commit, push, pull request, merge, tag, release,
deployment, or destructive Git operation was performed; those remain behind the
human approval gate.

## Verification and evidence

- `cargo test -p quantrule-simulation` — 78 unit tests and 6 PORT-001 tests passed.
- `cargo test -p quantrule-simulation-service` — all integration targets passed,
  including the new `simulation_chart_meta` tests for timeframe, continuity,
  candles/context, SVG determinism and profile scope, meta rows, and the edge
  forward path.
- `cargo test -p quantrule-shell --test http_commands simulation` — 15 passed,
  including the numbered candle table, SVG download/stdout, and meta output.
- `cargo test -p quantrule-shell --test command_surface` — 4 passed after the
  deliberate help fixture update for `simulation series` and `simulation show`.
- `bun run check` — 0 errors, 0 warnings.
- `bun test` — 297 passed, 0 failed.
- `bun run e2e` Chromium — 160 passed, 1 skipped, after updating the deliberate
  help visual baseline and adding the meta-panel and candle-download tests.
- `bunx playwright test --project=firefox` — 144 passed, 17 visual tests skipped
  by the existing Firefox project configuration.
- `qr-governance contract check` — `contract ok: 98 commands, 131 views, 48 errors`.
- `qr-governance check --all` — `governance check ok`.
- `tools/gate.sh` — `gate passed: full` (fmt, clippy with `-D warnings`, workspace
  tests, rustdoc, and governance checkers).

The shell and browser tests now read the same checked-in candle JSON and chart
SVG fixtures under `tests/fixtures/client-parity/`, so the CLI/GUI parity claim
is evidence rather than an assumption.

The CI end-to-end target found two focus/scroll flakes in the existing chart
test. Both were corrected by scrolling the chart back into view after the note
fill, asserting the selected bar, and focusing the chart before the quick-mark
key; the chart's per-candle data overlay is now non-interactive. The subsequent
run passed every required check.

PR #1565 merged at `c90c3733` after `plan_and_check`, `rust`, `web`,
`web-cross-browser`, `web-e2e`, and `Gate` passed. #1557-#1564 are Done and
Closed on 2026-12-07. The main task worktree and its local and remote branch
were removed.

## Learning and corrections

- The plan said the series should be one continuous array. That required the
  chart to map a mark's marking-window bar to a slice index; the mapping is
  explicit in `marking_offset` and `window_bar_offset` rather than inferred from
  the array position.
- The first SVG count assertion counted the root and title attributes; the test
  was corrected to count candle groups, not to weaken the renderer.
- The edge-forward-path test initially used a window that ended in 2020, outside
  the recorded label window. The test now selects a 200-bar window so the last
  marking bar is still inside 2018–2019 and the forward path crosses the window
  edge, which is the invariant the plan names.
- The shell fixture grew past the 1,000-line file limit. The simulation response
  bodies were moved to `tests/support/simulation_fixtures.rs` instead of
  suppressing the size check.
- The help visual baseline changed because the command table grew by two rows;
  it was regenerated deliberately for the help screen only.
