# AI Transparency Log — Backtest Chart and Trade Attribution

- Date: 2026-12-01..2026-12-02 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1396
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Make a result inspectable: draw a deterministic equity/drawdown SVG from the
published `run.equity` series, overlay entry/exit markers from the published
`run.trades` rows, and open a marker's published bars and evidence. The chart
uses no library, clock, or random source, and it never recomputes a metric. The
two presentation-only IDs were approved by the human on 2026-12-02.

## Material assistance

- Recorded `backtest.chart.svg_export` and `backtest.chart.gestures` in the
  contract presentation-only set with the Human approval and date; updated the
  validator to carry per-entry approval dates.
- Added `chart.ts` geometry: sorted points, fixed viewBox, fixed two-decimal
  path strings, separate equity/drawdown paths, and nearest-point trade markers.
- Added `RunChart.svelte` to the Report tab with keyboard/pointer markers, a
  trade detail card (entry/exit bar, price, fees, net, reason), and SVG export.
- Added unit tests for determinism, markers, empty/single-point series, and E2E
  tests for the chart path, reload stability, marker/keyboard attribution,
  export, and an absent equity series.
- Updated docs, changelog, plan, and this log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 79 commands, 100 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 268 passed.
- `cd apps/web && bun run e2e`: 107 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 107 passed.
- `tools/gate.sh`: `gate passed: full` on the final tree.

## Learning and corrections

- No candle series is published in a run artifact, so the chart uses the
  published equity/drawdown series and trade markers; a candle chart would need
  a new server read and is not part of this change.
- The marker is a small SVG circle; the E2E click uses `force` because Playwright's
  actionability check is stricter than a pointer click on the chart. Keyboard
  focus and Enter exercise the same selection path.
- The presentation-only validator previously hardcoded a single approval date;
  it now maps each approved ID to its own date.
