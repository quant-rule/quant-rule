# AI Transparency Log — 1339 Research, Pack, and History Parity

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1339
- Plan: [#1332](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

Added research tier/state/limit filters and list timestamps, the full manifest fields, a comparison-baseline override, baseline and invalidation detail fields, pack validation/lifecycle records, and a history limit. All values are rendered from the gateway response; no comparison or decision is recomputed.

## Verification and evidence

- `bun run check` — 0 errors, 0 warnings.
- `bun test src/lib/research.test.ts src/lib/history.test.ts src/lib/packs.test.ts` — 15 passed.
- `bunx playwright test e2e/research.e2e.ts e2e/packs.e2e.ts e2e/history.e2e.ts --project=chromium` — 9 passed.
- `cargo run -p quantrule-governance -- check --all` — pending local rerun.

## Learning

- The research manifest already carries its pre-registration, seed, and holdout fields; the GUI was the only missing surface.
- The baseline table needed a constrained layout after the extra columns to keep the row action clickable.
