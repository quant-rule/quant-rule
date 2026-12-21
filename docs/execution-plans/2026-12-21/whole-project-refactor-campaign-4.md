# Whole-Project Refactor Campaign 4 Plan

- Date: 2026-12-21 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [Whole-Project Refactor Assessment](../../refactors/2026-12-21/whole-project-refactor.md)
- AI log: [whole-project-refactor-campaign-4.md](../../ai-transparency-log/2026-12-21/whole-project-refactor-campaign-4.md)
- Approval: human instruction "aproved proceed" on 2026-12-21 (UTC) after the Campaign 3 completion report.

## Intent

Continue the bounded whole-project refactor with the three remaining Medium findings: split the evidence Postgres run/stage stores by capability (`REF-2026-12-21-03`), remove the hand-maintained artifact-column drift risk (`REF-2026-12-21-06`), and bring the browser client under the 1,000-line source rule with checker coverage (`REF-2026-12-21-09`).

## Current state

- Baseline: Campaign 3 working tree passed `tools/gate.sh` full (4,780 passed, 0 failed, 56 ignored; 336 browser tests); 4,836 tests listed; fixture digest and representative output unchanged.
- Open selected findings: `REF-2026-12-21-03`, `REF-2026-12-21-06`, `REF-2026-12-21-09` (all Medium). Remaining Low findings stay open.
- Relevant paths: `crates/quantrule-evidence-service/src/{postgres.rs,postgres_runs.rs,stage/postgres.rs}`; `crates/quantrule-model/src/{portfolio.rs,build.rs}` and `docs/registry/indicators.json`; `apps/web/src/lib/SimulationChart.svelte`, `apps/web/e2e/simulation-screens.e2e.ts`, `apps/web/src/lib/clientParity.test.ts`, `crates/quantrule-governance/src/checks/file_size.rs`.

## Scope

1. Cycle 1 — `REF-2026-12-21-03`: split `postgres_runs.rs` into capability submodules with thin `RunStore` delegations; move `PgHypothesisStore` out of `postgres.rs` into its own module; move stage Postgres row helpers into a submodule so each file is under 800 lines.
2. Cycle 2 — `REF-2026-12-21-06`: make artifact column contracts registry-backed, either generated from the registry with explicit override data or checked by a governance checker against registry outputs; preserve every existing artifact column and order.
3. Cycle 3 — `REF-2026-12-21-09`: split `SimulationChart.svelte` and the two over-cap test files along their existing seams; extend `file-size` to non-generated browser source; preserve DOM, CSS, keyboard behavior, and SVG output.

Excluded: other findings; behavior/API/schema/dependency/arithmetic changes; test weakening or fixture changes; commits, pushes, PRs, board writes, cleanup.

## Assumptions and uncertainty

- Automated delegation in `postgres_runs.rs` must preserve every SQL statement, transaction boundary, bind order, and error string; store conformance suites and full tests are the equivalence check.
- Artifact column generation must reproduce all 16 current lists exactly, including existing exclusions/renames; a checker is acceptable only if it fails on every undeclared drift.
- Browser component extraction must preserve `data-testid` hooks, keyboard handlers, and visual styles; `bun run check`, `bun test`, and build must pass (Playwright e2e is not part of the fast gate).

## Decisions

| Decision | Options considered | Consequence | Approval state |
|---|---|---|---|
| REF-03 seam | Capability modules + thin trait delegations vs one big impl | Keeps one trait impl while splitting bodies; no SQL change | Selected |
| REF-06 seam | Generate lists in build.rs with overrides vs add a governance checker | Generation removes duplicate authority; checker is smaller if schema stays manual | Checker first if generation risks ordering; final choice recorded in notes |
| REF-09 seam | Extract chart interaction/controls vs CSS-only move | Component extraction preserves scoped styles and behavior | Selected |

## Acceptance criteria

- Postgres run/stage files under 800 lines; all existing store tests and conformance suites pass; no SQL semantic change.
- Every artifact column list is generated from or checked against registry outputs with declared overrides; bundle bytes unchanged.
- No non-generated web source over 1,000 lines; file-size checker observes `apps/web/src` and `apps/web/e2e` with generated exclusions; browser check/test/build pass.
- Full gate passes; test count does not decrease; fixture digest and representative output hash unchanged; selected findings move to `Refactored` (not `Verified`).

