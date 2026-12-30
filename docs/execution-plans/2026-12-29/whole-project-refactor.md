# Whole-Project Refactor Campaign 1 — 2026-12-29

- Date: 2026-12-29 (UTC)
- Status: Verified
- Approved: 2026-12-30 (UTC) by human instruction `APROVE PROCEED`
- Verified: 2026-12-30 (UTC) after both PRs merged and the sequential verifier pass
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md); [Execution Plan Workflow](../../workflows/execution-plan.md)
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-29/whole-project-refactor.md)
- AI transparency log: [whole-project-refactor.md](../../ai-transparency-log/2026-12-29/whole-project-refactor.md)
- Claim type: Behaviour Claim (structure only; observable behavior must remain unchanged)
- Baseline commit: `419dca46f037f58a84c6547aedda3cf0b9ee30e2` (`main`)
- Issue: none yet; the Refactor Planner creates the two refactor issues only after human approval of this plan (AGENTS section 11)

## Intent

Reduce structural change friction in the two highest-pressure seams found by the
whole-project refactor assessment while preserving every observable behavior:

1. Split the 1,000-line in-memory evidence stage store (`stage/memory.rs`, the
   assessment's only High finding) into cohesive modules mirroring the already
   split Postgres stage-store seams, so a normal edit no longer fails the
   hard 1,000-line gate.
2. Extract the 410-line `submit_stage` workflow from the 895-line evidence
   stage-route module into named submission helpers and a sibling route module,
   so the submission contract is reviewable and has room to change.

The work is read-only until the plan is approved; implementation additionally
requires the Git authorizations in AGENTS section 9.

## Current state

- Assessment baseline: commit `419dca46`, test inventory `5335`, golden-fixture
  aggregate SHA256 `571f2bd1891be047ad21b6cbaef7a660957fb89bd796b42171937678abde9b5e`,
  representative `quantrule help` output SHA256
  `a85adc1ae80c475919c9ff46ae5cc93353adb4176acd7d939356721ec3376aba`, and
  `tools/gate.sh` passed (`gate passed: full`).
- `crates/quantrule-evidence-service/src/stage/memory.rs` is 1000 lines:
  `impl StageStore` at line 199, `impl StageOutbox` at line 811, plus lease,
  notification, artifact-reference, and reconciliation helpers; its tests are
  already in `stage/memory/tests.rs` (334 lines). The Postgres backend already
  uses `stage/postgres/{mod,submit,claim,finalize,delete,references}.rs`.
- `crates/quantrule-evidence-service/src/routes/stages.rs` is 895 lines;
  `submit_stage` starts at line 206 and spans to line 615 (410 lines); private
  helpers and `StageSubmitBody` sit above it; list/detail/artifact/cancel/delete
  handlers follow it; `routes/documents.rs` is 889 lines and `runs/memory.rs` is
  940 lines.
- All 13 assessment findings were verified against this baseline and moved to
  `Triaged`; the two findings in this campaign are `REF-2026-12-29-01` and
  `REF-2026-12-29-02`.

## Scope

### Included

- Cycle 1 (REF-2026-12-29-01, High): mechanical split of
  `crates/quantrule-evidence-service/src/stage/memory.rs` into
  `stage/memory/{mod,state,store,outbox,artifacts}.rs`, keeping `MemoryStages`
  and the `StageStore`/`StageOutbox` impls public exactly as before.
- Cycle 2 (REF-2026-12-29-02, Medium): mechanical split of
  `crates/quantrule-evidence-service/src/routes/stages.rs` into
  `routes/stages/{mod,submit}.rs`, extracting the submission workflow and its
  private submission helpers into `submit.rs`, with unchanged routes and error
  behavior.
- Module docs on every new file, module-map consistency check, one grouped
  `CHANGELOG.md` entry under `[Unreleased]` `Changed`, and the AI transparency
  log update after implementation/verification.

### Explicitly excluded

- All other assessment findings (`REF-2026-12-29-03` through `-13`) remain
  `Triaged` for later campaigns; no partial edits to those seams.
- No behavior, formula, validation, error-string, route, API, schema, migration,
  dependency, generated-file, fixture, or command-contract change.
- No new test cases are required for a pure move; existing tests must be kept
  and must not be weakened. Any need for a logic edit stops the cycle.
- No strategy/model behavior change; no Quant Validator record is required
  because this is a behavior-neutral structural refactor.

## Assumptions and uncertainty

- Moving code between modules requires only `pub(super)`/`pub(crate)` visibility
  changes; if a split needs a new public API or a logic edit, stop and re-plan.
- Existing evidence-service tests cover the memory stage store and stage
  routes; no test depends on the source file path or line layout.
- `stage/memory/tests.rs` can remain the child test module of
  `stage/memory/mod.rs`; no `#[path]`, `include!`, or glob import is needed.
- `routes/stages.rs` is mounted by `routes/mod.rs` as `pub mod stages;`; a
  directory module with `mod.rs` preserves every `stages::*` reference.
- `deploy/v3/evidence/` is untracked root-only runtime data and stays untouched.

## Decisions

| Decision | Options | Consequence | Approval state |
|---|---|---|---|
| Cycle 1 seam | A: split by Postgres operation seams; B: extract outbox/artifact block only; C: leave | A gives symmetry and room; B is smaller but leaves a mixed state machine | Approved (A) |
| Cycle 2 seam | A: split into route `mod.rs` + `submit.rs` with named helpers; B: only extract private helpers in place; C: leave | A brings both files below the 600-line scan trigger; B reduces `submit_stage` but leaves the file near the cap | Approved (A) |
| Campaign budget | Cap 2 cycles (default cap 3); stop after Cycle 2 or an earlier stop condition | Bounded reviewable campaign; remaining findings need a new approved plan | Approved |

Human plan approval authorizes only the scope above; it does not by itself
authorize commits, pushes, pull requests, or merges (AGENTS section 9).

## Acceptance criteria

1. Cycle 1: `stage/memory.rs` no longer exists as a file; each file under
   `stage/memory/` (excluding tests) is at most 600 lines; `MemoryStages`,
   `StageStore`, and `StageOutbox` behavior/API are unchanged; module docs
   exist; `qr-governance check --checker file-size` passes.
2. Cycle 2: `routes/stages.rs` no longer exists as a file; each file under
   `routes/stages/` is at most 600 lines; `submit_stage` is at most 150 lines;
   every route path, status code, validation order, and error string is
   unchanged; module docs exist; `qr-governance check --checker file-size`
   passes.
3. Both cycles: no change to test count (5335), golden fixture aggregate hash,
   `quantrule help` output hash, generated files, or dependencies; no new
   `#[allow]`, `unsafe`, `unwrap`, or `expect` in library code; `tools/gate.sh`
   passes at each merged seam; no unrelated diff.
4. Each finding reaches `Refactored` only after its PR is merged and reaches
   `Verified` only after the Refactor Verifier's independent pass (or disclosed
   sequential same-agent pass) records the evidence.
