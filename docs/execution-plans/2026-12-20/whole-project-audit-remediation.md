# Whole-Project Audit Remediation — 2026-12-20

- Status: Verified
- Date: 2026-12-20 (UTC)
- Issue: #1749 (WP1), #1750 (WP2), #1751 (WP3), #1755 (WP3 regression guard)
- Claim type: Behaviour Claim
- Owner: Planner
- Workflow: [Execution Plan](../../workflows/execution-plan.md)
- AI log: [Whole-project audit remediation](../../ai-transparency-log/2026-12-20/whole-project-audit-remediation.md)

## Intent

Remediate the four findings in the draft audit
[`docs/audits/2026-12-20/whole-project-audit.md`](../../audits/2026-12-20/whole-project-audit.md)
at baseline `44083428`. The outcome is that simulation accepts current recorded
model bundles under the documented identity, the README points at the current
model contract, the claim-composite constructor cannot panic on a caller lookup,
and library test doubles do not use banned `.expect()` locks. Affected users are
simulation researchers/operators, docs readers, and workspace library callers.

## Current state

- `AUD-2026-12-20-01` (Major): the simulation service accepts only
  `model:price-core@2026-12-12`/`2026-12-12.2` (`criteria.rs:52,54,424–433`),
  while the current bundle writer and docs use `model:price-core@2026-12-13`
  and registry `2026-12-17.2`; fixtures/tests pin the stale tuple and
  `docs/workflows/simulation-research.md`/its template disagree with the HTTP
  contract.
- `AUD-2026-12-20-02` (Minor): `README.md:420` labels the 2026-12-12
  `price-core.md` as the current model contract instead of the 2026-12-13
  contract named by `docs/model/README.md`.
- `AUD-2026-12-20-03` (Minor): public
  `ClaimCompositeConfig::new_with_lookup` (`claim.rs:321–327`) calls lookup a
  second time and uses `.expect("validated claim")` at line 360, so a stateful
  lookup can panic instead of returning an error.
- `AUD-2026-12-20-04` (Minor): 39 `.expect()` lock calls remain in public
  in-memory clients/stores compiled in `quantrule-runtime`,
  `quantrule-data-service`, and `quantrule-evidence-service`.
- Baseline checks passed (`cargo fmt --check`, governance `check --all`, workspace
  clippy, and workspace tests), but the existing simulation tests encode the
  stale identity rather than exercising current bundle output.

## Scope

Included:

- Update simulation admission constants, test fixtures/assertions, workflow and
  template documentation, and the README current-contract link; add a test that
  creates from a current-identity bundle and keeps foreign/legacy identities
  refused.
- Remove the duplicate claim lookup/`.expect` in `ClaimCompositeConfig` and add a
  regression test with a stateful lookup.
- Replace the 39 library test-double lock `.expect()` calls with explicit poison
  handling or Result errors, and verify the strict Clippy lints for the three
  affected crates.
- Run the relevant tests, strict lints, governance checks, and the workspace
  gate; update the audit traceability, changelog, AI transparency log, and
  worktree/branch cleanup records.

Excluded:

- No changes to model computation, indicator/event definitions, strategy
  decisions, execution/portfolio rules, research hypotheses, or backtest
  results. No Quant Validator record is required because no model or strategy
  behavior changes; simulation admission identity is a service contract, not a
  model reading or signal decision.
- No rewrite of historical dated model contracts or historical audit records.
- No deployment, release tag, or unrelated cleanup.

## Assumptions and uncertainty

- The current model identity `model:price-core@2026-12-13` and registry
  `2026-12-17.2` are approved and authoritative (`docs/model/README.md`,
  `docs/architecture/http-api.md:169`, `config/defaults/README.md:12`).
- Option A for `AUD-01` is sufficient for the supported current-bundle flow; if
  the human wants simulation to follow future model editions automatically,
  Option B should be selected before implementation.
- Option B for `AUD-04` preserves existing test-double signatures; if a
  crate's public in-memory type is not intended as library API, Option A
  (test-support gating) may be preferred during issue scoping.
