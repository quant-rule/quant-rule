# Volume Profile and Fibonacci Remediation — Execution Plan

- Status: In Progress
- Date: 2026-12-28 (UTC)
- Issue: unassigned (agreed slug `volume-profile-fibonacci-remediation`)
- Claim type: Behaviour Claim
- Owner: Orchestrator
- Workflows: Audit Workflow + Model Change + Execution Plan
- Approved: Human, 2026-12-28 (UTC), instruction `APROVE PROCEED` after review of the proposed remediation plan
- Plan path: `docs/execution-plans/2026-12-28/volume-profile-fibonacci-remediation.md`
- AI log: `docs/ai-transparency-log/2026-12-28/volume-profile-fibonacci-remediation.md`
- Audit record: `docs/audits/2026-12-28/volume-profile-fibonacci-remediation-audit.md`
- Worktree / branch: `../quant-rule--volume-profile-fibonacci-remediation` / `fix/volume-profile-fibonacci-remediation`
- Supersedes findings: `F-01`..`F-06` from the verification of the volume-profile/Fibonacci overhaul

## 1. Intent

Close the remediation findings from the verification of the merged volume-profile and Fibonacci overhaul:

| ID | Finding | Traceability |
|---|---|---|
| F-01 | Independent Quant Validator reproduction was not performed; only a sequential same-agent record exists. | R-32 |
| F-02 | Revised indicators `volume_profile` and `fibonacci` lack appended typed validation claims; existing indicator claims still reference `model:price-core@2026-12-13`. | R-09, R-10 |
| F-03 | Fibonacci event detector tracks leg changes by values instead of leg identity, so equal-value replacement legs can inherit open episodes and stale band-entry state. | R-07, R-13, R-14, R-16 |
| F-04 | Session-scoped profile events carry previous-bar state across session boundaries; session VA acceptance adds an inside-close precondition not in the approved event table. | R-08, R-12, R-13 |
| F-05 | Several listed edge cases lack direct tests and the evidence map uses existence-only row tests for formula/causality/determinism/golden evidence. | R-11..R-16 |
| F-06 | Contract/documentation inaccuracies: `fiber_confluence_atr` typo, stale `price-core.md` row and attribution, stale plan status prose. | R-05, R-06, R-17, R-23, R-24 |

The remediation preserves all prior frozen editions and baselines, adds no strategy or edge claim, and leaves all new predictive claims `pending`.

## 2. Current State

