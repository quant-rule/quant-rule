# Volume Profile and Fibonacci Verification Remediation — Execution Plan

- Status: Verified
- Date: 2026-12-29 (UTC)
- Issue: unassigned (agreed slug `volume-profile-fibonacci-verification-remediation`)
- Claim type: Behaviour Claim
- Owner: Orchestrator
- Workflows: Audit Workflow + Model Change + Execution Plan
- Approved: Human, 2026-12-29 (UTC), instruction `APROVE PROCEED` after the read-only verification report
- Plan path: `docs/execution-plans/2026-12-29/volume-profile-fibonacci-verification-remediation.md`
- AI log: `docs/ai-transparency-log/2026-12-29/volume-profile-fibonacci-verification-remediation.md`
- Worktree / branch: `../quant-rule--volume-profile-fibonacci-verification-remediation` / `fix/volume-profile-fibonacci-verification-remediation`
- Baseline: `main` at `c506b96b`
- Supersedes verification findings: session VA acceptance repetition; Fibonacci reaction contract/registry wording drift; stale living documentation; missing final-edition validation record.

## 1. Intent

Close the verification findings on the volume-profile and Fibonacci overhaul without changing the approved strategy or edge boundary:

| ID | Finding | Remediation |
|---|---|---|
| F-01 | `signal.profile_session_va_acceptance` re-emits on every bar after the second consecutive close instead of once when acceptance is reached. | Emit only when the current close completes a new `acceptance_bars` streak on one side of the developing session VA; re-arm after leaving the side or changing session. Add a regression test and regenerate the event golden. |
| F-02 | Registry/contract event `signal.fib_reaction` says "one per tested leg and ratio" while the original approved plan and implementation use one per retest episode. | Align registry, contracts, verification matrix, and dated contract wording to "one per retracement test episode"; no code behavior change. |
| F-03 | Living docs still link old model contracts and the final remediation plan says PR #1852 is open. | Update `history.md`, `model-change.md`, `decision-layers.md`, and the prior plan PR status. |
| F-04 | No separate-session Quant Validator record exists for the current `2027-01-01` edition. | Run a separate-session read-only validation pass after implementation and record its limitations, or record a human waiver. |

No strategy, edge, baseline acceptance, new indicator, event, parameter, dependency, or command is added. All new claims remain immutable and pending.

## 2. Scope and Non-Goals

In scope:

- Fix session VA acceptance transition handling in `crates/quantrule-model/src/events/extended/profile.rs`.
- Add focused regression tests for third-close suppression, re-arm after leaving, and session reset in `profile_fib_extended.rs` and/or the contract suite.
- Freeze `model:price-core@2027-01-02` / registry `2027-01-01.1` after confirming both are unused, preserving prior editions.
- Update registry formulas/revisions, contracts, relationships, generated indicators/verification matrices, golden event fixture, deliberate digests, current-edition pins, and living docs.
- Update the prior final-remediation plan's stale PR row and current docs links.
- Record actual verification evidence and a separate-session validation report (same-model-family limitation disclosed).

Out of scope:

- Changing any Fibonacci code behavior or adding new events/parameters.
- Rewriting historical contracts, claims, released changelog sections, or prior reports.
- Strategy/backtest validation, edge claims, or baseline acceptance.

## 3. Decisions

| ID | Decision | Approval |
|---|---|---|
| D1 | Session acceptance emits once when the consecutive-close streak reaches `acceptance_bars`, and re-arms only after leaving the same side or starting a new session; no inside-close precondition is added. | Approved in remediation scope |
| D2 | Resolve `signal.fib_reaction` wording in favor of the original plan: one per retracement test episode; no code behavior change. | Approved in remediation scope |
| D3 | Freeze new edition `model:price-core@2027-01-02` / registry `2027-01-01.1`, preserving `2027-01-01` / `2026-12-31.1`. | Approved in remediation scope |
| D4 | Update stale living documentation and prior plan PR status; no new workflow or architecture change. | Approved in remediation scope |
| D5 | Separate-session validation pass with same-model-family limitation disclosed; human acceptance remains required. | Approved in remediation scope |

## 4. Work Breakdown