- Repository checks and tests were observed in the session target; the
  implementation must use the worktree-local target through `tools/gate.sh`.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | `AUD-01`: choose Option A — align simulation service constants, fixtures/tests, workflow, and template to `model:price-core@2026-12-13`/`2026-12-17.2`; keep legacy/foreign identities refused. | Current bundles create successfully; stale fixtures are updated; docs agree with HTTP contract. | Approved (human, 2026-12-20) |
| D2 | `AUD-02`: choose Option A — update `README.md:420` to the 2026-12-13 current model contract. | Minimal docs fix; README matches `docs/model/README.md`. | Approved (human, 2026-12-20) |
| D3 | `AUD-03`: plan named Option A (reuse validated metadata), while approved V4 requires a lookup succeeding then failing to return `ClaimUnregistered`; implementation used audit Option B — return an explicit `ClaimUnregistered` error on the second lookup and remove `.expect`. | Constructor returns `ClaimUnregistered` instead of panicking on an inconsistent lookup; valid claim behavior is unchanged; merged in PR #1753 and independently verified. | Approved; implementation deviation recorded (2026-12-20) |
| D4 | `AUD-04`: choose Option B — explicit lock-poison handling for the 39 library test-double sites, using `PoisonError::into_inner` for infallible test-double accessors and existing error mapping for Result methods. | No banned `.expect()` in those library paths; poison behavior is explicit and test-double signatures stay stable. | Approved (human, 2026-12-20) |
| D5 | Delivery: three work packages/issues/PRs — WP1 covers `AUD-01` and `AUD-02` (stale current-model identity), WP2 covers `AUD-03`, WP3 covers `AUD-04`. | One logical branch/PR per work package; independent audit traceability remains per finding. | Approved (human, 2026-12-20) |

### Traceability

| Finding | Work package | Planned issue | Planned PR | Verification |
|---|---|---|---|---|
| AUD-2026-12-20-01 | WP1 | #1749 | #1752 | V1, V2, V6, V8–V13 |
| AUD-2026-12-20-02 | WP1 | #1749 | #1752 | V3, V6, V8–V13 |
| AUD-2026-12-20-03 | WP2 | #1750 | #1753 | V4, V6, V8–V13 |
| AUD-2026-12-20-04 | WP3 | #1751, #1755 | #1754, #1756 | V5, V6, V8–V13 |

Follow-up issue #1755 / PR #1756 added the poison-lock regression tests required by the independent verification of `AUD-2026-12-20-04`.

## Acceptance criteria

- [x] `POST /simulation/runs` accepts a bundle whose provenance carries the current model identity and `quantrule_model::REGISTRY_VERSION`, returns `201`, and records both values; a legacy or foreign identity is refused with `simulation.mark_invalid`.
- [x] Simulation workflow/template and README current-model references match the current model contract; governance link checks pass.
- [x] `ClaimCompositeConfig::new_with_lookup` returns `Err(StrategyConfigError::ClaimUnregistered)` for a lookup that succeeds then returns `None`, and the strategy module has no production `.expect` at the validation site.
- [x] The strict `expect_used`/`unwrap_used` Clippy lint passes for `quantrule-runtime`, `quantrule-data-service`, and `quantrule-evidence-service` library targets; affected tests pass.
- [x] Full workspace gate passes without test weakening; all work-package issues are `Done`, PRs merged, audit findings `Verified`, changelog and AI transparency log updated, and task worktrees/branches removed.

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| 1 | WP1: repair simulation entry identity and current-model docs | Implementation, Test, Code Reviewer | Plan approval | `crates/quantrule-simulation-service/src/criteria.rs`, `tests/common/mod.rs`, `tests/simulation_identity.rs`, `tests/concurrency.rs`, `src/bundle.rs`, `src/research.rs`, `docs/workflows/simulation-research.md`, `docs/workflows/templates/simulation-run.md`, `README.md` | Constants/fixtures/docs aligned; current-identity integration test passes; legacy rejection test remains; PR green | Plan approval; checks green; human review/merge gate |
| 2 | WP2: remove public claim constructor panic | Implementation, Test, Code Reviewer | Plan approval | `crates/quantrule-backtest/src/strategy/claim.rs` | Explicit `ClaimUnregistered` error on inconsistent lookup with regression test; PR green | Plan approval; checks green; human review/merge gate |
| 3 | WP3: replace library test-double lock expects | Implementation, Test, Code Reviewer | Plan approval | `crates/quantrule-runtime/src/client.rs`, `crates/quantrule-runtime/src/client/{artifacts,counts,evidence,memory,model,packs}.rs`, `crates/quantrule-data-service/src/artifacts/memory.rs`, `crates/quantrule-data-service/src/catalog.rs`, `crates/quantrule-evidence-service/src/runs/memory.rs`, `crates/quantrule-evidence-service/src/stage/memory.rs` | Explicit poison handling; strict lint passes for three crates; PR green | Plan approval; checks green; human review/merge gate |
| 4 | Closure: publish audit traceability, board/PR lifecycle, changelog, AI log, cleanup, plan verification | Planner, Implementation, Reviewer, Improvement Verifier | Phases 1–3 merged | `docs/audits/2026-12-20/whole-project-audit.md`, `CHANGELOG.md`, `docs/ai-transparency-log/2026-12-20/whole-project-audit-remediation.md`, issues/PRs/worktrees | Audit findings `Verified`; records updated; worktrees/branches removed; plan `Verified` | Human acceptance and no open verification rows |

