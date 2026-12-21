# Whole-Project Refactor Campaign 5 Plan

- Date: 2026-12-21 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [Whole-Project Refactor Assessment](../../refactors/2026-12-21/whole-project-refactor.md)
- AI log: [whole-project-refactor-campaign-5.md](../../ai-transparency-log/2026-12-21/whole-project-refactor-campaign-5.md)
- Approval: human instruction "aproved proceed" on 2026-12-21 (UTC) after the Campaign 4 completion report.

## Intent

Close the last two `Open` findings of the whole-project assessment with two behavior-neutral seams: move the presentation SVG renderer out of the research analysis evaluation module (`REF-2026-12-21-11`) and remove the blanket dead-code allowance plus dead generated/helper code (`REF-2026-12-21-12`).

## Current state

- Baseline: Campaign 4 working tree passed `tools/gate.sh` full (4,787 passed, 0 failed, 56 ignored; 336 browser tests); 4,843 tests listed; fixture digest and representative output unchanged.
- Open selected findings: `REF-2026-12-21-11` (Low) and `REF-2026-12-21-12` (Low). No other assessment finding is open.
- Relevant paths: `crates/quantrule-research/src/analysis/{mod.rs,svg.rs}`, `crates/quantrule-research/src/lib.rs`, `crates/quantrule-evidence-service/src/routes/runs/charts.rs`; `crates/quantrule-shell/src/command.rs`, `crates/quantrule-shell/src/command/{generated.rs,auth_commands.rs}`, `crates/quantrule-model/src/events/extended.rs`, `crates/quantrule-governance/src/contract/render/mod.rs` and its tests.

## Scope

1. Cycle 13 — `REF-2026-12-21-11`: move `analysis/svg.rs` verbatim to `crates/quantrule-research/src/chart.rs`, expose `pub mod chart;` from the research crate root, remove `pub mod svg;` from `analysis`, and update the sole evidence consumer (`charts.rs`) to `quantrule_research::chart`. Keep the renderer pure and its SVG output byte-identical.
2. Cycle 14 — `REF-2026-12-21-12`: delete the dead `_user_view` helper; delete the dead `session_extension_atr` getter and its private `ExtendedEventConfig` field/initializer; change the Rust contract renderer to omit `CONTRACT_HASH` and generated command/operation fields not consumed by the shell; regenerate `generated.rs` with `qr-governance contract generate --write`; remove the blanket `#[allow(dead_code)]` and stale staging comment from `command.rs`. Keep the generated Rust table compiling with `clippy -D warnings` and the contract check green.

Excluded: all other findings; behavior/API/schema/dependency/arithmetic changes; test weakening or fixture changes; commits, pushes, PRs, board writes, cleanup.

## Assumptions and uncertainty

- Moving `svg.rs` requires only the evidence import change; the module has no evaluation imports and its only consumer is `charts.rs`. Chart golden bytes must stay identical.
- Removing generated fields must preserve every shell-consumed field, the generated `COMMANDS` registry order and names, and the `contract check` comparison against the contract; the contract renderer tests and `validate/reference.rs` parser are the guards.
- Removing the `ExtendedEventConfig` field must not change any event output; the field has no readers.

## Decisions

| Decision | Options considered | Consequence | Approval state |
|---|---|---|---|
| REF-11 seam | Option A: sibling `quantrule_research::chart`; Option B: move into evidence service | A keeps the pure renderer reusable and removes presentation from `analysis`; smallest boundary correction | A selected |
| REF-12 seam | Option A: tailor generated Rust and delete dead items; Option B: keep full table with narrowed allows | A removes the suppression entirely; generated Rust carries only shell-consumed data | A selected |

## Acceptance criteria

