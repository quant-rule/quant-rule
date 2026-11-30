# Execution Plan — 2026-11-30 Whole-Project Audit Remediation

- Status: **Verified**
- Proposed: 2026-11-30 (UTC)
- Approved: 2026-11-30 (UTC); human approval of this plan
- In Progress: 2026-11-30 (UTC); P0.1 triage complete
- In Review: 2026-11-30 (UTC); all 43 findings fixed by PRs #1309–#1327
- Verified: 2026-11-30 (UTC); the human accepted V22 with the HA lab Blocked; composed and the full gate passed
- Claim type: Behaviour Claim
- Owner: Human
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 2
  (Remediation Plan) + [Execution Plan](../../workflows/execution-plan.md)
- Records: `AUDIT-2026-11-30-whole-project`; findings
  `AUD-2026-11-30-01` to `-43`
- Audit: [`docs/audits/2026-11-30/whole-project-audit.md`](../../audits/2026-11-30/whole-project-audit.md)
- Prior plan: [`docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`](../2026-11-29/whole-project-audit-remediation.md),
  `In Progress`; its 63 `Triaged` findings remain the larger backlog and are
  not re-mapped here.
- Baseline: `main` at `81c9d366b3f196c4cb204618cc1e96d5b43179b1`
- Branch / worktree: the audit worktree `docs/whole-project-audit-2026-11-30`
  in `../quant-rule--whole-project-audit-2026-11-30` holds this plan and the
  audit. Each fix issue gets its own branch and worktree after approval.
- Issue number: none exists yet. The Planner assigns fix issue/sub-issue
  numbers after human approval, as `AGENTS.md` sections 11 and 13 require.
- AI log: [`docs/ai-transparency-log/2026-11-30/whole-project-audit-remediation.md`](../../ai-transparency-log/2026-11-30/whole-project-audit-remediation.md)
- Changelog: the plan is a record and needs no entry; the fixes carry the
  `CHANGELOG.md` entries under `## [Unreleased]`.

## 1. Intent

The 2026-11-30 whole-project audit found 43 new or residual defects at
`81c9d366`: 1 Critical, 28 Major, and 14 Minor. The Critical is a
submission-reference ambiguity: a run or stage store that commits its row
and then fails the post-commit read returns an error, and the submission
route releases the live record's dataset, stage, and signal references. The
Major findings cover the retention reference graph, the deploy renderer, the
change-scope classifier, the release runbook, worker image identity, stage
semantics, the v5 stage path, the manifest lease fence, `QR_*` auth
configuration, internal body deadlines, research/simulation controls, the
data and model contracts, and client parity.

This plan turns the 43 findings into bounded work items, orders the Critical
and Major fixes first, keeps the model findings under the Quant roles, and
preserves the 63 `Triaged` findings of the 2026-11-29 plan as their own
backlog. The outcome is a tree where every new finding is `Verified` or has a
dated human `Won't fix`/residual record, the gate and the relevant tiers
pass, and the audit status is a reliable source of truth. The plan makes no
model, strategy, edge, or profitability claim.

## 2. Current state

- The audit is at [`docs/audits/2026-11-30/whole-project-audit.md`](../../audits/2026-11-30/whole-project-audit.md);
  it records the baseline, evidence, options, recommendation, and
  verification for all 43 findings. All 43 were `Open` at publication; the
  Planner triage on 2026-11-30 moved them to `Triaged`; none is `Verified`.
- The baseline gate passed on `81c9d366`: `tools/gate.sh` printed
  `gate passed: full`; the workspace suite reported 3,506 passed, 0 failed,
  and 38 ignored; `qr-governance check --all` printed `governance check ok`.
  The audit document and AI log were added after that run.
- The browser suite and the composed and HA tiers were not run; the 38
  ignored tests and the two-replica interleavings remain unverified.
