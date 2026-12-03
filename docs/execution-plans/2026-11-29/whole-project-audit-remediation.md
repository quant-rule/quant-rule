# Execution Plan — 2026-11-29 Whole-Project Audit Remediation

- Status: **Superseded**
- Superseded: 2026-12-03 (UTC); the v1.8.0 release published the fixes, but the
  plan's V rows remain implementer self-checks and are not independently
  verified. Remaining closure is tracked by the 2026-12-03 audit remediation.
- Proposed: 2026-11-29 (UTC)
- Approved: 2026-11-29 (UTC); human approval of this plan
- In Progress: 2026-11-29 (UTC); P1.1 fixed by #1274 and merged as `560d0827`;
  P1.2 fixed by #1277 and merged as `d5ccec80`; P2.1 fixed by #1280 and merged as
  `5d008fb3`; P2.2 fixed by #1283 and merged as `4fa3fb89`; P2.3 fixed by #1286
  and merged as `d48ad375`; P2.4 fixed by #1289 and merged as `829ce2f5`
- Claim type: Behaviour Claim
- Owner: Human
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 2
  (Remediation Plan) + [Execution Plan](../../workflows/execution-plan.md)
- Records: `AUDIT-2026-11-29-whole-project`; findings
  `AUD-2026-11-29-01` to `-75`
- Audit: [`docs/audits/2026-11-29/whole-project-audit.md`](../../audits/2026-11-29/whole-project-audit.md)
- Baseline: `main` at `220f10b7a61a5b6d6787c7c8e32cc730e0eba217` (v1.6.3
  plus four documentation-only commits)
- Branch / worktree: the audit worktree `docs/whole-project-audit-2026-11-29`
  in `../quant-rule--whole-project-audit-2026-11-29` holds this plan and the
  audit record; each fix issue gets its own branch and worktree after approval
- Issue number: none exists yet. The Planner assigns fix issue/sub-issue
  numbers after human approval, as `AGENTS.md` sections 11 and 13 require.
- AI log: [`docs/ai-transparency-log/2026-11-29/whole-project-audit-remediation.md`](../../ai-transparency-log/2026-11-29/whole-project-audit-remediation.md)
- Changelog: the audit and this plan are records; the fixes carry the
  `CHANGELOG.md` entries. No entry is needed for the plan document alone.

## 1. Intent

The 2026-11-29 whole-project audit found 75 `Open` findings at `220f10b7`:
2 Critical, 31 Major, 39 Minor, and 3 Info. The Critical findings are silent
volume corruption in the CSV upload boundary and a failed `research create`
that can release a live record's dataset reference. The Major findings span
the research ledger, retention references, backtest provenance and publishing,
portfolio accounting, model ladder/progression/divergence/registry contracts,
client state and parity, service readiness, proxy transfer bounds, and the
audit/release records.

This plan turns every finding into a bounded, verifiable remediation work item,
orders the Critical and Major fixes first, and keeps model, accounting, and
evidence changes under the Quant and Improvement Verifier gates. The outcome is
a tree where every finding is `Verified` or has a dated human `Won't fix`/
residual-risk record, the full gate and the browser/composed/HA tiers pass, and
the audit status is a reliable source of truth. The plan makes no model,
strategy, edge, profitability, or release claim.

## 2. Current state

- The audit is at `docs/audits/2026-11-29/whole-project-audit.md`; it records
  the baseline, evidence, options, recommendation, and verification for all 75
  findings. `AUD-2026-11-29-01`, `-02`, `-03`, `-05`, `-06`, `-07`, `-08`,
  `-09`, and `-10` are `Fixed` by #1274, #1277, #1280, #1283, #1286, and #1289;
  the other 66 are `Triaged`; no finding is `Verified`.
- The baseline gate passed: `tools/gate.sh` printed `gate passed: full`; 3,478
  tests passed, 0 failed, 37 ignored; `qr-governance check --all` printed
  `governance check ok`; the audit-document link check passed.
- The two Critical findings, `AUD-2026-11-29-01` (CSV arity/volume) and
  `AUD-2026-11-29-02` (research dataset-reference release), are both `Fixed`.
- The prior audit `AUDIT-2026-11-17-whole-project` is recorded as 53 `Fixed`
  with a human residual-risk waiver for the independent Verifier, while the
  v1.6.0–v1.6.3 release notes say it is `Verified`. That contradiction is
  `AUD-2026-11-29-11`; it is a records defect, not a reason to treat the prior
  findings as `Verified`.
- The audit worktree is clean except for the audit document, its AI log, and
  this plan; no code, test, config, issue, PR, tag, or board item has changed.

## 3. Scope

Included:

- Every finding `AUD-2026-11-29-01` to `-75`, grouped into the work items in
  section 7.
- The tests, docs, records, release-gate changes, and Quant/Verifier evidence
  those fixes require.
- The Planner's independent triage (P0.1): re-read each finding against
  `220f10b7`, mark `Stale`/`Duplicate` with a dated note if it no longer
  reproduces, and map it to exactly one work item.
- The closure evidence for each work item: a regression guard that fails before
  and passes after (or a written reason why a fail-before test is impossible),
  the gate, review, Quant Validator record where required, and audit status
  update.

Explicit non-goals:

- No new feature, indicator, event, strategy, execution rule, portfolio rule,
  analytics capability, service, schema, dependency, or architecture decision
  without a separate approval.
