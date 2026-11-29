# AI transparency log — 1272 CSV arity

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 3
  (Execution) under the approved whole-project remediation plan
  (`AUDIT-2026-11-29-whole-project`; plan branch
  `docs/whole-project-audit-2026-11-29`). Claim type: Behaviour Claim.
- Intent: close `AUD-2026-11-29-01` by refusing a non-OHLCV row shape at the
  data-ingest boundary instead of storing column 6 as volume, and by not
  skipping a header-like row after the data starts.
- Boundary: the change is limited to the data-service ingest/tolerant parser,
  its route/unit tests, and the changelog. No model, strategy, execution,
  portfolio, schema, API, or other service behavior changed.
- Issue: https://github.com/quant-rule/quant-rule/issues/1272

## What was read

- The audit finding and its detail block; the data lifecycle and manual ingest
  contracts; the existing `ingest.rs`, `tolerant.rs`, and route tests.
- The prior fixture/header behavior and the strict/tolerant route mapping to
  `dataset.invalid`.

## Implemented

- A shared `CsvShape` state machine requires the first header-like line to be
  the exact five- or six-column OHLCV header (`date`, `timestamp`, or `time`
  for the timestamp column; fixed price/volume names).
- A headerless first data row sets the arity; every later row must match it.
- A seven-column header or row is refused. A header-like line after the first
  header/data row is a strict error and a counted tolerant skip with
  `unexpected_header`.
- Added unit tests for the seven-column header, wrong header, seven-column row,
  mid-file header, timestamp header, tolerant skips, and a route test that
  asserts a refused upload is not catalogued.
- Added the `[Unreleased]` changelog entry.

## Verification

- `cargo test -p quantrule-data-service`: 79 unit tests plus all integration
  tests pass; the new route test passes.
- `cargo clippy -p quantrule-data-service --all-targets -- -D warnings`: clean.
- `cargo fmt --all -- --check`: clean.
- `tools/gate.sh --changed main` in the fix worktree: `gate passed: full`;
  3,486 passed, 0 failed, 37 ignored.
- No browser, composed, HA, or Windows tier was run for this data-service-only
  change.

## Learning and corrections

- The old parser treated any all-alphabetic first cell as a header on every
  line; the fix restricts that to the first line and validates the names. The
  first-column aliases preserve the common `timestamp`/`time` headers without
  accepting arbitrary labels.
- The tolerant path treats a bad header as a whole-file failure but counts a
  bad data-row shape and a mid-file header as skips; this keeps the strict and
  tolerant paths deterministic and separately testable.
- The audit finding remains `Triaged` until the fix merges; this log does not
  claim `Fixed` or `Verified`.

## What was not done

- No model, strategy, execution, portfolio, schema, release, deployment, or
  other audit finding was changed.
- No commit, push, or PR was made by this log entry itself; the fix commit and
  push are recorded in the branch history.
