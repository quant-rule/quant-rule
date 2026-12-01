# AI Transparency Log — Run Trades and Equity

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1387
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Add `run trades` and `run equity`, with browser Run detail Trades and Equity
views, over the published `portfolio/trades.csv` and `portfolio/equity.csv`.
The evidence service reads and verifies the recorded artifacts; no client
recomputes a trade statistic, return, or drawdown. The slice does not change
model, strategy, execution, portfolio, or analytics behaviour.

## Material assistance

- Added two commands and four contract views; regenerated the shell table,
  browser specs, hash, surface, and generated docs (70 commands, 85 views).
- Added `RunTrade`, `RunTrades`, `RunEquityPoint`, and `RunEquity` API types.
- Added a shared artifact reader and evidence routes for trades and equity,
  including size/hash verification, trade limits, missing-artifact notes, and
  malformed CSV handling.
- Added gateway routes and deadline tests; shell text/JSON handlers; browser
  Trades/Equity tabs; Chromium E2E; API/evidence/shell tests; docs and changelog.
- Added the two commands to the client-parity command list and the command
  tutorial.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 70 commands, 85 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-api result_tests`: 2 passed.
- `cargo test -p quantrule-evidence-service --test report`: 8 passed.
- `cargo test -p quantrule-gateway --test surface`: 11 passed.
- `cargo test -p quantrule-shell --test http_commands`: trades/equity tests passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 246 passed.
- `cd apps/web && bun run e2e`: 91 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 91 passed.
- `tools/gate.sh`: `gate passed: full`.

## Learning and corrections

- The test helper reused a fixed run seed and leader lease, so two finished runs
  collided. It now derives the run seed from the artifact name and releases the
  leader lease after completion.
- The trades view first summed fees in the browser; that was removed. Fees,
  commission, and funding are separate published columns, and no arithmetic
  remains in the client.
- The client screen table cannot name three components in one cell; it names the
  owning report component and describes the Trades/Equity subviews in prose.
