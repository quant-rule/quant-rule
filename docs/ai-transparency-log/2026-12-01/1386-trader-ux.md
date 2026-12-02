# AI Transparency Log — Trader-First Campaign Closure

- Date: 2026-12-01..2026-12-02 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1386
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Close the trader-first front-end campaign after the 13 executable leaves and
record the decision-gated follow-ups. The campaign changed presentation, read
models, and evaluation display; it did not change signal generation.

## Material assistance

- Recorded the final verification table: all leaves and F01–F04/D01 are `Pass`.
- Recorded D3 (read-only `research validate`) and D4 (`backtest.chart.svg_export`
  and `backtest.chart.gestures`).
- Recorded D1 as a full run notes/tags schema and D2 as a read-only programme
  view; created follow-up issues #1414 and #1415.
- Recorded the suite-level walkthrough limitation and the absence of a published
  candle series.

## Verification and evidence

- Contract: 79 commands, 100 views, 37 errors.
- `governance check --all`: `governance check ok`.
- `tools/gate.sh` on `main`: `gate passed: full`.
- Web: 268 unit tests; 107 Chromium; 107 Firefox.
- Client parity: 4 passed.
- Worktrees/branches: 13 leaf worktrees and branches removed; board leaves Done.

## Learning and corrections

- The planned decision-gated IDs #1400/#1401 had been consumed by pull request
  numbers, so the approved follow-ups are #1414 and #1415.
- F01 is recorded as suite-level: the browser and shell tests cover every step
  and the shared view fixture, but no single Docker composed stack was run.
- A candle chart is not claimed; the published run artifacts carry equity and
  trades, not candles.
