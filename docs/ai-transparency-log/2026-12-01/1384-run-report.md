# AI Transparency Log — Run Report Summary

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1384
- Plan: [`docs/execution-plans/2026-12-01/1384-run-report.md`](../../execution-plans/2026-12-01/1384-run-report.md)
- Claim type: Behaviour Claim

## Intent and boundary

Add a metrics-only report for a finished backtest so both clients can read the
published `portfolio/metrics.json` without downloading artifacts. The report is
a read model: it does not recompute a return, a drawdown, a trade statistic, or
a monthly return, and it does not change model, strategy, execution, portfolio,
or analytics behaviour.

## Material assistance

- Added the `run.report` command and the `RunReport`, `RunMetrics`, and
  `MonthlyReturn` contract views; regenerated the shell table, browser specs,
  contract hash, surface fixture, and generated docs.
- Added the API report types and serde tests, the evidence route and artifact
  verification, the gateway route, the shell parser/handler/renderer, and the
  browser `RunReport.svelte` component and Run detail toggle.
- Added evidence route tests for a finished run, a metrics-less run, a queued
  run, a missing run, malformed metrics, and a changed blob; shell text/JSON
  tests; two Playwright cases; and the parity/conformance count updates.
- Updated the living architecture, client, manual, changelog, plan, and AI log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 68 commands, 81 views, 37 errors`.
- `cargo test -p quantrule-api report`: 9 tests passed.
- `cargo test -p quantrule-evidence-service --test report`: 6 tests passed.
- `cargo test -p quantrule-gateway --test surface`: 11 tests passed.
- `cargo test -p quantrule-shell`: 70 unit tests and the command tests passed,
  including `run_report_prints_the_published_metrics_and_months` and
  `run_report_json_prints_the_report_object`.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 246 passed, 0 failed.
- `cd apps/web && bun run e2e`: 90 passed (Chromium), including the published
  report and the non-succeeded note.
- `cd apps/web && bunx playwright test --project=firefox`: 90 passed.
- `tools/gate.sh`: `gate passed: full` with the worktree-local target directory.
- `qr-governance check --all`: `governance check ok`.

## Learning and corrections

- The first API parse used `deny_unknown_fields` on the metrics artifact; the
  published artifact also carries `schema` and `open_position`, so the test
  caught the contradiction and the attribute was removed from the artifact
  reader. The report still publishes only the fields it names.
- The report is assembled in the evidence service, not in either client. The
  browser does not parse the artifact, so the shell and browser cannot drift.
- Trades, equity, comparison, charts, config upload, and navigation changes were
  deliberately left out of this slice; they remain follow-up work.
- The report publishes raw numbers and clear labels. A shared percent/currency
  format contract is a later slice, not hidden client arithmetic.
