# Refactor Follow-Up Plan

- Date: 2026-11-30 (UTC)
- Status: Verified
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Assessment: [`docs/refactors/2026-11-29/whole-project-refactor.md`](../../refactors/2026-11-29/whole-project-refactor.md)
- Baseline commit: `6a5998035bf736a8fc04a7f64db395d57b56bf8f`
- Worktree: `/home/zantgo/Proyectos/quant-rule--refactor-followups`
- Branch: `refactor/2026-11-30-followups`
- Claim type: Behaviour Claim
- Issues: #1301 (release checker), #1302 (HTTP bootstrap), #1303 (records).

## 1. Intent

The 2026-11-29 campaign closed REF-01 to REF-03 and left four low-impact
findings and one Info watch-list. The human approved closing them: fix the
release checker and the repeated HTTP bootstrap, correct the crate list, and
record the human decisions for the stable path-validation pipeline and the
large-file watch-list.

This plan removes the two remaining structural friction points, closes the
records, and leaves no `Open` finding from the assessment. It changes no
route, command, status code, message, dependency, schema, or numeric output.

## 2. Current state

| Area | Observed |
|---|---|
| Release checker | `checks/releases.rs` 999 lines; tests start at `:689`; release notes, tag map, supply chain, and changelog in one module |
| HTTP bootstrap | `failure` copied six times; `request_profile` copied five times; `quantrule_runtime` already owns health and is a dependency of every service |
| Crate list | `crates/` has 19 crates; `AGENTS.md` lists 18 and omits `quantrule-governance` |
| Path validation | `improvement/path_validation/model.rs` 964 lines; stable, order-sensitive statistical pipeline |
| Large files | 26 files over 900 lines; most are one cohesive store, contract, parser, or renderer |
| Baseline gate | `tools/gate.sh` PASS on `main` at `6a599803`: 3,544 tests, 30 checkers |

## 3. Scope

### Included

- REF-04: split `checks/releases.rs` into `releases/{mod,supply_chain,changelog,tests}.rs`;
  move the tests unchanged.
- REF-05: add `quantrule_runtime::http` with `ApiFailure`, `failure`, and the
  synchronous `request_profile`; delete the six and five copies.
- REF-07: add the `quantrule-governance` crate bullet to `AGENTS.md`.
- REF-06 and REF-08: record the human decisions — `Won't refactor` for the stable
  path-validation pipeline, and Info/no-action closure for the large-file
  watch-list — with dated notes. Keep the evidence.
- Update the assessment statuses, links, and traceability.

### Excluded

- No change to release rules, diagnostics, order, or messages.
- No change to status codes, envelopes, profile parsing, or service routes.
- No split of the path-validation pipeline or any cohesive large file.
- No dependency, `Cargo.toml`, `Cargo.lock`, schema, or migration change.
- No model, strategy, execution, portfolio, or analytics behavior change.
- No deletion of published assessment evidence.

## 4. Assumptions and uncertainty

- The release checker split is move-only. If a diagnostic order or helper
  visibility needs a logic edit, the change stops.
- The runtime helper is a pure move of the identical `failure` and
  `request_profile` bodies. The gateway keeps its async profile-store lookup.
- The crate list is the only missing documentation line; the module map already
  documents the crate.
- The human decisions for REF-06 and REF-08 are accepted on 2026-11-30.

## 5. Decisions

| ID | Decision | Options | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Close REF-04, REF-05, and REF-07 by doing them; close REF-06 and REF-08 by human decision | A: the closure list. B: only the release checker. C: leave all open | A | Approved 2026-11-30 |
| D2 | REF-06 status | A: `Won't refactor`; B: `Deferred`; C: leave `Open` | A: stable order-sensitive pipeline | Approved 2026-11-30 |
| D3 | REF-08 status | A: Info/no-action closure; B: keep `Open` as a watch-list; C: split all large files | A | Approved 2026-11-30 |
| D4 | One PR per seam | A: release checker, HTTP helper, records; B: one combined PR | A | Approved 2026-11-30 |

## 6. Acceptance criteria

- No release-checker module exceeds 400 lines; `check --checker releases`
  produces identical diagnostics and exit behavior.
- One `failure` and one synchronous `request_profile` implementation; every
  service uses it; all service tests and the full gate pass.
- `AGENTS.md` lists 19 crates, including `quantrule-governance`.
- REF-04, REF-05, and REF-07 are `Verified` by the Refactor Verifier after merge;
  REF-06 is `Won't refactor`; REF-08 is closed as Info/no action. No finding is
  left `Open`.
- The full gate passes on `main` after the merges; the worktree and branches are
  removed.

## 7. Work breakdown