- No model or strategy profitability claim; model fixes are correctness or
  contract fixes. No baseline is accepted or invalidated by this plan without
  the human/Quant decision named in D5.
- No release, tag, deploy, merge, or board change without the separate human
  authorization required by `AGENTS.md` sections 9 and 14.
- No rewrite of historical release notes, audits, or logs; corrections are
  dated addenda or the next release's records.
- No `Won't fix`, `Deferred`, or residual-risk acceptance; only the human
  records those.
- No bulk cleanup of board items, worktrees, or branches outside the approved
  closure step.

## 4. Assumptions and uncertainty

- The findings are reproducible at `220f10b7`; the four commits after the
  v1.6.3 tag are documentation-only. P0.1 re-reads each finding; a stale one is
  marked `Stale` with a dated note, not fixed.
- The browser suite, composed tier, HA tier, and Windows runtime were not
  exercised by the audit. A work item that needs one of them is `Blocked`, not
  `Pass`, until the tier runs.
- The model findings `AUD-2026-11-29-36` to `-45` include contract choices
  (docs vs code). D5 fixes the decision boundary; a code semantic change needs
  the Quant Researcher, Quant Developer, and Quant Validator and a deliberate
  golden/baseline decision.
- The accounting/portfolio findings `AUD-2026-11-29-59` and `-60` change
  published behaviour and require the Quant Validator and a baseline
  invalidation or re-run decision.
- The retention/reference fixes may require a reference table or a
  leader/advisory lock. D3 selects the design; a schema change needs its own
  migration/recovery note and human approval.
- The config-identity fix can be implemented without a new dependency by
  preserving the catalog hash; D4 selects the mechanism.
- The audit/release fixes do not need an independent Verifier pass if the
  human chooses the dated correction route; D6 records the decision. A future
  `Verified` claim requires the Improvement Verifier.
- The operator can run the web, composed, Postgres, and HA tiers on the host or
  CI. If a tier cannot run, the row is `Blocked` with the reason; the plan is
  not `Verified`.
- No new dependency is expected. A dependency need stops the work and returns
  to the human.

## 5. Decisions

| ID | Decision | Options | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Execution order | A. P0 triage, then P1 Critical, then P2–P8 one leaf at a time; B. parallel phases | A; parallel only with explicit human authorization | Approved |
| D2 | Quant roles | A. Quant Researcher + Quant Developer + Quant Validator for every model/strategy/accounting behaviour change, with deliberate golden/baseline handling; B. implement without quant roles | A | Approved |
| D3 | Retention reference model | A. One reference table plus stage/run citation checks and a leader/advisory lock; B. cross-service queries; C. document independent expiry | A, with migrations and a two-process test | Approved |
| D4 | Config identity | A. Preserve the catalog `config_hash` through the materialized workspace; B. canonicalize parsed fields everywhere; C. rename the artifact field to `materialized_config_hash` | A | Approved |
| D5 | Model contract semantics | A. Correct the registry/docs to the implemented predicates unless the human/Quant chooses a code change; B. change the detectors to the published formulas and re-baseline | A for `AUD-39`; individual code semantics require a human/Quant decision | Approved |
| D6 | Audit/release closure | A. Dated addendum/correction naming the 53 `Fixed` and the waiver, plus checker cross-checks; B. run the Improvement Verifier and update the audit to `Verified` | A; B before any future `Verified` claim | Approved |
| D7 | Release index | A. Update the template/prose to the unsigned ADR-PC-001 boundary and add forbidden phrases; B. document both signed and unsigned paths | A | Approved |
| D8 | Client parity | A. Reconcile the browser to the shell/API contract (optional inputs, verdict, history, labels); B. narrow the shell/API contract to the browser | A | Approved |
| D9 | Publish memory | A. Stream the walk/upload and stop copying the model bundle into every run; B. preflight and cap concurrency only | A + B as the interim guard | Approved |
| D10 | Issue creation | A. Create one fix issue/sub-issue per work item after approval; B. create during execution | A; no board change before approval | Approved |

D5 approves the documentation/evidence correction for `AUD-39` only. A change to
a detector's event semantics is not approved by this plan; it requires a
separate Quant Researcher/Developer/Validator decision and a deliberate
golden/baseline update.

## 6. Acceptance criteria

- Every Critical and Major finding is `Verified`, or the human records a dated
  `Won't fix` with residual-risk acceptance; every Minor and Info finding is
  `Verified`, `Won't fix`, `Stale`, or `Duplicate` with a dated note.
- Each fix has a regression guard that fails before and passes after, or a
  written reason why a fail-before test is impossible.
- `tools/gate.sh`, the web suite, the composed tier, the HA tier where
  applicable, and every current doc checker pass on the merged tree.
- The two Critical fixes pass their specific tests: a seven-column upload is
  refused and a concurrent/archived research create keeps the live reference.
- The model/accounting fixes have the required Quant Validator record and a
  documented golden/baseline disposition; no test is weakened, skipped, or
  removed to obtain a pass.
- The audit status and release records state the truth: no release note says
  `Verified` unless the named audit document says so; the release index matches
  ADR-PC-001.
- The changelog, AI log, and record map are updated; the fix worktrees and
  branches are removed after merge, and the `Done` board items remain.

## 7. Work breakdown

The work is ordered. P0.1 is the Planner's verification; P1 starts only after
approval. Each work item is one issue or sub-issue with one branch and one
reviewer. The `Branch` column is the proposed slug; the Planner prepends the
issue number after approval.

