# AI Transparency Log — Overview and Trader-First Navigation

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1394
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Land on work, not setup: add a server-composed `overview` read model and a
browser Home, and group the screens as Overview, Data, Design, Backtest,
Results, Research, and System. The overview reads existing records and computes
no metric. Workbench is presented as Diagnostics and Runs as Backtests; every
screen and command remains reachable.

## Material assistance

- Added `Overview`, `OverviewRun`, `OverviewResearch`, `OverviewDataset`, and
  `OverviewCounts`; added `GET /overview` and the shell `overview` command.
- Added an internal dataset list to the data service and `DatasetClient`
  `dataset_summaries` so the overview can show data freshness without a client
  aggregate.
- Added the browser `OverviewPanel.svelte`, the grouped sidebar, the Overview
  default route, and click-through to runs, research records, and datasets.
- Added `help groups`; the shell group table mirrors the browser navigation.
- Added evidence, shell, gateway, data, conformance, and E2E tests; updated
  docs, changelog, plan, and this log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 76 commands, 99 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-evidence-service --test overview`: 2 passed.
- `cargo test -p quantrule-data-service --test routes`: 26 passed.
- `cargo test -p quantrule-shell --test client_parity`: 4 passed.
- `cargo test -p quantrule-gateway --test surface`: 11 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 253 passed.
- `cd apps/web && bun run e2e`: 97 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 97 passed.
- `tools/gate.sh`: `gate passed: full` on the final tree.

## Learning and corrections

- The browser tests looked for the old Workbench and Runs labels; they now use
  Diagnostics and Backtests. The command families and URLs are unchanged.
- The client-doc checker expected the literal `Workbench — <tab>` rows; it now
  checks `Diagnostics — <tab>` so the document and navigation cannot drift.
- The overview counts are computed from the server lists before the display cap:
  active, succeeded, and pending counts are not silently truncated.
- The default browser route moved from Connection to Overview; the Connection
  and token tests navigate to `#/connection` explicitly.
