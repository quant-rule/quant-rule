# Whole-Project Refactor Campaign 4 Plan

- Date: 2026-12-22 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-22/whole-project-refactor.md)
- AI log: [whole-project-refactor-campaign-4.md](../../ai-transparency-log/2026-12-22/whole-project-refactor-campaign-4.md)
- Baseline commit: `a197b6ac` (main after PR #1817)

## Intent

Run the fourth bounded campaign from the 2026-12-22 whole-project refactor assessment. It shares one stage-panel implementation across the Model, Strategy, and Portfolio stage screens (`REF-2026-12-22-01`) and moves the remaining test support and inline test tails behind focused test modules (`REF-2026-12-22-07`). Every command, browser control, test id, rendered text, artifact, fixture, and test name remains unchanged.

## Current state

- `REF-2026-12-22-01`: `ModelStagePanel.svelte` (544 lines), `StrategyStagePanel.svelte` (501), and `PortfolioStagePanel.svelte` (600) each repeat the stage labels/formatters, filters/load/selection logic, detail scaffold, artifact download/bundle logic, action confirmations, and summary table; only the submit form and evidence extras are stage-specific.
- `REF-2026-12-22-07`: `crates/quantrule-backtest-service/tests/worker/support.rs` is 990 lines and mixes queue/object fakes, fixtures, failure clients, and worker-service builders; `crates/quantrule-simulation-service/tests/common/mod.rs` is 714 lines and mixes the in-memory store with request and fixture helpers; four production files still carry large inline `mod tests { ... }` tails: `model/src/progression/leg.rs`, `model-service/src/bundle.rs`, `model/src/events/panel.rs`, and `model/src/events/level.rs`. Other paths named in the assessment already use sibling `tests.rs` modules in this tree.
- Campaigns 1-3 are merged; baseline commit is `a197b6ac`. Finding `REF-2026-12-22-02` remains `Open`.

## Scope

Included findings (campaign cap: three cycles):

| Cycle | Finding | Seam | Metric |
|---|---|---|---|
| 1 | `REF-2026-12-22-01` | add shared `StagePanel.svelte` and `stagePanel.ts`; panels keep only props, submit preparation, and evidence snippets | shared labels/formatters/state/actions/download/confirmation defined once; panels substantially smaller; browser stage e2e unchanged |
| 2 | `REF-2026-12-22-07` (support modules) | split backtest worker `support.rs` into fakes/fixtures/services modules and simulation `tests/common/mod.rs` into store/request/fixture modules with re-exports | catch-all support files become small module roots; existing test imports unchanged |
| 3 | `REF-2026-12-22-07` (inline tails) | move inline `mod tests { ... }` tails in the four remaining files into sibling `tests.rs` modules | production files drop below 600 lines where the tail dominated; test names and count unchanged |

Excluded: `REF-2026-12-22-02` stays `Open` for a later campaign; no behavior, text, selector, fixture, schema, API, dependency, generated-contract, or test-weakening change. The contract-binding and client-parity checks stay unchanged: each panel keeps literal `data-testid` wrapper snippets around the shared scaffold's content.

## Assumptions and uncertainty

- The human instruction `approved proceed` continues the whole-project refactor queue after PR #1817 merged.
- Svelte snippet props can pass stage-specific evidence views and submit forms into one `StagePanel` while preserving all `data-testid` values, accessible labels, DOM order, and displayed text.
- The contract-binding test and `client-parity` checker require the binding component source to contain literal `data-testid` attributes; the panels keep small wrapper snippets carrying those literal attributes, and the shared scaffold renders the wrapped content. No test or checker is changed.
- Worker support and simulation common modules are test-only; re-exporting their items from the module root preserves every existing test path and test name.
- Moving an inline `mod tests { ... }` body into a sibling `tests.rs` declared by `#[cfg(test)] mod tests;` keeps module paths and test names identical.
- Composed/HA tiers are not required; browser stage e2e flows are the guard for the shared panels.

## Decisions

- Option A from the assessment is selected for both findings.
- Cycle order is stage panel scaffold, support module splits, inline test tails; each cycle is independently reversible.
- No new dependency, no `unsafe`, no new `#[allow]`, no new `unwrap`/`expect` in library code.
- Diff budget: stage panel files and their evidence/test files, contract binding test if required, test support modules, four test-tail moves, and verification records; no schema, fixture, manifest, or API change.
- Human approval state: continuation approved by `approved proceed`; plan `In Progress` in worktree `quant-rule--whole-project-refactor-campaign-4`.

## Acceptance criteria

- `REF-2026-12-22-01`: one shared `StagePanel.svelte` and `stagePanel.ts` own labels, formatters, filters/load, selection, detail rendering, selection reset, confirmations, artifact download, and bundle saving; panels keep stage-specific submit and evidence extras; all stage e2e flows and browser tests pass.
- `REF-2026-12-22-07`: worker support is split into focused files under `tests/worker/support/`; simulation common is split into focused files under `tests/common/`; both roots re-export the same public test helpers; inline test tails in the four named production files move to sibling `tests.rs` modules; Rust test inventory remains 4,948; fixture manifest unchanged.
- Full `tools/gate.sh` passes; fixture manifest and `quantrule help` output hashes unchanged.

## Work breakdown

| Phase | Owner | Action | Paths / artifacts | Dependency |
|---|---|---|---|---|
| P1 | Implementer | Add shared stage-panel labels/test-id map and `StagePanel.svelte`; reduce Model, Strategy, and Portfolio panels to stage-specific submit form, evidence snippets, and literal test-id wrapper snippets | `apps/web/src/lib/stagePanel.ts`, `apps/web/src/lib/StagePanel.svelte`, `apps/web/src/lib/{Model,Strategy,Portfolio}StagePanel.svelte` | Plan |
| P2 | Implementer | Split worker test support into fakes/fixtures/services and simulation common into store/requests/fixtures with root re-exports | `crates/quantrule-backtest-service/tests/worker/support/`, `crates/quantrule-simulation-service/tests/common/` | P1 |
| P3 | Implementer | Move inline test tails to sibling `tests.rs` modules | `crates/quantrule-model/src/progression/leg/`, `crates/quantrule-model-service/src/bundle/`, `crates/quantrule-model/src/events/{panel,level}/` and their source roots | P2 |
| P4 | Implementer | Run targeted browser/cargo checks, stage e2e, full gate; update assessment, plan, AI log, changelog | verification records, `docs/refactors/2026-12-22/whole-project-refactor.md`, `docs/ai-transparency-log/2026-12-22/whole-project-refactor-campaign-4.md`, `CHANGELOG.md` | P1-P3 |
| P5 | Reviewer / human | Independent review, commit, PR, merge, cleanup | Git/PR/board records | P4 |

## Verification

- `cd apps/web && bun run check && bun test && bun run build` — browser typecheck, unit tests, and build pass.
- `cd apps/web && bun run e2e -- e2e/model-stage.e2e.ts e2e/strategy-stage.e2e.ts e2e/portfolio-stage.e2e.ts` — stage flows pass when Playwright is available.
- `cargo test -p quantrule-backtest-service --test worker` — worker tests compile and pass with split support.
- `cargo test -p quantrule-simulation-service` — simulation tests compile and pass with split common module.
- `cargo test -p quantrule-model -p quantrule-model-service` — moved test modules compile and pass.
- `tools/gate.sh` — full fast gate passes (fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, 43 checkers, browser checks).
- `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` — 4,948 tests, unchanged; no removed tests.
- Fixture manifest and `quantrule help` SHA-256 — unchanged from baseline.
- Limitations: no composed/HA tier for these seams; browser stage e2e is attempted and recorded as unavailable only if Playwright cannot run locally.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P1 shared stage panel | Shared scaffold owns labels/formatters/state/actions/downloads/confirmations; panels own submit and evidence extras | `bun run check`; `bun test`; `bun run build`; source diff | shared implementation defined once; panels smaller; tests and build pass | `stagePanel.ts` and `StagePanel.svelte` added (401 lines shared scaffold); Model/Strategy/Portfolio panels reduced to 247/162/264 lines with submit forms, evidence snippets, and literal test-id wrappers; `svelte-check` 0 errors, 0 warnings; `bun test` 353 passed across 58 files; `vite build` passed; contract-binding test and `client-parity` checker unchanged and passing | Pending |  |  |  |
| V02 | P1 stage e2e | Model, strategy, portfolio stage flows unchanged | `bun run e2e -- e2e/model-stage.e2e.ts e2e/strategy-stage.e2e.ts e2e/portfolio-stage.e2e.ts` | pass, or explicitly recorded as unavailable | 11 chromium tests passed across model, strategy, and portfolio stage flows | Pending |  |  |  |
| V03 | P2 support modules | Worker support and simulation common split with root re-exports | `cargo test -p quantrule-backtest-service --test worker`; `cargo test -p quantrule-simulation-service` | support roots below 600 lines; tests pass | worker support split into `mod` 33, `fakes` 572, `fixtures` 315, `services` 112 lines; simulation common split into `mod` 22, `store` 485, `requests` 93, `fixtures` 135; worker 68 tests and simulation suites passed | Pending |  |  |  |
| V04 | P3 inline tails | Four inline test tails moved to sibling test modules | `cargo test -p quantrule-model -p quantrule-model-service`; `qr-governance check --checker file-size` | moved modules compile; production files below 600 lines; check passes | `progression/leg.rs` 413 lines, `model-service/src/bundle.rs` 516, `events/panel.rs` 379, `events/level.rs` 388; moved `tests.rs` modules 545/286/517/516 lines; model and model-service tests passed | Pending |  |  |  |
| V05 | P4 full gate | Combined diff passes full fast gate | `tools/gate.sh` | exit 0; fmt, clippy, tests, doc, checkers, browser pass | exit 0; 229 test-result groups, 4,889 passed, 59 ignored, 0 failed; `governance check ok`; browser 353 tests across 58 files, 0 failed; fmt, clippy `-D warnings`, rustdoc `-D warnings`, and build passed | Pending |  |  |  |
| V06 | P4 equivalence | Test inventory, fixtures, and representative output unchanged | test list; fixture manifest; `quantrule help` SHA-256 | 4,948 tests; fixture `99b9c2cc…`; help `7c5d19e8…` | 4,948 Rust tests unchanged; fixture manifest `99b9c2cc2359d448a8f49ca1b90bcd0da17c9cb74d06baa7d92e9bd408bca144`; `quantrule help` SHA-256 `7c5d19e8f71bebf79d8735d67546df6848ef8ed7df56574a5580420a99fb797c`, both unchanged | Pending |  |  |  |
| V07 | P4 records | Assessment statuses, plan, AI log, and changelog updated | record inspection | findings and records match observed evidence | campaign 3 findings `Refactored`; campaign 4 findings `In progress`; plan, AI log, and changelog updated; assessment dated note added | Pending |  |  |  |
| V08 | P5 reviewer verification | Independent reviewer checks every row and diff | reviewer record | all rows Pass or human Accepted risk |  | Pending |  |  |  |
| V09 | P5 closure | Commit, PR, merge, and worktree/branch cleanup complete | Git/PR/board records | required approvals recorded; worktree/branch removed |  | Pending |  |  |  |

## Risks and recovery

- Shared stage panel could alter test ids, labels, DOM order, or error text; preserve every selector/text and verify with unit tests plus model/strategy/portfolio e2e; rollback is revert of the panel files.
- Contract-binding and `client-parity` checks could fail when test ids move into the shared component; keep literal test-id wrapper snippets in each panel and leave the test/checker unchanged.
- Test support splits could change imports or test names; keep root `pub use` re-exports and module paths identical; test count and names are the guard.
- Inline test tail moves could alter `super::` paths; keep each as `mod tests;` in the same parent module so `super::` resolution stays identical.
- Full gate failure stops the cycle; no test weakening or fixture regeneration.

## Stop conditions

- A seam requires a behavior, schema, API, dependency, or contract change.
- A test, fixture hash, help output hash, or representative artifact changes unexpectedly.
- Full gate fails outside the approved seam.
- A Git or board operation needs approval not present in the current instruction.