### P0 — Triage and verification

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P0.1 | All 75 | Re-read each finding against `220f10b7`; mark `Stale`/`Duplicate` with a dated note; map each finding to one work item; on approval update the audit statuses to `Triaged`/`Planned` | Planner | same docs branch | Human approval of this plan | every finding has one work item and a disposition; no `Open` Critical/Major without a decision |

### P1 — Critical safety and integrity

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P1.1 | 01 | Require the exact OHLCV header and arity; reject a seven-column row; reject a header-like mid-file row; add strict/tolerant tests | Implementation, Test, Code Reviewer | `fix/1272-csv-arity` | P0.1 | a seven-column upload returns `dataset.invalid`; a mid-file `null` row is a row error or a counted tolerant skip; 5/6-column fixtures pass; merged as `560d0827` |
| P1.2 | 02 | On any research-create conflict, reload the existing record; release only a reference this attempt created; count archived records when allocating the next id; add concurrent/archived regression | Implementation, Test, Code Reviewer | `fix/1276-research-reference` | P0.1, D3 | the existing `research:<id>` reference remains; a dataset erase is refused while the record exists; a concurrent create retries to the next id or receives `research.conflict`; merged as `d5ccec80` |

### P2 — Research, retention, and simulation

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P2.1 | 03 | Allocate research IDs from a monotonic sequence with tombstones; never reuse archived/erased IDs; test archive/erase/create | Implementation, Test | `fix/1279-research-id` | P1.2 | archiving/erasing the newest id cannot reissue it; a new create gets a new id; merged as `5d008fb3` |
| P2.2 | 05 | Make one current baseline per tier; set `supersedes` in the decision transaction; select the row without a successor; add a seeded test | Quant Researcher, Implementation, Test, Quant Validator | `fix/1282-baseline-current` | P0.1 | `baseline show model` returns the latest accepted baseline; a second acceptance supersedes the first; merged as `4fa3fb89` |
| P2.3 | 06, 07 | Read and record the bundle model/registry identity; bound the label/check windows to the declared partition; persist data/model/registry/partition on the run | Quant Researcher, Implementation, Test, Quant Validator | `fix/1285-simulation-identity` | P0.1 | a non-M1.3/registry bundle is refused or recorded truthfully; 2023–2025 are not read; the run detail names the identity; merged as `d48ad375` |
| P2.4 | 08, 09, 10 | Add the reference graph for stage→dataset, run→stage, signal→model, run→signal; enforce it in TTL/delete; serialise across replicas with a leader/advisory lock; add two-process tests | Implementation, Test, Release/Operations | `fix/1288-retention-refs` | P0.1, D3 | a cited stage/signal/model survives retention; an unreferenced one expires; the two-replica race keeps the new blob; merged as `829ce2f5` |
| P2.5 | 18, 32, 33 | Stop fabricating legacy digests (null + reason); verify compare artifacts by length/hash; cap window selection at `max_windows`; add tests | Implementation, Test | `fix/1291-evidence-edges` | P2.4 | a NULL row reads unavailable; a changed blob makes compare fail; a three-year cap-2 selection returns at most 2; merged as `9c56a434` |

### P3 — Backtest, publishing, and accounting

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P3.1 | 04, 17 | Return a decodable stage-erase receipt (or handle 204); add signal-mode e2e exit/bracket/min-holding/cap cases | Implementation, Test | `fix/audit-2026-11-29-stage-signal` | P0.1 | `history erase --kind stage` prints a receipt and exits 0; the e2e exit/bracket/cap cases pass |
| P3.2 | 56 | Preserve the catalog config hash through the materialized workspace; write it to strategy/execution/backtest/portfolio provenance; assert equality | Implementation, Test | `fix/audit-2026-11-29-config-identity` | P0.1, D4 | every artifact config id equals the run record's original hash; the worker test fails before |
| P3.3 | 57, 58, 62 | Move/clean the visible manifest on every non-success exit; treat a missing run as stopped; distinguish transient store errors from missing artifacts; classify stage_computed errors; add retry tests | Implementation, Test | `fix/audit-2026-11-29-publish-finalize` | P3.2 | a cancel after the manifest write leaves no manifest; a store-once failure retries and succeeds; a stale stage leaves no manifest |
| P3.4 | 59 | Enforce non-negative cash on every movement; reserve entry costs; add a submission preflight; record a typed margin breach; test funding and full-notional entries | Quant Researcher, Implementation, Test, Quant Validator | `fix/audit-2026-11-29-cash-funding` | P0.1, D2 | cash stays non-negative or a typed breach halts; the all-in fixture does not exhaust; affected baselines are recorded |
| P3.5 | 60 | Apply `max_exposure`, `per_trade_risk`, and `min_holding_bars` in the diagnostic portfolio stage, or mark it policy-not-applied; add a coupled comparison | Quant Developer, Implementation, Test, Quant Validator | `fix/audit-2026-11-29-stage-portfolio` | P3.4 | a 0.5 exposure stage fill is <= 0.5 × equity; a 5-bar minimum waits; the coupled comparison matches |
| P3.6 | 61 | Stream the artifact walk/upload; stop copying the model bundle into every run; add a peak-RSS benchmark; preflight memory/cap concurrency as an interim guard | Implementation, Test, Release/Operations | `fix/audit-2026-11-29-publish-memory` | P0.1, D9 | a full-size synthetic bundle streams one file at a time; the benchmark reports peak RSS; the model bundle is referenced |
| P3.7 | 63, 64, 65 | Preserve `SizingRejection` codes; attribute the failed stage correctly; record both data-version identities; add tests | Implementation, Test | `fix/audit-2026-11-29-run-diagnostics` | P3.2 | a below-step run reports `below_one_step`; an unknown config reports Data failed; artifact provenance carries the digest or a label field |

