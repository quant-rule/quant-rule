# AI Transparency Log — 1341 Addressability and Help Parity

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1341
- Plan: [#1332](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

Added hash routing and open-by-id for runs, simulations, research, packs, datasets, configs, signals, and stages; panels read the route id and use their existing server read. Added a generated Help contract from the surface fixture, showing usage, options, and output for all 67 commands. No gateway call or calculation was added.

## Verification and evidence

- `bun run check` — 0 errors, 0 warnings.
- `bun test src/lib/router.test.ts` — 3 passed.
- `bun test src/lib/clientParity.test.ts` — 11 passed; generated Help matches the surface.
- `bunx playwright test e2e/help.e2e.ts --project=chromium` — 2 passed.
- `bunx playwright test e2e/run-detail.e2e.ts --project=chromium` — 8 passed, including the direct hash link.
- The surface waivers are now empty.

## Learning

- The URL is the browser equivalent of the shell's record id; section-only links are not enough for review.
- The Help screen can render the same surface contract without a second hand-maintained command table.