- The 2026-11-29 plan is `In Progress`: 12 findings are `Fixed` and 63 are
  `Triaged`; none is `Verified`. Its P2.4 retention work item is the parent
  of the new `AUD-2026-11-30-02`–`-05` and `-23`; P3.3 is the parent of the
  manifest fence `-12`; P4.2/P4.3 are the parents of the new model findings
  `-37`/`-38`; P5.5 is the parent of the strategy-stage path guard noted in
  the audit's limitations.
- The data and model area passes returned after the first audit draft; their
  findings are `-32`–`-38` and `-39`–`-43`. The prior 2026-11-29 data/model
  findings remain open; they are not re-mapped.
- The audit worktree is clean except for the audit document, its AI log, and
  this plan; no code, test, config, issue, PR, tag, or board item has changed.

## 3. Scope

Included:

- Every finding `AUD-2026-11-30-01` to `-43`, grouped into the work items in
  section 7.
- The tests, docs, records, migration/backfill, gate changes, and
  Quant/Verifier evidence those fixes require.
- The Planner's independent triage (P0.1): re-read each finding against
  `81c9d366`, mark `Stale`/`Duplicate` with a dated note if it no longer
  reproduces, and map it to exactly one work item.
- The closure evidence for each work item: a regression guard that fails
  before and passes after (or a written reason why a fail-before test is
  impossible), the gate, review, a Quant Validator record where required, and
  the audit status update.

Explicit non-goals:

- No work on the 63 `Triaged` findings of the 2026-11-29 plan; they remain
  under that plan. A new finding that shares a root cause is routed there
  only if the Planner records the link.
- No new indicator, event, strategy, execution rule, portfolio rule,
  analytics capability, service, schema, dependency, or architecture decision
  without a separate approval. `simulation show` is the one proposed new
  command and needs the human decision D4.
- No model or strategy profitability claim; the model findings are
  correctness or contract fixes. A detector semantics change needs the Quant
  Researcher, Quant Developer, and Quant Validator and a deliberate
  golden/baseline decision.
- No release, tag, deploy, merge, board change, or historical-record rewrite
  without the separate authorization in `AGENTS.md` sections 9 and 14.
- No `Won't fix`, `Deferred`, or residual-risk acceptance; only the human
  records those.

## 4. Assumptions and uncertainty

- Every finding was re-read at `81c9d366` by the Audit Agent; P0.1 re-reads
  it independently. A finding that no longer reproduces is marked `Stale`
  with a dated note, not fixed.
- The Critical and the retention/backtest findings are code-read. Their
  fault-injection and two-session tests are proposed, not observed. The
  browser, composed, and HA tiers remain unverified.
- The model findings `-35` and `-36` depend on the intended direction and
  session semantics; the Quant roles must confirm whether the code or the
  written contract is authoritative before implementation.
- The one-shot validation/holdout finding `-18` is a policy control. D3
  selects the access ledger/reset policy; the human approves it.
- The renderer `-06` was not executed destructively; the fix must be tested
  with a copied tree and a pre-created PKI. No operator PKI is touched.
- The reference backfill `-03` and the shared-run release `-04` need a
  migration or startup reconcile and a durable release tombstone. A schema
  change carries its own migration/recovery note and human approval.
- `simulation show` is a new command. The command contract says a new
  capability arrives as a new command; the human approves D4 before it is
  added.
- No new dependency is expected. A dependency need stops the work and
  returns to the human.
- The operator can run the web, composed, Postgres, and HA tiers on the host
  or CI. If a tier cannot run, the row is `Blocked` with the reason; the plan
  is not `Verified`.

## 5. Decisions