### P4 — Model contracts

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P4.1 | 36 | Thread the effective model ladder into the bundle/report/result/CSV/manifest; add a subset-ladder test | Quant Developer, Test, Quant Validator | `fix/audit-2026-11-29-model-ladder` | P0.1, D2 | a subset model bundle has exactly the computed frames and `bars > 0`; the full fixture passes |
| P4.2 | 37, 38 | Return stage null while the origin is unconfirmed; remember every confirmed pivot before comparing; add regression tests | Quant Researcher, Quant Developer, Quant Validator | `fix/audit-2026-11-29-model-events` | P4.1 | the invalidated forming leg has `stage_code = None`; a missing middle pivot emits no divergence; goldens are updated deliberately |
| P4.3 | 39, 41, 42, 45 | Reconcile the registry formulas/matrix with the implemented predicates; require availability/math evidence; fix `dmi` availability; name the v4 signal subtypes; add formula/registry tests | Quant Researcher, Quant Developer, Test, Quant Validator | `fix/audit-2026-11-29-registry-contract` | P4.2, D5 | each chosen formula has a test; the verification matrix names the proof; subtype 24 is counted; `dmi` says `n+1` |
| P4.4 | 40 | Decide whether `structure.scale` may change major-only structure outputs; enforce or document the chosen contract | Quant Researcher, Quant Developer, Quant Validator | `fix/audit-2026-11-29-structure-scale` | D5 | a minor config matches the chosen contract; the registry/docs agree |
| P4.5 | 43, 44 | Include the engine identity in the model cache key and verify existing bytes; validate explicit timeframes against the model ladder; add tests | Implementation, Test | `fix/audit-2026-11-29-model-service` | P4.1 | a pre-seeded key yields different bytes or a fresh key; a frame outside `model_timeframes` is refused |

### P5 — Clients

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P5.1 | 46 | Move history into a profile-scoped store or make the panel reactive; clear/reload on profile switch; add a Playwright test | Implementation, Test | `fix/audit-2026-11-29-history-profile` | P0.1 | a profile switch clears the old rows and loads the new profile without Refresh |
| P5.2 | 47 | Add a simulation run-request token/selected-id guard; check the id in window/mark reads; add a deferred A/B test | Implementation, Test | `fix/audit-2026-11-29-simulation-race` | P5.1 | a delayed A response cannot replace B; marks use B |
| P5.3 | 48, 49 | Render the exact check verdict and sides; make inputs optional in the browser to match the shell/API; add parity tests | Implementation, Test | `fix/audit-2026-11-29-simulation-parity` | P5.2, D8 | the panel shows `underpowered`; both clients produce the same `sim_id` with empty inputs |
| P5.4 | 50, 51, 52, 53, 54 | Add real/none byte counts; render stage erase; sync help/glossary; update client docs/package; use generated labels in Inspect | Implementation, Test, Technical writer | `fix/audit-2026-11-29-client-contracts` | P5.1–P5.3 | the history receipt is truthful; stage erase is reachable; help/glossary/docs/labels match |
| P5.5 | 55 | Replace the duplicate path guard with one `Component::Normal`/drive-prefix helper; test both fetch paths and Windows | Implementation, Test, Security | `fix/audit-2026-11-29-path-guard` | P0.1 | `C:/`, `C:`, `..`, `/`, `a//b`, and `a\b` are refused; both fetch paths use it |

### P6 — App, services, and deployment

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P6.1 | 66 | Make `tools/remote.sh` build and export a non-empty `QR_IMAGE_DIGEST` before `up`; add a fail-fast check | Release/Operations, Implementation, Test | `fix/audit-2026-11-29-remote-digest` | P0.1 | `/version` reports the digest; `POST /runs` returns 202/200 on the remote profile |
| P6.2 | 67 | Register every request-time dependency in each service's `/ready`; add composed kill tests | Implementation, Test, Release/Operations | `fix/audit-2026-11-29-readiness` | P6.1 | stopping `data`/MinIO/RabbitMQ makes the affected `/ready` 503; gateway aggregates it |
| P6.3 | 68 | Bound the streamed proxy body (timeout-aware body or per-chunk deadline); add a stalled-body test | Implementation, Test | `fix/audit-2026-11-29-proxy-body` | P0.1 | a stalled candle/artifact body closes within the deadline |
| P6.4 | 69, 70 | Add a 404 route code; stop forwarding `Content-Length` on the synthesized empty-body GET; test framing | Implementation, Test | `fix/audit-2026-11-29-proxy-framing` | P6.3 | a rejected path returns 404/route code; the upstream sees no content-length |
| P6.5 | 71, 72, 73, 74 | Use `vars_os()` and return a typed config error; add the missing ErrorCode variant; reject duplicate `sslmode`; add exact counts or a truncation flag; add tests | Implementation, Test, Security | `fix/audit-2026-11-29-config-api` | P0.1 | no panic on a non-UTF-8 env; all 36 codes tested; duplicate mode refused; 201 runs report 201/truncated |
| P6.6 | 75 | Rewrite the application-service module docs to the browser/shell-through-gateway boundary | Technical writer, Architect | `docs/audit-2026-11-29-app-docs` | P0.1 | no desktop claim remains; the docs match the Cargo graph |

