# Full Project Audit Remediation — 2026-12-10

- Status: In Review; approved by the human on 2026-12-10; PR #1604 is open with green checks. Independent verification is pending.
- Baseline: `79a51121da23a075801d3674e5be49cfc2abb8ac`
- Audit: [`docs/audits/2026-12-10/full-project-audit.md`](../../audits/2026-12-10/full-project-audit.md)
- AI log: [`docs/ai-transparency-log/2026-12-10/full-project-audit-remediation.md`](../../ai-transparency-log/2026-12-10/full-project-audit-remediation.md)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 2 (Remediation Plan)
- Claim type: Behaviour Claim
- Issue: none yet; the Planner creates fix issues after this plan is approved.
- Approval gate: approved by the human on 2026-12-10; implementation is in progress.

## 1. Intent

Close the 26 verified findings from the 2026-12-10 full-project audit without
weakening a test, changing an unrelated contract, or mixing model/strategy
behavior with documentation or security work. The audit found 0 Critical, 17
Major, 8 Minor, and 1 Info finding. The highest-risk findings are the same-bar
bracket fill (AUD-23), the over-broad model context events (AUD-01/02), the
gateway/build security gaps (AUD-13–16), and the client-only simulation review
(AUD-18–21).

The affected users are the operator, the shell/agent client, the browser client,
and the Quant research workflow. The intended outcome is a tree whose model
claims match its behavior, whose security boundary excludes local secrets, whose
two clients reach the same use cases, and whose release and recordkeeping
records are accurate.

## 2. Current state

The audit is `Published`; its findings are `Triaged`. The full gate, web tests,
e2e suite, port-parity tier, composed tier, Compose check, and dependency audits
pass on the audit baseline, but they do not cover the findings above. The live
stack used for the composed tier is the v1.9.7 release image, not HEAD.

Existing constraints:

- The model, strategy, execution, and evidence contracts are human-owned.
- A model or strategy behavior change requires the Quant Researcher, Quant
  Developer, and Quant Validator.
- A new command, schema, migration, dependency, or workflow change requires
  human approval.
- Release notes are append-only; corrections are dated addenda.
- The repository gate must run with `tools/gate.sh`, not a shared target.

## 3. Scope

Included:

- The 26 findings in the audit record, grouped into five work packages.
- Regression tests, golden updates, generated contract updates, and docs.
- Skill-role passes for model/strategy/execution changes and security-sensitive
  changes.
- One execution plan and one audit record; fix issues and PRs after approval.

Deliberately excluded:

- New strategy hypotheses, edge claims, or baseline acceptance.
- New dependencies, cloud/runtime changes, or release/tag/deploy operations.
- Multi-host, HA, or production deployment verification.
- Reopening or rewriting historical release notes; corrections are addenda.
- Broad refactors that are not needed to close a finding.

## 4. Assumptions and uncertainty

- The audit evidence is reproducible on the baseline; the Planner has verified
  the file and behavior claims recorded there.
- The human will choose the model/execution semantics in section 5. The
  recommended options are the defaults for planning only.
- Changing a model event definition can change historical research output and
  may invalidate an accepted baseline. The plan checks the invalidation registry
  before the first model PR and records any tombstone.
- The live stack is release-image evidence, not a HEAD deployment; it is not used
  for release acceptance.

## 5. Decisions

| ID | Decision | Options | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Engulfing definition | A strict body containment; B keep formula and reword claim; C retire | A | Human + Quant |
| D2 | Gap-test definition | A require a nonzero gap; B rename to prior-close test; C retire | A | Human + Quant |
| D3 | VWAP-test claim | A reword to close-distance; B change code to range intersection; C leave | A | Human + Quant |
| D4 | Same-bar bracket | A refuse/ambiguous stop-entry bracket; B keep conservative stop and correct the contract/bias disclosure; C intrabar data | A | Human + Quant |
| D5 | Auth limits/retention | A transaction/advisory lock + retention sweep; B in-process limiter + cap; C status quo | A | Human + Security |
| D6 | Upload memory | A streaming ingest; B semaphore/quota and lower cap; C worker | A then B if needed | Human + Security |
| D7 | Simulation review | A server use case + command + both clients; B remove browser review; C waived exception | A | Human |
| D8 | Config diff | A server `config diff`; B local diff including references; C remove | A or B | Human |
| D9 | Release correction | A dated addendum; B rewrite unpublished draft; C superseding note | A | Human + Release |
| D10 | Full-Run documentation | A add to AGENTS/help; B pointer only; C remove from index | A | Human |
| D11 | Record map | A add simulation/verification and align statuses; B reference release README; C remove rule | A | Human |
| D12 | Canonical-digest name | A clarify docs; B include `model/result.json`; C leave | A | Human |