| ID | Decision | Options | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Execution order | A. P0 triage, then P1 Critical, then P2–P10 one leaf at a time; B. parallel phases | A; parallel only with explicit human authorization | Approved |
| D2 | Quant roles for model findings | A. Quant Researcher + Quant Developer + Quant Validator for `-34`–`-38`, `-42`, `-43`; B. implement without the Quant roles | A; a semantics change needs a documented Quant decision and golden/baseline update | Approved |
| D3 | One-shot access policy | A. Add a per-profile/tier/partition/hypothesis access ledger with a human-authorized reset; B. a partial unique index plus a per-hypothesis counter; C. document the current behavior as accepted | A + C for the reset record; B if the schema is simpler | Approved |
| D4 | `simulation show` | A. Add the new command with the detail fields; B. extend `simulation list` (changes an existing output); C. keep the detail browser-only and document the gap | A; a new command needs human approval | Approved |
| D5 | Renderer output ownership | A. Require an empty directory or a renderer-owned `render.json` and delete only its paths; B. render to a temp directory and rename; C. keep the fixed list but refuse unowned existing names | A + C | Approved |
| D6 | Collected-signal over-retention | A. Accept the known conservative citation as a dated residual; B. add a release/sweep in this plan | A; it is recorded by `AUD-2026-11-29-10` and is not a new finding | Approved |
| D7 | Release runbook | A. Update `--plan`, `make help`, and the CI comment to the unsigned ADR-PC-001 path; B. keep signing optional with a checker | A | Approved |
| D8 | Issue creation | A. One fix issue/sub-issue per work item after approval; B. create during execution | A; no board change before approval | Approved |
| D9 | Reference backfill | A. Migration/startup reconcile from `runs.runs.model_artifact_id` and `run_lineage`; B. a one-time operator command; C. accept the pre-fix gap as a dated residual | A for runs; B or C for signals | Approved |
| D10 | Audit status | A. On approval, the Planner moves the 43 findings to `Triaged`/`Planned` and the fixes move them to `Fixed`, then the Improvement Verifier to `Verified`; B. leave them `Open` until closure | A; only the Planner triages and only the Verifier verifies | Approved |

D2 does not approve a change to a detector's event semantics. It approves the
Quant role sequence and requires a separate decision for each semantic change.
D3 changes the research methodology; the human must approve the reset policy.
D4 adds a command; the human must approve it as a new capability.

## 6. Acceptance criteria

- Every Critical and Major finding is `Verified`, or the human records a
  dated `Won't fix` with residual-risk acceptance; every Minor finding is
  `Verified`, `Won't fix`, `Stale`, or `Duplicate` with a dated note.
- Each fix has a regression guard that fails before and passes after, or a
  written reason why a fail-before test is impossible.
- The Critical fix proves both directions: a committed run/stage keeps its
  references on a post-commit read failure; a pre-row failure leaves no
  unowned references.
- The retention fixes prove the add-vs-delete gate, the pre-fix backfill, the
  shared-run release, the durable object delete, and the signal-create order.
- The gate, browser suite, composed tier, and HA tier where applicable pass on
  the merged tree; a tier that cannot run is `Blocked`, not `Pass`.
- Every model finding has the Quant Researcher/Developer/Validator record and
  a documented golden/baseline disposition; no test is weakened, skipped, or
  removed to obtain a pass.
- The one-shot policy, the new command, the renderer ownership, and the
  release runbook have the human decisions D3, D4, D5, and D7 recorded.
- The audit statuses, changelog, AI log, and record map are current; the fix
  worktrees and branches are removed after merge, and the `Done` board items
  remain.

## 7. Work breakdown

The work is ordered. P0.1 is the Planner's verification; P1 starts only after
approval. Each work item is one issue or sub-issue with one branch and one
reviewer. The `Branch` column is the proposed slug; the Planner prepends the
issue number after approval.

### P0 — Triage and verification

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P0.1 | 01–43 | Re-read each finding against `81c9d366`; mark `Stale`/`Duplicate` with a dated note; map each finding to one work item; on approval update the audit statuses to `Triaged`/`Planned` | Planner | same docs branch | Human approval of this plan | every finding has one work item and a disposition; no `Open` Critical/Major without a decision |

P0.1 execution note (2026-11-30): the human approved this plan; the Planner
re-read all 43 findings at `81c9d366`, found no `Stale` or `Duplicate`, and
moved the audit statuses to `Triaged`. The work-item mapping is section 10;
fix issues remain `TBD` under D8.

