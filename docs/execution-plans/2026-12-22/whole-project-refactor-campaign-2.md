# Whole-Project Refactor Campaign 2 Plan

- Date: 2026-12-22 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-22/whole-project-refactor.md)
- AI log: [whole-project-refactor-campaign-2.md](../../ai-transparency-log/2026-12-22/whole-project-refactor-campaign-2.md)
- Baseline commit: `6f7c5d7a` (main after PR #1815)

## Intent

Run the second bounded three-cycle campaign from the 2026-12-22 whole-project refactor assessment. It removes the duplicated gateway proxy prologue, splits the backtest stage runner along its feed and manifest seams, and separates run-config fingerprinting and strategy condition parsing from their composition-root modules. Commands, responses, artifacts, configs, and tests must remain behaviorally identical.

## Current state

- `REF-2026-12-22-08`: five proxy families repeat profile validation, upstream lookup, allowlist checks, OriginalUri restoration, header filtering, forwarding, and error mapping.
- `REF-2026-12-22-05`: `crates/quantrule-app/src/stages/backtest.rs` is 978 lines and mixes the runner, `RunFeed`/`BundleFeed`, and manifest/provenance serialization.
- `REF-2026-12-22-06`: `crates/quantrule-app/src/config/run.rs` (964 lines) mixes parsing with fingerprinting, and `strategy.rs` (943) mixes parsing with the condition grammar and numeric helpers.
- Campaign 1 (PR #1815) is merged; baseline commit is `6f7c5d7a`. The remaining findings are open.

## Scope

Included findings (campaign cap: three cycles, one seam per cycle):

| Cycle | Finding | Seam | Metric |
|---|---|---|---|
| 1 | `REF-2026-12-22-08` | shared gateway family-forwarding helper in `server/proxy/mod.rs` | five proxy modules lose the duplicated prologue; allowlists stay per module |
| 2 | `REF-2026-12-22-05` | split `stages/backtest.rs` into runner, feed, and manifest/provenance modules | `backtest.rs` drops below 600 lines; output bytes unchanged |
| 3 | `REF-2026-12-22-06` | move run fingerprinting to `config/fingerprint.rs` and strategy condition grammar/helpers to a strategy submodule | root config files drop below 800 lines; hashes and error text unchanged |

Excluded: all other assessment findings remain `Open` or `Refactored` for a later campaign; no browser UI, test-support, lint, startup, schema, API, dependency, fixture, or generated-contract change; no behavior change.

## Assumptions and uncertainty

- The human instruction `approved proceed` continues the whole-project refactor queue after PR #1815 merged.
- The shared proxy helper can preserve every `503` message, allowlist predicate, `OriginalUri` behavior, profile header, and framing-header rule; gateway tests are the guard.
- Backtest feed/manifest moves are code moves only; `backtest.rs` keeps the same public entry points and module paths used by callers.
- Config moves preserve every parse error, hash input, and ordering; existing config tests and golden config fixtures are unchanged.
- Composed/HA/browser e2e tiers are not required for these Rust seams; full fast gate is required.

## Decisions

- Option A from the assessment is selected for each included finding.
- Cycle order is gateway proxy, backtest runner, config helpers; each cycle is independently reversible.
- No new dependency, no `unsafe`, no new `#[allow]`, no new `unwrap`/`expect` in library code.
- Diff budget: only the paths named in the work breakdown plus new submodules under `server/proxy/`, `stages/backtest/`, and `config/strategy/`; no schema, fixture, manifest, or API change.
- Human approval state: continuation approved by `approved proceed`; plan `In Progress` in worktree `quant-rule--whole-project-refactor-campaign-2`.

## Acceptance criteria

- `REF-2026-12-22-08`: `server/proxy/mod.rs` owns one family-forwarding helper; family modules keep only their handler, allowlist predicate, and service-specific configuration; all gateway tests pass.
- `REF-2026-12-22-05`: `stages/backtest.rs` is below 600 lines; feed adapters and manifest/provenance serialization live in dedicated submodules; backtest bundle bytes and tests unchanged.
- `REF-2026-12-22-06`: run fingerprinting lives in `config/fingerprint.rs`; strategy condition parsing and numeric helpers live in a `strategy` submodule; `run.rs` and `strategy.rs` are below 800 lines; config hashes and errors unchanged.
- Full `tools/gate.sh` passes; test count does not decrease below 4,945; fixture manifest and `quantrule help` output hashes unchanged.

## Work breakdown

| Phase | Owner | Action | Paths / artifacts | Dependency |
|---|---|---|---|---|
| P1 | Implementer | Add shared gateway proxy family forwarder; simplify five proxy modules | `crates/quantrule-gateway/src/server/proxy/` (all family modules plus `mod.rs`) | Plan |
| P2 | Implementer | Split backtest runner into `stages/backtest.rs` plus feed and manifest submodules | `crates/quantrule-app/src/stages/backtest.rs`, `crates/quantrule-app/src/stages/backtest/` | P1 |
| P3 | Implementer | Extract run fingerprints and strategy condition/numeric helpers | `crates/quantrule-app/src/config/run.rs`, `crates/quantrule-app/src/config/fingerprint.rs`, `crates/quantrule-app/src/config/path.rs`, `crates/quantrule-app/src/config/strategy.rs`, `crates/quantrule-app/src/config/strategy/` | P2 |
| P4 | Implementer | Run targeted tests and full gate; update assessment, plan, AI log, changelog | verification records, `docs/refactors/2026-12-22/whole-project-refactor.md`, `docs/ai-transparency-log/2026-12-22/whole-project-refactor-campaign-2.md`, `CHANGELOG.md` | P1-P3 |
| P5 | Reviewer / human | Independent review, commit, PR, merge, cleanup | Git/PR/board records | P4 |

## Verification

- `cargo test -p quantrule-gateway` — proxy surface and boundary tests pass.
- `cargo test -p quantrule-app` — backtest, config, and golden tests pass; backtest bundle hashes unchanged.
- `tools/gate.sh` — full fast gate passes (fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, 43 checkers, browser checks).
- `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` — at least 4,945 tests; no removed tests.
- Fixture manifest and `quantrule help` SHA-256 — unchanged from baseline.
- Limitations: no Postgres-composed, HA, or browser e2e tier for these Rust seams; moves are reviewed as exact code moves.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P1 shared gateway proxy helper | Five family modules delegate profile, allowlist, URI, header, and forwarding prologue to one helper | `cargo test -p quantrule-gateway`; source diff | no duplicated prologue; exact errors and path filters unchanged; tests pass | gateway package tests pass; family modules now hold only handler and allowlist; shared helper owns the common prologue; exact error strings preserved | Pending |  |  |  |
| V02 | P2 backtest runner split | Runner, feed adapters, and manifest/provenance are separate modules | `wc -l crates/quantrule-app/src/stages/backtest.rs`; `cargo test -p quantrule-app` | root below 600 lines; app tests pass; bundle bytes unchanged | root 515 lines; `backtest/feed.rs` 208, `backtest/manifest.rs` 152, `backtest/error.rs` 154; `cargo test -p quantrule-app` passes (473 lib tests + integration suites) | Pending |  |  |  |
| V03 | P3 config helper extraction | Fingerprinting and strategy condition/helpers moved to dedicated submodules | `wc -l crates/quantrule-app/src/config/{run,strategy}.rs`; `cargo test -p quantrule-app` | root files below 800 lines; config tests pass; hashes/errors unchanged | `run.rs` 781, `strategy.rs` 779; `fingerprint.rs` 167, `path.rs` 47, `strategy/conditions.rs` 181; app tests pass; hashes/errors unchanged | Pending |  |  |  |
| V04 | P4 full gate | Combined diff passes full fast gate | `tools/gate.sh` | exit 0; fmt, clippy, tests, doc, checkers, browser pass | exit 0; 229 test-result groups, 4,886 passed, 59 ignored, 0 failed; governance check ok; browser 351 tests across 57 files, 0 failed; fmt, clippy, doc, build passed | Pending |  |  |  |
| V05 | P4 equivalence | Test inventory, fixtures, and representative output unchanged | test list; fixture manifest; `quantrule help` SHA-256 | at least 4,945 tests; fixture `99b9c2cc…`; help `7c5d19e8…` | 4,945 tests; fixture `99b9c2cc…`; help `7c5d19e8…`, all unchanged | Pending |  |  |  |
| V06 | P4 records | Assessment statuses, plan, AI log, and changelog updated | record inspection | findings and records match observed evidence | campaign 2 findings `In progress`; campaign 1 findings `Refactored`; plan, AI log, and changelog updated | Pending |  |  |  |
| V07 | P5 reviewer verification | Independent reviewer checks every row and diff | reviewer record | all rows Pass or human Accepted risk |  | Pending |  |  |  |
| V08 | P5 closure | Commit, PR, merge, and worktree/branch cleanup complete | Git/PR/board records | required approvals recorded; worktree/branch removed |  | Pending |  |  |  |

## Risks and recovery

- Shared proxy helper could alter header, path, or error behavior; preserve exact predicates and messages and verify with gateway tests; rollback is revert of proxy changes.
- Code moves can silently change imports or visibility; keep code identical and check diff for logic edits; rollback is file move revert.
- Config helper moves must preserve error paths and hash bytes; run config tests and compare fixture hashes; rollback is revert of move.
- Full gate failure stops the cycle; no test weakening or fixture regeneration.

## Stop conditions

- A seam requires a behavior, schema, API, dependency, or contract change.
- A test, fixture hash, help output hash, or representative artifact changes unexpectedly.
- Full gate fails outside the approved seam.
- A Git or board operation needs approval not present in the current instruction.
