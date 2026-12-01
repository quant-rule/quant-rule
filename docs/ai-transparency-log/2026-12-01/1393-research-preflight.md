# AI Transparency Log — Research Preflight

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1393
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Make research pre-registration deliberate: a read-only preflight, structured
green criteria, a visible tier/partition and holdout guard, and a decision form
that starts empty and requires an explicit accepted-consequence confirmation.
The change is presentation, reads, and client guards; it does not change the
manifest, the decision rules, or any model/strategy value.

## Material assistance

- Added `research validate` and `POST /research/validate`; it applies the create
  config, partition-window, manifest, and green-criteria validation and writes
  nothing.
- Added `ResearchValidation`/`ResearchCheck` and the config/dataset windows and
  execution costs the route reads from the bundle.
- Added the browser preflight card with checks, coverage, windows, and costs,
  plus a structured criteria editor.
- Added `--confirm-holdout` for `portfolio_holdout` and
  `--confirm-consequence` for an accepted decision; the browser exposes the same
  guards as a checkbox and disables create/decision until satisfied.
- The decision form now starts empty; the server still requires a succeeded run
  and canonical digest for `accepted`.
- Added evidence-route, shell, gateway, form, and E2E tests; updated docs,
  changelog, plan, and this log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 75 commands, 94 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-evidence-service --test research_validate`: 3 passed.
- `cargo test -p quantrule-shell --test research_commands`: 11 passed.
- `cargo test -p quantrule-gateway --test surface`: 11 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 252 passed.
- `cd apps/web && bun run e2e`: 94 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 94 passed.
- `tools/gate.sh`: `gate passed: full` on the final tree.

## Learning and corrections

- The first placeholder improvement id ended in `-00`, which the manifest
  rejects because sequences start at `01`; the dry-run now uses `-01` and writes
  nothing, so reuse is impossible.
- A number input bound to a string criterion target did not update the parent
  row in Svelte; the target is a text input with `inputmode="decimal"` and the
  structured object converts it to a number.
- The preflight returns 200 with failed checks for a validation problem, and
  propagates a 5xx for an infrastructure problem; a failed dry-run is not an API
  failure.
- The D3 gate was resolved by the Architect in favor of the read-only command;
  the alternative duplicated server rules in the browser.