5. After both cycles, board items, changelog entry, AI transparency log, and
   worktree/branch cleanup are complete; the `Done` board items remain on the
   board.

## Work breakdown

| Phase | Owner | Action and paths | Depends on |
|---|---|---|---|
| P0 — Approval and setup | Refactor Planner / Implementer | Human approves this plan; Planner marks plan `Approved`, marks REF-01/02 `Planned`, creates two refactor issues (`Todo`, `Behaviour Claim`); Implementer confirms worktree `quant-rule--whole-project-refactor-2026-12-29` on branch `refactor/whole-project-refactor-2026-12-29` from `419dca46` and commits the plan, assessment, and AI log before code (after Git authorization) | Human approval; commit authorization |
| P1 — Cycle 1 implementation | Refactor Implementer | Split `crates/quantrule-evidence-service/src/stage/memory.rs` into `stage/memory/{mod,state,store,outbox,artifacts}.rs` (leave `tests.rs` in place); keep visibility internal, preserve every transition/order/error string and module docs; run targeted tests and clippy; open one seam PR | P0; issue In Progress; PR authorization |
| P2 — Cycle 1 verification | Refactor Verifier | Recompute baseline metrics/test count/golden hash/`quantrule help` hash, inspect complete diff, confirm only Cycle 1 seam; record verification; move REF-01 `Refactored` after merge then `Verified` after pass | P1; merge |
| P3 — Cycle 2 implementation | Refactor Implementer | Split `crates/quantrule-evidence-service/src/routes/stages.rs` into `routes/stages/{mod,submit}.rs`; move `StageSubmitBody`, submission workflow, and private helpers into `submit.rs`; preserve routes/status/error order and messages; module docs; targeted tests and clippy; open one seam PR | P1/P2; issue In Progress; PR authorization |
| P4 — Cycle 2 verification | Refactor Verifier | Repeat independent equivalence/metric check for REF-02; move REF-02 `Refactored` after merge then `Verified` after pass | P3; merge |
| P5 — Campaign closure | Refactor Planner / Implementer | Update assessment statuses and links; update `CHANGELOG.md` and AI log; move board items per lifecycle; run worktree check, archive any unclassified data if required, remove worktree and local/remote branches after merge; re-scan and record Loop Decision (stop or new plan) | P4; human acceptance |

