# Full-Project Audit Remediation — 2026-12-09

- Status: In Progress
- Date: 2026-12-09 (UTC)
- Audit: [`AUDIT-2026-12-09-full-project`](../../audits/2026-12-09/full-project-audit.md)
- Baseline: `2b878480` (`main`, clean; `v1.9.7`)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) (Stage 2),
  [Execution Plan](../../workflows/execution-plan.md)
- Claim type: Behaviour Claim; no model, strategy, or edge claim
- Issue: AUD-01 is [#1591](https://github.com/quant-rule/quant-rule/issues/1591); the remaining fix issues follow the same pattern. Approval of this plan covers the filename and the issue creation.
- Approval: human, 2026-12-09; execution started with AUD-2026-12-09-01; D6
  remains open for the release-gate work item

## 1. Intent

Close the nine findings of `AUDIT-2026-12-09-full-project`: three Major defects
(stage temp-file leak, release-audit closure gap, shell `stage events` text
cap), five Minor defects (stale release markers, missing Full-Run routing,
browser source size, model-bundle partial publication, concurrent fetch part
path), and one Minor record defect (release/full-run product value and stale
report state).

The outcome is a tree where a cancelled or failed stage leaves no private
bundle, the release gate cannot be bypassed by omitting an audit ID, a
documented full-year stage can be inspected, the living documents name the
current release and workflow set, the browser sources obey the source-size rule,
the shared model-bundle writer keeps its marker contract, concurrent fetches
cannot publish unverified bytes, and the `v1.9.7` records agree with their
evidence.

Affected users: the operator running a full-year stage or fetching artifacts,
the human reading the release and audit records, and agents using the shell and
the root contract.

## 2. Current state

The baseline is `v1.9.7`, gate-green, with 4,010 passing tests and 53 ignored.
The audit found the gaps by code reading and by running the governance checkers
whose green result is itself the evidence for AUD-2026-12-09-02, -04, and -06.
The release note `v1.9.7` records three Major full-run findings as `Fixed` with
`UNVERIFIED` rows while the release gate passes; the 2026-12-09 audit document
has no `Audit ID:` and the note names it only in prose. The stage worker creates
a full-bundle staging directory but cleans it only inside `publish_artifact`.
`stage events` reads through a 256 MB text cap while the recorded full-year
`events.csv` is 470 MB. The remaining findings are record and source-size
defects.

## 3. Scope

Included:

- a staging-directory guard that covers executor errors, partial downloads, and
  the pre-publish cancellation/lease checks, plus a startup sweep for stale
  directories;
- a shell path that streams and filters the events CSV by timeframe (or refuses
  an over-cap artifact with a specific `artifact_too_large` error), with the
  report/decision path kept bounded;
- an exclusive unique part-file name and a rename bound to the verified file;
- a model-bundle writer that writes `report.json` last and removes partial
  output, or writes into a temporary directory and renames it on success;
- a release-audit checker that requires an `Audit ID:` and parses every
  `AUD-` finding named in the note, not only the `- Audit status:` line;
- an audit document status/record correction for the 2026-12-09 full-run
  findings, and a dated addendum to the `v1.9.7` release note/report where the
  published record is wrong;
- updates to `AGENTS.md`, `docs/roles/`, `docs/tutorials/`, and current
  `docs/config/` markers plus the `current-release` checker scope;
- Full-Run added to the three `AGENTS.md` workflow lists and the selection
  table;
- the `file-size` checker extended to `apps/web`, with generated-file
  exemptions, and the two over-cap browser sources split;
- the release note's composed row and the full-run workflow's expected row
  corrected, with a dated addendum where the record is published.

Excluded:

- no change to indicator, event, strategy, execution, portfolio, or model
  semantics; no signal-path change;
- no new dependency, schema, migration, or command;
- no relitigation of the `v1.9.7` release decision; the plan corrects records,
  it does not rewrite the published claim;
- no multi-host or HA claim; the composed tier runs against the existing stack.

## 4. Assumptions and uncertainty

1. The stage-leak fix can be local to the model executor/worker; the strategy
   and portfolio executors already own their staging with a `Drop` guard.
2. Streaming/filtering `events.csv` is feasible without changing the printed
   event table; a sampled output must match the current `stage events` bytes.
3. The `.part` race is a low-frequency concurrency defect; an exclusive name
   and a path/inode check close it without a lock.
4. The model-bundle writer's only production caller is the model service's
   private staging path; the writer change is therefore behavior-neutral for
   the service and is covered by the bundle golden tests.
5. The release-gate change will make the current `v1.9.7` note fail until the
   record is corrected. The record correction is a dated addendum, not a
   rewrite. The human must decide whether the three 2026-12-09 Major findings
   are `Verified` or carry a dated human `Won't fix`; this plan does not presume
   that decision.
6. The browser split is a behavior-neutral refactor; E2E, visual, and unit
   tests must prove the rendered output is unchanged.
7. No Quant Validator record is required: none of the findings changes a model,
   strategy, execution, portfolio, or signal-path value. The gateway/shell
   contract change is behavioral, not quantitative.

## 5. Decisions

| ID | Decision | Alternatives | Consequence | Approval |
|---|---|---|---|---|
| D1 | Fix all nine findings in one programme, split into separate PRs by seam | fix only the Majors; defer Minors | The release gate and the shell/stage contracts become consistent; more review work | Human, at plan approval |
| D2 | Release-gate fix: require `Audit ID:` and parse every named `AUD-` finding | only parse `- Audit note:`; only require the status line | The gate sees the 2026-12-09 findings; the `v1.9.7` note needs a dated addendum | Human, at plan approval |
| D3 | Shell fix: stream/filter the CSV by timeframe | raise the cap with an explicit error; add a server-side filtered endpoint | Bounded memory; the output must stay byte-identical for the existing fixtures | Human, at plan approval |
| D4 | Stage fix: RAII guard at directory creation + startup sweep | sweep only; delete each file after upload | Covers executor errors and cancellations; the sweep covers process kills | Human, at plan approval |
| D5 | Model-bundle fix: temporary directory + rename, or report-last atomic writes | restore the shared writer; document the current behavior | Preserves the marker contract; production staging keeps manifest-last | Human, at plan approval |
| D6 | Record correction: dated addendum for the published `v1.9.7` note/report | new release note; leave historical records | Preserves the audit trail; the gate can then read the corrected status | Human, at plan approval |
| D7 | Browser split: extend `file-size` to `apps/web`, exempt generated files, split the two sources | written justification; split only | The rule is enforced; the component and E2E suite become reviewable | Human, at plan approval |
| D8 | Branch/PR strategy: one branch and PR per work item, all linked to this plan | one large PR | Reviewable, revertible changes; more merge steps | Human, at plan approval |

## 6. Acceptance criteria

- A cancelled model stage and a model stage whose second `get_file` fails leave
  no `quantrule-stage-model-*` directory; the stage row is failed/cancelled and
  no manifest is visible.
- `stage events` on a full-year stage either succeeds with the requested
  timeframe (stream/filter) or refuses with a specific `artifact_too_large`
  error; it never reports a generic transport failure for a deterministic size
  limit. The existing sampled output is byte-identical.
- Two concurrent `run fetch`/`stage fetch` calls to one target either produce
  the verified record bytes or one fails without replacing a verified target.
- A failed model-bundle write leaves no `report.json` and no bundle; a retry is
  accepted.
- `release-audit` fails a note that mentions an audit with a severe `Fixed`
  finding outside `- Audit status:`, and fails an audit without `Audit ID:`.
  The `v1.9.7` note either names the 2026-12-09 audit with every Major finding
  `Verified`/dated human `Won't fix`, or the gate remains red.
- `current-release` covers `AGENTS.md`, `docs/roles/`, `docs/tutorials/`, and
  the current config records; no living marker names `v1.9.3`.
- Full-Run appears in the `AGENTS.md` kind list, selection table, and Stage 0
  intake list.
- `SimulationChart.svelte` and `simulation-screens.e2e.ts` are at most 1,000
  lines; the `file-size` checker sees `apps/web` and exempts generated files.
- The `v1.9.7` release note/report and the full-run workflow agree on product
  1.9.7 for the 2026-12-09 run; the published records carry dated corrections.
- `tools/gate.sh` full pass; `bun run check`, `bun test`, `bun run build`, and
  `bun run e2e` pass; `tools/test_tiers.sh composed` passes on the running
  stack; `qr-governance check --all` passes.
- No model/strategy behavior change; no Quant Validator record is required and
  the plan says why.

## 7. Work breakdown

| Step | Work | Owner | Paths | Depends on |
|---|---|---|---|---|
| 1 | Stage staging guard and startup sweep; regression tests | Implementation | `crates/quantrule-backtest-service/src/stage/{model,worker,executor}.rs`; stage tests | — |
| 2 | Shell `stage events` streaming/filter or explicit over-cap refusal; sampled-output test | Implementation | `crates/quantrule-shell/src/client.rs`; `command/stage_commands.rs`; shell tests | — |
| 3 | Unique part-file name and verified rename; concurrency test | Implementation | `crates/quantrule-shell/src/client.rs`; shell tests | Step 2 (same file) |
| 4 | Model-bundle writer marker/cleanup/atomic publication; failure-injection test | Implementation | `crates/quantrule-app/src/artifact/model_bundle/bundle.rs`; bundle tests | — |
| 5 | Release-audit checker: `Audit ID`, all `AUD-` findings, record addenda | Implementation | `crates/quantrule-governance/src/checks/release_audit.rs`; `docs/audits/2026-12-09/full-run-findings.md`; `docs/releases/2026-12-09/v1.9.7.md`; `v1.9.6.md` | Step 4? No; release decision D6 |
| 6 | `current-release` scope and living markers; Full-Run in `AGENTS.md` | Implementation | `AGENTS.md`; `docs/roles/README.md`; `docs/tutorials/`; `docs/config/`; `current_release.rs` | — |
| 7 | Extend `file-size` to `apps/web`; split `SimulationChart.svelte` and `simulation-screens.e2e.ts` | Implementation / Refactor | `crates/quantrule-governance/src/checks/file_size.rs`; `apps/web/src/lib/SimulationChart.svelte`; `apps/web/e2e/simulation-screens.e2e.ts` | — |
| 8 | Release/full-run record corrections and workflow expected row | Implementation | `docs/releases/2026-12-09/v1.9.7.md`; `docs/reports/2026-12-09/all-runs-verification-v1.9.7.md`; `docs/workflows/full-run.md` | Step 5 |
| 9 | Full verification, plan closeout, worktree/branches removal | Test / Release Verifier | `tools/gate.sh`; `apps/web`; `tools/test_tiers.sh composed`; this plan | Steps 1–8 |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Stage leak (01) | Cancel during execute and a second-artifact failure leave no staging directory | New stage tests; `rg` for the temp prefix | No `quantrule-stage-model-*` directory; stage failed/cancelled | Staging guard, startup sweep, and three regression tests; full gate passed 4,016/0/53 | Pass | Implementation (self-check) | 2026-12-09 | `fix/audit-2026-12-09-stage-staging`; Improvement Verifier pending |
| V02 | Shell text path (03) | Over-cap artifact is explicit or full-year stream succeeds; sampled output identical | New shell test; `stage events` fixture | Clear error or correct filtered output; bytes unchanged | Pending | Pending | — | — | 470 MB recorded size |
| V03 | Part race (08) | Two concurrent fetches cannot publish unverified bytes | New concurrency test | One fails or target matches the record | Pending | Pending | — | — | Fail-before/pass-after |
| V04 | Bundle writer (07) | Failed write leaves no marker; retry accepted | New failure-injection test; bundle golden | No `report.json`; `ensure_available` passes | Pending | Pending | — | — | Production staging unchanged |
| V05 | Release gate (02) | `release-audit` sees an audit named outside the status line and an audit without `Audit ID:` | Checker fixtures; `qr-governance check --checker release-audit` | Fails on the pre-fix v1.9.7 note; passes after the dated record correction | Pending | Pending | — | — | D6 decision required |
| V06 | Current release (04) | No living marker names v1.9.3; checker covers the root | `rg`; checker fixture | No stale marker; fixture fails | Pending | Pending | — | — | — |
| V07 | Full-Run routing (05) | Full-Run appears in all three AGENTS lists | `rg "Full-Run" AGENTS.md` | Three hits and the selection row | Pending | Pending | — | — | — |
| V08 | Web size (06) | Both files at most 1,000 lines; checker covers web | `wc -l`; checker fixture; `bun run check`/`test`/`build`/`e2e` | At most 1,000; fixture fails; all web checks pass | Pending | Pending | — | — | Behavior-neutral refactor |
| V09 | Records (09) | Release note, report, and workflow agree on 1.9.7; status current | `rg`; `release-audit`; link check | Agreement; dated addenda; gate result | Pending | Pending | — | — | — |
| V10 | Full gate | Full workspace gate | `tools/gate.sh` | `gate passed: full` | Pending | Pending | — | — | — |
| V11 | Web | Type, unit, build, E2E | `bun run check`, `bun test`, `bun run build`, `bun run e2e` | 0 errors; 301 unit; 167 E2E/1 skipped | Pending | Pending | — | — | — |
| V12 | Composed | Composed tier on the running stack | `tools/test_tiers.sh composed` | product 1.9.7; queue/quorum/Postgres; v4/v5 parity | Pending | Pending | — | — | Existing stack |
| V13 | Governance | All checkers | `qr-governance check --all` | `governance check ok` | Pending | Pending | — | — | — |
| V14 | Quant boundary | No model/strategy behavior change | Diff review; no engine change | No signal-path change; no Quant Validator record needed | Pending | Pending | — | — | — |

## 9. Traceability

| Finding | Proposed fix issue | Proposed PR | Regression guard | Verification |
|---|---|---|---|---|
| AUD-2026-12-09-01 | [#1591](https://github.com/quant-rule/quant-rule/issues/1591) | [#1593](https://github.com/quant-rule/quant-rule/pull/1593) | cancel/failure staging test | V01 |
| AUD-2026-12-09-02 | Full-project audit 02 — release audit closure | `fix/audit-2026-12-09-release-gate` | checker fixtures + v1.9.7 note | V05 |
| AUD-2026-12-09-03 | Full-project audit 03 — shell stage events | `fix/audit-2026-12-09-stage-events` | over-cap/full-year test | V02 |
| AUD-2026-12-09-04 | Full-project audit 04 — current release markers | `docs/audit-2026-12-09-current-release` | checker fixture | V06 |
| AUD-2026-12-09-05 | Full-project audit 05 — Full-Run routing | `docs/audit-2026-12-09-full-run-routing` | index/AGENTS check | V07 |
| AUD-2026-12-09-06 | Full-project audit 06 — browser source size | `refactor/audit-2026-12-09-web-size` | over-cap fixture + wc | V08 |
| AUD-2026-12-09-07 | Full-project audit 07 — model bundle writer | `fix/audit-2026-12-09-bundle-writer` | failure-injection test | V04 |
| AUD-2026-12-09-08 | Full-project audit 08 — fetch part race | `fix/audit-2026-12-09-fetch-race` | concurrency test | V03 |
| AUD-2026-12-09-09 | Full-project audit 09 — release records | `docs/audit-2026-12-09-release-records` | `rg` + release-audit | V09 |

The issue IDs are created by the Planner after this plan is approved. The PR
names are proposed; the branch convention allows a descriptive slug when no
issue number exists yet.

## 10. Risks and recovery

- The release-gate change makes the published `v1.9.7` note fail until the record
  is corrected. The correction is a dated addendum; the published claim is not
  rewritten. If the human does not decide `Verified`/`Won't fix` for the three
  2026-12-09 Major findings, the gate remains red and the plan stops.
- The shell streaming change can alter output if the filter order differs. The
  test compares the full sampled output byte for byte; a difference stops the
  change.
- The stage cleanup can delete a file the worker still needs. The guard lives
  until the worker has uploaded the file; the cancel/failure tests and the stage
  conformance suite cover it.
- The browser split can change rendering. The E2E/visual suite and the 301 unit
  tests must pass unchanged; a screenshot or DOM difference stops the split.
- The model-bundle change can affect the model-service staging path. The bundle
  golden tests and the full gate cover it; the service manifest remains last.
- The composed tier reuses the existing runs; a fresh stack is not started in
  this plan. The recorded result names the product and the reused runs.

## 11. Stop conditions

- The human does not approve this plan or does not decide the residual-risk
  question in D6.
- The release-gate correction would require rewriting a published claim rather
  than adding a dated addendum.
- A fix changes model, strategy, execution, portfolio, or signal-path behavior;
  route to the Quant roles and stop.
- A regression test cannot be made fail-before/pass-after without weakening a
  test; stop and report.
- A required dependency, schema, migration, or command appears; stop and ask.
- The full gate, web checks, composed tier, or `check --all` fails on the
  implementation; fix within scope or stop.

## 12. Approval

This plan is `Proposed`. Implementation does not start until the human approves
it. Approval covers the filename, the nine fix issues/sub-issues, the branch/PR
split, and the dated record corrections; it does not authorize a release, a
published claim rewrite, or a model/strategy change.
