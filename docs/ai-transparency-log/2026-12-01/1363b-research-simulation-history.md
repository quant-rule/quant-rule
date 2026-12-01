# AI Transparency Log — Research, Simulation, History, and Supporting Screens

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1363 (second slice: research, simulation, history, help, connection, operations, profiles, inspect)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)
- ADR: [`docs/adr/2026-12-01/1358-one-contract-two-hosts.md`](../../adr/2026-12-01/1358-one-contract-two-hosts.md)
- Branch: `feat/1363b-research-simulation-history`
- Base: `f0d8c309` (the #1362 browser foundation merge on `main`)

## Intent and boundary

Migrate the remaining browser research screens to the generated contract
surface without changing the contract, generator, shell, services, command
names, or routes. `ResearchPanel`, `SimulationRunsPanel`,
`SimulationRunDetail`, `SimulationChart`, `SimulationMarksTable`,
`SimulationCheckPanel`, `SimulationDecisionPanel`, `HistoryPanel`,
`HelpPanel`, `ConnectionPanel`, `OperationsPanel`, `ProfilesPanel`, and
`InspectPanel` now render generated `ViewSpec` fields, use generated option
specs where the contract exposes the values, and derive enabled controls only
from the server-owned `allowed_actions`. The old parity tests and fixtures are
retained; #1365 owns their deletion. No workbench, dataset, config, run, pack,
or D2a screen was changed.

## Implemented

- Research: `OptionForm` for `research create` and `research decide`;
  `RecordDetail`/`RecordTable` for the improvement run, comparison, baseline,
  and invalidation views; `ActionButton` for submit, decide, compare, archive,
  and erase; raw JSON; comparison identity fields and manifest preserved.
- Simulation: generated list/detail views, generated `simulation list` status
  and limit values, `created_at` and counts, `ActionButton`/`actionState` for
  mark/unmark/oracle/check/decide, exact check `verdict`, explicit neutral mark,
  arbitrary human-mark deletion, session undo, and a generated series-field
  table on the chart.
- History: generated `HistoryRow`, `allowed_actions` row controls, limit 50
  and archived-excluded defaults, typed erase confirmation, and a non-mutating
  archive/erase preview that prints the shell's `would <action> <kind> <id>`.
- Help: the generated `COMMANDS` and `HELP_TOPICS` only; no hand-written
  command table remains in the panel.
- Connection: full `VersionInfo` including contracts and `client_contract`,
  generated `CONTRACT_HASH` comparison, and `client.contract_mismatch` as a
  blocking state. Token storage and the token tests are unchanged.
- Operations, profiles, and inspect: generated views, raw JSON, and
  `data-field`/`data-value` coverage.

## Verification and evidence

Run from `apps/web/` on the final tree:

- `bun run check` — 0 errors, 0 warnings.
- `bun test` — 235 passed, 0 failed, 2782 expectations across 34 files.
- `bun run build` — Vite build passed; 221 modules, 398.95 kB (101.18 kB
  gzip).
- `bun run e2e` — 84 passed, 0 failed (Chromium).

The E2E cases cover the underpowered check verdict, simulation counts, research
comparison identity, version contracts and the contract-hash mismatch, the
neutral mark, a server-loaded human mark deletion, the history preview, help
topics, and the list defaults. No Rust gate was run because the change is
limited to `apps/web/`.

## Learning, including rejected or corrected suggestions

- The simulation list does not need raw JSON: adding it made an existing
  profile-scope assertion match both the table cell and the `<pre>` text. The
  raw JSON stays on the run detail, where it belongs.
- The decision panel first nested a generated `OptionForm` inside another
  `<form>`; nested forms are invalid. The outer element is now a `<div>` and
  the `ActionButton` drives the decision.
- A global application gate for `client.contract_mismatch` was considered and
  kept out of this slice: the connection state blocks the stale surface and the
  existing screens render only from the active connection; a global route gate
  is an application-shell decision, not a screen change.
- The contract binding test reads literal `data-testid` strings. The research
  submit control keeps a wrapper with that literal rather than relaxing the
  test or editing the shared `ActionButton`.

## Contract gaps observed

- `PositionalSpec` carries no `values`, so the generated `simulation decide`
  entry names `test|refine|stop` only in its usage text. The panel keeps a
  three-value radio group next to the generated note option and generated
  `decide` action; a fully generated decision enum needs a contract change.
- `VersionInfo.contracts` is a `[name, version]` tuple array on the wire, while
  the generated `ContractEntry` view describes objects with `name` and
  `version`. The connection panel renders the tuple table directly and emits
  `contracts.name`/`contracts.version`; using `RecordTable` there would need the
  contract or the server shape to agree.
- The shell at this base has no `client.contract_mismatch` implementation, so
  the browser uses the ADR code and a message that names both hashes. An exact
  shell-message match needs the shell-side check in the E2/E3 slice.
- `ImprovementRunDetail` has no `archived_at` and publishes no archive/erase
  action; the browser gates those from the selected summary row's
  `allowed_actions`, which is the server's documented split.