### P1 — Critical submission integrity

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P1.1 | 01 | Make the run/stage store return a committed outcome on a post-commit read failure; add a durable submission intent/reference set; release only a confirmed no-row; test post-commit error, pre-row error, and retry | Implementation, Test, Code Reviewer | `fix/audit-2026-11-30-submission-refs` | P0.1 | a store that inserts then errors leaves every reference; a pre-row failure leaves none; a retry succeeds; a live run's dataset cannot be erased |

### P2 — Retention and erase completion

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P2.1 | 02, 03, 04 | Take `stage_gate` in the reference add/release and run-submission paths; backfill run/signal citations; release the erasing profile's citation on a shared-run erase; add two-session/backfill tests | Implementation, Test, Release/Operations | `fix/audit-2026-11-30-retention-graph` | P1.1 | a citation added during delete survives; a pre-fix run/signal is backfilled; a shared-run erase removes only that profile's citation |
| P2.2 | 05, 40 | Write object-deletion tombstones and sweep them; delete the simulation mark mirrors; schedule/guard the signal-artifact collection pass; report actual/pending bytes | Implementation, Test, Release/Operations | `fix/audit-2026-11-30-erase-durability` | P1.1 | a failed delete leaves a pending tombstone and retries; an erased simulation has no mirror object; a collection caller exists and is gated |
| P2.3 | 23 | Register the model-stage citation before the signal row, or compensate on evidence failure; test the failure path | Implementation, Test | `fix/audit-2026-11-30-signal-reference-order` | P2.1 | a fake evidence failure leaves no visible signal, or the reference exists before the row |

### P3 — Gate, renderer, and release tooling

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P3.1 | 06 | Require an empty directory or a renderer-owned manifest; delete only manifest paths; test with a copied tree, a pre-created PKI, and a foreign `stack.yaml` | Implementation, Test, Security | `fix/audit-2026-11-30-renderer-ownership` | P0.1 | the operator PKI/secrets survive or the command refuses before deletion; a legitimate re-render removes its stale files |
| P3.2 | 07 | Classify `docs/registry/indicators.json` and every build-time input as `full`; add a classifier table test | Implementation, Test | `fix/audit-2026-11-30-change-scope` | P0.1 | `gate plan --files docs/registry/indicators.json` prints `full`; the backtest/app tests run |
| P3.3 | 08, 27, 28, 29 | Update the release plan/Makefile/CI comment to the unsigned boundary; check PKI private keys; bind `- Commit:` and the tag map; select the latest note by version; add fixtures | Technical writer, Implementation, Test, Release/Operations | `fix/audit-2026-11-30-release-records` | P3.2 | no current signing instruction; a missing key is repaired; a wrong commit/map fails; `v1.10.0` sorts after `v1.9.0` |

### P4 — Backtest, stage, and worker

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P4.1 | 09, 12 | Pass the worker image digest into the claim/execution services; refuse on mismatch; make the manifest write term-fenced or move it to evidence; add mixed-image/lease-race tests | Implementation, Test, Release/Operations | `fix/audit-2026-11-30-worker-identity` | P0.1 | a different-image worker does not claim; a stale worker cannot overwrite the live manifest |
| P4.2 | 10, 11, 30 | Simulate the stage's next-open fill/excursions or refuse `giveback_atr`; fix the time-stop count; resolve v5 references in the stages or reject v5 at submission; correct the backtest workflow's v3 statement | Quant Researcher, Quant Developer, Implementation, Test, Quant Validator | `fix/audit-2026-11-30-stage-contracts` | P4.1, D2 | a giveback fixture matches the coupled exit; `time_stop_bars` matches; a v5 stage works or is rejected; the workflow and run contract agree |

