# AI Transparency Log — Workbench, runs, and packs on the generated surface

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1363, slice `1363a` (workbench, runs, packs)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)
- Branch / base: `feat/1363a-workbench-runs-packs` from `main` at `f0d8c309`

## Intent and boundary

Migrate the workbench (model, strategy, portfolio), runs, and packs browser
screens to the generated contract. Stage submit forms and filter bars take their
fields and defaults from `stage.run.*`, `stage.list`, `run.list`, `pack.list`,
and `signal.list`; record tables and details render the generated
`StageRunSummary`, `StageRunDetail`, `RunSummary`, `RunDetail`, `PackSummary`,
`PackRecord`, `ArtifactSummary`, and `ArtifactRecord` views; conditional controls
read the server-owned `allowed_actions`. Every rendered record field carries
`data-field` and JSON `data-value`; run, pack, signal, decision, and event
payloads expose `RawJson`. No contract, generator, service, shell, or shared
component was changed. Two additive screen helpers back the migration:
`OptionsBar.svelte` renders the generated filter options for the three filter
bars, and `commandFilters.ts` validates a filter value against the generated
option and takes the limit default and bounds from it. The six shared
components, `optionForm.ts`, `recordView.ts`, `actions.ts`, `screens.ts`, and
`types.ts` are untouched.

## Verification and evidence

- `cd apps/web && bun run check` — 0 errors, 0 warnings.
- `cd apps/web && bun test` — 242 passed, 0 failed, 2804 expectations.
- `cd apps/web && bun run build` — 224 modules transformed; 407.89 kB JS.
- `cd apps/web && bun run e2e` — 82 passed, 0 failed (Chromium).
- One full-sequence attempt reused a sibling worktree's `vite preview` on port
  4173 and failed on unrelated pages; the same suite passed on an isolated port
  (82 passed) and then passed through the repository script once that server
  released 4173. No test was weakened to obtain a green run.
- No Rust command was run: the change is web-only, as the slice instructs.

## Learning, including rejected or corrected suggestions

- The retained static parity tests read the component source for a literal
  `data-testid="…"`. `ActionButton` receives its test id as a prop, so the id now
  sits on the control container that wraps it and the button remains inside.
  Rejected: editing `clientParity.test.ts` or `contractBinding.test.ts` to accept
  the prop form; #1365 owns replacing those tests and the instruction forbids
  weakening them.
- `RawJson` renders the whole record as text even while the disclosure is
  closed, so loose `getByText` assertions began matching both the field and the
  JSON. The E2E assertions were scoped to `data-field` cells, which is the
  conformance surface the corpus needs, instead of removing the raw view.
- A failed run now lists the artifacts its record carries, because `RunDetail`
  is a generated all-field view. The old test that expected the artifact section
  to disappear was replaced by one that asserts the recorded artifact field is
  visible while the download control is withheld by `allowed_actions`. The field
  is not dropped to preserve an old layout.
- The `stage.list` `kind` option is exposed inside the three workbench tabs. Each
  tab still defaults to its own kind and filters rows by the selected kind; an
  explicit change is a deliberate widening, not a leak. This keeps the shell
  `stage list --kind` reachable from the browser.
- `signal show` declares `fetch`, but `ArtifactRecord` has no `allowed_actions`,
  so the signal download stays a plain button. Adding the field to
  `ArtifactRecord` is a contract decision, not a screen change; it is reported
  rather than worked around.