## Verification

Commands run in this worktree with its own target directory
(`CARGO_TARGET_DIR=$PWD/target/gate` unless noted):

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test -p quantrule-evidence-service` after each cycle
- `tools/gate.sh` (full gate after each cycle; baseline already passed)
- `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- check --all`
- `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- check --checker file-size`
- Test inventory: `CARGO_TARGET_DIR=$PWD/target/gate cargo test --workspace -- --list 2>/dev/null | grep -c ': test$'` → must not be below 5335
- Fixture aggregate: `{ git ls-files 'crates/*/tests/fixtures/*'; git ls-files 'docs/port-parity/*'; git ls-files 'docs/registry/model-golden-lock.json'; } | sort | xargs sha256sum | sha256sum` → `571f2bd1891be047ad21b6cbaef7a660957fb89bd796b42171937678abde9b5e`
- Representative output: `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-shell --bin quantrule -- help | sha256sum` → `a85adc1ae80c475919c9ff46ae5cc93353adb4176acd7d939356721ec3376aba`
- Cycle 1 metric: `wc -l crates/quantrule-evidence-service/src/stage/memory/*.rs` (all non-test files ≤600), `test ! -e crates/quantrule-evidence-service/src/stage/memory.rs`
- Cycle 2 metric: `wc -l crates/quantrule-evidence-service/src/routes/stages/*.rs` (all files ≤600), `test ! -e crates/quantrule-evidence-service/src/routes/stages.rs`, and inspect `submit_stage` span (≤150 lines)

Limitations: fast workspace gate only; composed/multi-host/HA/live-browser
tiers are opt-in and not required for a behavior-neutral move. Sequential
same-agent role passes are disclosed; no claim of independent review is made.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 approval | Human approves plan and authorizes Git operations | Human message; plan status | Plan `Approved`; authorization recorded | Approved 2026-12-30 UTC by human instruction `APROVE PROCEED` | Pass | Human | 2026-12-30 | Plan approved; Git operations authorized |
| V02 | P0 issues | Two refactor issues exist with `Behaviour Claim`; REF-01/02 `Planned` | GitHub issue list/board; assessment | 2 issues, correct claim type, `Todo`/`In Progress` rule respected | #1856 and #1857 created with `Behaviour Claim`; board `Item type=Issue`, `State=Open`, `Claim Type=Behaviour Claim`; #1856 `In Progress` (start 2026-12-30), #1857 `In Progress` after Cycle 1 | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Board fields set via GitHub Project |
| V03 | P0 worktree | Dedicated worktree and branch from `419dca46`; plan/assessment/AI log committed | `git worktree list`, `git log --oneline -1` | Worktree path and branch correct; plan commit before code | Worktree `quant-rule--whole-project-refactor-2026-12-29`, branch `refactor/whole-project-refactor-2026-12-29`; commits `10fa6af7` plan, `fc39c570` Cycle 1, `fa9627fd` Cycle 2 | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Plan committed before code |
| V04 | P1 implementation | Cycle 1 files split with module docs and no logic edit | `test ! -e .../stage/memory.rs`; `wc -l .../stage/memory/*.rs`; diff review | No `memory.rs`; each non-test file ≤600; docs present | `memory.rs` absent; `mod.rs` 57, `state.rs` 151, `store.rs` 600, `outbox.rs` 179, `artifacts.rs` 110 lines; module docs present; no logic edit | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | `tests.rs` import list updated only |
| V05 | P1 implementation | Cycle 1 targeted tests/clippy pass | `cargo test -p quantrule-evidence-service`; clippy command | All pass, 0 warnings | `cargo test -p quantrule-evidence-service` passed; clippy passed in full gate with `-D warnings` | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Includes 23 stage integration tests and 8 memory tests |
| V06 | P1 implementation | Cycle 1 full gate passes | `tools/gate.sh` | `gate passed: full`, exit 0 | `gate passed: full`, exit 0; 247 test-result lines ok, 0 failed; Bun 387 passed; tooling checks ok | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | First run exposed broken rustdoc link; fixed and rerun |
| V07 | P1 equivalence | Test inventory not decreased | `cargo test --workspace -- --list` count | ≥5335 | 5335 | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Unchanged |
| V08 | P1 equivalence | Golden fixtures unchanged | fixture aggregate command | `571f2bd1…f59b5e` | `571f2bd1891be047ad21b6cbaef7a660957fb89bd796b42171937678abde9b5e` | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Unchanged |
| V09 | P1 equivalence | Representative output unchanged | `quantrule help \| sha256sum` | `a85adc1a…6aba` | `a85adc1ae80c475919c9ff46ae5cc93353adb4176acd7d939356721ec3376aba` | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Unchanged |
| V10 | P1 verification | Cycle 1 diff is one seam; REF-01 verified | Complete diff review; file-size check | No unrelated change; REF-01 `Refactored` then `Verified` | PR #1858 merged at `55ed4e56`; complete diff is the Cycle 1 split only; file-size check ok; post-merge sequential verifier pass confirmed identical tree | Pass | Sequential same-agent Refactor Verifier (not independent) | 2026-12-30 | REF-01 `Verified`; no unrelated change |
| V11 | P3 implementation | Cycle 2 route split; handler ≤150 lines; error/route behavior preserved | `test ! -e .../routes/stages.rs`; `wc -l .../routes/stages/*.rs`; diff review | Files ≤600; `submit_stage` ≤150; same routes/errors/order | `routes/stages.rs` absent; `mod.rs` 427, `submit.rs` 546 lines; `submit_stage` 140 lines; route paths/errors/order unchanged | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Helpers extracted verbatim |
| V12 | P3 implementation | Cycle 2 targeted tests/clippy pass | `cargo test -p quantrule-evidence-service`; clippy command | All pass, 0 warnings | `cargo test -p quantrule-evidence-service` passed; clippy passed in full gate with `-D warnings` | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | 23 stage integration tests passed |
| V13 | P3 implementation | Cycle 2 full gate passes | `tools/gate.sh` | `gate passed: full`, exit 0 | `gate passed: full`, exit 0; 247 test-result lines ok, 0 failed; Bun 387 passed; tooling checks ok | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Includes Cycle 1 |
| V14 | P3 equivalence | Test inventory not decreased | `cargo test --workspace -- --list` count | ≥5335 | 5335 | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Unchanged |
| V15 | P3 equivalence | Golden fixtures unchanged | fixture aggregate command | `571f2bd1…f59b5e` | `571f2bd1891be047ad21b6cbaef7a660957fb89bd796b42171937678abde9b5e` | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Unchanged |
| V16 | P3 equivalence | Representative output unchanged | `quantrule help \| sha256sum` | `a85adc1a…6aba` | `a85adc1ae80c475919c9ff46ae5cc93353adb4176acd7d939356721ec3376aba` | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Unchanged |
| V17 | P4 verification | Cycle 2 diff is one seam; REF-02 verified | Complete diff review; file-size check | No unrelated change; REF-02 `Refactored` then `Verified` | PR #1859 merged at `51e9d5c8`; complete diff is the Cycle 2 split plus closure records; file-size check ok; post-merge sequential verifier pass confirmed identical tree | Pass | Sequential same-agent Refactor Verifier (not independent) | 2026-12-30 | REF-02 `Verified`; no unrelated change |
| V18 | P5 closure | Assessment statuses/links and module map consistent | `qr-governance check --all`; doc review | Check ok; findings status/links match | `governance check ok` after closure docs update; selected findings `Verified`, other findings `Triaged` | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Module map references only `stage/` and `routes/` directories |
| V19 | P5 closure | Changelog and AI transparency log updated | `git diff CHANGELOG.md docs/ai-transparency-log/2026-12-29/whole-project-refactor.md` | One grouped entry; evidence recorded | `CHANGELOG.md` `[Unreleased]` `Changed` entry added; AI log updated with implementation and verification evidence | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | No behavior change; no Quant Validator record required |
| V20 | P5 closure | Board, PRs, worktree, and branches closed/cleaned | board query; `qr-governance worktree check`; cleanup | Both issues `Done` after merge; worktree/branches removed; no board deletion | PRs #1858/#1859 merged; issues #1856/#1857 moved to `Done` with `Closed date` 2026-12-30; worktree check passed after generated build artifacts were removed; worktree and local and remote branches removed; board items retained | Pass | Sequential same-agent Refactor Verifier (not independent) | 2026-12-30 | Cleanup performed after closure PR merge |

## Traceability

| Finding | Impact | Issue / sub-issue | PR | Verification rows |
|---|---|---|---|---|
| REF-2026-12-29-01 | High | [#1856](https://github.com/quant-rule/quant-rule/issues/1856) | [#1858](https://github.com/quant-rule/quant-rule/pull/1858) | V04–V10 |
| REF-2026-12-29-02 | Medium | [#1857](https://github.com/quant-rule/quant-rule/issues/1857) | [#1859](https://github.com/quant-rule/quant-rule/pull/1859) | V11–V17 |
| REF-2026-12-29-03 … -13 | Medium/Low | Not in this campaign; stay `Triaged` for later plans | — | Re-scan after closure |

## Risks and recovery

- Visibility/import mistakes in a split: compiler errors catch them; keep
  `pub(super)`/`pub(crate)` narrow and run targeted tests before the full gate.
- Accidental behavior change in `submit_stage`: extraction must not reorder
  validation, release, store create, or outbox publication; tests and diff
  review guard it; any golden/output change stops the cycle.
- Partial move or stale module resolution: use directory modules (`mod.rs`) and
  remove the old file only after `cargo test` resolves the new module; search
  all `super::`/`crate::stage`/`routes::stages` imports.
- Rollback: revert the single seam commit/PR (no schema, data, or dependency
  migration); baseline branch `419dca46` remains available.

## Stop conditions

- A seam requires a logic edit, new public API, new dependency, schema change,
  or behavior change.
- `submit_stage` validation order or any error string must change to split it.
- Test count drops, a test is weakened/removed, a golden fixture or
  representative output hash changes, or a gate check fails outside scope.
- Commit, push, PR, or merge authorization is missing when needed.
- A new structural finding outside this plan is discovered; stop and re-plan
  rather than expanding scope.
