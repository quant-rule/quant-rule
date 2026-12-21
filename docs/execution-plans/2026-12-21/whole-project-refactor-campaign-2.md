# Whole-Project Refactor Campaign 2 Plan

- Date: 2026-12-21 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [Whole-Project Refactor Assessment](../../refactors/2026-12-21/whole-project-refactor.md)
- AI log: [whole-project-refactor-campaign-2.md](../../ai-transparency-log/2026-12-21/whole-project-refactor-campaign-2.md)
- Approval: human instruction "aproved proceed" on 2026-12-21 (UTC) after the Campaign 1 completion report.

## Intent

Continue the whole-project refactor with a second bounded campaign of three behavior-neutral seams: remove the catch-all research helpers module (`REF-2026-12-21-08`), narrow the service/app public module surfaces (`REF-2026-12-21-07`), and add the missing shared gateway `AuthStore` conformance suite (`REF-2026-12-21-10`). Each cycle changes one seam and preserves every command, API, artifact, and numeric output.

## Current state

- Baseline for this campaign: the Campaign 1 working tree on branch `refactor/whole-project-assessment`, which passed `tools/gate.sh` full (4,779 passed, 0 failed, 55 ignored; 336 browser tests) with the 312-file fixture digest and representative output hash unchanged.
- Selected findings are `Open` in the assessment: `REF-2026-12-21-08` (Medium), `REF-2026-12-21-07` (Medium), `REF-2026-12-21-10` (Medium). `REF-2026-12-21-02` (High) and the other findings remain open outside this campaign.
- Relevant files: `crates/quantrule-research/src/analysis/{mod.rs,metrics_helpers.rs,metrics_trade_return.rs,metrics_risk.rs,metrics_cost_statistics.rs}`; service/app `lib.rs` roots and callers; `crates/quantrule-gateway/src/auth/{store.rs,model.rs,token.rs}` and `crates/quantrule-gateway/tests/`.

## Scope

Included (one seam per cycle):

1. Cycle 1 — `REF-2026-12-21-08`: split `analysis/metrics_helpers.rs` into cohesive `calendar`, `benchmark`, and `statistics` modules (or fold functions into consuming modules), replace the glob import with explicit imports, and remove the forbidden `helpers` module name.
2. Cycle 2 — `REF-2026-12-21-07`: narrow internal `pub mod` declarations in `quantrule-evidence-service`, `quantrule-data-service`, `quantrule-app`, and `quantrule-gateway` where no external crate path uses them, preserving root re-exports and updating test imports.
3. Cycle 3 — `REF-2026-12-21-10`: add a shared `AuthStore` conformance suite run against `MemoryAuthStore` in the fast gate and optionally `PgAuthStore` when `QR_TEST_DATABASE_URL` is set, matching the profile/stage conformance pattern; share obvious policy constants where they can be reused without changing SQL behavior.

Explicitly excluded: all other findings including `REF-2026-12-21-02` (High); any behavior, API, schema, dependency, test weakening, fixture, or arithmetic change; commits, pushes, PRs, board writes, and worktree cleanup (human-gated).

## Assumptions and uncertainty

- The selected seams are behavior-neutral; the current full gate, fixture digest, test count, and representative output hash are the equivalence reference.
- Moving `metrics_helpers` functions may require visibility changes (`pub(super)`/`pub(crate)`) and explicit imports in the three metric builders and `analysis/mod.rs`; no public `quantrule_research::analysis::*` output may change.
- Narrowing module visibility can break integration tests that import internal module paths; those tests must use the crate-root re-exports or become unit tests. Compiler errors guide the smallest visibility change; no new public item is added.
- The optional Postgres conformance case stays `#[ignore]` without `QR_TEST_DATABASE_URL`, matching existing suites.

## Decisions

| Decision | Options considered | Consequence | Approval state |
|---|---|---|---|
| Campaign findings | Three selected Medium seams vs all remaining findings | Bounded campaign; other findings stay `Open` | Approved via human "aproved proceed" |
| Cycle 1 | A: calendar/benchmark/statistics split; B: fold into consumers + rename | A keeps shared functions discoverable; B smaller movement | A selected |
| Cycle 2 | A: narrow unused `pub mod` to private/pub(crate); B: keep modules and only mark items `pub(crate)` | A removes public module shells; B less test churn | A selected |
| Cycle 3 | A: shared `AuthStore` conformance suite + shared policy constants; B: constants only | A catches backend drift; B smaller | A selected |