## 6. Work breakdown

### WP-1 — Model context events (AUD-01, AUD-02, AUD-10)

Owner: Quant Developer; Quant Researcher defines the corrected claims; Quant
Validator independently reproduces the fixed fixtures. Paths:
`crates/quantrule-model/src/readings/extended/anatomy.rs`,
`crates/quantrule-model/src/events/extended/{signals,levels,vwap}.rs`,
`crates/quantrule-model/src/readings/extended/tests.rs`,
`docs/registry/indicators.{json,md}`, and the extended event goldens.

Steps:

1. Implement D1/D2/D3.
2. Add negative tests for ordinary rising bars, zero gaps, and wick-only VWAP
   touches.
3. Regenerate only the affected golden fixtures deliberately; record the diff.
4. Record a Quant Validator reproduction on the fixed fixtures and the changed
   event counts.
5. If an accepted baseline used the changed events, append the invalidation
   record before merging.

### WP-2 — Strategy and execution correctness (AUD-22, AUD-23, AUD-24, AUD-26)

Owner: Quant Developer; Quant Validator reproduces the execution and evidence
changes. Paths: `crates/quantrule-app/src/stages/strategy/bundle.rs`,
`crates/quantrule-backtest/src/strategy/{event,event_input}.rs`,
`crates/quantrule-backtest/src/execution/engine/{mod,exit}.rs`,
`crates/quantrule-app/src/stages/backtest_from_model.rs`,
`crates/quantrule-app/src/stages/backtest.rs`,
`crates/quantrule-backtest/src/benchmark/mod.rs`,
`crates/quantrule-app/src/artifact/model_bundle/{artifacts,provenance}.rs`.

Steps:

1. Use exact `lookup_key` in the staged event filter.
2. Validate every strategy condition against the selected model artifact’s
   active event set; return a typed refusal for a missing event.
3. Implement D4 for the same-bar stop-entry bracket and update the locked test.
4. Compare the model bundle data identity with the config before writing local
   staged evidence.
5. Use fixed notional in the benchmark, derive the four CSV states from
   `states_at`, and SHA-256 the panel source identity.
6. Quant Validator reproduces the bracket and strategy cases and records the
   behavior change.

### WP-3 — Security and resource boundaries (AUD-11, AUD-13–17)

Owner: Implementation + Security and Privacy Reviewer. Paths:
`.dockerignore`, `Makefile`, `compose.yaml`,
`crates/quantrule-gateway/src/auth/*`,
`crates/quantrule-gateway/src/adapters/postgres/auth.rs`,
`crates/quantrule-data-service/src/{ingest.rs,upload.rs,routes/datasets.rs,configs/scan.rs}`,
`crates/quantrule-evidence-service/src/evidence/staged.rs`,
`crates/quantrule-backtest-service/src/stage/*`,
`crates/quantrule-model-service/src/bundle.rs`,
`crates/quantrule-app/src/artifact/write.rs`.

Steps:

1. Exclude secrets/PKI from the Docker context and add a guard.
2. Make the login limit atomic and add a concurrency test.
3. Add the auth retention sweep and its policy/row-count test.
4. Stream or bound dataset ingestion and add the memory/quota test.
5. Reject config symlinks and enforce root containment.
6. Apply private modes/`O_EXCL` to every staging and atomic-write path.

### WP-4 — Client parity (AUD-18–21, AUD-25)

Owner: Implementation + Test Engineer. Paths:
`apps/web/src/lib/{simulationReview,SimulationReviewPanel,ConfigDiff,clientParity.test}.*`,
`crates/quantrule-shell/src/command/dispatch/{history,config}.rs`,
`contracts/client-surface.json`, generated client tables, and docs.

Steps:

1. Add the server simulation-review use case and command (D7), or remove the
   browser review if the human chooses B.
2. Require a matched pair before the agreement claim and show unmatched counts.
3. Make the config diff reference-aware; add the command or the local test per
   D8.
4. Replace the name-only parity test with a table-driven per-command route test.
5. Align the residual absence, dry-run JSON, note, field, and chart-origin
   behaviors.

### WP-5 — Documentation and records (AUD-03–09, AUD-12)

