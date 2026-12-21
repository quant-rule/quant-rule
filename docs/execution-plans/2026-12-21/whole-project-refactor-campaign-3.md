# Whole-Project Refactor Campaign 3 Plan

- Date: 2026-12-21 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [Whole-Project Refactor Assessment](../../refactors/2026-12-21/whole-project-refactor.md)
- AI log: [whole-project-refactor-campaign-3.md](../../ai-transparency-log/2026-12-21/whole-project-refactor-campaign-3.md)
- Approval: human instruction "aproved proceed" on 2026-12-21 (UTC) after the Campaign 2 completion report.

## Intent

Continue the bounded whole-project refactor with three behavior-neutral seams: decompose the extended-reading hub into config/output/engine modules (`REF-2026-12-21-02`), remove `#[path]` module overrides and glob re-exports (`REF-2026-12-21-13`), and remove the residual library `expect` calls (`REF-2026-12-21-14`).

## Current state

- Baseline: the Campaign 2 working tree passed `tools/gate.sh` full (4,780 passed, 0 failed, 56 ignored; 336 browser tests) with unchanged fixture digest and representative output.
- Selected findings are `Open`: `REF-2026-12-21-02` (High), `REF-2026-12-21-13` (Low), `REF-2026-12-21-14` (Low). Other findings remain open outside this campaign.
- Relevant paths: `crates/quantrule-model/src/readings/extended.rs` and its child modules; ten `#[path]` sites plus `crates/quantrule-deploy/src/render/observability.rs`; `crates/quantrule-governance/src/history.rs` and `improvement/model_characterization/extract.rs`.

## Scope

1. Cycle 1 — `REF-2026-12-21-02`: extract `ExtendedConfig` to `extended/config.rs`, `ExtendedReadings` to `extended/readings.rs`, and the computation/empty engine to `extended/engine.rs`; keep `extended.rs` as module root/re-exports. The flat published output contract remains; family field ownership is recorded as residual for a future approved campaign.
2. Cycle 2 — `REF-2026-12-21-13`: move test/support files to standard module paths and remove all `#[path]` attributes; replace the two glob re-exports in `deploy/src/render/observability.rs` with explicit lists.
3. Cycle 3 — `REF-2026-12-21-14`: replace the two `expect("validated")` calls in `history::erase` and the `expect("window is non-empty")` in `extract_cell_with_bars` with explicit error/purge paths.

Excluded: all other findings; behavior, API, schema, dependency, test weakening, fixture, or arithmetic changes; commits, pushes, PRs, board writes, and cleanup (human-gated).

## Assumptions and uncertainty

- Moving test files changes relative `include_str!` paths; those paths must be updated and verified by compilation/tests.
- The extended-reading split must preserve public re-exports (`quantrule_model::readings::{ExtendedConfig, ExtendedReadings}`), all field order, and numeric outputs.
- Removing `#[path]` must keep each test module's `super` scope and Cargo test target discovery unchanged.

## Decisions

| Decision | Options considered | Consequence | Approval state |
|---|---|---|---|
| REF-02 seam | Option B: split config/output/engine modules; keep flat published output; Option A nested family structs | B is behavior-neutral and bounded; A remains a later API-changing campaign | B selected |
| REF-13 layout | Standard `mod tests;` paths and explicit re-exports | Matches repository rules; no behavior change | Selected |
| REF-14 errors | Explicit `Err`/`continue` paths vs type-level encoding | Small, local, preserves valid behavior | Selected |

## Acceptance criteria

- Extended-reading files all under 600 lines; root is a thin module/re-export; tests/goldens unchanged.
- `rg '#\[path' crates` empty; `rg 'pub use .*::\*' crates` empty; workspace tests compile.
- No `.expect(`/`.unwrap()` in the two named governance library functions; governance tests pass.
- Full gate passes; test count does not decrease; fixture digest and representative output hash unchanged; selected findings move to `Refactored` (not `Verified`).

## Work breakdown

