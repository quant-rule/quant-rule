# AI Transparency Log — Run Comparison

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1388
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Compare any two succeeded runs' published portfolio metrics in both clients.
`run compare` reads each run's recorded `portfolio/metrics.json`, returns the
candidate, baseline, delta, and direction-of-good, and never recomputes a
metric. The comparison is unavailable with a note when either run is unfinished
or has no metrics.

## Material assistance

- Added `run.compare` and the `RunComparison`/`RunComparisonRow` views;
  regenerated the shell table, browser specs, hash, surface, and docs.
- Added API types and an evidence route that reads and verifies both metric
  artifacts; added the gateway route and deadline test.
- Added shell text/JSON output and the browser Compare tab; added API, evidence,
  gateway, shell, and Chromium E2E tests.
- Updated the campaign plan row, docs, tutorial, changelog, and this log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 71 commands, 87 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-api comparison_tests`: 1 passed.
- `cargo test -p quantrule-evidence-service --test report`: 10 passed.
- `cargo test -p quantrule-gateway --test surface`: 11 passed.
- `cargo test -p quantrule-shell --test http_commands run_compare`: 1 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 246 passed.
- `cd apps/web && bun run e2e`: 92 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 92 passed.
- `tools/gate.sh`: `gate passed: full`.

## Learning and corrections

- The comparison table initially used `add_optional` for `unrealized_pnl`, which
  is a non-optional published field; the compiler caught it and the row now uses
  the scalar helper.
- The test helper now derives the run seed from the artifact name and body so two
  finished runs can coexist in one in-memory store.
- Direction is explicit metadata (`higher`, `lower`, `neutral`), not a client
  heuristic; delta is candidate minus baseline.
