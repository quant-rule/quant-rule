# Whole-Project Refactor Campaign Plan

- Date: 2026-12-21 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [Whole-Project Refactor Assessment](../../refactors/2026-12-21/whole-project-refactor.md)
- AI log: [whole-project-refactor.md](../../ai-transparency-log/2026-12-21/whole-project-refactor.md)
- Approval: human instruction "aproved proceed" on 2026-12-21 (UTC) after the Stage 1 assessment; this plan records the selected bounded campaign before implementation.

## Intent

Make the next correct change cheaper and more local without changing observable behavior. The campaign addresses three assessed seams in order: the hidden `include!` evaluator body (`REF-2026-12-21-01`), the mixed runtime secret/config module (`REF-2026-12-21-05`), and the mixed model-service route module (`REF-2026-12-21-04`). Each cycle changes one seam and must preserve all command, API, artifact, and numeric output.

## Current state

- Baseline commit: `fe6b6678a104b43f5c93b6617c64af40a000cf07`; task worktree `quant-rule--whole-project-assessment` on branch `refactor/whole-project-assessment`.
- Baseline gate: `tools/gate.sh` passed full (4,779 passed, 0 failed, 55 ignored; browser 336 passed); 4,834 tests listed; 312 fixture files hashed.
- The Stage 1 assessment records 14 `Open` findings; this campaign selects three and leaves the others `Open`. `REF-2026-12-21-02` (High) remains open for a later campaign and is not silently deferred.
- Relevant files: `crates/quantrule-governance/src/improvement/model_prediction.rs` plus `eval_body.inc`; `crates/quantrule-runtime/src/config.rs`; `crates/quantrule-model-service/src/routes.rs`.

## Scope

Included (one seam per cycle):

1. Cycle 1 — `REF-2026-12-21-01`: move the 789-line `eval_body.inc` body into a normal Rust submodule, restore rustfmt and file-size visibility, and keep the evaluator behavior and tests unchanged.
2. Cycle 2 — `REF-2026-12-21-05`: move the secret-file contract from `runtime/src/config.rs` into `runtime/src/config/secret.rs` with the existing public re-exports, leaving environment parsing in `config.rs`.
3. Cycle 3 — `REF-2026-12-21-04`: split `model-service/src/routes.rs` by endpoint family (shared route table/helpers, public compute, ELPM report, event inspection, internal bundle) while keeping the same seven routes and responses.

Explicitly excluded: all other assessment findings, including the High `REF-2026-12-21-02` ExtendedReadings split; any arithmetic, serialization, API, schema, dependency, test, fixture, or behavior change; commits, pushes, PRs, board writes, and worktree cleanup (human-gated).

## Assumptions and uncertainty

- The selected seams are behavior-neutral moves; tests and golden fixtures cover the behavior. The baseline gate and fixture manifest are the equivalence reference.
- No external crate depends on the internal `analysis::svg` path or on private helper paths changed here; compiler and workspace tests verify this.
- Rust module privacy may require `pub(super)` items in the new submodules; visibility is narrowed to the smallest scope needed, never widened to crate API.
- If a seam requires a logic edit, new dependency, behavior change, or schema change, implementation stops and returns to planning.

## Decisions

| Decision | Options considered | Consequence | Approval state |
|---|---|---|---|
| Campaign findings | Three selected seams vs all 14 | Bounded campaign; remaining findings stay `Open` | Approved via human "aproved proceed" |
| Cycle 1 | A: normal `model_prediction/eval.rs` submodule; B: semantic split of evaluator | A is smallest behavior-neutral move; B deferred | A selected |
| Cycle 2 | A: `config/secret.rs` + re-exports; B: top-level `runtime::secret` | A preserves existing paths and matches `config/tls.rs`/`variables.rs` | A selected |
| Cycle 3 | A: `routes/{mod,compute,elpm,events,bundle}.rs`; B: move only internal routes | A exposes the public/internal trust boundary; B smaller | A selected |
| Verification | Sequential self-checks vs independent verifier | One agent performs sequential passes; results are not independent verification; human acceptance remains required | Disclosed |

## Acceptance criteria