## Acceptance criteria

- `metrics_helpers.rs` no longer exists; no non-test glob import in `quantrule-research/src`; research files stay under 1,000 lines.
- No `pub mod` remains in the selected crate roots without an external crate-path consumer or deliberate root re-export; `cargo check --workspace --all-targets` and all tests pass.
- `tests/auth_conformance.rs` exercises memory auth store in the fast gate and Postgres when a disposable database is provided; shared attempt/claim constants have one Rust definition.
- Full gate passes; test count does not decrease; 312-file fixture digest and representative output hash are unchanged; selected findings move to `Refactored` (not `Verified`).

## Work breakdown

| Phase | Role | Paths | Work |
|---|---|---|---|
| P0 | Refactor Planner | `docs/execution-plans/2026-12-21/whole-project-refactor-campaign-2.md` | Record this approved plan before implementation |
| C4 | Refactor Implementer | `crates/quantrule-research/src/analysis/*.rs` | Split catch-all helpers; explicit imports; keep metric output identical |
| C5 | Refactor Implementer | `crates/quantrule-{evidence,data}-service/src/lib.rs`, `quantrule-app/src/lib.rs`, `quantrule-gateway/src/lib.rs`, affected tests | Narrow module visibility; keep root re-exports |
| C6 | Refactor Implementer | `crates/quantrule-gateway/src/auth/*`, `crates/quantrule-gateway/src/adapters/postgres/auth.rs`, `crates/quantrule-gateway/tests/auth_conformance.rs` | Add shared auth store conformance suite and shared policy constants |
| V | Refactor Verifier (sequential pass, not independent) + human | assessment, plan, AI log, worktree diff | Run checks, compare metrics/fixtures/output, fill verification table, report open items |

## Execution notes (2026-12-21)

