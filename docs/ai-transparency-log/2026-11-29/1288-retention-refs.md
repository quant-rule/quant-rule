# AI transparency log — 1288 retention references

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 3
  (Execution) under the approved whole-project remediation plan
  (`AUDIT-2026-11-29-whole-project`; plan
  `docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`). Claim
  type: Behaviour Claim.
- Intent: close `AUD-2026-11-29-08`, `-09`, and `-10` by making stage, run,
  signal, and dataset retention obey one reference graph and by serialising stage
  recording against retention across evidence replicas.
- Boundary: the change is limited to the evidence stage/run/retention path, the
  data and strategy client seams that register consumer references, migration 25,
  the affected tests, the contracts, the changelog, and this log. No model,
  strategy, execution, portfolio, or strategy-result behavior changed.
- Issue: https://github.com/quant-rule/quant-rule/issues/1288

## Role passes

- **Implementation:** registered a stage's dataset reference before its row,
  released it from the delete/TTL transaction, and included stages in the startup
  reconciliation.
- **Test Engineer:** added the stage dataset-reference assertion, the citation
  protection test, the signal-to-model test, the run-to-signal test, and the
  two-session PostgreSQL gate test.
- **Release/Operations:** checked the migration ledger, the cross-replica gate,
  the startup reconciliation, and the disposable Postgres conformance path.
- No Quant Researcher, Quant Developer, or Quant Validator record is required:
  the change does not alter model, strategy, execution, portfolio, or
  strategy-result behavior.

## What was read

- The audit findings `AUD-2026-11-29-08` to `-10` and the approved plan P2.4/V07
  row; the history-retention, research-artifact, stage-surface, and
  data-active-active contracts.
- The stage store, stage route submit/delete, retention sweep, reconciliation,
  dataset-reference release log, run submission/erase, run lineage, data artifact
  references, strategy signal creation, and the evidence leader/outbox code.

## Implemented

- Stage submit registers `stage:<id>` on the stage's dataset before `stage.create`;
  a failed create records a release tombstone and releases the reference. Delete
  and TTL return the releases, write the tombstone in the Postgres delete
  transaction, and call the data service. Startup reconciliation scans stages too.
- Migration 25 adds `stage.artifact_references`. A signal registers
  `signal:<id>` against its model stage at compute time; a promoted run registers
  `run:<id>` for its model artifact and lineage. Stage delete/TTL skip a cited
  artifact; run erase releases the run's stage and signal references.
- Run submission registers `run:<id>` on every cited signal artifact through the
  data service's existing artifact-reference route.
- A `StageGate` trait has a memory implementation and a PostgreSQL session
  advisory implementation. Stage recording, explicit delete, and retention take
  the gate across verification, row changes, and blob deletion, closing the
  two-replica delete-after-check window.

## Verification

- `cargo test -p quantrule-evidence-service --test stages --test promoted_runs
  --test stage_conformance`: 14 stage-route, 9 promoted-run, and the memory
  conformance test pass.
- `cargo test -p quantrule-evidence-service --test runs --test retention
  --test outbox_conformance`: 21 run, 4 retention, and 1 memory outbox test pass.
- The disposable Postgres `stage_conformance` test passes, including the cited
  stage, TTL skip, and two-session gate assertion.
- `cargo test -p quantrule-strategy-service`: 15 tests pass, including the
  signal-to-model reference assertion.
- `cargo test -p quantrule-runtime`: 141 unit tests and the client/migration
  suites pass; `migration_contract` passes with migration 25 pinned.
- `cargo clippy` on the affected crates with `-D warnings`: clean.
- `qr-governance check --all`: `governance check ok`.
- `tools/gate.sh`: `gate passed: full`; 3,502 passed, 0 failed, 38 ignored.

## Learning and corrections

- The stage store is shared by several profiles, so delete/TTL release every
  submission's dataset reference, not only the caller's profile.
- The reference table is in the evidence stage schema rather than the data
  catalog: a model stage artifact is not a catalog artifact, and stage retention
  must decide without reading another service's schema.
- A stage artifact citation is global to the content id. A signal in one profile
  can therefore protect a shared stage artifact; this is the safe direction.
- The PostgreSQL gate holds a pooled session for the critical section. The pool
  must have more than one connection; the service pool does.