- Each selected finding's named metric improves in the expected direction and its target files exist in the planned module layout.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, workspace tests, rustdoc, and `qr-governance check --all` pass after the campaign.
- The test count does not decrease; no test or fixture is removed, skipped, or changed; the 312-file fixture manifest digest remains `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f`.
- Representative output `quantrule help metrics` remains byte-identical (SHA-256 `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142`).
- The selected findings move from `Open` to `Refactored` in the assessment (not `Verified`; independent verification is pending), and the AI transparency log records actual changes and evidence.

## Work breakdown

| Phase | Role | Paths | Work |
|---|---|---|---|
| P0 | Refactor Planner | `docs/execution-plans/2026-12-21/whole-project-refactor.md` | Record this approved plan before implementation |
| C1 | Refactor Implementer | `crates/quantrule-governance/src/improvement/model_prediction.rs`, `model_prediction/eval.rs`, remove `eval_body.inc` | Move evaluator body into a normal module; explicit imports; preserve API/tests |
| C2 | Refactor Implementer | `crates/quantrule-runtime/src/config.rs`, `src/config/secret.rs` | Extract secret-file contract and re-export unchanged paths |
| C3 | Refactor Implementer | `crates/quantrule-model-service/src/routes.rs`, `src/routes/*.rs` | Split endpoint families; keep route table and handler behavior |
| V | Refactor Verifier (sequential pass, not independent) + human | assessment, plan, AI log, worktree diff | Run checks, compare metrics/fixtures/output, fill verification table, report open items |

## Execution notes (2026-12-21)

