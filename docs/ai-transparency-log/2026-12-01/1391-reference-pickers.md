# AI Transparency Log — Reference Pickers and Lookup Metadata

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1391
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Add contract-owned lookup metadata to reference options and positionals, render a
generated combobox in the browser, and print the same source as a shell help
hint. The CLI still accepts an id; a lookup is presentation and discovery, not a
new domain rule.

## Material assistance

- Added `lookup` to the generated Rust and TypeScript option/positional specs,
  with validation for the allowed sources.
- Added `RecordPicker.svelte` as a combobox with a datalist; it fetches datasets,
  configs, stage artifacts, stages, packs, baselines, signals, runs, and
  simulation bundles. A lookup failure or an empty source leaves the field
  editable.
- Integrated the picker in the generated form and added `lookup:` lines to the
  shell command help.
- Annotated the reference options and positionals across run, stage, config,
  research, signal, pack, inspect, verify, and simulation commands.
- Added contract validation, form metadata, and E2E coverage; updated docs and
  changelog.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 73 commands, 89 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-governance --lib an_unknown_lookup`: 1 passed.
- `cargo test -p quantrule-shell --test client_parity`: 4 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 247 passed.
- `cd apps/web && bun run e2e`: 93 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 93 passed.
- `tools/gate.sh`: `gate passed: full` (final run on the committed tree).

## Learning and corrections

- The first implementation used a `<select>`; it broke tests and made an empty
  source unusable. The combobox keeps typed ids and suggestions.
- The form disabled the picker when submission was incomplete, which made the
  signal form impossible to fill. The field remains editable; only the submit
  button is disabled.
- A failed lookup shows a hint but never blocks manual entry.
