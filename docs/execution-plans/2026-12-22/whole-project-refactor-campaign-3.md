# Whole-Project Refactor Campaign 3 Plan

- Date: 2026-12-22 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-22/whole-project-refactor.md)
- AI log: [whole-project-refactor-campaign-3.md](../../ai-transparency-log/2026-12-22/whole-project-refactor-campaign-3.md)
- Baseline commit: `df262dcc` (main after PR #1816)

## Intent

Run the third bounded three-cycle campaign from the 2026-12-22 whole-project refactor assessment. It adds the missing lint-allowance rationale, moves the service client configuration-error mapping into `quantrule-runtime`, and replaces the repeated browser store generation/reset/stale-response guard with one scoped-store helper. Commands, responses, artifacts, configs, startup errors, exit codes, and browser behavior must remain identical.

## Current state

- `REF-2026-12-22-10`: eleven non-test `#[allow]` attributes in `crates/*/src` have no adjacent rationale (`bundle.rs:148,637`, `elpm_bundle.rs:33`, `research_commands.rs:130`, `verdict.rs:121`, `signal.rs:504`, `contract/validate/mod.rs:630`, `extended/families.rs:326`, `research_contracts/ledger.rs:357`, `research_contracts.rs:352`, `participation.rs:8`).
- `REF-2026-12-22-11`: five service binaries duplicate `ClientError` to `RuntimeError::Config` mapping with differing helper signatures: `model-service`, `evidence-service`, `strategy-service`, `gateway`, and `backtest-service`.
- `REF-2026-12-22-12`: five browser stores (`configs`, `datasets`, `packs`, `runs`, `signals`) repeat `let generation = 0`, `reset()`, and `at !== generation` checks in every async action.
- Campaigns 1 and 2 are merged; baseline commit is `df262dcc`. The other findings remain `Open`.

## Scope

Included findings (campaign cap: three cycles, one seam per cycle):

| Cycle | Finding | Seam | Metric |
|---|---|---|---|
| 1 | `REF-2026-12-22-10` | add adjacent rationale comments to the eleven uncommented `#[allow]` attributes; add rationale to the remaining doc-only `too_many_arguments` sites | zero uncommented `#[allow]` in `crates/*/src`; clippy unchanged |
| 2 | `REF-2026-12-22-11` | add one `client_config_error` mapping in `quantrule-runtime` and replace all five binary copies | one mapping implementation; exact error fields and message text preserved |
| 3 | `REF-2026-12-22-12` | add a plain `createScopedStore` helper and migrate the five named stores one at a time | stores lose local `generation`/reset/stale-check duplication; guard unit test added |

Excluded: all other assessment findings remain `Open` or `Refactored` for a later campaign; no browser panel split, test-support move, startup scaffold refactor, schema, API, dependency, fixture, generated-contract, or behavior change.

## Assumptions and uncertainty

- The human instruction `approved proceed` continues the whole-project refactor queue after PR #1816 merged.
- Rationale comments are inert; no lint allow is removed or broadened.
- `ClientError` always names the service whose client failed, so deriving the URL variable from the error preserves every startup error message and exit code.
- The browser helper's generation counter preserves the exact stale-response timing: a reset increments the generation before the initial snapshot is restored, and no awaits occur inside reset.
- Composed/HA tiers are not required for these Rust seams; `profile-scope.e2e.ts` is the browser guard for the store migration and is attempted when Playwright is available in the worktree.

## Decisions

- Option A from the assessment is selected for each included finding.
- Cycle order is lint rationale, client config error mapping, scoped browser store helper; each cycle is independently reversible.
- No new dependency, no `unsafe`, no new `#[allow]`, no new `unwrap`/`expect` in library code.
- Diff budget: only the paths named in the work breakdown plus `apps/web/src/lib/scopedStore.ts` and its unit test; no schema, fixture, manifest, or API change.
- Human approval state: continuation approved by `approved proceed`; plan `In Progress` in worktree `quant-rule--whole-project-refactor-campaign-3`.

## Acceptance criteria

- `REF-2026-12-22-10`: every non-test `#[allow]` in `crates/*/src` has an adjacent comment stating why the lint is inapplicable; `cargo clippy --workspace --all-targets -- -D warnings` passes; no attribute removed or widened.
- `REF-2026-12-22-11`: `quantrule-runtime` exposes one client-config-error mapping; the five binaries call it; local copies are gone; unit tests cover missing and invalid URL mapping; startup error shape and messages are unchanged.
- `REF-2026-12-22-12`: `createScopedStore` owns generation, reset, and current-generation checks; the five stores use it and contain no local `generation` declarations or `at !== generation` checks; browser check, unit tests, build, and profile-scope e2e pass.
- Full `tools/gate.sh` passes; Rust test count does not decrease below 4,945; fixture manifest and `quantrule help` output hashes unchanged.

## Work breakdown

| Phase | Owner | Action | Paths / artifacts | Dependency |
|---|---|---|---|---|
| P1 | Implementer | Add rationale comments to uncommented lint allowances and doc-only too-many-arguments sites | `crates/quantrule-app/src/artifact/model_bundle/{bundle,elpm_bundle}.rs`, `crates/quantrule-app/src/stages/backtest_from_model.rs`, `crates/quantrule-app/src/service.rs`, `crates/quantrule-data/src/metadata.rs`, `crates/quantrule-governance/src/contract/validate/mod.rs`, `crates/quantrule-governance/src/improvement/model_claim/verdict.rs`, `crates/quantrule-governance/src/checks/research_contracts.rs`, `crates/quantrule-governance/src/checks/research_contracts/ledger.rs`, `crates/quantrule-governance/src/research/stats.rs`, `crates/quantrule-model/src/events/{signal,panel}.rs`, `crates/quantrule-model/src/events/signal/tests.rs`, `crates/quantrule-model/src/events/extended/{families,shared}.rs`, `crates/quantrule-model/src/readings/extended/participation.rs`, `crates/quantrule-shell/src/command/research_commands.rs` | Plan |
| P2 | Implementer | Add `client_config_error` to runtime and replace the five binary mappings; update the worker source guard to expect the shared helper | `crates/quantrule-runtime/src/error.rs`, `crates/quantrule-runtime/src/lib.rs`, `crates/quantrule-{model,evidence,strategy,backtest}-service/src/main.rs`, `crates/quantrule-backtest-service/tests/worker/source.rs`, `crates/quantrule-gateway/src/bin/qr_gateway.rs` | P1 |
| P3 | Implementer | Add `scopedStore` helper and migrate five browser stores; add helper unit test | `apps/web/src/lib/scopedStore.ts`, `apps/web/src/lib/scopedStore.test.ts`, `apps/web/src/lib/{configs,datasets,packs,runs,signals}.svelte.ts` | P2 |
| P4 | Implementer | Run targeted tests, browser e2e, and full gate; update assessment, plan, AI log, changelog | verification records, `docs/refactors/2026-12-22/whole-project-refactor.md`, `docs/ai-transparency-log/2026-12-22/whole-project-refactor-campaign-3.md`, `CHANGELOG.md` | P1-P3 |
| P5 | Reviewer / human | Independent review, commit, PR, merge, cleanup | Git/PR/board records | P4 |

## Verification

- `cargo test -p quantrule-runtime` — mapping unit tests pass.
- `cargo test -p quantrule-model-service -p quantrule-evidence-service -p quantrule-strategy-service -p quantrule-backtest-service -p quantrule-gateway` — affected binary and service tests pass.
- `cargo clippy --workspace --all-targets -- -D warnings` — lint allowances compile cleanly.
- `cd apps/web && bun run check && bun test && bun run build` — browser typecheck, unit tests, and build pass.
- `cd apps/web && bun run e2e -- e2e/profile-scope.e2e.ts` — profile-scope browser flow passes when Playwright is available.
- `tools/gate.sh` — full fast gate passes (fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, 43 checkers, browser checks).
- `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` — at least 4,945 tests; no removed tests.
- Fixture manifest and `quantrule help` SHA-256 — unchanged from baseline.
- Limitations: no composed/HA tier for these seams; if Playwright cannot run locally, the browser e2e result is recorded as unrun rather than claimed.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P1 lint rationale | Every non-test `#[allow]` has adjacent rationale; no attribute removed or widened | source scan; `cargo clippy --workspace --all-targets -- -D warnings` | zero uncommented attributes; clippy passes | source scan reports zero uncommented `#[allow]` in `crates/*/src`; `cargo clippy --workspace --all-targets -- -D warnings` passed; no attribute removed or widened | Pending |  |  |  |
| V02 | P2 runtime mapping | One `client_config_error` in runtime; five binaries call it; local copies gone | `cargo test -p quantrule-runtime`; source diff | one helper; startup error fields/messages unchanged; runtime tests pass | `client_config_error` added to `quantrule-runtime` and used by all five binaries; local copies removed; worker source guard updated to expect the shared helper; runtime tests 185 lib + integration suites passed, including 3 new mapping tests | Pending |  |  |  |
| V03 | P3 scoped browser stores | Five stores use `createScopedStore`; helper unit test added | `bun run check`; `bun test`; `bun run build`; source diff | stores have no local generation/reset guard duplication; tests and build pass | `scopedStore.ts` helper and 2 unit tests added; five stores migrated and no longer declare local generations; `svelte-check` 0 errors; `bun test` 353 passed across 58 files; `vite build` passed | Pending |  |  |  |
| V04 | P3 profile-scope e2e | Profile switch drops rows and rejects stale responses | `bun run e2e -- e2e/profile-scope.e2e.ts` | pass, or explicitly recorded as unavailable | `bun run e2e -- e2e/profile-scope.e2e.ts` passed 14 chromium tests | Pending |  |  |  |
| V05 | P4 full gate | Combined diff passes full fast gate | `tools/gate.sh` | exit 0; fmt, clippy, tests, doc, checkers, browser pass | exit 0; 229 test-result groups, 4,889 passed, 59 ignored, 0 failed; `governance check ok`; browser 353 tests across 58 files, 0 failed; fmt, clippy `-D warnings`, rustdoc `-D warnings`, and build passed | Pending |  |  |  |
| V06 | P4 equivalence | Test inventory, fixtures, and representative output unchanged | test list; fixture manifest; `quantrule help` SHA-256 | at least 4,945 tests; fixture `99b9c2cc…`; help `7c5d19e8…` | 4,948 Rust tests (+3 runtime mapping tests; no test removed); fixture manifest `99b9c2cc2359d448a8f49ca1b90bcd0da17c9cb74d06baa7d92e9bd408bca144`; `quantrule help` SHA-256 `7c5d19e8f71bebf79d8735d67546df6848ef8ed7df56574a5580420a99fb797c`, both unchanged | Pending |  |  |  |
| V07 | P4 records | Assessment statuses, plan, AI log, and changelog updated | record inspection | findings and records match observed evidence | campaign 2 findings `Refactored`; campaign 3 findings `In progress`; plan, AI log, and changelog updated; assessment dated note added | Pending |  |  |  |
| V08 | P5 reviewer verification | Independent reviewer checks every row and diff | reviewer record | all rows Pass or human Accepted risk |  | Pending |  |  |  |
| V09 | P5 closure | Commit, PR, merge, and worktree/branch cleanup complete | Git/PR/board records | required approvals recorded; worktree/branch removed |  | Pending |  |  |  |

## Risks and recovery

- Rationale comments could imply a nonexistent invariant; keep each wording tied to the visible flat-record or threaded-state reason; rollback is comment-only.
- Deriving the upstream service from `ClientError` changes behavior only if a caller passed a service different from the failing client; every call site constructs the client with that same service; unit tests assert the named URL variable; rollback is restore the local functions.
- The browser helper could change reset timing or stale-response handling; preserve `begin` before the await and `isCurrent` after every await; rollback is revert of the five store migrations and helper.
- Full gate failure stops the cycle; no test weakening or fixture regeneration.

## Stop conditions

- A seam requires a behavior, schema, API, dependency, or contract change.
- A test, fixture hash, help output hash, or representative artifact changes unexpectedly.
- Full gate fails outside the approved seam.
- A Git or board operation needs approval not present in the current instruction.