### P7 — Release, audit, and records

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P7.1 | 11 | Add a dated correction/addendum for the 53 `Fixed` findings and the independent-Verifier waiver; keep released notes unrewritten; state the audit status truthfully | Planner, Release/Operations | `docs/audit-2026-11-29-audit-status` | P0.1, D6 | no current note says `Verified` without the audit saying so; the correction names the waiver |
| P7.2 | 12 | Make `audit-backlog` require `Verified`/`Won't fix`/dated accepted risk; make `release-audit` read the named audit document; add fixtures | Implementation, Test | `fix/audit-2026-11-29-audit-checkers` | P7.1 | a `Fixed` Major fails; a note/audit mismatch fails; corrected records pass |
| P7.3 | 13 | Update the release-index template/prose to unsigned ADR-PC-001; describe the CI-reuse gate accurately; extend the boundary checker | Technical writer, Release/Operations, Test | `docs/audit-2026-11-29-release-index` | P7.1, D7 | no signing instruction remains; the boundary checker catches the old words |
| P7.4 | 14, 21, 22, 23, 24, 25, 26, 30, 31 | Update the current-release markers, run-contract version, registry guide, manual chapter, HTTP routes, provenance wording, stale rustdoc, data README, and data-plane ladder claim | Technical writer, Architect, Test | `docs/audit-2026-11-29-docs-current` | P0.1 | the named checks pass; the current release and contracts agree |
| P7.5 | 19, 20 | Backfill or downgrade the Verified plan attribution; extend the doc-length checker/coverage and settle the "under/at most" wording | Planner, Implementation, Test | `docs/audit-2026-11-29-plan-doc-length` | P0.1, D6 | every Verified row has reviewer/date; the checker covers the release index and the cap wording |

### P8 — Data service and minor records

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P8.1 | 15, 16, 27, 28, 29 | Cache/refresh the config scan and skip unreadable files; retain tolerant quality reports; check v5 reference hashes; normalize erase confirmation; add dataset creation order; add tests | Implementation, Test | `fix/audit-2026-11-29-data-catalog` | P0.1, P1.1 | a warm config read does not rescan; the tolerant report is retained (or conflicts); a wrong hash is invalid; bare hex erases; the list is newest-first |
| P8.2 | 34, 35 | Add Simulation Research/Change-Scope to the AGENTS table; validate `LadderWriter` with `Candle::new` or document the precondition; add tests | Technical writer, Implementation, Test | `docs/audit-2026-11-29-agents-ladder` | P0.1 | the table matches the index; an invalid ladder push is refused or documented |

### P9 — Closure

| Work item | Findings | Scope | Roles | Branch | Depends on | Acceptance |
|---|---|---|---|---|---|---|
| P9.1 | All | Full gate, web suite, composed+Postgres, HA where applicable, audit statuses, changelog, AI logs, board transitions, worktree/branch cleanup | Reviewer, Release/Operations, Human | merged `main` | P1–P8 | every verification row `Pass` or human `Accepted risk`; no task worktree/branch remains; the `Done` items stay |

## 8. Verification

| Gate | Command | Expected |
|---|---|---|
| Fast gate | `tools/gate.sh` | format, clippy, all tests, rustdoc, every checker pass |
| Web | `cd apps/web && bun run check && bun test && bun run build && bun run e2e` | type check, unit, build, Playwright pass |
| Composed + Postgres | `tools/test_tiers.sh composed` with a disposable `QR_TEST_DATABASE_URL` | health, version, two-run digest, Postgres suites pass |
| HA | `tools/test_tiers.sh ha` | the v3 lab preflight and `Simulated HA` rows pass; `Real HA` is not claimed |
| Port parity | `tools/test_tiers.sh parity` | every registered port matches its golden |
| Docs | `qr-governance check --all`; `--checker links`; `--checker doc-length`; `--checker workflows`; `--checker releases`; `--checker command-surface`; `--checker labels`; `--checker execution-plans` | all pass |
| Specific fixes | The regression guard named in each work item | fails before, passes after |
| Audit closure | `qr-governance check --checker release-audit`; `--checker audit-backlog`; Improvement Verifier record | no note/audit mismatch; every Critical/Major `Verified` or human `Won't fix` |
| Cleanup | `qr-governance worktree check <worktree>`; `git worktree list`; `git branch -a` | no task worktree or local/remote branch remains; no board item removed |

