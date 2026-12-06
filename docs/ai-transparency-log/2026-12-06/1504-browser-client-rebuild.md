# AI Transparency Log — #1504 Browser Client Rebuild

- Date: 2026-12-06 (UTC)
- Tool: OpenCode / MiniMax M4
- Work item: #1504 (container) with sub-issues #1505–#1537
- Execution plan: `docs/execution-plans/2026-12-06/1504-browser-client-rebuild.md`

## Intent and boundary

The human asked for a review of the browser client and a plan to make it usable and
understandable for quantitative traders while keeping feature parity with the shell,
then approved the plan and instructed full implementation without stopping.

AI performed the read-only review, the plan, the board setup, and the implementation.
The human owns acceptance, the commit and push gates, the pull requests, the merge, and
the board transitions to `In Review` and `Done`. The security, quant, and code-review
passes in this work are sequential passes by the same agent unless a subagent is named;
no independent review is claimed.

## Review and planning (implemented)

- Live inspection of the running Compose stack, the shell binary, and every browser
  screen through Chromium, with 17 screenshots and printed output as evidence.
- Two read-only subagents: a per-component UX audit of all 46 Svelte components and a
  full 94-command parity audit of the shell against the browser.
- A 33-sub-issue decomposition on the GitHub board under container #1504, each with one
  claim type, a phase line, and its dependencies.

## Verification and evidence

- Baseline evidence captured 2026-12-06: the 585-row config screen, the 4,000-pixel run
  record, the six-decimal metrics, the two-scale equity chart, the epoch-second inspect
  output, and the nominal-parity test assertions.
- The parity audit recorded 78 Full, 15 Partial, and 1 Missing command, and quoted the
  assertions that allow a dropped option to pass.
- Verification results for the implementation are recorded in the plan verification table
  as each row is observed; no result is written before it is run.

## Implemented (updated as work lands)

- Phase 0 is implemented and committed: the token sheet and guard test, the data-display
  primitives, the interaction primitives, the type-aware formatter, and the URL binding
  for every record.
- The overview read model carries published per-result metrics, and the shell prints them.
- The run, stage, dataset, inspect, and config screens are rebuilt. Four parallel
  subagents implemented the screens under a frozen shared layer; the orchestrator
  migrated the affected e2e assertions and finished one interrupted panel.
- Observed: `bun run check` 0 errors; `bun test` 297 pass; Chromium e2e 153 passed and 1
  skipped (accounts live); Firefox e2e 137 passed and 17 skipped (the layout baseline is
  Chromium-only); `cargo test` for `quantrule-api`, `quantrule-evidence-service`, and
  `quantrule-shell` passed; `tools/gate.sh` printed `gate passed: full`; `qr-governance
  contract check` and `check --all` printed ok.
- The Phase 2 and 3 screens were built by six parallel subagents under a frozen shared
  layer; the orchestrator reviewed every result, migrated the affected e2e assertions, and
  fixed the defects the migration exposed: a numeric criteria binding that threw on
  submit, a chart that captured a key twice at two handler levels, a chart toolbar that
  lost the keyboard scope after a click, and a research list that fetched a different
  limit than it showed.

## Learning

- Rejected: a server-side PDF renderer. The browser prints the published report with a
  stylesheet, so a renderer, a route, and a command would be added for nothing.
- Rejected: a component kit and a chart library. A dependency is a human decision, and
  the release image and gate grow with it.
- Rejected: resetting the disposable accounts volumes. It deletes data and needs explicit
  authorization, so sign-in is verified from code and fixtures and the limitation is
  recorded as open decision O-1.
- Corrected: the first board pass wrote a mistyped Status field id and left the container
  Status unset; the fields are now resolved by name at run time.
- Corrected: the exit lab was assumed to need new port-parity evidence. PORT-001 already
  covers `exit_lab`, so the issue needs a route, a command, and clients only.

## #1526 simulation exit lab (2026-12-06)

### Intent and boundary

- Expose the existing `quantrule-simulation::exit` comparison to both clients. The
  change adds a route, a command, a browser panel, tests, and documentation; it does
  not change a model, strategy, execution, or portfolio rule and adds no dependency.
- The route reads the recorded bundle and the stored human marks, derives the label
  window from published bar times, and uses the run's pre-registered check event and
  check window for the check set. It writes no run artifact and never feeds the signal
  path.

### Implementation

- Added `POST /simulation/runs/{id}/exit-lab`, the `simulation exit-lab` command, the
  generated contract table and docs, `SimulationExitLab.svelte`, and printed-output,
  service, API, and end-to-end tests.
- The browser panel sends the five optional bracket fields; the shell sends only the
  options the user names; the service applies the recorded defaults and validates the
  bracket before calling the published entry point.

### Verification and evidence

- `cargo test -p quantrule-simulation --test port_parity` — 6 passed, including the
  exit-lab cases, the reordered-input case, and the determinism case.
- `cargo test -p quantrule-simulation-service --test simulation_exit_lab` — 5 passed:
  the comparison, the requested bracket, unusable configurations, a run without a
  selection, and profile isolation.
- `cargo test -p quantrule-shell simulation_exit_lab` — 2 passed: the printed output
  and request body, and a non-numeric option refused before the gateway.
- `cd apps/web && bun run check` — 0 errors, 0 warnings; `bun test` — 295 passed;
  Chromium and Firefox simulation e2e — 16 passed each; the full Chromium suite —
  155 passed, 1 skipped (accounts live); the full Firefox suite — 139 passed, 17
  skipped (the visual baseline is Chromium-only).
- `qr-governance contract check` — `contract ok: 95 commands, 122 views, 47 errors`;
  `qr-governance check --all` — `governance check ok`; `tools/gate.sh` — `gate passed: full`.
- Quant roles: the Quant Researcher protocol pass, the Quant Developer implementation
  pass, and the Quant Validator reproduction pass were sequential passes by the same
  agent, not independent agents. No claim of independent review is made. The
  validator's evidence is the PORT-001 comparison, the deterministic route test, and
  the fact that the route calls `build_with_entries` without new arithmetic.

### Learning

- Corrected the first design: the check set is the run's recorded check event, not the
  oracle marks. The historical SIM-03 lab and the recorded check config use the event
  window; comparing oracle marks would test a different sample and duplicate the label
  logic.
- The contract generator validates command order against the generated shell table, so
  a new command requires regenerating the table rather than hand-editing its position.
- The shared parity fixture is float-sensitive: rewriting `view.json` through
  `JSON.stringify` changed `1.0` to `1` and failed the Rust comparison, so only the
  command list is edited in place.
- The shell's contract-option test helper assumed `sample` was a valid value for every
  option; it now chooses a value from the option's declared type.