- Base: `main` at `3f26f96d` (merge of PR #1850), clean before worktree creation.
- Existing current edition: `model:price-core@2026-12-30` / registry `2026-12-29.2`.
- Existing model golden lock: `sha256:789c985f57c4ada0e30e65047d1792183edd92c223a4fa543667ff3ef9c989f9`.
- Registry: 88 indicators, 187 active events, 462 validation claims, 166 parameters.
- Existing gaps are documented in `docs/audits/2026-12-28/volume-profile-fibonacci-remediation-audit.md`.

## 3. Scope and Non-Goals

In scope:
- Fix F-03 in `events/extended/fibonacci.rs` using leg identity.
- Fix F-04 in `readings/extended/profile.rs`, `readings.rs`, `engine.rs`, and `events/extended/profile.rs`.
- Add missing edge/causality/determinism/golden tests and correct the verification evidence map.
- Append `CLM-0463` (`volume_profile`) and `CLM-0464` (`fibonacci`) with aligned contract records and claim relationships; existing claims remain immutable.
- Freeze `model:price-core@2026-12-31` / registry `2026-12-30.1` after preflight verifies both are unused.
- Update current-edition pins, golden fixtures, golden lock, deliberate digests, generated tables, docs, changelog, and AI log.
- Complete independent Quant Validator reproduction (or a human-recorded waiver).

Out of scope:
- Strategy rules, backtests, validation campaigns, edge/baseline claims.
- New indicators, events, outputs, parameters, commands, endpoints, dependencies, or data sources.
- Rewriting historical editions, released changelog sections, existing validation claims, or prior reports/logs.

## 4. Decisions

| ID | Decision | Approval |
|---|---|---|
| D1 | Include behavior fixes for F-03 and F-04 in one remediation change; a new model edition is required because event outputs change. | Approved in plan approval |
| D2 | New edition `model:price-core@2026-12-31`, registry `2026-12-30.1` after preflight confirms both are unused. | Approved in plan approval |
| D3 | Option A for session events: session VA acceptance is consecutive closes beyond the same session VAH/VAL within one session, with no required inside close; session events reset at session boundaries; rolling acceptance keeps its inside-close rule. | Approved in plan approval |
| D4 | Append `CLM-0463` (volume_profile context state-lift on `composite_poc_distance_atr`) and `CLM-0464` (fibonacci direction on `fib_direction`); existing claims immutable. | Approved in plan approval |
| D5 | Independent Quant Validator reproduction by a separate reviewer/session; if unavailable, human records an explicit waiver. | Approved in plan approval |

## 5. Work Breakdown

1. **Phase 0 (done):** Create worktree/branch, audit record, plan, and AI log.
2. **Phase 1 (preflight):** Record baseline; verify new edition/registry unused; confirm clean tree and tests.
3. **Phase 2 (contract and registry):** Write dated `2026-12-31` contracts with corrected session and Fibonacci rules; update registry definitions/revisions; append claims, contract records, and relationships with canonical hashes.
4. **Phase 3 (implementation):** Quant Developer fixes Fibonacci leg-ID scoping and session-boundary event handling; adds internal session IDs to `ExtendedReadings`.
5. **Phase 4 (tests and fixtures):** Test Engineer adds the edge, lifecycle, session, causality, and determinism tests; updates test helpers and verification evidence map; regenerates event fixtures deliberately and reviews the diff.
6. **Phase 5 (identity and artifacts):** Update all current edition/registry pins, regenerate registry/labels/verification matrices, update golden lock and deliberate digests, run identity and service tests.
7. **Phase 6 (docs and records):** Update changelog, AI log, validation record, and original plan V-29/V-39 rows; verify no stale current-edition references.
8. **Phase 7 (verification):** fmt, clippy, workspace tests, governance checks, full gate; Code Reviewer review; sequential Quant Validator reproduction disclosed as not independent by a separate agent/session where available.
9. **Phase 8 (handoff):** Commit locally per authorization; PR/push/merge only under the Git approval gate.

## 6. Verification

All rows below start `Pending` and are filled with observed results, reviewer, UTC date, and notes. A row is `Pass` only with executed evidence; the only alternative is a human-recorded accepted exception.

| ID | Verification item | Evidence / command | Pass condition | Status |
|---|---|---|---|---|
| R-01 | Plan, audit, and AI log | Worktree files and `git log` | Records present and committed before implementation | Pending |
| R-02 | Worktree/branch discipline | `git worktree list`, `git status --short --branch` | Dedicated worktree/branch only; main untouched | Pending |
| R-03 | Baseline and unused identity | `git rev-parse HEAD`, counts, lock, `git log --all`, `rg` | Baseline recorded; new edition/registry unused | Pending |
| R-04 | Decisions approved | Plan approval record | D1–D5 recorded | Pass |
| R-05 | New dated contract complete | `docs/model/2026-12-31/*.md`; doc checks | Exact formulas, session/Fibonacci behavior, edge cases documented; old dated docs preserved | Pending |
| R-06 | Documentation corrections | Diff review | Typo, age/naked-POC definitions, price-core corrections applied | Pending |
| R-07 | Fibonacci leg-identity fix | Code inspection + new tests | `fib_leg_ids` scopes episodes and band state; replacement leg resets | Pending |
| R-08 | Session-boundary fix | Code inspection + new tests | Same-session state only; Option A acceptance; rolling unchanged | Pending |
| R-09 | Appended indicator claims | `validation.json`, `contracts.json`, `claim-relationships.json`, validation/claims/model-contracts checks | `CLM-0463`/`CLM-0464` appended, typed, pending, hashes valid; existing 462 unchanged | Pending |
| R-10 | Registry consistency | `registry --write`; `check --checker registry` | Version/revisions/formulas coherent; 88 indicators, 187 events, 464 claims, 166 parameters | Pending |
| R-11 | Verification evidence map | `verification build`; verification and matrix checks | Every row maps to substantive tests; checks pass | Pending |
| R-12 | Volume edge coverage | New tests in Phase 4 | All listed profile edge cases covered and pass | Pending |
| R-13 | Fibonacci edge coverage | New tests in Phase 4 | All listed Fibonacci edge cases covered and pass | Pending |
| R-14 | Causality | Domain properties + new prefix/mutation tests | No future bar changes earlier outputs/events | Pending |
| R-15 | Determinism | Repeat/order tests + domain properties | Identical repeated runs; ordered iteration | Pending |
| R-16 | Golden fixtures | Ignored regeneration test; diff review | Only expected event/session changes; no unintended reading changes | Pending |
| R-17 | Edition identity pins | `check --checker model-identity`, `rg` | New edition/registry coherent; old edition preserved | Pending |
| R-18 | Golden lock | `check --checker model-identity`; lock file | Digest/model/registry match fixtures | Pending |
| R-19 | Labels/client parity | `labels generate --write`; labels/client-parity checks | Generated tables current | Pending |
| R-20 | Artifact/bundle integration | `cargo test -p quantrule-app --lib artifact::`; model-service model/bundle tests | Artifact headers/provenance/oracle pass | Pending |
| R-21 | Simulation entry pins | `cargo test -p quantrule-simulation-service --test simulation_identity` | Entry pins and fixtures match | Pending |
| R-22 | Reproducibility digests | Backtest/app tests and digest fixtures | Deliberate digest updates consistent and reproducible | Pending |
| R-23 | Generated docs/matrices | `registry --write`, `verification build`, `labels generate --write`, `check --all` | Generated artifacts current; governance checks pass | Pending |
| R-24 | Original plan closure | Update original plan V-29/V-39 rows | Rows reflect actual validation evidence; no stale pending claim | Pending |
| R-25 | Changelog and AI log | `CHANGELOG.md`, AI log, changelog check | Unreleased entry present; AI log records actual work/evidence/limitations | Pending |
| R-26 | Validation report | `docs/reports/<date>/volume-profile-fibonacci-revalidation.md` | Commands, results, limitations, pending status recorded | Pending |
| R-27 | Purity/layer/file size | structure, file-size, module-doc checks | Pure deterministic code; files within limits; module docs present | Pending |
| R-28 | Formatting | `cargo fmt --all -- --check` | Clean | Pending |
| R-29 | Lints | `cargo clippy --workspace --all-targets -- -D warnings` | No warnings | Pending |
| R-30 | Workspace tests | `cargo test --workspace --no-fail-fast` | All pass | Pending |
| R-31 | Full gate | `tools/gate.sh` | `gate passed: full` observed | Pending |
| R-32 | Independent Quant Validator | Separate reviewer/session reproduction or human waiver | Record written; limitations disclosed | Pending |
| R-33 | Code review and scope | Full diff review | No unrelated changes, secrets, or historical rewrites | Pending |
| R-34 | PR and approval gates | Authorized PR, checks, human review | Required checks green; human review recorded | Pending |
| R-35 | Post-merge cleanup | `worktree check`, `git worktree list`, branch list | Worktree/branches removed after merge; main clean | Pending |
| R-36 | Claims remain pending | Validation histories and validation report | No predictive/acceptance status changed; no edge/baseline claim | Pending |
| R-37 | Rollback/risk record | Risk review in plan/AI log | Recovery path recorded; no partial artifact mismatch | Pending |

## 7. Risks and Recovery

- Edition churn: keep `2026-12-30` frozen; update all current pins atomically; rollback reverts code, fixtures, generated artifacts, and lock together.
- Golden churn: regenerate only through existing ignored regeneration tests; review every diff; stop on unexpected reading changes.
- Claim hashes/relationships: preserve existing records byte-for-byte; validate with governance checks.
- Session semantics: Option A is approved; tests encode it; do not silently switch to Option B.
- Independent validation: separate reviewer/session required; otherwise explicit human waiver records the limitation.
- Cleanup: run `qr-governance worktree check` before removal; archive if data is reported.

## 8. Stop Conditions

Stop and ask the human if: proposed edition/registry exists; scope requires a new output/parameter/event/dependency; a golden fixture changes unexpectedly; historical claims/contracts would need modification; a governance/gate failure cannot be isolated; H2-equivalent behavior decisions conflict; independent validation is unavailable without waiver; or Git authorization is missing at a commit/push/PR/merge gate.
