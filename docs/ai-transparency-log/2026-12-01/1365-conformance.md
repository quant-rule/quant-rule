# AI Transparency Log — Client Conformance Gate

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1365 (conformance corpus and gate mutation tests)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)

## Intent and boundary

Remove the last hand-written command table and prove that the generated
contract covers every command, option, positional, view field, error, action,
screen binding, and contract hash. The cross-client normalized view and the
browser user journeys remain the value-level and interaction evidence.

## Verification and evidence

- `cargo run -q -p quantrule-governance -- check --all` — `governance check ok`.
- `cargo test -p quantrule-governance -p quantrule-shell` — all binaries pass,
  including the contract mutation tests and the shared normalized view.
- `cd apps/web && bun run check && bun test && bun run build && bun run e2e` —
  see the PR body for the observed counts.
- `contracts/client-surface.json` — 67 commands, 78 views, 37 errors, 15 actions.
- `conformance.test.ts` loops every command, view, option, positional, error,
  and action; `recordView.test.ts`/`optionForm.test.ts` cover the renderer/form
  behavior; `contractBinding.test.ts` covers the screen bindings.
- The legacy `view-49.json` snapshot and `commandHelp.generated.ts` duplicate were
  removed; the full normalized view, 52-request path/method/profile set, and
  seeded-divergence test remain.

## Learning and rejected suggestions

- The hand-written `capabilities.COMMANDS` was still a second source after the
  generated foundation; deleting it and updating the old parity test is the
  actual enforcement. Keeping it would have left a silent drift path.
- Four declared error codes are catalog entries (`artifact.conflict`,
  `artifact.invalid`, `hypothesis.invalid`, `hypothesis.not_found`) not currently
  referenced by a command. They remain in the catalog; the conformance test
  requires every command error to resolve, not every catalog entry to be
  reachable.
- `simulation decide`'s positional enum values now reach `formFields` and render
  as a select; the local radio in the simulation decision panel is a
  presentation of the same contract values.
- The legacy surface test id override for `simulation check show` was removed;
  the legacy projection now carries the unique generated `sim-check-stored` id.
- `commandHelp.generated.ts` was not emitted by the contract generator and was
  unused after Help moved to `COMMANDS`/`HELP_TOPICS`; it was deleted rather than
  kept as a second list.
