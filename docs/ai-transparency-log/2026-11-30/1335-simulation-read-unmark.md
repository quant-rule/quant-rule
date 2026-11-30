# AI Transparency Log — 1335 Simulation Series and Unmark Commands

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1335
- Plan: [#1332](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

Added the shell commands for the two browser-only simulation capabilities: reading a chart series and deleting a mark. Both use existing service routes. The decided-run lock remains authoritative in the store; the shell test uses the fixture and the browser undo remains the control.

## Verification and evidence

- `cargo test -p quantrule-shell --test client_parity` — 66 commands; series and unmark are exercised.
- `cargo test -p quantrule-shell` — passed.
- `cargo clippy -p quantrule-shell --all-targets -- -D warnings` — pending local rerun.
- `cargo run -p quantrule-governance -- check --all` — pending local rerun.
- `cd apps/web && bun test src/lib/clientParity.test.ts` — pending local rerun.

## Learning

- The chart series is already a public service read; the shell needed only a command and a deterministic raw renderer.
- The undo button is a deletion capability, not a presentation-only action, so it required a command.