| Phase | Role | Paths | Work |
|---|---|---|---|
| P0 | Refactor Planner | `docs/execution-plans/2026-12-21/whole-project-refactor-campaign-3.md` | Record plan before implementation |
| C7 | Refactor Implementer | `crates/quantrule-model/src/readings/extended.rs`, `extended/{config,readings,engine}.rs` | Split aggregate hub; preserve re-exports |
| C8 | Refactor Implementer | moved test/support files; `crates/quantrule-deploy/src/render/observability.rs` | Remove `#[path]` and glob re-exports; fix relative fixture paths |
| C9 | Refactor Implementer | `crates/quantrule-governance/src/history.rs`, `improvement/model_characterization/extract.rs` | Replace library `expect` calls |
| V | Refactor Verifier (sequential pass, not independent) + human | assessment, plan, AI log, worktree diff | Run checks, compare metrics/fixtures/output, fill table |

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --no-fail-fast`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `qr-governance check --all`
- `tools/gate.sh` full
- `rg -n '#\\[path' crates`; `rg -n 'pub use .*::\\*' crates`; `rg -n 'metrics_helpers' crates/quantrule-research/src`
- Fixture digest and representative output hash compared with baseline
- Limitations: no Composed/Multi-host/HA/port-parity/Playwright e2e/benchmark tiers; independent verification is not claimed.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P0-03 | P0: plan written before implementation | Plan exists with required sections and approval basis | `test -f docs/execution-plans/2026-12-21/whole-project-refactor-campaign-3.md`; `qr-governance check --checker execution-plans` | Pass | Plan exists; execution-plans check ok; plan status `In Review` | Pass | Sequential self-check (not independent) | 2026-12-21 | Approval basis human `aproved proceed` |
| C7-01 | C7: REF-2026-12-21-02 seam | Extended-reading hub split into config/readings/engine; root thin; re-exports preserved | `wc -l crates/quantrule-model/src/readings/extended.rs crates/quantrule-model/src/readings/extended/{config,readings,engine}.rs` | Pass | Root 42, config 173, readings 274, engine 528 lines; re-exports preserved | Pass | Sequential self-check (not independent) | 2026-12-21 | Flat output fields remain; residual recorded in assessment |
| C7-02 | C7: REF-2026-12-21-02 behavior | Extended-reading golden/per-row tests unchanged and passing | `cargo test -p quantrule-model` | Pass | Model tests passed in full gate | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| C8-01 | C8: REF-2026-12-21-13 seam | No `#[path]` overrides or glob re-exports; standard module paths; relative fixtures fixed | `rg -n '#\\[path' crates`; `rg -n 'pub use .*::\\*' crates`; `cargo check --workspace --all-targets` | Pass | Both searches empty; workspace check passed | Pass | Sequential self-check (not independent) | 2026-12-21 | 10 path overrides removed; 2 glob re-exports replaced |
| C8-02 | C8: REF-2026-12-21-13 behavior | Affected crate tests pass | `cargo test --workspace` | Pass | Full workspace tests passed in full gate | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| C9-01 | C9: REF-2026-12-21-14 seam | Named library functions contain no `expect`/`unwrap` | `rg -n '\\.(unwrap\|expect)\\(' crates/quantrule-governance/src/history.rs crates/quantrule-governance/src/improvement/model_characterization/extract.rs` | Pass | Search empty | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| C9-02 | C9: REF-2026-12-21-14 behavior | Governance history and characterization tests pass | `cargo test -p quantrule-governance` | Pass | Governance tests passed in full gate | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-15 | V: full gate | fmt, clippy, tests, doc, checkers, web check/unit/build pass | `tools/gate.sh` | `gate passed: full` | `gate passed: full`, exit 0; 4,780 passed, 0 failed, 56 ignored; 336 browser tests passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-16 | V: test inventory | Test count does not decrease | `CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list` | ≥ 4,836 listed; 0 failures | 4,836 listed; gate 4,780 passed, 0 failed | Pass | Sequential self-check (not independent) | 2026-12-21 | Same as Campaign 2 |
| V-17 | V: fixtures | Golden fixtures unchanged | fixture `sha256sum` manifest digest | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | Pass | Sequential self-check (not independent) | 2026-12-21 | 312 files |
| V-18 | V: representative output | Shell output byte-identical | `target/gate/debug/quantrule help metrics \| sha256sum` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-19 | V: records | Assessment findings `Refactored`; AI log updated; plan `In Review` | `qr-governance check --all` | Pass | Selected findings `Refactored`; AI log updated; plan `In Review`; `governance check ok` | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-20 | V: independent verification | Reviewer independent of implementation confirms equivalence and metric | Human review of diff and evidence | Human acceptance | | Pending | Human | | Sequential self-check is not independent verification |
| V-21 | V: closure | Commit, push, PR, board transition, worktree cleanup | Human authorization and `qr-governance worktree check` | Human-gated | | Pending | Human | | No git operations performed without separate authorization |

## Risks and recovery

- Extended-reading split must preserve imports for family modules; compiler and golden tests detect breakage; revert only the affected module move if needed.
- Moving test files can change `super`/relative paths; fix include paths and module declarations; do not weaken or skip tests.
- A residual flat `ExtendedReadings` field contract remains; do not claim family ownership complete; report it for human decision.
- Git operations remain human-gated.

## Stop conditions

Stop and return to planning if a selected seam needs a logic change, new dependency, schema/contract change, behavior change, test weakening, or fixture update; if a cycle exceeds its scope or touches unrelated paths; or if any required check fails and cannot be fixed within the seam.
