# AI Transparency Log — Coverage and Partition Context

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1392
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Add `inspect coverage <data_version>` and the Inspect Coverage view: timeframe
coverage shares and overlap with the fixed research partitions, including
holdout and excluded-2023 warnings. The read is diagnostic and never evidence.
Partition overlap is derived from the declared UTC windows; the client does no
date arithmetic.

## Material assistance

- Added `CoverageReport`, `TimeframeCoverage`, and `PartitionCoverage`; added the
  data-service `/inspect/coverage` route and the shell command.
- Added the browser Coverage mode with timeframe and partition tables and
  explicit holdout/2023 notices.
- Added data, shell, gateway, and Chromium E2E coverage; updated the campaign
  plan, docs, changelog, and this log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 74 commands, 92 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-data-service --test routes a_dataset_is_inspected`: passed.
- `cargo test -p quantrule-shell --test http_commands inspect_coverage`: passed.
- `cargo test -p quantrule-gateway --test surface`: 11 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 247 passed.
- `cd apps/web && bun run e2e`: 93 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 93 passed.
- `tools/gate.sh`: `gate passed: full`.

## Learning and corrections

- The coverage share is computed on the server from published counts; the
  browser only formats it.
- Partition overlap is half-open at the exclusive end; overlap days are rounded
  up so a same-day overlap is visible.
- The first data test moved `Arc<DataState>` into the timeframes router; it now
  clones the state for the coverage read.