Limitations: the composed and web tiers need the operator's host/CI; cross-machine
determinism remains reviewer verification; the Postgres suites need a disposable
database; the HA tier needs the lab; Windows platform behavior needs a Windows
runner. A tier that does not run is `Blocked`, not `Pass`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0.1 triage | Every finding is re-read against `220f10b7` and has one work item or a dated `Stale`/`Duplicate` note | audit review; `qr-governance check --checker execution-plans` | 75 findings mapped; no `Open` Critical/Major without a decision |  | Pending |  |  |  |
| V02 | P1.1 CSV | A seven-column upload is refused; a mid-file header-like row is a row error or a counted tolerant skip | `cargo test -p quantrule-data-service`; new route/ingest tests | `400 dataset.invalid`; no catalog row; 5/6-column fixtures pass | Seven-column upload refused with no catalog row; mid-file header strict error and tolerant skip; 79 unit plus all integration tests pass; full gate 3,486 passed, 0 failed, 37 ignored; #1274 merged `560d0827` | Pending |  |  | Reviewer status remains pending |
| V03 | P1.2 research reference | A failed/concurrent/archived create cannot release a live `research:<id>` reference | `cargo test -p quantrule-evidence-service --test research_routes --test research_references`; new concurrent test | the existing reference remains; dataset erase refused | Archived newest id not reused; two concurrent creates left both `research:<id>` references; pre-fix the archived create returned `409` and the concurrent loser lost the winner's reference; 19 research-route + 2 reference tests pass; full gate 3,488 passed, 0 failed, 37 ignored; #1277 merged `d5ccec80` | Pending |  |  | Reviewer status remains pending |
| V04 | P2.1 research ID | An archived/erased id is never reused | new allocation test; `research create` after archive/erase | new id; no conflict loop | Erased newest id not reissued; concurrent allocations were distinct; the conformance allocator started above existing ids; 83 unit, 19 route, 2 reference, 1 id, and 6 ledger tests pass; the Postgres migration/tombstone test passed on a disposable database; full gate 3,491 passed, 0 failed, 37 ignored; #1280 merged `5d008fb3` | Pending |  |  | Reviewer status remains pending |
| V05 | P2.2 baseline | `baseline show`/`compare` select the current baseline; a new acceptance supersedes | seeded profile test; `cargo test -p quantrule-evidence-service` | latest model baseline; one current per tier | Seeded chain returns `MODEL-2026-11-04-10..11`; a second acceptance sets `supersedes` to the first; compare uses the current row unless the explicit baseline names the first; 84 unit, 3 baseline, 19 route, and 6 ledger tests pass; the Postgres decision/migration test passed on a disposable database; full gate 3,495 passed, 0 failed, 37 ignored; #1283 merged `4fa3fb89` | Pending |  |  | Reviewer status remains pending |
| V06 | P2.3 simulation | Simulation records/enforces model, registry, data, and 2018–2022 windows | simulation service tests; HTTP run detail and browser meta | truthful identity; no 2023–2025 window | `M9.9` and missing-registry bundles are refused; a 2025-covering bundle is refused; prose criteria exclude a 2020 event from the label window and default the check to 2020–2022; 5 identity tests, 8 Postgres concurrency tests, 392 app tests, 186 web tests, and the full gate 3,501 passed, 0 failed, 38 ignored; #1286 merged `d48ad375` | Pending |  |  | Reviewer status remains pending; the shell has no `simulation show` command |
| V07 | P2.4 retention | A cited stage/signal/model survives retention; an unreferenced one expires; the two-replica race keeps the blob | two-process/composed retention test | dependencies survive; unreferenced expires | Stage submit registers and release removes `stage:<id>`; a cited stage is `Protected` and skipped by TTL; a promoted run protects its model stage; a signal registers `signal:<id>`; a run registers `run:<id>` on its signal; the disposable Postgres conformance test passed citation/TTL and the two-session gate; full gate 3,502 passed, 0 failed, 38 ignored; #1289 merged `829ce2f5` | Pending |  |  | Reviewer status remains pending; a collected signal can leave a conservative model-stage citation |
| V08 | P2.5 evidence edges | Legacy NULL reads unavailable; compare verifies hashes; window cap respected | evidence/simulation tests | no synthetic digest; changed blob fails; <= cap | Legacy NULL projects as null with a reason; changed metrics blob fails compare; three-year cap-2 selection returns 2; 90 + 50 API unit, 20 research-route, 21 run, and 73 simulation unit tests pass; full gate 3,506 passed, 0 failed, 38 ignored; #1292 merged `9c56a434` | Pending |  |  | Reviewer status remains pending |
| V09 | P3.1 stage/signal | Stage erase prints a receipt; signal e2e covers exit/bracket/caps | shell/http fixture; `run_v5_signal_e2e` | success output; e2e cases pass |  | Pending |  |  |  |
| V10 | P3.2 config identity | Artifact config ids equal the run record's original hash | worker integration test | equality across strategy/execution/backtest/portfolio |  | Pending |  |  |  |
| V11 | P3.3 publish/finalize | No orphan manifest; a transient store error retries; stale stage cleans up | worker/evidence tests | no manifest on cancel/fail; retry succeeds |  | Pending |  |  |  |
| V12 | P3.4 cash/funding | Cash stays non-negative; an all-in entry does not exhaust | ledger/run tests; Quant Validator record | no negative cash; typed breach or funded entry |  | Pending |  |  |  |
| V13 | P3.5 stage portfolio | The stage applies the policy or says it does not | stage test with `max_exposure=0.5`; coupled comparison | cap/holding applied or explicit marker |  | Pending |  |  |  |
| V14 | P3.6 publish memory | Publishing streams files; peak RSS is bounded | benchmark; synthetic large file | one file at a time; reported peak RSS |  | Pending |  |  |  |
| V15 | P3.7 diagnostics | Sizing reason, failed stage, and data-version identity are truthful | backtest/worker tests | `below_one_step`, Data/Model/Backtest, digest/label |  | Pending |  |  |  |
| V16 | P4.1 model ladder | A subset bundle has exactly the computed frames | model-service/app bundle test | two frames, `bars > 0`; full fixture passes |  | Pending |  |  |  |
| V17 | P4.2 model events | Unconfirmed origin stage null; missing pivot cannot create a divergence | model tests; Quant Validator record | stage `None`; no event |  | Pending |  |  |  |
| V18 | P4.3 registry/evidence | Chosen formulas are tested; verification names the proof; subtype/availability fixed | registry/verification checkers; model tests | formulas match; matrix evidence; 24 counted; `dmi` `n+1` |  | Pending |  |  |  |
| V19 | P4.4 structure scale | The chosen major/minor contract is enforced and documented | model config test; registry/docs | minor config matches the contract |  | Pending |  |  |  |
| V20 | P4.5 model service | Cache key includes engine identity; explicit frames use the model ladder | model-service tests | fresh bytes/key; outside frame refused |  | Pending |  |  |  |
| V21 | P5.1 history profile | A profile switch clears the old history | Playwright profile-switch test | new profile rows without Refresh |  | Pending |  |  |  |
| V22 | P5.2 simulation race | A late A response cannot replace B | unit/Playwright deferred test | B remains selected; marks use B |  | Pending |  |  |  |
| V23 | P5.3 simulation parity | The browser renders the exact verdict; empty inputs match the shell | unit/e2e/parity test | `underpowered`; same `sim_id` |  | Pending |  |  |  |
| V24 | P5.4 client contracts | Stage erase, byte counts, help/glossary/docs, Inspect labels match | shell/web tests; doc checkers | receipt; labels; docs/package current |  | Pending |  |  |  |
| V25 | P5.5 path guard | Windows drive prefixes are refused on both fetch paths | unit/Windows test | `C:/`/`C:`/`..` refused |  | Pending |  |  |  |
| V26 | P6.1 remote digest | `make remote` records a non-empty digest; submissions work | `tools/remote.sh`; `/version`; `POST /runs` | digest present; 202/200 |  | Pending |  |  |  |
| V27 | P6.2 readiness | A stopped request-time dependency makes `/ready` 503 | composed kill test | 503; gateway reflects it |  | Pending |  |  |  |
| V28 | P6.3 proxy body | A stalled body closes within the deadline | fake upstream stalled-body test | connection released |  | Pending |  |  |  |
| V29 | P6.4 proxy framing | Rejected paths use a 404 code; no content-length on the synthesized GET | gateway tests | 404/route code; empty body |  | Pending |  |  |  |
| V30 | P6.5 config/API | No env panic; 36 codes; duplicate sslmode refused; exact/truncated counts | runtime/api/deploy tests | typed error; all codes; 201/truncated |  | Pending |  |  |  |
| V31 | P6.6 app docs | No desktop claim remains | `rg -n "desktop" crates/quantrule-app/src`; review | clean; docs match |  | Pending |  |  |  |
| V32 | P7.1 audit status | No current note claims `Verified` without the audit saying so | dated correction; `rg`; `release-audit` | truthful audit state |  | Pending |  |  |  |
| V33 | P7.2 audit checkers | A `Fixed` Major and a note/audit mismatch fail | checker fixtures; `check --all` | fail before, pass after correction |  | Pending |  |  |  |
| V34 | P7.3 release index | The index describes the unsigned boundary and the real CI gate | `rg`; `programme-boundary` checker | no signing instruction |  | Pending |  |  |  |
| V35 | P7.4 current docs | Release markers, run-contract, registry, manual, HTTP, provenance, rustdoc, data docs match | `rg`; `check --all` | no stale current claim |  | Pending |  |  |  |
| V36 | P7.5 plan/doc length | Verified rows have reviewer/date; the doc-length checker covers the named documents | `awk`; `doc-length` fixture | 0 blanks; checker fails at cap |  | Pending |  |  |  |
| V37 | P8.1 data service | Warm config reads do not rescan; tolerant quality retained; v5 hash checked; bare hex erases; newest order | data-service tests | all five pass |  | Pending |  |  |  |
| V38 | P8.2 info | AGENTS table includes Simulation Research/Change-Scope; ladder writer validates or documents | docs check; model/data test | table/index match; typed error or documented precondition |  | Pending |  |  |  |
| V39 | P9.1 fast gate | `tools/gate.sh` passes on the merged tree | `tools/gate.sh` | pass |  | Pending |  |  |  |
| V40 | P9.2 web/composed/HA | The web, composed+Postgres, and HA tiers pass | `bun` suite; `test_tiers.sh composed`; `ha` | pass or a human `Accepted risk` |  | Pending |  |  |  |
| V41 | P9.3 audit closure | Every finding is `Verified` or human `Won't fix`; the audit status is current | Improvement Verifier record; audit review | no unresolved Critical/Major |  | Pending |  |  |  |
| V42 | P9.4 changelog/AI log | The fixes have changelog and AI-log entries; no unrelated change | `CHANGELOG.md`; AI logs; review | current history; no stray change |  | Pending |  |  |  |
| V43 | P9.5 cleanup | No task worktree or local/remote branch remains; the `Done` items stay | `qr-governance worktree check`; `git worktree list`; `git branch -a` | clean; board unchanged |  | Pending |  |  |  |

