# AI Transparency Log — 1338 Data, Profile, and Run Parity

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1338
- Plan: [#1332](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

Added the dataset name option, skipped-row detail, the shell-equivalent profile slug, server-side run status/limit filters, and a verified download-all action. The profile slug is a client-side input derivation that matches the shell algorithm; the page displays the derived id before submission.

## Verification and evidence

- `bun run check` — 0 errors, 0 warnings.
- `bun test src/lib/profiles.test.ts` — slug cases pass.
- `bunx playwright test e2e/datasets.e2e.ts e2e/profiles.e2e.ts e2e/runs.e2e.ts e2e/run-detail.e2e.ts --project=chromium` — 19 passed.
- `cargo run -p quantrule-governance -- check --all` — pending local rerun.

## Learning

- The shell's profile slug is a small but real behavior; a browser-only alternative would create two ids for the same name.
- Server-side run filters must live in the polling store, otherwise a poll would silently reset the user's filter.
