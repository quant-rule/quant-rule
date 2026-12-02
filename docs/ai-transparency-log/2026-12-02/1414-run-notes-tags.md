# AI Transparency Log — Run Notes and Tags

- Date: 2026-12-02 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1414
- Plan: [`docs/execution-plans/2026-12-02/1414-run-notes-tags.md`](../../execution-plans/2026-12-02/1414-run-notes-tags.md)
- Claim type: Behaviour Claim

## Intent and boundary

Add an append-only, profile-owned note and tag history to a run. The annotation
is evidence about a run; it never changes the shared run row, canonical digest,
or a model/strategy/execution/portfolio value.

## Material assistance

- Added the schema and plan, the API types and validation, and the evidence
  migration.
- Added the annotation store and routes, the contract commands, shell output,
  and the browser panel.
- Added store, route, shell, and browser tests.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 81 commands, 102 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-evidence-service --test annotations`: 3 passed.
- `cargo test -p quantrule-shell --test http_commands run_annotate`: 2 passed.
- `cargo test -p quantrule-gateway --test surface`: 11 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 269 passed.
- `cd apps/web && bun run e2e`: 108 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 108 passed.
- `tools/gate.sh`: `gate passed: full` on the final tree.

## Learning and corrections

- The route checks run visibility before the annotation store, so a profile that
  cannot see the run gets `run.not_found` rather than an empty history.
- The shared run row is untouched; the canonical digest ignores annotations.
- The store normalizes tags and the shell test proves the wire body; the real
  server trims and sorts them.
- The browser panel shows the latest version and the full history from one read.