## 10. Traceability

| Work item | Findings | Issue (after approval) | PR (after execution) | Verification |
|---|---|---|---|---|
| P0.1 | 01–75 triage | TBD | TBD | V01 |
| P1.1 | 01 | #1272 | #1274 | V02 |
| P1.2 | 02 | #1276 | #1277 | V03 |
| P2.1 | 03 | #1279 | #1280 | V04 |
| P2.2 | 05 | #1282 | #1283 | V05 |
| P2.3 | 06, 07 | #1285 | #1286 | V06 |
| P2.4 | 08, 09, 10 | #1288 | #1289 | V07 |
| P2.5 | 18, 32, 33 | #1291 | #1292 | V08 |
| P3.1 | 04, 17 | TBD | TBD | V09 |
| P3.2 | 56 | TBD | TBD | V10 |
| P3.3 | 57, 58, 62 | TBD | TBD | V11 |
| P3.4 | 59 | TBD | TBD | V12 |
| P3.5 | 60 | TBD | TBD | V13 |
| P3.6 | 61 | TBD | TBD | V14 |
| P3.7 | 63, 64, 65 | TBD | TBD | V15 |
| P4.1 | 36 | TBD | TBD | V16 |
| P4.2 | 37, 38 | TBD | TBD | V17 |
| P4.3 | 39, 41, 42, 45 | TBD | TBD | V18 |
| P4.4 | 40 | TBD | TBD | V19 |
| P4.5 | 43, 44 | TBD | TBD | V20 |
| P5.1 | 46 | TBD | TBD | V21 |
| P5.2 | 47 | TBD | TBD | V22 |
| P5.3 | 48, 49 | TBD | TBD | V23 |
| P5.4 | 50, 51, 52, 53, 54 | TBD | TBD | V24 |
| P5.5 | 55 | TBD | TBD | V25 |
| P6.1 | 66 | TBD | TBD | V26 |
| P6.2 | 67 | TBD | TBD | V27 |
| P6.3 | 68 | TBD | TBD | V28 |
| P6.4 | 69, 70 | TBD | TBD | V29 |
| P6.5 | 71, 72, 73, 74 | TBD | TBD | V30 |
| P6.6 | 75 | TBD | TBD | V31 |
| P7.1 | 11 | TBD | TBD | V32 |
| P7.2 | 12 | TBD | TBD | V33 |
| P7.3 | 13 | TBD | TBD | V34 |
| P7.4 | 14, 21, 22, 23, 24, 25, 26, 30, 31 | TBD | TBD | V35 |
| P7.5 | 19, 20 | TBD | TBD | V36 |
| P8.1 | 15, 16, 27, 28, 29 | TBD | TBD | V37 |
| P8.2 | 34, 35 | TBD | TBD | V38 |
| P9.1 | all closure | TBD | TBD | V39–V43 |

