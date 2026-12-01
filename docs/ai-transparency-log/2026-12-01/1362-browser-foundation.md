# AI Transparency Log — Browser Generated Foundation

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1362 (browser generated foundation, D1)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)
- ADR: [`docs/adr/2026-12-01/1358-one-contract-two-hosts.md`](../../adr/2026-12-01/1358-one-contract-two-hosts.md)
- Branch: `feat/1362-browser-foundation`
- Base: `2e329dd6` (#1360 merged); `8e465c36` (#1364) merged before final review

## Intent and boundary

Implement the foundation that makes the browser render from the generated client
contract: generic option form, record table, record detail, action button, and
raw JSON components; an exhaustive `Record<CommandId, ScreenBinding>`; and the
first proof migration of the datasets and configs screens. The change is limited
to `apps/web/`. It does not change the contract, generator, shell, services, or
command behavior, and it adds no dependency.

Simulation, research, packs, runs, workbench, history, inspect, operations,
profiles, and help are not migrated; D2 (#1363) owns them. The old parity tests
and `capabilities.ts` are retained; #1365 owns their replacement.

## Implemented

- `OptionForm.svelte` with `optionForm.ts`: every option and positional derived
  from a `CommandSpec`, including labels, required markers, enum selects,
  defaults, min/max hints, file/JSON controls, a bindable `value`, an optional
  `only` projection, and a split option/positional payload.
- `RecordTable.svelte`, `RecordDetail.svelte`, and `recordView.ts`: every
  `ViewSpec` field emitted as a column or label/value row; nested object views
  and array item views expand recursively; every leaf carries `data-field` and
  JSON-encoded `data-value`.
- `ActionButton.svelte` and `actions.ts`: a control renders only when the record
  publishes `allowed_actions`, and is enabled only when the action is named.
- `RawJson.svelte`: a `<details>` disclosure over `JSON.stringify` with a copy
  button; no hand-built value text.
- `screens.ts`: an explicit `Record<CommandId, ScreenBinding>` so a new generated
  command fails `svelte-check` until a screen names it.
- `DatasetsPanel.svelte` and `ConfigsPanel.svelte` migrated to the generic
  components; existing test ids, E2E behavior, and printed values are retained.
  The dataset and config details also show the raw JSON.
- Tests: `contractBinding.test.ts`, `recordView.test.ts`, `optionForm.test.ts`,
  and `actions.test.ts`. E2E datasets/configs assertions now also check the
  generated `data-field`/`data-value` map.

## Verification and evidence

Run from `apps/web/` on the final tree, after merging `origin/main` at
`8e465c36`:

- `bun run check` — 0 errors, 0 warnings.
- `bun test` — 230 pass, 0 fail, 2762 expect() calls across 34 files.
- `bun run build` — Vite build succeeded; 220 modules, 414.71 kB (103.40 kB gzip).
- `bun run e2e` — 78 Chromium tests passed.
- `qr-governance check --checker client-parity` — `governance check ok`.
- `qr-governance check --checker command-surface` — `governance check ok`.
- `qr-governance check --checker doc-length` — `governance check ok`.

The tests assert every generated command has a binding, every binding matches
the generated `browser` block, every binding names a section, component, and test
id that exists, and every field of a nested/array `ViewSpec` is emitted with its
raw value.

## Learning, including rejected or corrected suggestions

- Rejected deriving `SCREEN_BINDINGS` from `COMMANDS`: a new command would be
  bound automatically and `svelte-check` would not fail, which defeats the
  requirement. The explicit record plus `contractBinding.test.ts` keeps the
  contract as the source and still forces a screen decision.
- Rejected adding a DOM test harness or a component-testing dependency: no
  dependency is approved. The rendering decisions live in pure helpers
  (`formFields`, `tableCells`, `detailRows`, `actionState`), so the unit tests
  exercise the same code the components call.
- Corrected the initial idea of stringifying a `File` for `data-value`; it
  produces `{}`. The form uses the file name, or `null` when no file is chosen.
- `simulation.check.show` is bound to the generated test id `sim-check-stored`,
  but `SimulationCheckPanel.svelte` only carried `sim-check`. The old
  `surface.json` still names `sim-check` for both check commands. A two-line
  `data-testid="sim-check-stored"` wrapper was added around the stored-check
  verdict so the binding resolves. This is the only D2 screen touched and it
  changes no field, option, route, or visible behavior.
- The `allowed_actions` field is rendered by the generic views and read by
  `ActionButton` from the record itself; no client state predicate is added. No
  migrated D1 screen wires an archive/erase control yet, because adding
  destructive dataset actions is D2 screen work.
- No contract change was invented. An object field with `view: null` (for
  example `CheckSide.filter`) is rendered as one raw JSON value rather than
  expanded; expanding it would need a declared view. A `directory` positional has
  no browser-native control and renders as text; D2 can compose the fetch screen
  without that field.
