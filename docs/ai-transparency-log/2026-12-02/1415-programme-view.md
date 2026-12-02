# AI Transparency Log — Read-only Programme View

- Date: 2026-12-02 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1415
- Plan: [`docs/execution-plans/2026-12-02/1415-programme-view.md`](../../execution-plans/2026-12-02/1415-programme-view.md)
- Claim type: ADR (Architecture Decision)

## Intent and boundary

Expose the programme and charter context around a research result as a read-only
record: premise, rationale, tier, frozen inputs, partitions, budget, holdout,
cells, and profile-scoped links to runs/baselines. The Markdown charter stays
human-owned; no service parses it and no signal-path value changes.

## Material assistance

- Added the embedded programme JSON, the ADR, and the read model.
- Added the evidence route, contract command/views, shell output, and browser
  panel.
- Added schema, route, shell, and browser tests.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 82 commands, 107 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-evidence-service --test programme`: 1 passed.
- `cargo test -p quantrule-shell --test http_commands programme`: 1 passed.
- `cargo test -p quantrule-gateway --test surface`: 11 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 269 passed.
- `cd apps/web && bun run e2e`: 110 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 110 passed.
- `tools/gate.sh`: `gate passed: full` on the final tree.

## Learning and corrections

- The programme record is embedded with `include_str!`, so a service reads no
  filesystem path and a release carries the exact context.
- Links are by tier, not cell, because the improvement summary has no partition;
  the screen still shows each run's state.
- The Markdown charter stays human-owned; the screen shows the JSON record and
  the charter path, not a parsed copy.
- CI caught two layers around the record location: `/data/**` dropped it from the
  first push, and the structure check refused a committed `data/` file. It now
  lives in `contracts/programme.json`, the tracked contract location, and the
  embedded `include_str!` proves it is in the tree.