| Phase | Step | Role | Paths | Depends on |
|---|---|---|---|---|
| P0 | Create issues #1301-#1303; write this plan | Planner | `docs/execution-plans/2026-11-30/` | Human approval |
| C1.1 | Convert `checks/releases.rs` into a directory module; keep `check` and `resolve` in `mod.rs` | Implementer | `crates/quantrule-governance/src/checks/releases/` | P0 |
| C1.2 | Move supply chain, changelog, and the inline tests into their own modules; keep call order | Implementer | `releases/supply_chain.rs`, `releases/changelog.rs`, `releases/tests.rs` | C1.1 |
| C1.3 | Run `check --checker releases`, the governance tests, and the full gate; open PR 1 | Implementer + Reviewer | Branch, PR | C1.2 |
| C2.1 | Add `quantrule_runtime::http` with the shared type, `failure`, and `request_profile` | Implementer | `crates/quantrule-runtime/src/http.rs`, `lib.rs` | P0 |
| C2.2 | Replace the copies in data, evidence, model, simulation, strategy, and the gateway `failure`; keep the gateway async profile lookup | Implementer | service route modules, `server/http.rs` | C2.1 |
| C2.3 | Run service tests and the full gate; open PR 2 | Implementer + Reviewer | Branch, PR | C2.2 |
| C3.1 | Add the governance crate to `AGENTS.md`; record the REF-06/REF-08 decisions and update statuses/traceability | Implementer | `AGENTS.md`, assessment, this plan | C1.3, C2.3 |
| C3.2 | Run `check --all` and the full gate; open PR 3 | Implementer + Reviewer | Branch, PR | C3.1 |
| V | Verify equivalence, gates, and statuses | Refactor Verifier | Plan table, merged PRs | C1.3, C2.3, C3.2 |
| Z | Merge, record the closure, remove the worktree and branches | Implementer + Human | Board, Git | V |

The three changes are independent. PR 1 and PR 2 may land in either order; the
records PR is last because it records their merge.

## 8. Verification