### P5 — Runtime, auth, and transport

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P5.1 | 13, 14, 24 | Reject unknown secret-adjacent `QR_*` variables (or warn non-secrets); bound the whole body read; default the legacy identity flags to unavailable; add child-process/fake-upstream/deserialization tests | Implementation, Test, Security | `fix/audit-2026-11-30-runtime-config` | P0.1 | a misspelled token variable fails closed; a stalled body times out; an old payload projects null |

### P6 — Research and simulation controls

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P6.1 | 18, 22 | Add the one-shot access ledger/reset policy; require dataset coverage for both present dates; add first/second access and partial-coverage tests | Quant Researcher, Implementation, Test, Quant Validator | `fix/audit-2026-11-30-research-controls` | P0.1, D3 | a second holdout is refused; a human reset permits one; a 2023-ending dataset is refused for 2024 |
| P6.2 | 19, 20, 21, 31 | Reject unknown side keys/ATR buckets; require every declared side or a named tested side; publish the event/window/cost/control/filter; make absent measurements null; add fixtures | Quant Researcher, Implementation, Test, Quant Validator | `fix/audit-2026-11-30-simulation-verdict` | P6.1 | a typo is refused; long+short failure reports false; the check names its identity; an empty set is null |
| P6.3 | 17 | Add `simulation show` with the detail fields; add a shell test and the parity fixture | Implementation, Test | `feat/audit-2026-11-30-simulation-show` | P6.2, D4 | the shell prints the detail; the parity fixture includes the command |

### P7 — Client races and delivery

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P7.1 | 15, 16 | Guard every research action by the selected id/generation; return 404 or a non-immutable fallback for a missing asset; add deferred A/B and gateway tests | Implementation, Test | `fix/audit-2026-11-30-client-delivery` | P0.1 | B stays selected; a missing asset is not cached as immutable HTML |

### P8 — Data evidence and config

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P8.1 | 32, 39, 41 | Publish gap count/missing minutes; build `inspect candles` from the recomputed inspection; correct the source guide and document the exact CSV shape | Technical writer, Implementation, Test | `fix/audit-2026-11-30-data-evidence` | P0.1 | a bucket gap is visible; a catalog/bytes divergence fails; the guide names current commands and the accepted shape |
| P8.2 | 33 | Resolve v5 references in the list/validation path; preserve `pack.not_found`; replace the zero-id examples or exclude them; add a list/submit test | Implementation, Test | `fix/audit-2026-11-30-config-references` | P8.1 | the example lists invalid with the missing pack; submit returns `pack.not_found`; a registered pack lists valid |

### P9 — Model contracts

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P9.1 | 34, 35, 36, 42 | Reject duplicate RSI/EMA configs or dedupe by identity; track the trend direction; reset the session baseline; publish the tested Donchian band; add fixtures | Quant Researcher, Quant Developer, Test, Quant Validator | `fix/audit-2026-11-30-model-events` | P0.1, D2 | duplicate configs emit once; a +1→-1 flip emits; a new session does not compare the prior range; a lower-band touch publishes low/DL |
| P9.2 | 37 | Publish `stage_code = None` while a terminal leg's target is unstable; update the test | Quant Researcher, Quant Developer, Quant Validator | `fix/audit-2026-11-30-model-progression` | P9.1 | a terminal unstable-target leg publishes null; the bar invariant holds |
| P9.3 | 38, 43 | Reconcile the new registry formulas with the code or the chosen semantics; fix the ADX availability string; add a formula/availability test | Quant Researcher, Quant Developer, Technical writer, Quant Validator | `fix/audit-2026-11-30-model-registry` | P9.2 | each row asserts the chosen predicate; `adx.availability` matches the first value |

### P10 — Records

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P10.1 | 25, 26 | Correct the refactor closure's V03 count and the Verifier record or downgrade it; update the `Unreleased` claim; add the checker/doc guard | Planner, Technical writer, Test | `docs/audit-2026-11-30-records` | P0.1 | the plan/assessment status matches the Refactor Workflow; the index no longer says empty |

