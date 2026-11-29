# AI transparency log — 1279 research id

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 3
  (Execution) under the approved whole-project remediation plan
  (`AUDIT-2026-11-29-whole-project`; plan
  `docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`). Claim
  type: Behaviour Claim.
- Intent: close `AUD-2026-11-29-03` by allocating research ids from a monotonic
  per-profile/tier/date sequence and retaining erased ids as tombstones, so an
  archived or erased id is never reissued.
- Boundary: the change is limited to the evidence-service research id
  allocation, the research store implementations, one forward migration, the
  research-route tests, the changelog, and this log. No model, strategy,
  execution, portfolio, API, or other service behavior changed.
- Issue: https://github.com/quant-rule/quant-rule/issues/1279

## What was read

- The audit finding `AUD-2026-11-29-03`, its verification, and the P1.2
  reference-ownership result; the approved plan P2.1 and V04 rows; the
  assigned-once rule in `AGENTS.md` and `docs/workflows/run-contract.md`.
- The research create route, `next_id`, the `ImprovementStore` contract, the
  memory and Postgres stores, the research migrations, the retention-event
  schema, and the research-ledger conformance suite.

## Implemented

- Migration 23 adds `research.improvement_id_sequences` keyed by profile, tier,
  and UTC date, plus an append-only `research.improvement_id_tombstones` table.
  The migration seeds each sequence above the highest existing id; erased ids
  are recovered from `research.retention_events`, which survives the record.
- `ImprovementStore::allocate_improvement_sequence` is atomic in both stores.
  Postgres uses `INSERT ... ON CONFLICT DO UPDATE ... RETURNING` under the row
  lock; the memory store uses its state mutex and seeds from existing direct
  creates on the first allocation for a key.
- The research route allocates the sequence, formats the id, and still refuses
  a sequence above 99. The create loop keeps its bounded retry for an
  unexpected id conflict; a consumed sequence is never returned.
- The memory erase records a tombstone; the Postgres erase inserts the
  tombstone in the same transaction as the delete and the retention event.
- Removed the P1.2 `RacingStore` test wrapper: the allocator removes the
  list-snapshot race it was built to force, so the concurrent reference test
  now uses the normal harness.
- Tests: an erased id is not reissued at the route; concurrent allocations are
  distinct; the conformance suite starts the allocator above existing ids; the
  ignored Postgres test checks the tombstone row and its append-only trigger.

## Verification

- Fail-before: with the old list-derived `next_id`, the erased-id route test
  reissued `MODEL-2026-11-29-02` and failed at `assert_ne`; the fixed test
  passes.
- `cargo test -p quantrule-evidence-service`: 83 unit tests and all integration
  tests pass; `research_routes` 19, `research_references` 2, `research_ids` 1,
  `research_ledger` 6 passed / 1 ignored in the fast gate.
- The ignored `the_postgres_ledger_conforms` passed against a disposable
  `qr_p21_test` database on the running Compose Postgres; the database was
  dropped afterwards. This exercised the migration, the allocator seed above
  existing ids, the tombstone insert, and the append-only trigger.
- `cargo clippy -p quantrule-evidence-service --all-targets -- -D warnings`:
  clean.
- `cargo fmt --all -- --check`: clean.
- `tools/gate.sh --changed main`: `gate passed: full`; 3,491 passed, 0 failed,
  37 ignored. No browser, composed, HA, or Windows tier was run for this
  evidence-service-only change.

## Learning and corrections

- The migration initially could not recover ids erased before it existed. The
  retention events already record every research erase, so the seed reads those
  as well as the live rows; a highest erased id is no longer reissued.
- The Postgres allocator seeds from existing runs and tombstones on the first
  insert for a key, and the memory allocator mirrors that. This keeps a directly
  seeded record (tests or an operator import) above the sequence even if it was
  erased before the first allocation, without a second migration.
- The 99 cap remains a route rule, not a table constraint: the sequence may
  advance to 100, but the route refuses to format it, so a later allocation
  cannot wrap back into 01.

## What was not done

- No change to the archive, erase, decision, or dataset-reference semantics
  beyond recording the id tombstone.
- No model, strategy, execution, portfolio, release, deployment, or other audit
  finding was changed.
- No commit, push, or PR was made by this log entry itself; the fix commit and
  push are recorded in the branch history.