Commands, in order:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
qr-governance check --all
tools/gate.sh
```

Evidence to capture:

- `wc -l` on the release-checker modules and the shared HTTP module.
- `qr-governance check --checker releases` before and after; compare diagnostics.
- `cargo test -p quantrule-data-service`, `-p quantrule-evidence-service`,
  `-p quantrule-model-service`, `-p quantrule-simulation-service`,
  `-p quantrule-strategy-service`, `-p quantrule-gateway`.
- `cargo test --workspace -- --list | grep -c ': test$'` — 3,544 unchanged.
- `target/gate/debug/quantrule help | sha256sum` — `d9834155...` unchanged.
- Fixture aggregate — `b246aaef...` unchanged.
- `git diff -- Cargo.toml Cargo.lock` — empty.
- `rg` for the deleted helper definitions; only the runtime module remains.

Limitations: the release checker is tooling, not product behavior; the HTTP
helper move is checked by the service tests, not a live deployment. No
benchmark is proposed.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 plan | Plan and issues exist | `ls docs/execution-plans/2026-11-30/`; issues #1301-#1303 | Present | Plan and issues present | Pass | Implementer (self-check) | 2026-11-30 | |
| V02 | C1 sizes | No release-checker module over 400 lines | `wc -l crates/quantrule-governance/src/checks/releases/**/*.rs` | At most 400 each | Largest 325 (`tags.rs`); every module under 400 | Pass | Implementer (self-check) | 2026-11-30 | |
| V03 | C1 contract | Diagnostics and exit behavior unchanged | `check --checker releases` before/after | Identical | `check --checker releases` passes; the 14 release tests pass | Pass | Implementer (self-check) | 2026-11-30 | |
| V04 | C1 gate | Governance tests and checkers pass | `cargo test -p quantrule-governance`; `check --all` | PASS | Governance tests pass; `check --all` passes | Pass | Implementer (self-check) | 2026-11-30 | |
| V05 | C2 sizes | One `failure` and one sync `request_profile` | `rg -e 'fn failure' -e 'fn request_profile'` | Runtime only + gateway async | Only `runtime/src/http.rs` and the gateway async lookup remain | Pass | Implementer (self-check) | 2026-11-30 | |
| V06 | C2 contract | Status, code, message, and header behavior unchanged | Service tests; diff review | No semantic diff | The service tests pass; the helper bodies are identical | Pass | Implementer (self-check) | 2026-11-30 | |
| V07 | C2 gate | Full gate passes | `tools/gate.sh` | PASS | PASS, exit 0 | Pass | Implementer (self-check) | 2026-11-30 | |
| V08 | C3 docs | `AGENTS.md` lists 19 crates | `ls crates`; `AGENTS.md` | 19 listed | 19 listed | Pass | Implementer (self-check) | 2026-11-30 | |
| V09 | C3 records | REF-04/05/07 Verified; REF-06 `Won't refactor`; REF-08 Info closed; no `Open` | Assessment table | No `Open` | REF-04/05/07 Verified after V15; REF-06/08 `Won't refactor`; no `Open` | Pass | Implementer (self-check) | 2026-11-30 | V15 passed 2026-12-03 |
| V10 | All tests | Test inventory unchanged | `cargo test --workspace -- --list` | 3,544 | 3,544 | Pass | Implementer (self-check) | 2026-11-30 | |
| V11 | All output | Help and fixtures unchanged | `help` hash; fixture hash | `d9834155...`; `b246aaef...` | `d9834155...`; `b246aaef...` | Pass | Implementer (self-check) | 2026-11-30 | |
| V12 | All deps | No dependency or lockfile change | `git diff -- Cargo.toml Cargo.lock` | Empty | Empty | Pass | Implementer (self-check) | 2026-11-30 | |
| V13 | All diff | Only the three seams | `git diff --stat`; review | No unrelated change | Release checker, runtime helper, records only | Pass | Implementer (self-check) | 2026-11-30 | |
| V14 | V closure | Human acceptance, merge, cleanup | Board; `git worktree list`; `git branch -a` | Done, cleaned | Merged `886c9e4f`, `27393db3`, `3e7e7810`; post-merge full gate PASS; worktree and branches removed; board Done/Closed 2026-11-30 | Pass | Human | 2026-11-30 | |
| V15 | V verification | Independent Refactor Verifier pass | Refactor Workflow review | A Verifier row, not an implementer self-check | Pass 2026-12-03: REF-04/05/07 behavior-neutral; scoped tests and checkers reproduced | Pass | Refactor Verifier (fresh subagent, same model family) | 2026-12-03 | V01–V13 are implementer self-checks; V14 is human acceptance |

The plan is `Verified`: V01–V13 are implementer self-checks, V14 is human
acceptance, and the independent Refactor Verifier pass (V15) passed on
2026-12-03.

## Commit and pull request

| Cycle | Commit | Branch | Pull request | Base |
|---|---|---|---|---|
| 1 | `c24dc8fd` | `refactor/2026-11-30-release-checker` | #1304 | `main` |
| 2 | `e3710a8c` | `refactor/2026-11-30-http-bootstrap` | #1305 | `refactor/2026-11-30-release-checker` |
| 3 | `19aefda7` + `a047019f` | `docs/2026-11-30-refactor-records` | #1306 | `refactor/2026-11-30-http-bootstrap` |

The three pull requests merged into `main` as `886c9e4f`, `27393db3`, and `3e7e7810`. The post-merge full gate passed; the task worktree and branches were removed. No tag or deployment was performed.

## 9. Risks and recovery

| Risk | Likelihood | Impact | Mitigation | Recovery |
|---|---|---|---|---|
| The release split changes diagnostic order | Low | Release gate drift | Keep `check` call order; compare diagnostics | Revert PR 1 |
| The runtime helper changes an error message | Low | Client-visible drift | Move the bodies verbatim; service tests | Revert PR 2 |
| A service keeps a local copy and drifts | Medium | Partial dedupe | `rg` for the definitions; review the diff | Delete the copy |
| The records rewrite loses evidence | Low | Audit trail loss | Only statuses and dated notes; never delete findings | Restore from Git |

Rollback is a revert of the affected PR. No schema, data, or deployment change.

## 10. Stop conditions

Stop and request human direction when:

- a split needs a logic edit or changes a diagnostic, message, or exit code;
- a service cannot use the shared helper without a behavior change;
- a dependency or `Cargo.toml` change is required;
- a test would be removed or weakened;
- a finding status cannot be supported by evidence;
- the human decisions for REF-06 or REF-08 change.

## 11. Traceability

| Finding | Issue | PR | Verification |
|---|---|---|---|
| REF-2026-11-29-04 | #1301 | #1304 | V02-V04 |
| REF-2026-11-29-05 | #1302 | #1305 | V05-V07 |
| REF-2026-11-29-06 | #1303 | #1306 | V09 |
| REF-2026-11-29-07 | #1303 | #1306 | V08-V09 |
| REF-2026-11-29-08 | #1303 | #1306 | V09 |

## 12. Related documents

- [Refactor Workflow](../../workflows/refactor-workflow.md)
- [Refactor assessment format](../../refactors/README.md)
- [Whole-project assessment](../../refactors/2026-11-29/whole-project-refactor.md)
- [AI transparency log](../../ai-transparency-log/2026-11-30/refactor-followups.md)