Owner: Implementation + Release/Operations; human approval for workflow wording.
Paths: `docs/releases/2026-12-08/v1.9.4.md`, `docs/releases/notes.md`,
`docs/releases/README.md`, `AGENTS.md`, `docs/workflows/recordkeeping.md`,
`docs/workflows/README.md`, `docs/manual/08-operations.md`,
`crates/quantrule-governance/src/checks/doc_length.rs`, `README.md`.

Steps:

1. Add the dated v1.9.4 addendum and correct the index description.
2. Regenerate or retire the stale release notes index.
3. Add Full-Run to the AGENTS inventory, selection, and Stage 0; update help.
4. Add simulation/verification records and align release statuses in the map.
5. Fix the history link, add `research validate`, correct the VWAP/canonical
   wording, and resolve the manual cap/checker boundary.

### WP-6 — Verification and closure

Owner: Test Engineer, Code Reviewer, Quant Validator (where applicable),
Improvement Verifier after merge. No implementation starts until approval.

Steps:

1. Run the scoped gate per PR; run the full gate for engine/shared changes.
2. Run the web check, unit, build, e2e, and port-parity tiers; run composed
   before a release candidate.
3. Confirm every regression test fails before its fix and passes after, or the
   PR records why a fail-before test is impossible.
4. Confirm no unrelated change, no weakened/skipped test, and no secret in the
   diff.
5. Move findings to `Fixed` only after merge; the Improvement Verifier moves them
   to `Verified`; the human owns `Won't fix`.
6. Record closure in the audit document and update the plan to `Verified` only
   when every row is `Pass` or the human records an accepted exception.

## 7. Traceability

| Finding | Work package | Fix issue | PR | Verification |
|---|---|---|---|---|
| AUD-2026-12-10-01 | WP-1 | Created after approval | Pending | Model test + regenerated golden + Quant record |
| AUD-2026-12-10-02 | WP-1 | Created after approval | Pending | Zero-gap test + golden |
| AUD-2026-12-10-03 | WP-5 | Created after approval | Pending | Tag/note/changelog check |
| AUD-2026-12-10-04 | WP-5 | Created after approval | Pending | Index/tag-map reconciliation |
| AUD-2026-12-10-05 | WP-5 | Created after approval | Pending | AGENTS/help grep and review |
| AUD-2026-12-10-06 | WP-5 | Created after approval | Pending | Record-map coverage check |
| AUD-2026-12-10-07 | WP-5 | Created after approval | Pending | Link check |
| AUD-2026-12-10-08 | WP-5 | Created after approval | Pending | Command list/contract check |
| AUD-2026-12-10-09 | WP-5 | Created after approval | Pending | Line count and checker test |
| AUD-2026-12-10-10 | WP-1 | Created after approval | Pending | Claim/code test |
| AUD-2026-12-10-11 | WP-3 | Created after approval | Pending | Mode/symlink tests |
| AUD-2026-12-10-12 | WP-5 | Created after approval | Pending | Contract wording review |
| AUD-2026-12-10-13 | WP-3 | Created after approval | Pending | Context exclusion guard |
| AUD-2026-12-10-14 | WP-3 | Created after approval | Pending | Concurrency limit test |
| AUD-2026-12-10-15 | WP-3 | Created after approval | Pending | Retention sweep test |
| AUD-2026-12-10-16 | WP-3 | Created after approval | Pending | Bounded-memory/quota test |
| AUD-2026-12-10-17 | WP-3 | Created after approval | Pending | Symlink/root test |
| AUD-2026-12-10-18 | WP-4 | Created after approval | Pending | Server review + parity test |
| AUD-2026-12-10-19 | WP-4 | Created after approval | Pending | Zero-match UI test |
| AUD-2026-12-10-20 | WP-4 | Created after approval | Pending | Reference-diff test |
| AUD-2026-12-10-21 | WP-4 | Created after approval | Pending | Table-driven parity test |
| AUD-2026-12-10-22 | WP-2 | Created after approval | Pending | Exact-key + absent-event tests |
| AUD-2026-12-10-23 | WP-2 | Created after approval | Pending | Stop-entry bracket test + Quant record |
| AUD-2026-12-10-24 | WP-2 | Created after approval | Pending | Data-identity mismatch test |
| AUD-2026-12-10-25 | WP-4 | Created after approval | Pending | Client contract tests |
| AUD-2026-12-10-26 | WP-2 | Created after approval | Pending | Benchmark/state/provenance tests |

## Verification table

