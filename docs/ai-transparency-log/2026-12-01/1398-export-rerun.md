# AI Transparency Log — Report Export and Iteration

- Date: 2026-12-01..2026-12-02 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1398
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Share and repeat a result without recomputing it. `run export` prints a
Markdown or CSV document from the published report; the browser downloads the
same document kinds. The run detail adds Run again prefill and Compare to
previous using the existing `run.compare` read. No schema or metric changes.

## Material assistance

- Added `run export <run_id> --format markdown|csv` with shell document
  rendering; `--json` prints the raw `RunReport`.
- Added browser `reportMarkdown`/`reportCsv` and the report download controls;
  the Markdown uses the generated formats and CSV keeps raw values.
- Added Run again: it finds the run's config in the recent list, then prefills
  the dataset, config, and optional frozen model artifact on Configs.
- Added Compare to previous: it finds the previous succeeded run in the recent
  list and calls `run.compare`.
- Added shell, unit, and E2E coverage for Markdown/CSV, empty reports, rerun
  prefill, and compare previous; updated docs, changelog, plan, and this log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 78 commands, 99 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-shell --test http_commands run_export`: 3 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 265 passed.
- `cd apps/web && bun run e2e`: 101 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 101 passed.
- `cd apps/web && bun run e2e`: 101 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 101 passed.
- `tools/gate.sh`: `gate passed: full` on the final tree.

## Learning and corrections

- The run detail does not carry `config_id`, and the leaf forbids a schema
  change; Run again reads the recent run list to recover the config id.
- The browser Markdown export uses the generated formats while CSV keeps raw
  numbers; both are derived from the same `RunReport`.
- The shell export is a document, not a JSON envelope; `--json` deliberately
  prints the raw report so an agent can read the contract shape.
