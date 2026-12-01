# AI Transparency Log — Config Upload and Inspection

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1389
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Add `config upload <directory> [--name]` and `config inspect <config_id>` so a
trader can upload and read a run-config bundle from both clients. Inspection
returns the run, data, model, execution, portfolio, strategy, and reference
sections with server filesystem paths (`output_root`, `path`) redacted. Upload
uses the existing validated `POST /catalog/configs` endpoint. No model, strategy,
execution, portfolio, or analytics value changes.

## Material assistance

- Added the two commands and the `ConfigDetail` view; regenerated the shell
  table, browser specs, hash, surface, and docs (73 commands, 88 views).
- Added the API detail type, public data-service inspection route with recursive
  path redaction, and shell inspect/upload handlers with a recursive bundle
  reader that refuses symlinks and enforces the bundle limits.
- Added the browser upload form and config-section detail; added the data
  service, shell, and Chromium E2E coverage.
- Updated docs, tutorial, changelog, campaign plan, and this log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 73 commands, 88 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-data-service --test configs`: 11 passed.
- `cargo test -p quantrule-shell --test http_commands config_inspect`: 1 passed.
- `cargo test -p quantrule-shell --test http_commands config_upload`: 1 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 246 passed.
- `cd apps/web && bun run e2e`: 93 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 93 passed.
- `tools/gate.sh`: `gate passed: full`.

## Learning and corrections

- The first config-detail E2E matched both the section and the raw JSON; it now
  targets the section field explicitly.
- The browser file input sends relative names and the shell sends a recursive
  relative map; neither client sends a filesystem path to the server.
- Redaction is recursive for `output_root` and `path` keys. A path-like field
  with a different name must be reviewed before it is exposed.