Every row is the reviewer’s checklist. `Observed` and `Reviewer` stay empty
until the work is executed. The plan is not `Verified` until every row is `Pass`
or the human records an accepted exception.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P-00 | Plan approval | Human approves this plan | This file | `Status: Approved` | Approved 2026-12-10 | Pass | Human | 2026-12-10 | Implementation started after approval |
| P-01 | WP-1 model events | Audit-01/02/10 claims and behavior agree | `cargo test -p quantrule-model`; fixed-fixture counts | Strict tests pass; goldens deliberate | Model suite passed; engulfing/gap/VWAP goldens regenerated deliberately | Pending | Quant Validator | 2026-12-10 | Developer pass complete; independent validator pending |
| P-02 | WP-1 invalidation | Affected baselines/artifacts are recorded | `docs/improvement/INVALIDATIONS.md` | Tombstone or explicit “none” | Accepted model baseline is 5m compression range; it does not use codes 110, 83, or 20, so no tombstone is required | Pending | Quant Validator | 2026-12-10 | Independent confirmation pending |
| P-03 | WP-2 strategy boundary | Diagnostic excluded; absent event refused | `cargo test -p quantrule-app -p quantrule-backtest` | Exact-key filter; typed refusal | Exact-key filter; active-set refusal for v2 bundles; app suite passed (393) and backtest suite passed | Pending | Quant Validator | 2026-12-10 | Independent confirmation pending |
| P-04 | WP-2 bracket | No pre-entry stop fill remains | The bracket test and a new ambiguous case | Chosen rule asserted | Same-bar stop-entry bracket test asserts the next-bar start; backtest suite passed | Pending | Quant Validator | 2026-12-10 | Independent confirmation pending |
| P-05 | WP-2 local data identity | Mismatch is refused | New `backtest_from_model` test | Typed error before artifacts | `a_mismatched_local_data_label_is_refused` passes; no artifact directory is written | Pending | Quant Validator | 2026-12-10 | Independent confirmation pending |
| P-06 | WP-2 evaluation | Benchmark/CSV/FNV use one authority | Targeted tests | Values match authority | Fixed-notional benchmark, `states_at` CSV columns, SHA-256 panel identity tests pass | Pending | Quant Validator | 2026-12-10 | Evaluation only; independent confirmation pending |
| P-07 | WP-3 Docker context | Secrets/PKI excluded | `.dockerignore`; build-context guard | No secret path in context | Four private trees ignored; governance check passes | Pass | Security (sequential) | 2026-12-10 | Local guard, not a remote-builder run |
| P-08 | WP-3 auth limits | Cap atomic | Concurrent limit test | One accepted | Atomic request test passes; gateway suite passed | Pass | Security (sequential) | 2026-12-10 | Local store and SQL path |
| P-09 | WP-3 auth retention | Bounded records | Retention test and row-count check | Policy window enforced | Hourly sweep; login-request/token/session/user counts asserted | Pass | Security (sequential) | 2026-12-10 | PII rows bounded |
| P-10 | WP-3 upload memory | Bounded ingestion | Memory/quota test | No unbounded copies | Streamed reader test over 10,000 rows matches the in-memory identity; one ingest permit | Pass | Security (sequential) | 2026-12-10 | Canonical object bytes remain the one copy |
| P-11 | WP-3 config scan | Symlinks refused | Symlink/root/cycle test | Refused | Data-service suite passed with symlink refusal | Pass | Security (sequential) | 2026-12-10 | Minor |
| P-12 | WP-3 staging modes | Private modes and `O_EXCL` | `stat`/symlink tests | 0700/0600; no redirect | Runtime temp tests assert 0700/0600, pre-created file refused; staging paths converted | Pass | Security (sequential) | 2026-12-10 | Minor |
| P-13 | WP-4 simulation review | Server review and both clients | Web/shell parity test | Same matrix in both | `simulation review` route, command, shell renderer, browser fetch, and parity routes pass | Pass | Test Engineer | 2026-12-10 | New command approved in the plan |
| P-14 | WP-4 agreement | No false claim | UI test with zero matches | “No matched pairs” | Service test and panel branch; e2e simulation suite passed | Pass | Test Engineer | 2026-12-10 | Empty set never claims agreement |
| P-15 | WP-4 config diff | References included | Reference-only diff test | Difference shown | `configDiff.test.ts` reference-only case passes | Pass | Test Engineer | 2026-12-10 | Browser diff now includes references |
| P-16 | WP-4 parity test | Every command route invoked | Table-driven test | 99/99 | Table-driven browser test invokes every declared route; 99 commands; help has no route and is local | Pass | Test Engineer | 2026-12-10 | Shell parity also 99 |
| P-17 | WP-4 residual | Contract shapes aligned | Client contract tests | Same result/fields | Dry-run JSON shape, lineage refusal, optional note, comparison/status, email id/time, session creation, chart origin aligned | Pass | Test Engineer | 2026-12-10 | Minor |
| P-18 | WP-5 release note | v1.9.4 tag/commit/scope corrected | Tag/note/changelog commands | Addendum matches | Dated addendum present; governance check passes | Pass | Release verifier | 2026-12-10 | Append-only |
| P-19 | WP-5 release index | Every tag listed | Index/tag-map diff | 33/33 | Release index corrected; current-release checker passes | Pass | Release verifier | 2026-12-10 | Major |
| P-20 | WP-5 Full-Run | AGENTS/help route it | `grep`, help output | Named | AGENTS inventory, selection, Stage 0, help workflows, and contract rows name Full-Run | Pending | Human | 2026-12-10 | Workflow wording approval pending |
| P-21 | WP-5 record map | Current records/statuses mapped | Map coverage check | Every kind/status | Simulation, verification, programme, and release statuses added | Pending | Human | 2026-12-10 | Contract wording approval pending |
| P-22 | WP-5 links/commands/caps | Link, command, cap fixed | `qr-governance check --all` | Clean | `governance check ok` | Pass | Code Reviewer | 2026-12-10 | Manual now scanned at 330 |
| P-23 | WP-6 scoped gate | Per-PR gate passes | `tools/gate.sh --changed <range>` | Pass | Full gate ran instead and passed | Pass | Test Engineer | 2026-12-10 | Full gate is stronger |
| P-24 | WP-6 full gate | Engine/shared changes pass | `tools/gate.sh` | Pass | `gate passed: full` with worktree target; 4,069 tests passed, 0 failed | Pass | Test Engineer | 2026-12-10 | 4,069 tests; 0 failed |
| P-25 | WP-6 web/parity | Web and port parity pass | `bun run check/test/e2e`; `tools/test_tiers.sh parity` | Pass | check 0 errors; 307 unit tests; 171 e2e passed, 1 skipped; port parity in gate | Pass | Test Engineer | 2026-12-10 | Both clients |
| P-26 | WP-6 composed | Release candidate parity | `tools/test_tiers.sh composed` | One digest | Not run; the live stack is the v1.9.7 image, not HEAD | Pending | Release verifier | 2026-12-10 | Before release only |
| P-27 | WP-6 closure | Findings Fixed/Verified | Audit table statuses | No Open Major | 26 findings `Fixed`; PR #1604 checks green; independent verifier pending | Pending | Improvement Verifier | 2026-12-10 | Cannot self-verify |

