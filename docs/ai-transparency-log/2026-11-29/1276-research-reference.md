# AI transparency log — 1276 research reference

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 3
  (Execution) under the approved whole-project remediation plan
  (`AUDIT-2026-11-29-whole-project`; plan
  `docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`). Claim
  type: Behaviour Claim.
- Intent: close `AUD-2026-11-29-02` by making a failed or concurrent research
  create keep the dataset reference owned by an existing record, and stop
  reusing an archived research id.
- Boundary: the change is limited to the evidence-service research create path,
  its store error marker, its tests, the changelog, and this log. No schema,
  API, model, strategy, execution, portfolio, or other service behavior
  changed. The monotonic id allocator and erased-id tombstones remain
  `AUD-2026-11-29-03` / P2.1.
- Issue: https://github.com/quant-rule/quant-rule/issues/1276

## What was read

- The audit finding `AUD-2026-11-29-02`, its verification, and the related
  `AUD-2026-11-29-03`; the approved remediation plan P1.2 and P2.1 rows; the
  history-retention and run-contract invariants.
- The research create route, `next_id`, the `ImprovementStore` contract, the
  memory and Postgres create implementations, the archive/erase paths, and the
  existing research-route and harness tests.

## Implemented

- `next_id` reads `list_including_archived`, so an archived record still counts
  against its tier/date sequence and its id is not reissued.
- `ImprovementStoreError` now has an `id_conflict` constructor and an
  `is_id_conflict` predicate; the memory and Postgres stores use the
  constructor instead of a duplicated literal, and the route no longer treats
  every message containing `already` as an id collision.
- On a create error, the route reloads the record. It keeps the reference when
  the record names the same dataset, releases it only when no record owns it
  (a different dataset or no record), and keeps it when the record cannot be
  read so a transient read failure cannot delete a live reference.
- Added two regression tests: an archived newest id is not reused and keeps its
  reference; two concurrent creates that read the same snapshot both keep their
  references. Added the `[Unreleased]` changelog entry.

## Verification

- Fail-before, archived test: pre-fix the second create returned `409`; after
  the fix it returns `201` with the next id and both references remain.
- Fail-before, concurrent test: pre-fix the winner's `research:<id>` reference
  was deleted (only the loser's reference remained); after the fix both
  references remain.
- `cargo test -p quantrule-evidence-service`: all unit and integration tests
  pass; the research-route and reference suites pass 21 tests (19 + 2).
- `cargo clippy -p quantrule-evidence-service --all-targets -- -D warnings`:
  clean.
- `cargo fmt --all -- --check`: clean.
- `tools/gate.sh --changed main` in the fix worktree: `gate passed: full`;
  3,488 passed, 0 failed, 37 ignored. No browser, composed, HA, or Windows tier
  was run for this evidence-service-only change.

## Learning and corrections

- The first concurrent test passed on the pre-fix code because it read the
  store after the barrier; the second create could finish before the first read.
  Capturing the list before the barrier made both creates share the snapshot
  and exposed the release bug.
- The release decision is now based on the record's dataset, not on error text.
  A read failure keeps the reference: a leaked reference blocks a dataset
  erase, while deleting a live one loses the record's input.
- `AUD-2026-11-29-03` is not closed by this change. An erased id can still be
  reissued until the monotonic sequence and tombstones land in P2.1.

## What was not done

- No monotonic sequence or tombstone table, and no erased-id test; that is
  P2.1.
- No model, strategy, execution, portfolio, schema, API, release, deployment,
  or other audit finding was changed.
- No commit, push, or PR was made by this log entry itself; the fix commit and
  push are recorded in the branch history.
