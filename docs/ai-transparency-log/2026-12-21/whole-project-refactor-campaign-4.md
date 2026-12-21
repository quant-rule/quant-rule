# Whole-Project Refactor Campaign 4 — AI Transparency Log

- Date: 2026-12-21 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214)
- Plan: [`docs/execution-plans/2026-12-21/whole-project-refactor-campaign-4.md`](../../execution-plans/2026-12-21/whole-project-refactor-campaign-4.md)
- Assessment: [`docs/refactors/2026-12-21/whole-project-refactor.md`](../../refactors/2026-12-21/whole-project-refactor.md)

## 1. Intent and boundary

Run a fourth bounded Refactor Workflow campaign under the human instruction
"aproved proceed" after the Campaign 3 report. Selected findings:
`REF-2026-12-21-03` (Postgres store capability split), `REF-2026-12-21-06`
(registry-backed artifact columns), and `REF-2026-12-21-09` (browser source
size and file-size checker). No behavior/API/schema/dependency change; no git
closure operation.

## 2. Proposed versus implemented

- Proposed: three behavior-neutral seams in the Campaign 4 plan.
- Implemented: split the Postgres run and stage stores into capability modules
  with a single trait impl of thin delegations and moved the hypothesis store
  into its own module; added the `artifact-columns` sub-check under
  `model-contracts` with declared additions/exclusions for the 16 model lists;
  extracted `SimulationChartSurface.svelte` and the two web fixture modules;
  extended `file-size` to non-generated browser source. Selected findings are
  `Refactored`, not `Verified`.

## 3. Verification and evidence

- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D
  warnings`; `qr-governance check --all` (`governance check ok`); `tools/gate.sh`
  returned `gate passed: full` (exit 0; 4,787 passed, 0 failed, 56 ignored; 336
  browser tests). Test inventory is 4,843 listed (+7 checker tests). Browser
  `bun run check` 0 errors/0 warnings, `bun test` 336 passed, `bun run build`
  succeeded; targeted Chromium Playwright `simulation-screens.e2e.ts` and
  `simulation-chart.e2e.ts` passed 27/27. The 312-file fixture digest
  `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` and
  `quantrule help metrics` hash
  `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` are
  unchanged. Full Playwright suite not run.

## 4. Learning

- Rust rejects duplicate trait impl blocks for one type, so capability splits
  keep one trait impl and move bodies to inherent `pg_*` methods; SQL and bind
  order stay verbatim.
- A registry checker was chosen over generation because five existing column
  lists intentionally differ in order from the current registry; enforcing
  registry order would have required duplicating those lists as override data.
- Moving the SVG to a child component required passing the binding
  `data-testid` from the parent so the contract-binding test still observes the
  test id in `SimulationChart.svelte` while the DOM attribute is unchanged.
- `REF-2026-12-21-11` and `-12` (Low) remain open for a later approved campaign.
