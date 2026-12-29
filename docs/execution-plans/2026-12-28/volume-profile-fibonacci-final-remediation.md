# Volume Profile and Fibonacci Final Remediation — Execution Plan

- Status: Verified
- Date: 2026-12-28 (UTC)
- Issue: unassigned (agreed slug `volume-profile-fibonacci-final-remediation`)
- Claim type: Behaviour Claim
- Owner: Orchestrator
- Workflows: Audit Workflow + Model Change + Execution Plan
- Approved: Human, 2026-12-28 (UTC), instruction `APROVE PROCEED` after the read-only verification report
- Plan path: `docs/execution-plans/2026-12-28/volume-profile-fibonacci-final-remediation.md`
- AI log: `docs/ai-transparency-log/2026-12-28/volume-profile-fibonacci-final-remediation.md`
- Worktree / branch: `../quant-rule--volume-profile-fibonacci-final-remediation` / `fix/volume-profile-fibonacci-final-remediation`
- Baseline: `main` at `e3567e48`
- Pull request: #1852 (merged; task worktree and branch removed)

## 1. Intent

Close the two code-level edge defects and the stale record defects found in the read-only verification of the volume-profile/Fibonacci overhaul:

| ID | Finding |
|---|---|
| F-01 | Band-entry re-arm evaluates the previous bar's band with the current bar's ATR instead of the previous bar's ATR. |
| F-02 | Missing/non-positive ATR bars can extend Fibonacci reaction/break episodes past `reaction_bars`. |
| F-03 | Execution-plan statuses, PR/cleanup rows, and one Unreleased changelog sentence are stale. |

No strategy, edge claim, or baseline acceptance is added. All existing validation claims remain immutable and pending.

## 2. Scope and Decisions

In scope:

- Pass the previous bar's ATR-derived tolerance when evaluating previous-bar band occupancy for profile POC/VAH/VAL/HVN/LVN/session-POC tests and Fibonacci retracement/extension/confluence tests.
- Expire Fibonacci reaction/break episodes by bar horizon even when ATR is missing or non-positive; evaluate reaction/break only on ATR-valid confirmation bars within the horizon.
- Add focused regression tests for both defects and update registry formulas/revisions, contracts, verification evidence, generated artifacts, fixtures, and current-edition docs.
- Freeze `model:price-core@2027-01-01` / registry `2026-12-31.1`, preserving `model:price-core@2026-12-31` / `2026-12-30.1` history.
- Update stale plan rows and the stale Unreleased changelog sentence.

Out of scope:

- New indicators, events, parameters, claims, dependencies, commands, or strategy/backtest behavior.
- Re-registering existing event validation claims; they remain immutable historical pending claims.
- Rewriting prior dated contracts, reports, logs, or released changelog sections.

## Verification table

All rows start `Pending`; fill with observed evidence before handoff.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| F-01 | Previous-bar ATR band semantics | Previous-bar band check uses previous bar ATR in all affected detectors | Focused ATR-change regression test | No repeat while inside previous band; correct re-arm after leave | `profile_fib_extended` 40 passed including `profile_band_rearm_uses_the_previous_bar_atr` and `fibonacci_band_rearm_uses_the_previous_bar_atr`; profile and Fibonacci previous tolerances now read bar-1 ATR | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| F-02 | Missing-ATR reaction window | Episodes expire by horizon when ATR is unavailable/zero | Focused missing/zero-ATR window regression test | No reaction or break after horizon | `fibonacci_episode_window_expires_while_atr_is_missing` passed; missing/non-positive ATR branch now retains only episodes still inside `reaction_bars` | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| F-03 | Records closure | Plan rows and changelog reflect merged/cleanup state and current pins | Plan/changelog diff; governance checks | No stale current-edition or pending-PR prose | Prior remediation plan marked `Verified`, PR #1851 merged, R-34/R-35 `Pass`; original plan marked `Verified`; stale changelog pin sentence corrected and final-remediation entry added | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| F-04 | Registry and contracts | Registry `2026-12-31.1`; changed event formulas/revisions and contracts current | `qr-governance` registry/model-contracts/validation/claims checks | Checks pass; historical claims unchanged | Registry `2026-12-31.1`; 11 affected event formulas/revisions updated, contracts/relationships updated; 464 claims unchanged and pending; `check --all` ok | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| F-05 | Identity and generated artifacts | New edition pins, lock, labels, verification matrices, fixtures current | Identity/labels/verification checks; focused tests | Checks pass; deliberate fixture/digest updates only | `model:price-core@2027-01-01` / `2026-12-31.1`; lock `sha256:057cc20c…`; oracle `sha256:8f73878b…`; event golden added only codes 149 and 189; verification/labels regenerated; model-service, simulation, app, and backtest tests passed | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| F-06 | Formatting, lints, tests, gate | New code/tests/docs green | `cargo fmt --all -- --check`; clippy; workspace tests; `tools/gate.sh` | Clean; full gate passes | `tools/gate.sh`: `gate passed: full` with fmt, clippy, workspace tests, rustdoc, governance, and web checks/build | Pass | Sequential AI review (not independent) | 2026-12-28 | |

## 4. Risks and Rollback

- Event behavior changes only on ATR transitions and missing-ATR windows; regenerate event fixtures deliberately and review the diff.
- Preserve `2026-12-31` / `2026-12-30.1` contracts, claims, and reports as history.
- Rollback reverts code, registry, generated artifacts, identity pins, fixtures, and docs together.