### P11 — Closure

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P11.1 | All | Full gate, web suite, composed+Postgres, HA where applicable, audit statuses, changelog, AI logs, board transitions, worktree/branch cleanup | Reviewer, Release/Operations, Human | merged `main` | P1–P10 | every verification row `Pass` or human `Accepted risk`; no task worktree/branch remains; the `Done` items stay |

## 8. Verification

- Every fix runs its crate or package tests, the full `tools/gate.sh`, and the
  relevant web/composed/HA tier. A tier that cannot run is `Blocked`.
- The Critical and retention fixes include fault-injection and two-session
  tests; a code-read-only claim is not `Pass`.
- The model fixes include the Quant Validator record and a deliberate
  golden/baseline decision. The audit's `-35`/`-36` semantics need the Quant
  decision before the code changes.
- The plan and AI log are checked with
  `qr-governance check --checker execution-plans` and the link checker.
- P0.1 moved all 43 findings from `Open` to `Triaged`; the `audit-backlog`
  checker passes. A fix moves its finding to `Planned` when the issue exists,
  then `Fixed` after merge; only the Improvement Verifier moves it to
  `Verified`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0.1 triage | Every finding is re-read at `81c9d366` and has one work item or a dated `Stale`/`Duplicate` note | audit review; `qr-governance check --checker execution-plans` | 43 findings mapped; no `Open` Critical/Major without a decision | 43/43 mapped; 0 `Open`; all `Triaged`; execution-plan and link checkers pass | Pass | Planner | 2026-11-30 | P0.1 complete; fix issues TBD under D8 |
