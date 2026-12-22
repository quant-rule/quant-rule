# Whole-Project Refactor Campaign Plan

- Date: 2026-12-22 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-22/whole-project-refactor.md)
- AI log: [whole-project-refactor.md](../../ai-transparency-log/2026-12-22/whole-project-refactor.md)
- Baseline commit: `3fcb215c198b69c70a86ae31135062e3bdb5a8e6`

## Intent

Run the first bounded whole-project refactor campaign from the 2026-12-22 assessment without changing observable behavior. The campaign improves the trustworthiness of the refactor baseline, removes the duplicated cross-replica advisory-lock primitive, and consolidates Postgres run finalization under one module tree with shared transaction helpers. Affected users are maintainers: commands, outputs, artifacts, schemas, and tests must stay unchanged.

## Current state

- Assessment `REF-2026-12-22-09` reports the structure scorecard counts inline `#[cfg(test)]` modules as production `unwrap`/`expect` lines (2,561 reported versus one production string-literal match).
- Assessment `REF-2026-12-22-03` finds three copies of a PostgreSQL advisory-lock gate in `quantrule-evidence-service` and `quantrule-data-service`, with two acquisition policies.
- Assessment `REF-2026-12-22-04` finds Postgres run finalization split between root `postgres_finalize.rs` and `postgres_runs/finalize.rs`, with duplicated failed-state outbox and stage writes.
- Baseline full gate passes; test inventory is 4,938 listed tests; fixture manifest SHA-256 is `99b9c2cc2359d448a8f49ca1b90bcd0da17c9cb74d06baa7d92e9bd408bca144`.
- The 2026-12-22 assessment and this plan are on branch `refactor/whole-project-refactor-assessment` in worktree `quant-rule--whole-project-refactor-assessment`.

## Scope

Included findings (campaign cap: three cycles, one seam per cycle):

| Cycle | Finding | Seam | Metric |
|---|---|---|---|
| 1 | `REF-2026-12-22-09` | `crates/quantrule-governance/src/checks/structure.rs` production panic metric | production `unwrap`/`expect` count drops from 2,561 to 1 literal match; inline test fixture excluded |
| 2 | `REF-2026-12-22-03` | new shared advisory gate in `quantrule-runtime` replacing three service copies | three service gate modules become thin wrappers; no duplicated guard/unlock code |
| 3 | `REF-2026-12-22-04` | move fenced finalization under `quantrule-evidence-service/src/postgres_runs/finalize/` and share stage/outbox helpers | zero root `postgres_finalize`; one helper per shared SQL sequence |

Explicitly excluded: all other assessment findings (`REF-2026-12-22-01`, `-02`, `-05`, `-06`, `-07`, `-08`, `-10`, `-11`, `-12`) remain `Open` for a later campaign; no browser panel, config, gateway proxy, test-support, startup, or lint changes; no new dependency, schema, API, command, output format, or behavior change; no test weakening or fixture regeneration.

## Assumptions and uncertainty

- The human instruction `approved proceed` approves the assessment recommendations (option A in each selected finding) and continuation into this bounded campaign; Git commit, push, PR, merge, and release gates remain separate.
- The inline `#[cfg(test)]` parser can be implemented without changing any production count or adding a dependency; edge cases are attribute-only test modules, `#[cfg(test)]` items before other code, and comment lines.
- The advisory gate extraction can preserve both acquisition policies (`TryWithRetry` for history/stage, `Blocking` for artifacts), lock keys, error text, and unlock-on-drop behavior.
- The finalization move and helper extraction preserve every SQL string, statement order, leader fence, rollback, and transaction boundary; fast-tier tests are the available evidence because the composed Postgres tier is opt-in.
- Verification uncertainty: no composed/multi-host/HA tier or browser e2e is required for these three Rust/tooling seams, but the full fast gate must pass.

## Decisions

- Option A is selected for each included finding because it addresses the named duplication/cohesion cause without changing behavior.
- Cycle order is tooling metric first, then shared advisory gate, then finalization consolidation; each cycle is independently verifiable and reversible.
- No new workspace dependency is introduced; `quantrule-runtime` already depends on `sqlx` and `tokio`.
- No `unsafe`, no new `#[allow]`, no `unwrap`/`expect` in library code, no behavior-bearing edits.
- Diff budget: only the paths listed in the work breakdown plus the moved `postgres_runs/finalize/fenced.rs` and the new `checks/structure/scan.rs`; no schema, migration, fixture, manifest, or API change; net duplicated-code line count must decrease.
- Human approval state: approved to proceed by the 2026-12-22 human instruction `approved proceed`; this plan is `In Progress` while the work is implemented in the existing worktree.