## Verification

| Check | Command | Expected |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | Exit 0, no diff |
| Governance | `CARGO_TARGET_DIR="$PWD/target/audit" cargo run --quiet -p quantrule-governance -- check --all` (or worktree-local target) | `governance check ok` |
| Simulation contract | `CARGO_TARGET_DIR="$PWD/target/audit" cargo test -p quantrule-simulation-service` | All pass, including current-identity create and legacy refusal tests |
| Claim constructor | `CARGO_TARGET_DIR="$PWD/target/audit" cargo test -p quantrule-backtest` | Regression test returns `ClaimUnregistered`; no panic |
| Library error rule | `CARGO_TARGET_DIR="$PWD/target/audit" cargo clippy -p quantrule-runtime -p quantrule-data-service -p quantrule-evidence-service --lib --no-deps -- -D clippy::expect_used -D clippy::unwrap_used` | Exit 0 |
| Workspace gate | `tools/gate.sh` in each task worktree | Full gate passes; no skipped required checks |
| Docs links | `qr-governance check --all` after doc edits | Link check passes; current model references agree |
| Scope review | `git diff --stat` and full diff review on each PR | Only approved paths changed; no model/strategy output changes |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Current-identity simulation test accidentally permits foreign model identities | Keep an explicit rejection test for foreign and legacy tuples; assert exact identity echo in detail | Revert WP1 commit/PR before merge; restore prior contract and re-run simulation tests |
| Claim validation refactor changes accepted condition behavior | Preserve `validate_claim_eligibility`, role/type, subject, direction, and duplicate checks; add regression test for valid and invalid lookup cases | Revert WP2; return to approved plan and reassess if contract behavior changes |
| Masking a poisoned lock changes test-double failure behavior | Use explicit poison policy per accessor; keep Result-returning methods returning the same error shape; run all affected crate tests | Revert WP3; choose test-support gating (Option A) with human approval |
| Worktree/branch cleanup loses test evidence or violates board rules | Run `qr-governance worktree check <worktree>` before removal; never remove board items; keep `Done` history | Preserve worktree and report blocker if check fails; do not force removal |
| No issue IDs exist before approval | Planner opens issues only after plan approval; plan uses traceability placeholders | Create issues/sub-issues with one claim type each and replace placeholders before execution |

## Stop conditions

- The human changes scope or rejects a work-package option, or the current model identity/registry is not the approved identity.
- A verification row fails because of a contract/model/strategy behavior change outside this plan.
- A required issue/PR/board operation lacks the required authorization or board configuration.
- A worktree cannot be cleaned safely or the audit document's `Verified` transition would violate role separation.
- Any implementation requires a new dependency, architecture decision, or release/deployment action.

## Verification table

