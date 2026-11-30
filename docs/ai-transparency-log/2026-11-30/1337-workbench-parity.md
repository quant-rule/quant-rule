# AI Transparency Log — 1337 Workbench Stage Parity

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1337
- Plan: [#1332](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

Added the stage input row to the model, strategy, and portfolio detail views; exposed the strategy decision's timeframe, open time, intent, and published evidence; and moved the stage status/limit filters to server-side requests. The client only formats published values and never recomputes a decision.

## Verification and evidence

- `bun run check` — 0 errors, 0 warnings.
- `bun test src/lib/clientParity.test.ts` — parity mapping unchanged.
- `cargo run -p quantrule-governance -- check --all` — pending local rerun.
- Workbench Playwright tests are the screen-level evidence.

## Learning

- The shell already published the evidence and input fields; the GUI was dropping them.
- Server-side stage filters avoid the earlier all-kinds, fixed-100 list that could hide a model stage.
