# AI Transparency Log — 1333 Strict Client-Surface Contract

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1333
- Plan: [#1332](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

Added the strict client-surface fixture and a read-only governance checker. The fixture records every current command, its options, output prose, gateway routes, and browser control. Nine explicit waivers name the sub-issues that remove the known parity gaps. No product behavior changed in this work item.

## Verification and evidence

- `cargo test -p quantrule-governance client_parity` — 4 passed.
- `cargo run -p quantrule-governance -- check --checker client-parity` — `governance check ok`.
- `cargo test -p quantrule-shell the_help_registry_matches_the_client_surface` — passed.
- `bun test src/lib/clientParity.test.ts` — 10 passed.

## Learning

- The test-id check alone was not enough; the surface now names routes, options, output prose, and the browser mapping.
- The shell help registry and the browser capability table can be compared to one fixture without a second source of truth.
- The initial waivers make the ratchet explicit; the final sub-issue must remove them.