At approval, every row names its plan item, acceptance criterion, evidence/command, and expected result. `Observed`, `Status`, `Reviewer`, and `Date` stay blank until execution and review; status values are `Pass`, `Fail`, `Blocked`, `Pending`, or `Accepted risk`.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Phase 1 / `AUD-01` simulation admission | Current-identity bundle creates with `201` and echoes model/registry; legacy/foreign tuple refused | `cargo test -p quantrule-simulation-service` (from worktree-local target) | All pass; new current-identity and rejection tests present | Focused simulation suite passed: 35 unit, 5 memory concurrency (8 Postgres ignored), 2 health, 17 simulation, 1 actions, 7 chart/meta, 5 exit-lab, 6 identity; 0 failed. PR #1752 merged at `ae23de40`; `AUD-01` independently verified. | Pass | Independent Reviewer | 2026-12-20 |  |
| V2 | Phase 1 / `AUD-01` workflow and template | Workflow and template state the same current identity as service and HTTP contract | `grep -n "2026-12-13\|2026-12-17.2\|2026-12-12" docs/workflows/simulation-research.md docs/workflows/templates/simulation-run.md docs/architecture/http-api.md` | No stale identity in current workflow/template | Workflow line 63 and template line 7 state `2026-12-17.2`; HTTP contract line 169 states the current identity; grep finds no stale current references. PR #1752 merged; `AUD-01` independently verified. | Pass | Independent Reviewer | 2026-12-20 |  |
| V3 | Phase 1 / `AUD-02` README | README current model contract link points to 2026-12-13 contract | `grep -n "Current model contract" README.md`; governance link check | Path exists; check passes | README line 420 links `docs/model/2026-12-13/price-core.md`; governance link check passed. PR #1752 merged; `AUD-02` independently verified. | Pass | Independent Reviewer | 2026-12-20 |  |
| V4 | Phase 2 / `AUD-03` claim lookup | Stateful lookup returns `Err(ClaimUnregistered)`, not panic; valid behavior preserved | `cargo test -p quantrule-backtest`; inspect `claim.rs` validation site | Pass; regression test present; no production `.expect` at line 360 | Focused backtest suite passed: 251 unit (including `an_inconsistent_lookup_returns_an_error_instead_of_panicking`), 4 boundaries, 9 golden execution, 39 doctests; 0 failed; production `.expect("validated claim")` removed; PR #1753 merged at `5b81310d`; `AUD-03` independently verified. | Pass | Independent Reviewer | 2026-12-20 |  |
| V5 | Phase 3 / `AUD-04` library test doubles | Strict expect/unwrap Clippy passes for runtime, data-service, evidence-service libraries | `cargo clippy -p quantrule-runtime -p quantrule-data-service -p quantrule-evidence-service --lib --no-deps -- -D clippy::expect_used -D clippy::unwrap_used` | Exit 0; affected tests pass | Strict Clippy passed exit 0 (failed before with 34 runtime + 3 data-service + 2 evidence expects); PR #1754 merged at `c185f158`; follow-up PR #1756 merged at `00ffbb17` adds 12 poison-lock tests (8 runtime, 2 data-service, 2 evidence-service), all passing; `AUD-04` independently re-verified after #1756. | Pass | Independent Reviewer | 2026-12-20 |  |
| V6 | Acceptance / workspace quality | Formatting, docs/governance, tests, clippy, and worktree-local gate pass | `cargo fmt --all -- --check`; `qr-governance check --all`; `tools/gate.sh` | All checks pass with no test weakening | All three work-package worktrees passed full `tools/gate.sh`; final merged `main` at `00ffbb17` passed full `tools/gate.sh` exit 0 (fmt, workspace clippy with warnings denied, workspace tests, rustdoc with warnings denied, governance `check --all`, Bun 335 passed/0 failed and production build). Closure record governance check passed. | Pass | Independent Reviewer | 2026-12-20 |  |
| V7 | Acceptance / scope boundary | No model computation, strategy decision, execution, portfolio, or research behavior changed; no Quant Validator record required | Full diff review against plan affected paths | Only approved files/contracts changed; Quant note states not applicable because no model/strategy behavior change | WP1/WP2/WP3 diffs limited to simulation identity/docs, claim validation error/regression test, and test-double poison handling; no model computation, strategy decision, execution, portfolio, or research behavior changed, so no Quant Validator record is required; closure record is docs-only. | Pass | Independent Reviewer | 2026-12-20 |  |
| V8 | Closure / issues and board | One issue per work package has one claim type, is `In Progress` while worked, `In Review` with green checks, and `Done` after acceptance/merge; dates recorded; `Done` items remain | `gh issue view <issue>`; project board inspection | All work packages Done; dates and claim types correct; no item removed | Issues #1749, #1750, #1751, and #1755 are closed and board `Done` with Item type Issue, `Behaviour Claim`, State Closed, Start date 2026-12-20, and Closed date 2026-12-20; `Done` board items remain. | Pass | Independent Reviewer | 2026-12-20 |  |
| V9 | Closure / pull requests and merge | Each work-package PR names scope, verification, changelog/AI records, and is merged after checks green and human acceptance | `gh pr view <pr>` and repository checks | PRs merged; no unrelated changes | PRs #1752, #1753, #1754, and #1756 are merged with green CI and board `Done` with Item type Pull request, `Behaviour Claim`, State Closed, and Closed date 2026-12-20; diffs contain only approved paths and records. | Pass | Independent Reviewer | 2026-12-20 |  |
| V10 | Closure / audit document traceability | On plan approval Planner marks audit `Published` and findings `Planned`; after verified closure Improvement Verifier marks findings `Verified` | Inspect `docs/audits/2026-12-20/whole-project-audit.md` status/rows | Correct role-owned transitions; links to issue/PR/plan present | Audit is `Published` with all four findings `Verified` on 2026-12-20; links point to #1749/#1752, #1750/#1753, #1751/#1754/#1755/#1756 and this plan; the Improvement Verifier's closure and AUD-04 evidence correction are recorded in the dated verification addendum. | Pass | Independent Reviewer | 2026-12-20 |  |
| V11 | Closure / changelog | `CHANGELOG.md` `[Unreleased]` records meaningful fixes in grouped release entries | `git diff CHANGELOG.md`; inspect entry under `[Unreleased]` | Entry present and grouped; no per-PR log noise | `[Unreleased]` `Fixed` contains the three work-package entries (simulation identity/docs, `ClaimUnregistered` lookup error, test-double poison/missing-run handling); no extra test-only entry was added for #1756. | Pass | Independent Reviewer | 2026-12-20 |  |
| V12 | Closure / AI transparency log | Material AI contributions recorded with date, tool, intent/boundary, verification, and learning | Inspect `docs/ai-transparency-log/2026-12-20/whole-project-audit-remediation.md` | File exists and matches plan base name; no invented evidence | Plan AI log records audit/planning, WP1, independent verification, closure, and cleanup evidence; issue AI logs #1750/#1751/#1755 exist with actual test results, #1755 includes a dated correction noting all 12 tests poison a mutex and 11/12 fail before #1754, and PR #1756 and issue #1755 bodies carry dated correction notes; no invented evidence. | Pass | Independent Reviewer | 2026-12-20 |  |
| V13 | Closure / worktree and branch cleanup | Task worktrees and local/remote branches removed; `Done` board items remain | `qr-governance worktree check <worktree>`; `git worktree list`; `git branch -a` | Check passes; no task worktree/branch remains; board history preserved | `qr-governance worktree check` passed clean for #1749, #1750, #1751, and #1755 after removing only gate-generated ignored directories; `qr-governance worktree remove --remote origin --yes` removed all four task worktrees and local/remote branches. The closure worktree/branch is removed after this records PR merges; `Done` board items remain. | Pass | Independent Reviewer | 2026-12-20 |  |
| V14 | Closure / plan verification | Every verification row is `Pass` or human-recorded `Accepted risk`; plan moves to `Verified` only then | Review this table and plan status | No `Pending`, `Fail`, or `Blocked` row; reviewer/human recorded | V1–V14 are `Pass` with no `Fail`, `Blocked`, or `Pending` row; independent closure reviewer inspected the diff, records, and cleanup evidence and recorded the pass; plan status is `Verified`, with human acceptance of this records PR as the final gate. | Pass | Independent Reviewer | 2026-12-20 |  |

## Related documents

- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/audit-workflow.md`](../../workflows/audit-workflow.md)
- [`docs/audits/2026-12-20/whole-project-audit.md`](../../audits/2026-12-20/whole-project-audit.md)
- [`AGENTS.md`](../../../AGENTS.md)