- `analysis` exports no `svg` module; `rg -n 'analysis::svg' crates` empty; `quantrule_research::chart` exists; research, evidence chart, and SVG fixture tests pass with identical bytes.
- No `#[allow(dead_code)]` blanket module allow in `command.rs`; `_user_view` and `session_extension_atr` removed from the shell/model source; generated Rust omits `CONTRACT_HASH` and shell-unused fields; `cargo clippy --workspace --all-targets -- -D warnings` passes; contract checker passes.
- Full gate passes; test count does not decrease; fixture digest and representative output hash unchanged; selected findings move to `Refactored` (not `Verified`).

## Work breakdown

| Phase | Role | Paths | Work |
|---|---|---|---|
| P0 | Refactor Planner | `docs/execution-plans/2026-12-21/whole-project-refactor-campaign-5.md` | Record plan before implementation |
| C13 | Refactor Implementer | research `analysis/mod.rs`, `analysis/svg.rs`, `chart.rs`, `lib.rs`; evidence `charts.rs` | Move presentation renderer out of analysis |
| C14 | Refactor Implementer | shell `command.rs`, `command/generated.rs`, `command/auth_commands.rs`; model `events/extended.rs`; governance `contract/render/mod.rs` and tests | Remove blanket allow and dead generated/helper code |
| V | Refactor Verifier (sequential pass, not independent) + human | assessment, plan, AI log, diff | Run checks, compare metrics/fixtures/output, fill table |

## Execution notes (2026-12-21)

