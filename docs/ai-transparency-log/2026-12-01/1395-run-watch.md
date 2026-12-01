# AI Transparency Log — Run Watch and Stage Timeline

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1395
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Make long runs legible without inventing progress. `run watch` polls the
existing `run status` until a terminal state and prints only observed status and
stage transitions; `--json` prints one `RunDetail` snapshot per change. The
browser run detail renders the same stage states and elapsed values as a
timeline, with no percentage.

## Material assistance

- Added `run watch` with `--interval` and `--timeout` client bounds, transition
  rendering, failure/cancel handling, and line-delimited `--json` snapshots.
- Added `RunTimeline.svelte` and placed it on the run detail record tab.
- Added a shell fixture sequence for queued → running → succeeded, failure,
  cancel, timeout, and JSON transitions.
- Updated the tutorial, manual, GUI reference, changelog, plan, and this log.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 77 commands, 99 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-shell --test http_commands run_watch`: 4 passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 253 passed.
- `cd apps/web && bun run e2e`: 97 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 97 passed.
- `tools/gate.sh`: `gate passed: full` on the final tree.

## Learning and corrections

- The timeout is a client bound, not a run result. The error names the configured
  timeout and the last observed status, and the output never includes a clock
  value.
- The first observation prints every stage; later observations print only a
  changed status, stage state/elapsed, or error.
- The timeline reuses the server's `StageStatus` codes. It does not derive a
  percentage from elapsed time.