All 75 findings are covered exactly once. A finding that P0.1 marks
`Stale`/`Duplicate` is removed from the fix row with a dated note; the work item
remains for the surviving findings. No issue or PR exists until the human
approves this plan.

## 11. Risks and recovery

- **Model, accounting, and portfolio changes invalidate results.** The fixes for
  `AUD-36`–`-45`, `-59`, and `-60` can change published values. A Quant
  Validator reproduces old and new behaviour; an affected baseline is recorded
  in [`docs/improvement/INVALIDATIONS.md`](../../improvement/INVALIDATIONS.md)
  and re-run or retired before a claim. No baseline is accepted by this plan.
- **The retention/reference fix is a schema/design change.** D3 chooses one
  reference table or a leader/advisory lock. A migration is forward-only and
  needs its own recovery note. The two-process test is the proof; the current
  single-process gate is not.
- **The config-identity fix changes artifact bytes.** It preserves the run
  identity; a golden/worker oracle that hashes the materialized config must be
  regenerated deliberately. A false equality is a stop condition.
- **The publish/finalization fix can leave or remove a manifest.** The tests
  inject a cancel after the manifest write, a store-once failure, and a missing
  run. A fix that exposes a manifest for a cancelled run is a regression.
- **The audit/release correction touches records.** Released notes are not
  rewritten; a dated addendum or the next release is the correction. If the
  human chooses the Improvement Verifier route (D6-B), the pass is independent
  and the audit statuses change; the checker still must prevent a false claim.
- **The client fixes change the browser's presentation and identity.** A
  browser profile switch or simulation create can be used in a live session;
  the fixes add tests before changing the interaction. The two-client parity
  contract is the source of truth.
- **The performance fix changes the publish path.** A streaming publisher must
  preserve the artifact order, hashes, and canonical digest. A benchmark and
  the composed two-run digest compare the result.
- **The readiness/proxy fixes change routing.** A stricter `/ready` can remove
  a task from rotation; the composed kill tests and a staged rollout verify it.
  A proxy body deadline must not truncate a legitimate large download.
- **Rollback.** Each work item is one branch and one PR; a failed fix is
  reverted by its PR. Migrations are forward-only; a schema change needs its own
  recovery note. The audit and release records are corrected by dated addenda,
  never rewritten.

## 12. Stop conditions

- A finding does not reproduce on `220f10b7`; mark it `Stale` with a dated note
  and do not implement it.
- A fix changes a model, strategy, accounting, or portfolio result; stop and
  route to the Quant Validator/Improvement Workflow with the golden/baseline
  decision. This applies to `AUD-36`–`-45`, `-59`, and `-60`.
- A fix requires a new dependency, schema, migration, service, architecture
  decision, or a change to the run/strategy/model contract; stop for human
  approval.
- A test cannot be written, a tier cannot run, or a browser/Windows/HA path is
  unavailable; record `Blocked` and the limitation; the plan is not `Verified`.
- A release, tag, merge, board change, or destructive Git operation is needed;
  stop for the separate approval gate.
- A finding is proposed as `Won't fix` or `Deferred`; only the human can decide.
- The audit/release correction would rewrite a published note or a `Done` board
  item; stop and use a dated addendum or a new record.
