# AI Transparency Log — Table Scale and Shared Formats

- Date: 2026-12-01..2026-12-02 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1397
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Make hundreds of runs and research rows readable. Numeric fields carry one
contract `format` and one `direction`; a single formatter renders them in
tables, details, the report, trades, and equity. The backtest and research
tables gain URL-backed filters, sorting, offset paging, and column selection;
the backtest table adds explicit bulk compare and archive. Raw values remain in
`data-value` and `--json`; sorting and paging are presentation over server rows,
never a new metric.

## Material assistance

- Added `direction` to the generated `FieldSpec` and validated it; added
  `format`/`direction` metadata to run metrics, trades, equity, monthly returns,
  and research validation.
- Added `formatNumber`/`formatValue` in `recordView.ts`; the report, trades,
  equity, generic tables, and details use it.
- Added URL-backed table state with sort, offset, page size, and columns; the
  router now carries a query in the fragment.
- Extended `RecordTable` with sortable headers, row selection, select-all, and
  visible-column filtering.
- Added backtest sorting, paging, column selection, bulk compare, and bulk
  archive; added research sorting, paging, column selection, and URL filters.
- Added unit and E2E coverage for the format matrix, URL state, pagination
  boundary, sorting, column hiding, selection, bulk compare, and bulk archive.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 77 commands, 99 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-governance --lib an_unknown_field_direction`: passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 262 passed.
- `cd apps/web && bun run e2e`: 98 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 98 passed.
- `cd apps/web && bun run e2e`: 98 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 98 passed.
- `tools/gate.sh`: `gate passed: full` on the final tree.

## Learning and corrections

- `pageRows` initially clamped to `rows.length - pageSize`, which made the last
  partial page two rows; it now clamps to the last row, so a 3-row table with a
  2-row page shows one row on page 2.
- URL state lives in the fragment query, not the URL search; the E2E assertions
  parse the hash explicitly.
- The research panel's mount-time URL sync cleared a deep-linked record id; it
  now preserves `recordId()`.
- The browser fetches a 200-row window for paging while the visible page size
  stays the shell's default 50; the request limit and the page size are separate
  concepts.