## Work breakdown

| Phase | Role | Paths | Work |
|---|---|---|---|
| P0 | Refactor Planner | `docs/execution-plans/2026-12-21/whole-project-refactor-campaign-4.md` | Record plan before implementation |
| C10 | Refactor Implementer | evidence `postgres.rs`, `postgres_runs.rs`, `postgres_runs/*`, `stage/postgres.rs`, `stage/postgres/*` | Split stores by capability |
| C11 | Refactor Implementer | `model/src/portfolio.rs`, `model/build.rs`, governance checker(s) | Registry-backed artifact columns |
| C12 | Refactor Implementer | web chart/tests, `checks/file_size.rs` | Split browser source; extend size checker |
| V | Refactor Verifier (sequential pass, not independent) + human | assessment, plan, AI log, diff | Run checks, compare metrics/fixtures/output, fill table |

## Execution notes (2026-12-21)

- Cycle 10: `PgHypothesisStore` moved to `postgres_hypothesis.rs`; `postgres_runs.rs` became `postgres_runs/{mod,submit,query,archive,lease,finalize}.rs`. Rust rejects duplicate trait impl blocks, so each capability module owns inherent `pg_*` methods and `mod.rs` keeps the single `RunStore` impl as thin delegations. `stage/postgres.rs` became `stage/postgres/{mod,submit,claim,finalize,delete,references}.rs`; row helpers stayed in `mod.rs` (415 lines) rather than a separate submodule because splitting the `StageStore` impl already brought every file under 800 lines. All SQL, bind order, and transaction bodies are verbatim.
- Cycle 11: chose the checker seam (`checks/model_contracts/artifact_columns.rs`, wired into the `model-contracts` checker) because the existing column order differs from current registry order in five lines and generation would have required duplicating those lists as order overrides. The checker derives active outputs per taxonomy from the registry and validates each of the 16 lists against base columns, declared additions/exclusions, no duplicates, and `available_at` last. The declared overrides cover participation, structure, progression, and the ELPM artifact fields; four unit tests prove missing-output, undeclared-column, and exclusion-publishing drift are reported.
- Cycle 12: extracted `SimulationChartSurface.svelte` (SVG template and SVG styles); the parent passes `data-testid="simulation-chart"` so the contract-binding test still observes the binding in `SimulationChart.svelte` while the DOM attribute is unchanged. Split `clientParityFixture.ts` and `simulation-fixtures.ts` out of the two over-cap tests. Extended `file-size` to `apps/web/src` and `apps/web/e2e` (`.ts`, `.svelte`, `.css`) with the generated-contract header exemption.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --no-fail-fast`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `qr-governance check --all`
- `tools/gate.sh` full
- `wc -l` changed files; `rg` for artifact column contract; `bun run check`, `bun test`, `bun run build`
- Fixture digest and representative output hash compared with baseline
- Limitations: no Composed/Multi-host/HA/port-parity/Playwright e2e/benchmark tiers; independent verification is not claimed.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P0-04 | P0: plan written before implementation | Plan exists with required sections and approval basis | `test -f docs/execution-plans/2026-12-21/whole-project-refactor-campaign-4.md`; `qr-governance check --checker execution-plans` | Pass | Plan exists; execution-plans check ok; plan status `In Review` | Pass | Sequential self-check (not independent) | 2026-12-21 | Approval basis human `aproved proceed` |
| C10-01 | C10: REF-2026-12-21-03 seam | Run/stage Postgres files split by capability; files under 800 lines | `wc -l crates/quantrule-evidence-service/src/postgres.rs crates/quantrule-evidence-service/src/postgres_runs/*.rs crates/quantrule-evidence-service/src/stage/postgres/*.rs` | Pass | Largest file 415 lines (stage mod); postgres.rs 277, hypothesis 94, run modules 128–322, stage modules 76–234 | Pass | Sequential self-check (not independent) | 2026-12-21 | Trait impl kept single with inherent capability methods |
| C10-02 | C10: REF-2026-12-21-03 behavior | Evidence store and conformance tests pass unchanged | `cargo test -p quantrule-evidence-service` | Pass | Evidence suites passed; full gate passed | Pass | Sequential self-check (not independent) | 2026-12-21 | SQL/bind/transaction bodies moved verbatim |
| C11-01 | C11: REF-2026-12-21-06 seam | Artifact columns generated or checked against registry with declared overrides | `rg -n 'artifact_reading_columns' crates/quantrule-governance/src crates/quantrule-model/src`; `qr-governance check --all` | Pass | `artifact_columns.rs` checker wired into model-contracts; four drift tests pass; `governance check ok` | Pass | Sequential self-check (not independent) | 2026-12-21 | Checker chosen to preserve exact existing column order |
| C11-02 | C11: REF-2026-12-21-06 behavior | Model/app bundle tests and golden bytes unchanged | `cargo test -p quantrule-model -p quantrule-app` | Pass | Model and app tests passed in full gate; fixture digest unchanged | Pass | Sequential self-check (not independent) | 2026-12-21 | 16 lists unchanged |
| C12-01 | C12: REF-2026-12-21-09 seam | Browser non-generated files under 1,000 lines; file-size checker covers web | `find apps/web/src apps/web/e2e -type f \( -name '*.ts' -o -name '*.svelte' -o -name '*.css' \) ! -path '*/generated/*' -print0 \| xargs -0 wc -l`; `qr-governance check --checker file-size` | Pass | Largest non-generated web file 906 lines; `SimulationChart.svelte` 813, surface 424, parity test 616/fixture 453, e2e screens 551/fixtures 572; file-size check ok; 6 checker tests pass | Pass | Sequential self-check (not independent) | 2026-12-21 | Checker scans `.ts`, `.svelte`, `.css` under both web roots |
| C12-02 | C12: REF-2026-12-21-09 behavior | Browser check, tests, and build pass | `cd apps/web && bun run check && bun test && bun run build` | Pass | `svelte-check` 0 errors/0 warnings; 336 bun tests pass; build succeeded; targeted Chromium Playwright `simulation-screens.e2e.ts` + `simulation-chart.e2e.ts` 27/27 passed | Pass | Sequential self-check (not independent) | 2026-12-21 | Full Playwright suite not run |
| V-22 | V: full gate | fmt, clippy, tests, doc, checkers, web check/unit/build pass | `tools/gate.sh` | `gate passed: full` | `gate passed: full`, exit 0; 4,787 passed, 0 failed, 56 ignored; 336 browser tests passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-23 | V: test inventory | Test count does not decrease | `CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list` | ≥ 4,836 listed; 0 failures | 4,843 listed; gate 4,787 passed, 0 failed | Pass | Sequential self-check (not independent) | 2026-12-21 | +7 checker tests |
| V-24 | V: fixtures | Golden fixtures unchanged | fixture `sha256sum` manifest digest | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | Pass | Sequential self-check (not independent) | 2026-12-21 | 312 files |
| V-25 | V: representative output | Shell output byte-identical | `target/gate/debug/quantrule help metrics \| sha256sum` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-26 | V: records | Assessment findings `Refactored`; AI log updated; plan `In Review` | `qr-governance check --all` | Pass | Selected findings `Refactored`; AI log updated; plan `In Review`; `governance check ok` | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-27 | V: independent verification | Reviewer independent of implementation confirms equivalence and metric | Human review of diff and evidence | Human acceptance | | Pending | Human | | Sequential self-check is not independent verification |
| V-28 | V: closure | Commit, push, PR, board transition, worktree cleanup | Human authorization and `qr-governance worktree check` | Human-gated | | Pending | Human | | No git operations performed without separate authorization |

## Risks and recovery

- Store split could alter SQL/bind order: compare statements and run evidence conformance tests; revert only the affected capability file if needed.
- Column generation could reorder columns: compare every list/order and golden bundle bytes; fall back to checker-only if generation cannot preserve order.
- Browser extraction could change DOM/CSS/keyboard behavior: keep props/handlers explicit, run browser tests/build; Playwright e2e remains a release check.
- Git operations remain human-gated.

## Stop conditions

Stop and return to planning if a selected seam needs a logic change, new dependency, schema/contract change, behavior change, test weakening, or fixture update; if a cycle exceeds its scope or touches unrelated paths; or if any required check fails and cannot be fixed within the seam.
