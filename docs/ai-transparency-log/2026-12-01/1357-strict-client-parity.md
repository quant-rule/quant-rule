# AI Transparency Log — Strict Client Parity v2 Plan

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1357 (parent execution plan)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)

## Intent and boundary

Design and record a contract-first architecture that makes content and behaviour parity between
the Svelte browser GUI and the Rust command shell a generated, enforced invariant, then plan the
v1.7.0 release. The work was planning and review only; no product code, test, issue body, PR,
worktree branch, or tag was changed during the review.

## Verification and evidence

At `main` `4718cc64`, clean working tree:

- `cd apps/web && bun test` — 199 passed, 0 failed.
- `cd apps/web && bun run check` — 0 errors, 0 warnings.
- `cd apps/web && bun run build` — passed.
- `cd apps/web && bun run e2e` — 70 passed (Chromium).
- `cargo test -p quantrule-shell` — all test binaries passed; `client_parity` 4/4.
- `qr-governance check --checker client-parity` — `governance check ok`.
- `qr-governance check --checker command-surface` — `governance check ok`.
- Not run in this review: the full workspace gate, Firefox, and the composed tier. Those are
  release rows in the plan, not inferred results.
- The issue tree #1357–#1367 was created and added to the QuantRule project after approval.

## Learning, including rejected or corrected suggestions

- Rejected "write more parity tests" as sufficient: the review found fields and options the
  browser never renders, and the existing tests cannot see them. The accepted fix is one contract
  and generated clients.
- Considered a shared Rust client core compiled to WASM (Option B). Deferred: generated clients
  plus a shared `ViewSpec` achieve content and behaviour parity with less toolchain and bundle
  risk. It remains a possible later step, not part of v1.7.0.
- Rejected pixel-identical or byte-identical terminal/DOM output; the human approved content and
  behaviour parity.
- Rejected free-form `exceptions` and `waivers`; the only allowed category is a typed,
  human-approved `presentation-only` entry.
- Corrected the review's initial assumption that the browser had a unique control per command:
  `simulation check` and `simulation check show` share `sim-check`.
- The version bump to 1.7.0 changes the model object's embedded version string. The plan requires
  a Quant Validator record proving the object diff is metadata-only.
- The model-service oracle is pinned to 1.6.3; the release plan regenerates it and verifies that
  no reading, event, or report value changes.

## Closure verification (2026-12-01)

- The 62-row verification table is Pass with closure evidence CE-01–CE-14.
- Final local Rust run: `cargo fmt --all -- --check` clean; clippy 0 warnings; workspace tests 0 failed; rustdoc 0 warnings.
- Final web/conformance run: `bun test` 246 passed; Chromium 88, Firefox 88; `bun run check` 0 errors/0 warnings; build passed. The earlier 199/70 counts in this log are the pre-conformance baseline and are superseded.
- `qr-governance check --all`: `governance check ok`; contract 67 commands, 78 views, 37 errors.
- Tag `v1.7.0` at `3345c28b` (object `2d99a0ad`); Release workflow 46577585705 passed; image, SBOM, and CVE evidence is in the release note.
- Board: #1357 and #1367 are Done with Closed date 2026-12-01; all 26 parity issue/PR items carry a Claim Type. All task worktrees and local/remote branches are removed; the plan-record branch is removed after its merge.