## Acceptance criteria

- `REF-2026-12-22-09`: `qr-governance structure --report` counts only production code for the panic metric, a regression test proves an inline `#[cfg(test)]` module and comment example are excluded, and all governance tests pass.
- `REF-2026-12-22-03`: one reusable advisory-gate implementation exists in `quantrule-runtime`; `history_gate.rs`, `stage/gate.rs`, and `artifacts/gate.rs` retain their public wrapper APIs and lock keys while delegating acquisition, retry, release, and unlock-on-drop to the shared implementation.
- `REF-2026-12-22-04`: `postgres_finalize.rs` no longer exists at crate root; fenced finalization lives under `postgres_runs/finalize/`; the failed-state and completed-state outbox/stage SQL sequences each have one helper; SQL text and transaction ordering are unchanged.
- Full `tools/gate.sh` passes; test inventory does not decrease below the 4,938 baseline (new regression tests increase the count and are recorded); fixture manifest digest and `quantrule help` output digest are unchanged; selected findings are updated to `In progress` in the assessment because the work is not yet committed or merged.

## Work breakdown

| Phase | Owner | Action | Paths / artifacts | Dependency |
|---|---|---|---|---|
| P1 | Implementer (sequential role pass) | Fix structure panic metric and add regression tests | `crates/quantrule-governance/src/checks/structure.rs` | Plan approval |
| P2 | Implementer (sequential role pass) | Add shared runtime advisory gate and test both policies/memory guard | `crates/quantrule-runtime/src/adapters/postgres.rs`, `docs/architecture/module-map.md` | P1 |
| P3 | Implementer (sequential role pass) | Replace three service gate copies with thin wrappers over the runtime gate; preserve lock keys and APIs | `crates/quantrule-evidence-service/src/history_gate.rs`, `crates/quantrule-evidence-service/src/stage/gate.rs`, `crates/quantrule-data-service/src/artifacts/gate.rs` | P2 |
| P4 | Implementer (sequential role pass) | Move root Postgres finalization under `postgres_runs/finalize/` and extract shared outbox/stage helpers without SQL changes | `crates/quantrule-evidence-service/src/lib.rs`, `crates/quantrule-evidence-service/src/postgres_finalize.rs`, `crates/quantrule-evidence-service/src/postgres_runs/finalize.rs`, `crates/quantrule-evidence-service/src/postgres_runs/finalize/fenced.rs` | P3 |
| P5 | Implementer (sequential role pass) | Run targeted tests and full gate; record observed evidence; update assessment statuses, AI log, and changelog | verification records, `docs/refactors/2026-12-22/whole-project-refactor.md`, `docs/ai-transparency-log/2026-12-22/whole-project-refactor.md`, `CHANGELOG.md` | P1-P4 |
| P6 | Reviewer / human | Independent review, commit, PR, merge, status transitions, cleanup | issue/PR/board/cleanup records | P5 and separate Git authorizations |

## Verification

Commands and expected evidence:

- `cargo test -p quantrule-governance --lib checks::structure` — new metric regression tests pass.
- `target/gate/debug/qr-governance structure --report` — production `unwrap`/`expect` metric no longer includes inline tests; report output recorded.
- `cargo test -p quantrule-runtime advisory` and `cargo test -p quantrule-evidence-service -p quantrule-data-service` — shared gate, wrappers, and service tests pass.
- `cargo test -p quantrule-evidence-service` — run, leader, outbox, and finalization tests pass.
- `tools/gate.sh` — full fast gate passes with the worktree-local target directory, including fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, all 43 governance checkers, and browser checks.
- `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` — test count is at least 4,938 and the added regression tests are recorded.
- Fixture manifest and `quantrule help` output hashes — unchanged from the assessment baseline.
- Limitations: no composed/Postgres, multi-host, HA, or browser e2e run is required for these seams; SQL conformance is checked by existing fast-tier tests and exact diff review.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P1 structure metric implementation | Inline `#[cfg(test)]` bodies and comment-only lines excluded from production panic count | `cargo test -p quantrule-governance --lib checks::structure` | tests pass; fixture with inline `unwrap`/`expect` reports zero production matches | 7 passed, 0 failed; inline test, top-level test attribute, and raw-string fixtures covered | Pending |  |  |  |
| V02 | P1 report output | Structure report reports only production match, not inline tests | `target/gate/debug/qr-governance structure --report` | count drops from 2,561 to 1 literal match | `unwrap`/`expect` lines in non-test source: 1 (the scanner pattern literal) | Pending |  |  |  |
| V03 | P2 runtime advisory gate | Generic gate supports memory, try-and-retry, blocking, release, and drop-unlock with one implementation | `cargo test -p quantrule-runtime advisory` | runtime gate tests pass; no new dependency or unsafe code | 2 passed, 0 failed; memory drop and explicit release tests pass | Pending |  |  |  |
| V04 | P3 service wrappers | Three service modules delegate to runtime gate and keep lock keys/APIs | source inspection; `cargo test -p quantrule-evidence-service -p quantrule-data-service` | zero duplicated `GuardInner`/unlock loops; constants unchanged; tests pass | wrappers delegate to `quantrule_runtime::adapters::postgres`; lock constants unchanged; targeted tests pass | Pending |  |  |  |
| V05 | P4 finalization move | Root `postgres_finalize.rs` removed and fenced module under `postgres_runs/finalize/` | `test ! -e crates/quantrule-evidence-service/src/postgres_finalize.rs`; source inspection | file absent; module compiles under `postgres_runs` | root file absent; `postgres_runs/finalize/fenced.rs` present and compiled | Pending |  |  |  |
| V06 | P4 shared SQL helpers | Failed-state outbox/stage writes use one helper; SQL strings and ordering unchanged | source diff; `cargo test -p quantrule-evidence-service` | one helper for outbox replacement and one for stage update; evidence tests pass | `queue_finalized`, `update_stage`, `insert_artifact` shared; evidence package tests pass | Pending |  |  |  |
| V07 | P5 full workspace gate | Full fast gate passes on the combined diff | `tools/gate.sh` | exit 0; fmt, clippy, tests, doc, 43 checkers, browser checks pass | exit 0; 229 test-result groups, 4,886 passed, 59 ignored, 0 failed; `governance check ok`; browser 351 tests across 57 files, 0 failed; fmt, clippy, doc, build passed | Pending |  |  |  |
| V08 | P5 test inventory | No test removed, skipped, or weakened; new regression tests are added | `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` | at least 4,938 `: test` lines; added tests listed | 4,945 `: test` lines; 7 added tests (5 structure, 2 runtime advisory); no removed tests | Pending |  |  |  |
| V09 | P5 equivalence | Fixture manifest and representative shell help output unchanged | fixture manifest command and `target/gate/debug/quantrule help` SHA-256 | fixture `99b9c2cc…`; help `7c5d19e8…` | fixture `99b9c2cc…`; help `7c5d19e8…`, both unchanged | Pending |  |  |  |
| V10 | P5 records | Assessment findings moved to `In progress`; AI transparency log and changelog updated with actual commands and results | `docs/refactors/2026-12-22/whole-project-refactor.md`; `docs/ai-transparency-log/2026-12-22/whole-project-refactor.md`; `CHANGELOG.md` | selected findings `In progress`; log matches observed evidence; changelog entry added | selected findings `In progress`; assessment, plan, transparency log, and changelog updated | Pending |  |  |  |
| V11 | P6 reviewer verification | Independent reviewer checks every row and the complete diff | reviewer record | all rows `Pass` or human `Accepted risk` |  | Pending |  |  |  |
| V12 | P6 closure | Commit, PR, board transition, merge, and worktree/branch cleanup completed per gates | Git/PR/board records | required approvals recorded; worktree/branch removed after merge |  | Pending |  |  |  |

## Risks and recovery

- Advisory gate unification could change contention or unlock timing: preserve exact lock keys, acquisition policy per service, error strings, and drop/release semantics; rollback is revert of the cycle's diff.
- Moving Postgres finalization could alter SQL order or a transaction fence: move first without changing statements, then extract helpers; inspect exact SQL text and run evidence tests; rollback is file move revert.
- Governance metric parsing could undercount real production panics: add fixtures for inline test module, `#[cfg(test)]` item before production code, and comment-only examples; keep a separate raw scan result in the AI log if needed.
- No schema, API, fixture, or test removal is allowed; a failing gate stops the cycle and is reported rather than weakening a test.
- Git state: changes remain in the task worktree until commit authorization; no push, PR, merge, or cleanup is performed in this step.

## Stop conditions

- A selected seam requires a behavior, schema, API, dependency, or lock-policy change.
- A golden fixture, test count, representative output, or fixture manifest hash changes unexpectedly.
- The full gate fails for a reason outside the approved seam.
- An issue/PR/board transition or Git operation needs authorization not present in the current instruction.
- Any review row remains `Fail` or `Blocked`.