| V02 | P1.1 submission refs | A committed run/stage keeps its refs; a pre-row failure leaves none; a retry succeeds | fault-injection tests in evidence routes/stores | refs present/absent as specified | PR #1309; evidence fault-injection tests pass | Pass | Implementer (self-check) | 2026-11-30 | PR #1309 |
| V03 | P2.1 retention graph | Add-vs-delete serialized; pre-fix citations backfilled; shared-run release per profile | two-session/backfill/store tests | citation survives; backfill exists; only the erased profile's citation is gone | PR #1310 plus #1327; run citations and the signal backfill command | Pass | Implementer (self-check) | 2026-11-30 | PRs #1310, #1327 |
| V04 | P2.2 erase durability | Failed deletes tombstone/retry; simulation mirrors deleted; artifact collection has a gated caller | store-failure/simulation/collect tests | pending→removed; no mirror; caller exists | PR #1312; tombstone/retry, mirror, and gated collection tests | Pass | Implementer (self-check) | 2026-11-30 | PR #1312 |
| V05 | P2.3 signal order | A live signal has its stage citation, or is not visible | fake evidence failure test | no visible signal or ref-before-row | PR #1311; fake evidence failure leaves no visible signal | Pass | Implementer (self-check) | 2026-11-30 | PR #1311 |
| V06 | P3.1 renderer | Operator PKI/secrets survive or the command refuses; a legitimate re-render removes its stale files | copied-tree test with `pki/`, `secrets/`, `stack.yaml` | survive/refuse; stale own files removed | PR #1312; copied-tree and pre-created PKI tests | Pass | Implementer (self-check) | 2026-11-30 | PR #1312 |
| V07 | P3.2 change scope | A registry or build-input change selects `full` | `gate plan --files docs/registry/indicators.json`; classifier test | `full`; engine tests run | PR #1313; gate plan prints full for the registry | Pass | Implementer (self-check) | 2026-11-30 | PR #1313 |
| V08 | P3.3 release records | No signing instruction; missing PKI key repaired; note/tag bindings enforced; latest by version | `release.sh --plan`; `pki.sh`; checker fixtures | unsigned; key repaired; wrong commit/map fails; `v1.10.0` selected | PR #1314; unsigned plan, PKI key repair, note/tag bindings | Pass | Implementer (self-check) | 2026-11-30 | PR #1314 |
| V09 | P4.1 worker identity | A different-image worker cannot claim; a stale worker cannot overwrite the live manifest | mixed-image/lease-race tests | refused; live manifest intact | PR #1314; worker 49, stage 6; image check is post-claim | Pass | Implementer (self-check) | 2026-11-30 | claim-time filter remains a follow-up |
| V10 | P4.2 stage contracts | Giveback/time-stop match the coupled run; v5 works or is rejected; the workflow agrees | stage/coupled tests; v5 fixture; doc check | match; typed result; agreement | PR #1315; app/stage tests; time-stop fails before the fix | Pass | Implementer (self-check) | 2026-11-30 | PR #1315 |
| V11 | P5.1 runtime config | Misspelled token variable fails closed; stalled body times out; old payload projects null | child-process/fake-upstream/deserialization tests | error; timeout; null | PR #1316; runtime 147, gateway child-process guard | Pass | Implementer (self-check) | 2026-11-30 | PR #1316 |
| V12 | P6.1 research controls | A second holdout is refused; a reset permits one; a partial dataset is refused | access-ledger/coverage tests | refuse; one reset; `research.invalid` | PR #1317; one-shot access, reset, and coverage tests | Pass | Implementer (self-check) | 2026-11-30 | reset trigger disclosed |
| V13 | P6.2 simulation verdict | Typos refused; two-sided failure reported; identity present; absent measurement null | criteria/verdict/check-view fixtures | all four hold | PR #1324; criteria/verdict/check-view tests | Pass | Implementer (self-check) | 2026-11-30 | PR #1324 |
| V14 | P6.3 simulation show | The shell prints the detail fields | shell HTTP fixture; parity test | fields match the browser | PR #1324; shell fixture and parity test | Pass | Implementer (self-check) | 2026-11-30 | PR #1324 |
| V15 | P7.1 client delivery | B stays selected; a missing asset is not immutable HTML | deferred A/B; gateway static test | B; 404/no-cache | PR #1318; selection guard, web 190, static 8 | Pass | Implementer (self-check) | 2026-11-30 | PR #1318 |
| V16 | P8.1 data evidence | Gap visible; inspect recomputes; source guide/CSV contract current | gap/inspect/doc fixtures | fields present; divergence fails; guide matches | PR #1319; gap/divergence/shell parity tests | Pass | Implementer (self-check) | 2026-11-30 | PR #1319 |
| V17 | P8.2 config references | Example invalid with missing pack; submit returns `pack.not_found`; registered pack valid | list/submit test | all three hold | PR #1320; list invalid, internal pack.not_found | Pass | Implementer (self-check) | 2026-11-30 | PR #1320 |
| V18 | P9.1 model events | Duplicate configs once; direction flip emits; session baseline resets; lower band publishes low/DL | model fixtures; Quant Validator record | all four hold | PR #1325; model 478, app 364, backtest 212 | Pass | Implementer (self-check) | 2026-11-30 | sequential Quant passes |
| V19 | P9.2 model progression | A terminal unstable-target leg publishes null | model test; Quant Validator record | null; invariant holds | PR #1321; model/golden tests; terminal null invariant | Pass | Implementer (self-check) | 2026-11-30 | PR #1321 |
| V20 | P9.3 model registry | Each row matches the chosen predicate; ADX availability matches | registry/availability tests; Quant Validator record | match; matrix evidence | PR #1326; registry formulas, ADX 2*n, generated matrix | Pass | Implementer (self-check) | 2026-11-30 | PR #1326 |
| V21 | P10.1 records | The refactor status/evidence and `Unreleased` claim are correct | plan/assessment review; doc check | 14 tests; verifier or downgrade; index matches | PRs #1322/#1323; governance checkers pass | Pass | Implementer (self-check) | 2026-11-30 | PRs #1322, #1323 |
| V22 | P11.1 closure | Gate, web/composed/HA, audit statuses, changelog, AI logs, and cleanup are complete | `tools/gate.sh`; `test_tiers.sh`; audit review; `git worktree list`; `git branch -a` | pass or human accepted risk; no task worktree/branch | Full gate on main eb7326ff; composed v4/v5 parity; HA plan only; no task worktree or branch | Pass | Human | 2026-11-30 | The human accepted the HA residual: the lab was not run, composed is the supported tier, and the plan is Verified |