- Cycle 13: `git mv` moved `analysis/svg.rs` to `crates/quantrule-research/src/chart.rs` with no code edits; `analysis/mod.rs` dropped `pub mod svg;` and `lib.rs` added `pub mod chart;`; `routes/runs/charts.rs` imports `quantrule_research::chart` and uses `chart::` paths. SVG rendering and bytes are unchanged.
- Cycle 14: removing the blanket allow exposed every unused generated item. The Rust renderer now emits only shell-consumed structs and fields (removed `CONTRACT_HASH`, `BindingSpec`, `WhenSpec`, `OpSpec`, `CommandSpec` id/preview/ops/response_kind/response/view/actions, `OptionSpec`/`PositionalSpec` parser-test-only fields, `NavigationScreen` id/hint, and `NAVIGATION_TITLE`); `generated.rs` was regenerated with `qr-governance contract generate --write` (7,354 to 4,027 lines). The parser test now reads option metadata from the checked-in contract JSON instead of generated Rust. Deleted `_user_view` and the `ExtendedEventConfig`/`ExtendedConfig` `session_extension_atr` dead field and getter; `UserSummary` import removed. The contract hash test now checks TS and the API hash file, and asserts generated Rust has no `CONTRACT_HASH`.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --no-fail-fast`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `qr-governance check --all`
- `tools/gate.sh` full
- `rg -n 'analysis::svg|#\\[allow\\(dead_code\\)\\]|_user_view|session_extension_atr' crates/quantrule-shell/src crates/quantrule-model/src crates/quantrule-research/src`
- Fixture digest and representative output hash compared with baseline
- Limitations: no Composed/Multi-host/HA/port-parity/Playwright e2e/benchmark tiers; independent verification is not claimed.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P0-05 | P0: plan written before implementation | Plan exists with required sections and approval basis | `test -f docs/execution-plans/2026-12-21/whole-project-refactor-campaign-5.md`; `qr-governance check --checker execution-plans` | Pass | Plan exists; execution-plans check ok; plan status `In Review` | Pass | Sequential self-check (not independent) | 2026-12-21 | Approval basis human `aproved proceed` |
| C13-01 | C13: REF-2026-12-21-11 seam | SVG renderer is a sibling chart module; analysis exports no svg | `rg -n 'analysis::svg\|pub mod svg' crates`; `rg -n 'pub mod chart' crates/quantrule-research/src/lib.rs`; `wc -l crates/quantrule-research/src/chart.rs` | Pass | Searches empty; `pub mod chart` present; `chart.rs` 408 lines; `analysis/mod.rs` 506 lines | Pass | Sequential self-check (not independent) | 2026-12-21 | Verbatim `git mv` |
| C13-02 | C13: REF-2026-12-21-11 behavior | Research/evidence chart tests pass; SVG bytes unchanged | `cargo test -p quantrule-research`; `cargo test -p quantrule-evidence-service --test analysis_routes`; fixture digest | Pass | Research 71 passed; evidence chart/analysis suites passed; fixture digest unchanged | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| C14-01 | C14: REF-2026-12-21-12 seam | Blanket allow, dead helpers, and unused generated fields are gone | `rg -n '#\[allow\(dead_code\)\]\|_user_view\|session_extension_atr' crates/quantrule-shell/src crates/quantrule-model/src`; `rg -n 'CONTRACT_HASH' crates/quantrule-shell/src/command/generated.rs` | Pass | Searches empty; generated.rs 4,027 lines (from 7,354); contract check ok | Pass | Sequential self-check (not independent) | 2026-12-21 | `generated.rs` regenerated from the tailored renderer |
| C14-02 | C14: REF-2026-12-21-12 behavior | Shell/model tests and contract check pass; clippy clean | `cargo test -p quantrule-shell -p quantrule-model`; `qr-governance check --all`; `cargo clippy --workspace --all-targets -- -D warnings` | Pass | Shell/model/governance tests passed; `governance check ok`; clippy clean | Pass | Sequential self-check (not independent) | 2026-12-21 | Parser test now reads contract JSON metadata |
| V-29 | V: full gate | fmt, clippy, tests, doc, checkers, web check/unit/build pass | `tools/gate.sh` | `gate passed: full` | `gate passed: full`, exit 0; 4,787 passed, 0 failed, 56 ignored; 336 browser tests passed | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-30 | V: test inventory | Test count does not decrease | `CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list` | ≥ 4,843 listed; 0 failures | 4,843 listed; gate 4,787 passed, 0 failed | Pass | Sequential self-check (not independent) | 2026-12-21 | Count unchanged |
| V-31 | V: fixtures | Golden fixtures unchanged | fixture `sha256sum` manifest digest | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` | Pass | Sequential self-check (not independent) | 2026-12-21 | 312 files |
| V-32 | V: representative output | Shell output byte-identical | `target/gate/debug/quantrule help metrics \| sha256sum` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` | Pass | Sequential self-check (not independent) | 2026-12-21 | |
| V-33 | V: records | Assessment findings `Refactored`; AI log updated; plan `In Review` | `qr-governance check --all` | Pass | All findings `Refactored`; AI log updated; plan `In Review`; `governance check ok` | Pass | Sequential self-check (not independent) | 2026-12-21 | No finding remains `Open` |
| V-34 | V: independent verification | Reviewer independent of implementation confirms equivalence and metric | Human review of diff and evidence | Human acceptance | | Pending | Human | | Sequential self-check is not independent verification |
| V-35 | V: closure | Commit, push, PR, board transition, worktree cleanup | Human authorization and `qr-governance worktree check` | Human-gated | | Pending | Human | | No git operations performed without separate authorization |

## Risks and recovery

- Moving `svg.rs` could break a hidden path reference; workspace check and `rg` prove the only consumer. SVG output is guarded by chart tests and the fixture digest.
- Tailoring generated Rust could drop a consumed field or break the contract parser; removing the allow exposes every dead field with compiler warnings, and `contract check`, shell tests, and clippy guard the result. Regenerate with `qr-governance contract generate --write` rather than hand editing.
- Removing `ExtendedEventConfig.session_extension_atr` is safe only because no reader exists; model extended-event tests guard output.
- Git operations remain human-gated.

## Stop conditions

Stop and return to planning if a selected seam needs a logic change, new dependency, schema/contract change, behavior change, test weakening, or fixture update; if a cycle exceeds its scope or touches unrelated paths; or if any required check fails and cannot be fixed within the seam.
