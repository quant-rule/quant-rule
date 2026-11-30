# AI Transparency Log — 1340 Simulation GUI Parity

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1340
- Plan: [#1332](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

Added the simulation status/limit filters, made create inputs and the decision note optional to match the server/shell, added the mark origin filter, and retained the stored-check display. The browser still does not compute a check or a decision.

## Verification and evidence

- `bun run check` — 0 errors, 0 warnings.
- `bun test src/lib/simulation.test.ts` — 27 passed; empty inputs is now accepted.
- `bunx playwright test e2e/simulation-screens.e2e.ts --project=chromium` — 6 passed.
- `cargo run -p quantrule-governance -- check --all` — pending local rerun.

## Learning

- The server already accepted empty inputs and notes; the browser was the stricter client.
- The mark filter is a read query, so the store can reload the marks without touching the chart series.