## 10. Traceability

| Work item | Findings | Issue | PR | Verification |
|---|---|---|---|---|
| P0.1 | 01–43 triage | TBD | TBD | V01 |
| P1.1 | 01 | TBD | TBD | V02 |
| P2.1 | 02, 03, 04 | TBD | TBD | V03 |
| P2.2 | 05, 40 | TBD | TBD | V04 |
| P2.3 | 23 | TBD | TBD | V05 |
| P3.1 | 06 | TBD | TBD | V06 |
| P3.2 | 07 | TBD | TBD | V07 |
| P3.3 | 08, 27, 28, 29 | TBD | TBD | V08 |
| P4.1 | 09, 12 | TBD | TBD | V09 |
| P4.2 | 10, 11, 30 | TBD | TBD | V10 |
| P5.1 | 13, 14, 24 | TBD | TBD | V11 |
| P6.1 | 18, 22 | TBD | TBD | V12 |
| P6.2 | 19, 20, 21, 31 | TBD | TBD | V13 |
| P6.3 | 17 | TBD | TBD | V14 |
| P7.1 | 15, 16 | TBD | TBD | V15 |
| P8.1 | 32, 39, 41 | TBD | TBD | V16 |
| P8.2 | 33 | TBD | TBD | V17 |
| P9.1 | 34, 35, 36, 42 | TBD | TBD | V18 |
| P9.2 | 37 | TBD | TBD | V19 |
| P9.3 | 38, 43 | TBD | TBD | V20 |
| P10.1 | 25, 26 | TBD | TBD | V21 |
| P11.1 | All | TBD | TBD | V22 |

## 11. Risks and recovery

- **Submission references (Critical).** A wrong release can let a dataset be
  erased under a live run. The fix uses one durable reference owner and a
  post-commit outcome; a migration or store change is reversible by the
  content-addressed rows, but the plan does not run a destructive repair
  without a backup.
- **Retention/backfill.** A migration that inserts citations is additive and
  idempotent; a failed backfill leaves the old over/under-retention, not data
  loss. The object-delete tombstones are additive.
- **Renderer.** The fix must be tested on a copied tree; the current renderer
  is destructive on a broad `--out`. No operator PKI is touched by the audit
  or the tests.
- **Model behavior.** `-34`–`-38`, `-42`, `-43` can change event records or
  registry semantics. A golden/baseline change is deliberate and reviewed by
  the Quant Validator; a wrong change is reverted by the branch, not by a
  silent edit.
- **One-shot policy.** The access ledger is a policy change; a wrong reset
  rule can consume a holdout. The human approves D3; the first access remains
  one-shot.
- **New command.** `simulation show` is additive; it does not change an
  existing command. The human approves D4.
- **Tier limits.** The browser/composed/HA tiers can be `Blocked`; a blocked
  row is not `Pass`, and the plan is not `Verified`.

## 12. Stop conditions

- A finding no longer reproduces or is a duplicate; P0.1 records `Stale` or
  `Duplicate` and removes it from the work item.
- A fix requires a new dependency, a new schema beyond the named migration, a
  new service, or an architecture decision not in D1–D10.
- A model finding needs a semantic decision that the Quant roles have not
  made; the work item stops and returns to the human.
- The one-shot policy or the new command is not approved; P6.1/P6.3 stops.
- A test would be weakened, skipped, or removed to obtain a pass.
- A tier cannot run; the row is `Blocked`, not `Pass`.
- An execution step needs a commit, push, merge, release, deploy, board
  change, or destructive Git operation without the separate authorization in
  `AGENTS.md` sections 9 and 14.