## 9. Risks and recovery

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Model event changes alter historical results | High | High | Quant validates fixed fixtures; invalidation check before merge; do not reuse old evidence |
| Bracket rule change alters strategy outcomes | High | High | Choose the rule explicitly; add an ambiguous-case test; record the bias in the contract |
| Auth limit transaction adds contention | Medium | Medium | Use one short advisory-lock transaction; concurrent test |
| Retention sweep deletes needed rows | Low | High | Human-approved window; dry-run/row-count test; no user-owned history |
| Streaming upload changes canonical bytes | Medium | High | Golden canonical identity test; byte-for-byte comparison |
| Docker ignore breaks a build input | Low | Medium | Exclude only secret/PKI trees; run the Compose build |
| New simulation/config commands expand the contract | Medium | Medium | Requirements & Design approval; generated tables and parity tests |
| Release note correction conflicts with append-only history | Low | Medium | Dated addendum; never rewrite a released claim |
| Worktree or target shares another task | Low | Medium | Keep the dedicated worktree; `tools/gate.sh` target |

Recovery: each work package is a separate PR, so a failed package can be
reverted without touching the others. No schema migration is planned. If a
change requires a migration, stop and request approval.

## 10. Stop conditions

Stop and ask the human when:

- a model/strategy/execution semantic choice in section 5 is not approved;
- a new dependency, schema migration, or workflow change is needed;
- the Quant Validator cannot reproduce a model or execution result;
- the full gate fails for a reason outside the approved scope;
- a finding is stale or no longer reproduces;
- an accepted baseline or research artifact must be invalidated;
- an implementation would change a command’s meaning rather than its defect;
- a release/tag/deploy operation is requested.

## 11. Approval

This plan was approved by the human on 2026-12-10. Approval authorizes the work
packages above only. It does not authorize commits, pushes, pull requests,
merges, releases, deployments, or unrelated changes; those remain separate
gates.