- Cycle 1: the evaluator body moved to `model_prediction/eval.rs`; because rustfmt expanded the formerly unformatted body to 1,088 lines, the evaluator was split into `eval.rs` (data/state/outcome parsing, 643 lines) and `eval_metrics.rs` (metric aggregation, controls, folds, prediction parsing, 454 lines); parent is 774 lines. No behavior or test changed.
- Cycle 2: secret contract moved to `config/secret.rs` (184 lines) with public re-exports; the private internal-bind helpers moved to `config/bind.rs` (68 lines) so `config.rs` is 765 lines, under the 800-line target.
- Cycle 3: route families moved to `routes/mod.rs` (79 lines), `inputs.rs` (208), `compute.rs` (133), `elpm.rs` (279), `events.rs` (134), `bundle.rs` (163), and `tests.rs` (70). `inputs.rs` and `tests.rs` were added beside the planned files for shared input resolution/error mapping and route tests; all seven routes and handler paths are unchanged.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --no-fail-fast`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `qr-governance check --all`
- `tools/gate.sh` full (includes browser check, unit, build)
- `rg -n 'include!' crates/quantrule-governance/src` → no non-generated include
- `wc -l` on changed files; `rg -n '#\\[path|pub use .*::\\*'` unchanged for untouched findings
- Fixture manifest digest and representative output hash compared with baseline
- Limitations: no Composed/Multi-host/HA/port-parity/Playwright e2e/benchmark tiers; independent verification is not claimed.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P0-01 | P0: plan written before implementation | Plan exists with required sections and approval basis | `test -f docs/execution-plans/2026-12-21/whole-project-refactor.md`; `qr-governance check --checker execution-plans` | Pass | Plan exists; execution-plans check ok; plan status `In Review` | Pass | Sequential self-check (not independent) | 2026-12-21 | Approval basis is the human instruction `aproved proceed` |
| C1-01 | C1: REF-2026-12-21-01 seam | `eval_body.inc` removed; evaluator is normal `.rs` modules under 1,000 lines; no non-generated `include!` in governance | `wc -l crates/quantrule-governance/src/improvement/model_prediction.rs crates/quantrule-governance/src/improvement/model_prediction/eval.rs crates/quantrule-governance/src/improvement/model_prediction/eval_metrics.rs`; `rg -n 'include!' crates/quantrule-governance/src` | Pass | No `include!`; parent 774, eval 643, eval_metrics 454 lines | Pass | Sequential self-check (not independent) | 2026-12-21 | Split into two modules after rustfmt expanded one file past 1,000 |
| C1-02 | C1: REF-2026-12-21-01 behavior | Governance model-prediction tests unchanged and passing | `cargo test -p quantrule-governance improvement::model_prediction` | Pass | 16 passed, 0 failed; full governance suite passed in full gate | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| C2-01 | C2: REF-2026-12-21-05 seam | Secret contract lives in `config/secret.rs`; `config.rs` under 800 lines; public re-exports preserved | `wc -l crates/quantrule-runtime/src/config.rs crates/quantrule-runtime/src/config/secret.rs crates/quantrule-runtime/src/config/bind.rs`; `rg -n 'pub use secret' crates/quantrule-runtime/src/config.rs` | Pass | config 765, secret 184, bind 68; `pub use secret::{...}` present | Pass | Sequential self-check (not independent) | 2026-12-21 | Bind helper extraction keeps config under 800 |
| C2-02 | C2: REF-2026-12-21-05 behavior | Runtime config and gateway auth rotation tests unchanged and passing | `cargo test -p quantrule-runtime config`; `cargo test -p quantrule-gateway` | Pass | Runtime 180 unit tests and gateway tests passed; full gate passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| C3-01 | C3: REF-2026-12-21-04 seam | Model-service routes split by endpoint family; same seven routes and handler paths | `wc -l crates/quantrule-model-service/src/routes/*.rs`; `rg -n 'route\\(' crates/quantrule-model-service/src/routes` | Pass | mod 79, inputs 208, compute 133, elpm 279, events 134, bundle 163, tests 70; 7 routes | Pass | Sequential self-check (not independent) | 2026-12-21 | Added `inputs.rs` and `tests.rs` beside planned files |
| C3-02 | C3: REF-2026-12-21-04 behavior | Model-service and gateway proxy tests unchanged and passing | `cargo test -p quantrule-model-service`; `cargo test -p quantrule-gateway` | Pass | Model-service and gateway suites passed; full gate passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-01 | V: full gate | fmt, clippy, tests, doc, checkers, web check/unit/build pass | `tools/gate.sh` | `gate passed: full` | `gate passed: full`, exit 0; 4,779 passed, 0 failed, 55 ignored; 336 browser tests passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-02 | V: test inventory | Test count does not decrease; no test removed/weakened | `CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list` | ≥ 4,834 listed; 0 failures | 4,834 listed; gate 4,779 passed, 0 failed | Pass | Sequential self-check (not independent) | 2026-12-21 | Same as baseline |
| V-03 | V: fixtures | Golden fixtures unchanged | fixture `sha256sum` manifest digest | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | Pass | Sequential self-check (not independent) | 2026-12-21 | 312 fixture files |
| V-04 | V: representative output | Shell output byte-identical | `target/gate/debug/quantrule help metrics \| sha256sum` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | Pass | Sequential self-check (not independent) | 2026-12-21 | 282 lines |
| V-05 | V: records | Assessment findings `Refactored`; AI log updated; plan status `In Review` | `qr-governance check --all`; `rg -n 'REF-2026-12-21-0[145]' docs/refactors/2026-12-21/whole-project-refactor.md` | Pass | Three findings `Refactored` with plan links; AI log updated; plan `In Review`; `governance check ok` | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-06 | V: independent verification | Reviewer independent of implementation confirms equivalence and metric | Human review of diff and evidence | Human acceptance | | Pending | Human | | Sequential self-check is not independent verification |
| V-07 | V: closure | Commit, push, PR, board transition, worktree cleanup | Human authorization and `qr-governance worktree check` | Human-gated | | Pending | Human | | No git operations performed without separate authorization |

## Risks and recovery

- Behavior drift from moving code: recover by reverting the affected cycle's file moves; golden fixtures, representative output hash, and full tests detect drift.
- Module visibility changes: compiler errors guide `pub(super)` fixes; do not widen to `pub` to silence errors.
- Mixed cycle diffs: each cycle touches only its named paths; assessment/plan/AI-log updates are documentation records.
- Campaign leaves `REF-2026-12-21-02` (High) open: report it explicitly; do not mark the campaign green or defer it without human action.

## Stop conditions

Stop and return to planning if a selected seam needs a logic change, new dependency, schema/config contract change, behavior change, test weakening, or fixture update; if a cycle exceeds its diff budget or touches unrelated paths; or if any required check fails and cannot be fixed within the seam. Git commit, push, PR, board, and worktree cleanup operations remain human-gated.