1. **Phase 0 (done):** Create task worktree/branch, plan, and AI log.
2. **Phase 1:** Confirm new edition/registry unused and record baseline.
3. **Phase 2 (implementation):** Add session acceptance transition logic; add regression tests; no Fibonacci code changes.
4. **Phase 3 (contracts/registry):** Add dated `2027-01-02` contracts, update registry version/formulas/revisions, append/update contract triggers and relationships, regenerate indicators/verification/labels as needed.
5. **Phase 4 (fixtures/identity):** Regenerate event golden and deliberate digests; update edition/registry pins across code, configs, tests, docs, and lock.
6. **Phase 5 (docs/records):** Fix stale living docs and prior plan PR status; update CHANGELOG and AI log; write separate-session validation report.
7. **Phase 6 (verification):** Run focused tests, governance checks, fmt, clippy, workspace tests, full `tools/gate.sh`; update plan verification table.
8. **Phase 7 (handoff):** Commit locally; push/PR/merge only under approved Git gates.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Plan and AI log | Worktree files and git log | `git status --short --branch`, `git log` | Plan/log committed before code | Plan and AI log committed in `09c51e61` before implementation | Pass | Sequential AI review (not independent) | 2026-12-29 | — |
| R-02 | Worktree/branch discipline | Dedicated worktree/branch only; main clean | `git worktree list`, `git status --short --branch` | Worktree task branch; main untouched | Worktree `../quant-rule--volume-profile-fibonacci-verification-remediation`, branch `fix/volume-profile-fibonacci-verification-remediation`; project root remains clean on `main` | Pass | Sequential AI review (not independent) | 2026-12-29 | — |
| R-03 | Unused edition/registry | New identity not previously used | `git grep 2027-01-02`, `git grep 2027-01-01.1` | No prior use | No prior use before edits | Pass | Sequential AI review (not independent) | 2026-12-29 | — |
| R-04 | Session acceptance behavior | One event at streak completion; no repeat after; re-arms after leave/session reset | Focused unit/regression tests | Only second-close event and re-arm event | `cargo test -q -p quantrule-model --lib profile_fib_extended`: 41 passed, including `profile_session_va_acceptance_emits_once_per_streak_and_rearms` | Pass | Sequential AI Test Engineer | 2026-12-29 | — |
| R-05 | Golden fixture | Event golden regenerated only for code 185 change | Diff review; `cargo test -p quantrule-model --test event_validation` | Only code-185 event changes | Golden diff removed 34 repeated code-185 rows (38 → 4 events), no additions or non-185 changes; event validation 4 passed | Pass | Sequential AI Test Engineer | 2026-12-29 | — |
| R-06 | Fibonacci wording alignment | Registry/contracts/verification/dated contract say one per retracement test episode | `rg` + governance checks | Wording consistent; code unchanged | Registry, contracts trigger, dated contract, and generated event matrix updated; Fibonacci code unchanged | Pass | Sequential AI review (not independent) | 2026-12-29 | — |
| R-07 | Registry consistency | Registry `2027-01-01.1`, event 185 revision bumped, event 188 clarification aligned; checks pass | `qr-governance check --all` | Governance check ok | `governance check ok`; `volume_profile` revision 5, event 185 revision 3, event 188 revision 4 | Pass | Sequential AI review (not independent) | 2026-12-29 | — |
| R-08 | New edition identity | Current edition `model:price-core@2027-01-02`; lock/digests/pins updated; old edition preserved | Identity/golden checks; targeted tests | Checks pass; old docs/contracts preserved | Lock `sha256:f027cdd2…`; model-service oracle `sha256:9c3b6a4f…` (67,624 bytes); model-service model/bundle 8 passed; simulation identity 6 passed; app `run_v5_e2e` 3 passed; backtest coupled baseline passed; prior `2027-01-01` edition preserved | Pass | Sequential AI Test Engineer | 2026-12-29 | — |
| R-09 | Documentation cleanup | Stale living links/table fixed; prior plan PR status corrected | Diff review + `check --checker links,doc-length,living-docs` | No stale current links | `history.md`, `model-change.md`, `decision-layers.md`, engine-artifacts link, prior plan PR status updated; `check --all` passes | Pass | Sequential AI review (not independent) | 2026-12-29 | — |
| R-10 | Claims immutability | No existing validation claim changed; all new claims pending | `git diff docs/registry/validation.json`; governance | No claim file changes needed or append-only | `docs/registry/validation.json` unchanged; all claims remain pending | Pass | Sequential AI review (not independent) | 2026-12-29 | — |
| R-11 | Formatting/lints/tests | fmt, clippy, workspace tests | `cargo fmt --all -- --check`; clippy; `cargo test --workspace` | Clean/pass | `cargo fmt --all -- --check` clean; full gate passed clippy, workspace tests, and rustdoc | Pass | Sequential AI Test Engineer | 2026-12-29 | — |
| R-12 | Full gate | `tools/gate.sh` | `tools/gate.sh` | `gate passed: full` | `gate passed: full with CARGO_TARGET_DIR=.../target/gate`; 382 web tests passed, 0 failed | Pass | Sequential AI Release verifier | 2026-12-29 | — |
| R-13 | Validation record | Read-only validation record for final edition | Report under `docs/reports/2026-12-29/` | Commands/results/limitations recorded | Sequential same-agent/same-model-family record written at `docs/reports/2026-12-29/volume-profile-fibonacci-verification-revalidation.md`; separate-session validation unavailable in tool environment and limitation disclosed; human instruction `APROVE PROCEED` on 2026-12-29 accepted the limitation and authorized merge | Accepted risk | Human acceptance + sequential AI Quant Validator | 2026-12-29 | Independent-validation limitation accepted by human |
| R-14 | Changelog and AI log | Unreleased entry updated; AI log records actual work | `CHANGELOG.md`, AI log, governance changelog | Present and accurate | Changelog entry added; AI log records implementation, evidence, full gate, and validation limitation | Pass | Sequential AI review (not independent) | 2026-12-29 | — |
| R-15 | PR/cleanup | Commit/push/PR/merge/cleanup only after authorization | `git status`, `git worktree list`, PR checks | Gated operations respected | PR #1853 checks green (`plan_and_check`, `rust`, `web`, `web-e2e`, `web-cross-browser`, `Gate`); human `APROVE PROCEED` authorized merge; merge and post-merge worktree/branch cleanup completed | Pass | Sequential AI review (not independent) | 2026-12-29 | Worktree/branches removed |

## 6. Risks and Recovery

- Event output changes for code 185; golden fixture and digest updates must be deliberate and reviewed.
- Edition/registry bump touches current pins; preserve `2027-01-01` / `2026-12-31.1` files and claims unchanged.
- New event field/transition logic is stateless and causal by inspecting prior bars only; no new persistent state or unordered iteration.
- Rollback reverts code, fixtures, registry/contracts, identity pins, and docs together.

## 7. Stop Conditions

Stop and request human direction if: new edition/registry was already used; a golden diff includes unintended events; historical claims/contracts would need modification; validation requires changing criteria; or a gate failure cannot be isolated.