- Cycle 4: analysis helpers split into `calendar.rs` (135 lines), `benchmark.rs` (114 lines), and `statistics.rs` (322 lines); `analysis/mod.rs` is 508 lines; explicit imports replaced the glob imports in the three metric-row modules and the parent module.
- Cycle 5: evidence-service went from 23 to 17 public modules (six private: `model_catalog`, `operations`, `postgres_finalize`, `postgres_outbox`, `postgres_runs`, `routes`); data-service from 13 to 10 (`catalog`, `routes`, `state` private); app from 15 to 12 (`dataset`, `fingerprint`, `workspace` private); gateway from 10 to 9 (`static_files` private). Root re-exports preserved. Modules whose public items are only test-accessed or form the documented public error surface were kept public to avoid dead-code/rustdoc regressions and are recorded as residual scope in the assessment note.
- Cycle 6: added `crates/quantrule-gateway/tests/auth_conformance.rs` (361 lines) with shared memory/Postgres conformance; added shared `MAX_LOGIN_ATTEMPTS`/`MAX_EMAIL_ATTEMPTS` constants and `attempt_limit_i32` in `auth/model.rs`, used by both implementations and bound into the Postgres SQL. The Postgres case remains ignored without `QR_TEST_DATABASE_URL`.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --no-fail-fast`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `qr-governance check --all`
- `tools/gate.sh` full
- `rg -n 'metrics_helpers' crates/quantrule-research/src` empty; `rg -n '^pub mod'` reviewed for selected roots
- Fixture manifest digest and representative output hash compared with baseline
- Limitations: no Composed/Multi-host/HA/port-parity/Playwright e2e/benchmark tiers; independent verification is not claimed.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P0-02 | P0: plan written before implementation | Plan exists with required sections and approval basis | `test -f docs/execution-plans/2026-12-21/whole-project-refactor-campaign-2.md`; `qr-governance check --checker execution-plans` | Pass | Plan exists; execution-plans check ok; plan status `In Review` | Pass | Sequential self-check (not independent) | 2026-12-21 | Approval basis is human `aproved proceed` |
| C4-01 | C4: REF-2026-12-21-08 seam | `metrics_helpers.rs` removed; explicit imports; research files under 1,000 lines | `rg -n 'metrics_helpers' crates/quantrule-research/src`; `wc -l crates/quantrule-research/src/analysis/*.rs` | Pass | No `metrics_helpers`; calendar 135, benchmark 114, statistics 322, mod 508 lines | Pass | Sequential self-check (not independent) | 2026-12-21 | No non-test glob imports in analysis |
| C4-02 | C4: REF-2026-12-21-08 behavior | Research analysis and evidence analysis tests unchanged and passing | `cargo test -p quantrule-research`; `cargo test -p quantrule-evidence-service --test analysis_routes` | Pass | Research 71 passed; evidence analysis routes passed; full gate passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| C5-01 | C5: REF-2026-12-21-07 seam | Selected crate roots expose only consumed/deliberate modules; root re-exports preserved | `rg -n '^pub mod' crates/quantrule-evidence-service/src/lib.rs crates/quantrule-data-service/src/lib.rs crates/quantrule-app/src/lib.rs crates/quantrule-gateway/src/lib.rs` | Pass | Evidence 17, data 10, app 12, gateway 9 public modules; 15 modules narrowed | Pass | Sequential self-check (not independent) | 2026-12-21 | Residual modules with test-only/public-error items kept public and recorded in assessment note |
| C5-02 | C5: REF-2026-12-21-07 behavior | Workspace check, docs, and tests pass with narrowed visibility | `cargo check --workspace --all-targets`; `cargo test --workspace` | Pass | Workspace check, clippy, rustdoc, and full tests passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| C6-01 | C6: REF-2026-12-21-10 seam | Shared auth conformance suite exists and runs memory + optional Postgres; shared policy constants defined once | `cargo test -p quantrule-gateway --test auth_conformance`; `rg -n 'MAX_.*ATTEMPTS' crates/quantrule-gateway/src` | Pass | Auth conformance 1 passed, 1 ignored; `MAX_LOGIN_ATTEMPTS`/`MAX_EMAIL_ATTEMPTS` defined in auth/model.rs and bound in Postgres SQL | Pass | Sequential self-check (not independent) | 2026-12-21 | Postgres case needs QR_TEST_DATABASE_URL |
| C6-02 | C6: REF-2026-12-21-10 behavior | Gateway auth tests unchanged and passing | `cargo test -p quantrule-gateway` | Pass | Gateway suites passed; full gate passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-08 | V: full gate | fmt, clippy, tests, doc, checkers, web check/unit/build pass | `tools/gate.sh` | `gate passed: full` | `gate passed: full`, exit 0; 4,780 passed, 0 failed, 56 ignored; 336 browser tests passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-09 | V: test inventory | Test count does not decrease; no test removed/weakened | `CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list` | ≥ 4,834 listed; 0 failures | 4,836 listed; gate 4,780 passed, 0 failed | Pass | Sequential self-check (not independent) | 2026-12-21 | +2 auth conformance tests |
| V-10 | V: fixtures | Golden fixtures unchanged | fixture `sha256sum` manifest digest | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | Pass | Sequential self-check (not independent) | 2026-12-21 | 312 files |
| V-11 | V: representative output | Shell output byte-identical | `target/gate/debug/quantrule help metrics \| sha256sum` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-12 | V: records | Assessment findings `Refactored`; AI log updated; plan status `In Review` | `qr-governance check --all`; `rg -n 'REF-2026-12-21-' docs/refactors/2026-12-21/whole-project-refactor.md` | Pass | Selected findings `Refactored`; AI log updated; plan `In Review`; `governance check ok` | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-13 | V: independent verification | Reviewer independent of implementation confirms equivalence and metric | Human review of diff and evidence | Human acceptance | | Pending | Human | | Sequential self-check is not independent verification |
| V-14 | V: closure | Commit, push, PR, board transition, worktree cleanup | Human authorization and `qr-governance worktree check` | Human-gated | | Pending | Human | | No git operations performed without separate authorization |

## Risks and recovery

- Behavior drift from moving metric helpers: recover by reverting the affected cycle; golden fixtures, representative output hash, and full tests detect drift.
- Visibility narrowing breaks a caller: restore the narrowest needed visibility or add a root re-export; never widen a private helper to crate API without a consumer.
- Conformance test can pass memory while Postgres SQL differs: keep the Postgres case opt-in and shared; do not mark it passed without `QR_TEST_DATABASE_URL`.
- `REF-2026-12-21-02` (High) remains open; do not mark this campaign green or defer it without human action.

## Stop conditions

Stop and return to planning if a selected seam needs a logic change, new dependency, schema/config contract change, behavior change, test weakening, or fixture update; if a cycle exceeds its diff budget or touches unrelated paths; or if any required check fails and cannot be fixed within the seam. Git commit, push, PR, board, and worktree cleanup operations remain human-gated.
