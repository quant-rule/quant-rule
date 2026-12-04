# Execution Plan — Full-Application Audit Remediation

- Date: 2026-12-03 (UTC)
- Status: Verified
- Approved: 2026-12-03 (UTC); human approval of this plan
- Verified: 2026-12-03 (UTC); P1–P10 merged as `0aec1306`; the post-merge
  closure was verified by a fresh Improvement Verifier and an independent Quant
  Validator; every V row is `Pass`
- Work item: no GitHub issue number assigned; slug `full-application-audit-remediation`
- Claim type: Behaviour Claim
- Workflow: Audit Workflow stage 2 (Remediation Plan) and
  [Execution Plan](../../workflows/execution-plan.md)
- Audit: [`AUDIT-2026-12-03-full-application`](../../audits/2026-12-03/full-application-audit.md)
- Baseline: `main` at `2a43a789ff0d5a3892338d1cf31b041b1d15ee93` (clean
  working tree)
- Branch / worktree: not created; each fix issue gets its own branch and
  worktree after this plan is approved
- AI log: [`full-application-audit-remediation.md`](../../ai-transparency-log/2026-12-03/full-application-audit-remediation.md)

## 1. Intent

Close the 31 findings of the 2026-12-03 full-application audit, in one ordered
remediation programme, without weakening a test or changing a strategy
hypothesis. The outcome is a tree where the Critical object-deletion path is
reference-safe, the reference graph and stage fence are durable, the published
model/event contracts match the code, the transport and client limits match
their contracts, and the audit/release/plan records share one definition of
“closed”.

The affected users are the single operator, the command-shell agent, the browser
researcher, and the Quant roles who consume model and strategy evidence.

## 2. Current state

- The audit records 1 Critical, 16 Major, and 14 Minor findings. The Planner
  re-read all 31 at `2a43a789`; none is `Stale` or `Duplicate`. They are now
  `Triaged` in the audit document.
- The baseline gate passed: 3,787 Rust tests passed, 0 failed, 39 ignored; the
  browser suite passed 273 unit tests and 115 Chromium/115 Firefox e2e tests.
- The Critical finding is the deferred object-deletion sweep. The Major
  findings cover the reference graph, stage fencing, strategy/risk behavior,
  model/event contracts, the transfer deadline, the internal body cap, the
  ladder cache, browser state, and closure records.
- Four prior findings marked `Fixed` fail their own verification criteria:
  `AUD-2026-11-30-02`, `-04`, `-36`, and `-38`. The remediation plan must close
  the class, not only the current symptom.
- The audit status model is inconsistent: Stage 1 requires `Open`, the
  `audit-backlog` checker rejects `Open`, and the release gate accepts `Fixed`
  even though the Audit Workflow requires `Verified`. The Planner has moved the
  audit to `Triaged` under this approved plan; the gate conflict remains a
  finding.

## 3. Scope

### Included

- All 31 findings, mapped to P1–P10 in section 6.
- The Critical object-deletion and stage-TTL retention path.
- The stage/signal reference graph and stage manifest fencing.
- The data ladder erase and cache identity.
- The gateway transfer deadline and internal byte cap.
- The strategy `min_holding_bars` and `per_trade_risk` behavior, with the Quant
  roles.
- The model event contracts, session boundary, structure/pivot comparisons,
  panel divergence, and effective-config serialization, with the Quant roles.
- Browser profile/selection state and the shell `run trades` limit.
- The audit/release/plan/refactor records, the `AGENTS.md` run format, the
  living document counts, the PKI client EKU, and the gate documentation.
- The verification/closure pass: Improvement Verifier, Quant Validator where
  required, changelog, AI logs, status reconciliation, and cleanup.

### Deliberately excluded

- New product capabilities, new commands, or a new research hypothesis.
- Any claim of an edge, profitability, a baseline acceptance, or a live
  deployment.
- Signed images, Real HA, a second-machine client, Windows, or a 72-hour soak.
- A refactor campaign; structural changes found while fixing a finding are
  deferred unless they are required for the fix.
- Changes to strategy thresholds, entry/exit rules, or partition windows
  without a separate Quant protocol and human approval.
- Deleting, archiving, or bulk-cleaning a board item; the board is append-only.

## 4. Assumptions and uncertainty

- A disposable Postgres database is available for the Critical retention,
  reference-graph, and stage-fence tests. Without it, P1–P3 cannot be verified.
- The model/strategy fixes may change published behavior and may invalidate a
  baseline. The Quant Researcher and Quant Developer decide the intended
  semantics; the Quant Validator reproduces the result. A change that needs a
  new hypothesis is out of scope and stops the plan.
- The audit status model is a methodology decision. D1 records the options; the
  human approval of this plan authorizes the recommended state machine, not a
  silent change to the Audit Workflow.
- The 2026-11-29 remediation plan and the 2026-11-30 refactor follow-up were
  authored under different plans. Superseding them or completing V15 needs the
  human and the original owners; this plan can only record the decision.
- The 39 ignored Rust tests and the composed/HA tiers were not run in the audit.
  The remediation verification must run the composed tier before a release and
  the Postgres tests for P1–P3.

## 5. Decisions

| ID | Decision | Options and consequence | Status |
|---|---|---|---|
| D1 | One audit state machine | A: `Open` is a Stage 1 draft ignored by the gate; Planner moves to `Triaged`/`Planned`; release requires `Verified` or a dated human `Won't fix`; both checkers are aligned. B: keep the gates and accept `Fixed` in the workflow. C: keep the workflow and reject `Fixed` in the release gate. | Recommended A; human approval required |
| D2 | Object deletion ownership | A: reference-aware sweep. B: record only unshared keys at erase. C: refcount/grace collector. A+B now, C as owner. | Recommended A+B |
| D3 | Stage citation transaction | A: `FOR UPDATE` existence check and `StageNotFound`. B: foreign key `ON DELETE RESTRICT`. C: hold the gate through the run row. | Recommended A+B |
| D4 | Stage manifest fence | A: term-scoped key, mirroring the run manifest. B: attempt directory. C: conditional cleanup on the row term. | Recommended A |
| D5 | Minimum holding | A: latch the first exit and execute it at the first eligible bar. B: change the contract to “suppress”. C: reject one-shot exits with a nonzero minimum. | Recommended A |
| D6 | Per-trade risk | A: size on worst-case fill including slippage, fees, and gap. B: reject unbounded price stops. C: document an approximate cap. | A + B (fill-resolved sizing plus a guaranteed stop; absolute price stops rejected) |
| D7 | Model event semantics | A: registry follows code where the code is intended. B: code follows registry. C: per-row Quant decision plus a generated formula check. | Recommended C |
| D8 | Ladder cache | A: include ladders in erase and tombstone. B: derivation-version key plus hash verification. C: document retention. | Recommended A+B |
| D9 | Browser state | A: central scope reset plus per-panel generation/selection guard. B: move panel data into the existing stores. C: add tests only. | Recommended A |
| D10 | Closure records | A: independent Improvement Verifier and Quant Validator pass, then reconcile the 11-29 plan and refactor V15. B: human records residual risk and the narrower closure definition. C: both. | Recommended A, B only with a dated human record |

## 6. Work breakdown

### P1 — Reference-safe object deletion (Critical, `AUD-2026-12-03-01`)

- P1.1: Make the object-deletion sweep revalidate every key against live
  `stage.artifacts` and `runs.artifacts` references before deleting it. Record
  only keys the erase actually owns; never enqueue a shared key. A database
  erase writes a durable event and leaves blob deletion to the sweep; a
  15-minute grace window covers a different run between its upload and its
  artifact-row commit.
- P1.2: Write a `stage.retention_events` row with the object keys in the stage
  TTL transaction, so a failed object delete is retryable and visible.
- P1.3: Add the shared-blob, recreated-run, failing-object-store, and grace-window
  regression tests against a disposable Postgres. The grace test proves a recent
  event leaves the blob, and the aged event removes it.
- Roles: Implementation, Test, Code Reviewer, Security/Privacy (data
  retention). No Quant role.
- Dependencies: none.

### P2 — Durable reference graph (`AUD-2026-12-03-02`, `-03`)

- P2.1: Add the `FOR UPDATE` existence check/FK to
  `pg_add_artifact_reference` and return `StageNotFound`; make the run and
  signal callers compensate or fail before the row is created.
- P2.2: Extend the release log to stage and signal citations, write the tombstone
  in the erase transaction, and add the reconciler sweep. Cover a failed
  release during a failed submission and during erase.
- Roles: Implementation, Test, Code Reviewer.
- Dependencies: P1.1 (same reference tables) but can proceed in parallel after
  the migration order is agreed.

### P3 — Stage manifest fence (`AUD-2026-12-03-04`)

- P3.1: Add the lease term to `StageManifest::key`, update the worker,
  finalizer, verifier, retention, and stage readers, and prove a stale cleanup
  cannot remove the live term's manifest.
- P3.2: Add the two-attempt lease-steal regression test.
- Roles: Implementation, Test, Code Reviewer.
- Dependencies: none; coordinate the object-key migration with P1/P2.

### P4 — Data ladder and ingest (`AUD-2026-12-03-09`, `-19`, `-20`, `-21`)

- P4.1: Include the derived ladder keys in dataset erase and tombstone; make a
  post-erase ladder write fail or be removed.
- P4.2: Key the ladder cache by a derivation version and verify its hash before
  serving; recompute when the cache is not verifiable.
- P4.3: Reject a wrong-kind pack at config upload; make `LadderSummary::push`
  failure-atomic; map spool/ingest I/O to `500 internal`.
- Roles: Implementation, Test, Data Steward, Code Reviewer.
- Dependencies: P4.1/P4.2 share the object key; P4.3 independent.

### P5 — Transport limits (`AUD-2026-12-03-07`, `-08`)

- P5.1: Normalize `/api/v1` before the transfer-deadline match, or move the
  deadline into the route table; test a 31-second upstream on the official base.
- P5.2: Separate the raw-byte cap from the typed JSON cap, or stream signal and
  model bytes; test >8 MiB and the documented 64 MiB boundary.
- Roles: Implementation, Test, Code Reviewer, Security (request limits).
- Dependencies: none.

### P6 — Strategy and risk behavior (`AUD-2026-12-03-05`, `-06`)

- P6.1: Latch the first strategy exit and execute it at the first eligible bar,
  or change the contract to “suppress” only with Quant and human approval.
- P6.2: Size `per_trade_risk` on the actual fill including slippage, fees, and
  the gap convention; reject an absolute price stop when the cap is enabled.
  The capped execution path uses a guaranteed protective stop.
- Roles: Quant Researcher (intent), Quant Developer (implementation), Quant
  Validator (independent reproduction), Test, Code Reviewer.
- Dependencies: none, but P6 must not start before the Quant protocol is
  recorded; a behavior change may need re-baselining.

### P7 — Model event contracts (`AUD-2026-12-03-12`, `-13`, `-14`, `-15`, `-16`)

- P7.1: Resolve each registry/event row (compression range, VWAP break, gap
  fade, profile concentration) to one predicate, update the registry and
  matrix, and add a value fixture per row.
- P7.2: Fix the contiguous-session boundary and the cross-session range
  comparison; add the two-day UTC fixture.
- P7.3: Compare structure break/BOS/CHOCH against the current pivot level and
  clear the panel previous-pivot state when a timestamp is missing; add the
  pivot-confirmation and non-consecutive fixtures.
- P7.4: Make `effective_json` round-trip through `parse_v4`, or emit a
  separate effective-config schema with a replay path.
- Roles: Quant Researcher, Quant Developer, Quant Validator, Test, Code
  Reviewer. P7.1–P7.3 change published behavior and may invalidate baselines;
  P7.4 is provenance-only.
- Dependencies: P7.1–P7.3 need the Quant protocol; P7.4 independent.

### P8 — Clients (`AUD-2026-12-03-17`, `-18`)

- P8.1: Add a captured-profile/generation guard to every browser panel read;
  clear all local panel state in the central profile-scope reset; guard stage
  event/explain and run selection with the selected id.
- P8.2: Honor the contract's `run trades --limit` maximum or correct the
  contract; add the parser and HTTP fixture.
- Roles: Implementation, Test, Code Reviewer, browser reviewer.
- Dependencies: none.

### P9 — Records, docs, and gate (`AUD-2026-12-03-10`, `-11`, `-22`–`-31`)

- P9.1: Implement D1: align `audit-backlog`, `release-audit`, the Audit
  Workflow, and the release note; record the human decision and update the
  audit statuses to `Planned` after this plan is approved.
- P9.2: Update `AGENTS.md` to the v3 run record; fix the view count, tier
  vocabulary, broken anchor, Backtest Workflow digest list, and `data_version`
  definition.
- P9.3: Reconcile the 11-29 plan (`Superseded` by the v1.8.0 closure), the
  refactor V15 (`In Review` until the verifier passes), and the v1.8.1 plan
  (`In Review` until human review).
- P9.4: Fix the PKI client EKU or document the dual use; replace the `v1.5.10`
  supply-chain sentinel with a released boundary; make `tools/gate.sh` full
  run the web suite or correct the change-scope table.
- Roles: Planner, Implementation, Test, Security, Release/Operations, human
  for D1/P9.3.
- Dependencies: D1 and the human records decisions; the docs can proceed after
  approval.

### P10 — Verification and closure

- P10.1: Independent Improvement Verifier pass on every Critical/Major fix;
  independent Quant Validator record for P6/P7.1–P7.3.
- P10.2: Run the full gate, browser suite, composed tier, Postgres retention/
  reference/stage tests, and the model golden fixtures; no test weakened.
- P10.3: Update the audit statuses to `Fixed` after merge, then `Verified`
  after the Verifier pass; update the changelog and AI logs; remove the task
  worktrees and branches; leave the board items.
- Roles: Improvement Verifier, Quant Validator, Release/Operations, Human.
- Dependencies: all prior phases.

## 7. Traceability

| Work item | Findings | Fix issue | Pull request | Verification |
|---|---|---|---|---|
| P1 | AUD-2026-12-03-01 | TBD | TBD | V01, V02 |
| P2 | AUD-2026-12-03-02, -03 | TBD | TBD | V03, V04 |
| P3 | AUD-2026-12-03-04 | TBD | TBD | V05 |
| P4 | AUD-2026-12-03-09, -19, -20, -21 | TBD | TBD | V06, V07 |
| P5 | AUD-2026-12-03-07, -08 | TBD | TBD | V08, V09 |
| P6 | AUD-2026-12-03-05, -06 | TBD | TBD | V10, V11 |
| P7 | AUD-2026-12-03-12, -13, -14, -15, -16 | TBD | TBD | V12–V15 |
| P8 | AUD-2026-12-03-17, -18 | TBD | TBD | V16, V17 |
| P9 | AUD-2026-12-03-10, -11, -22 to -31 | TBD | TBD | V18, V19 |
| P10 | All | TBD | TBD | V20, V21 |

## 8. Verification

The merged tree is verified with `tools/gate.sh` (format, clippy, workspace
tests, rustdoc, and `qr-governance check --all`), the browser suite
(`bun run check`, `bun test`, `bun run build`, Chromium and Firefox e2e), the
composed tier for a release, and a disposable Postgres for P1–P3. Model and
strategy fixes additionally use the registry fixtures, golden fixtures, a
causality/determinism test, and the Quant Validator record. No test is weakened,
skipped, or removed to obtain a pass.

The verification table below is the reviewer checklist. Every row starts
`Pending` and is filled during execution and review.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P1 object deletion | A live shared stage/run survives one consumer's erase; a recent event waits for the grace window | Postgres retention test: shared blob, erase one stage, `sweep_once`; recreated run; recent vs aged event | Second stage readable; blob present; recreated run keeps its bytes; recent event does not delete; aged event does | Postgres `stage_conformance` and `retention_objects` passed against a disposable `postgres:17`; the grace test leaves a recent blob and removes it after the event is aged | Pass | Implementer (self-check) | 2026-12-03 | Postgres 17 local container |
| V02 | P1 TTL | A failed stage TTL object delete leaves a retryable event | Postgres test: failing `ObjectStore`, `run_cleanup`, inspect `stage.retention_events` | Pending event with keys; second sweep removes | TTL event written; failing-store sweep left the event pending; retry sweep completed it | Pass | Implementer (self-check) | 2026-12-03 | Postgres 17 local container |
| V03 | P2 citation existence | A citation insert after delete fails or the stage survives | Deferred insert/delete interleaving test; memory and Postgres existence check | `stage.not_found` or protected stage | Missing artifact returns 0; present returns 1; post-delete returns 0. The paused Postgres interleaving test holds the stage row for the citation transaction; the delete waits and returns `Protected`; reversing the order makes the insert wait and return 0 | Pass | Implementer (self-check) | 2026-12-03 | Postgres 17; `stage_citation` interleaving test |
| V04 | P2 release retry | A failed stage/signal release is retried and the citation is gone | Failing release client, erase, reconciler sweep | Citation gone; stage deletes | Erase writes stage and signal tombstones; a missing owner leaves the tombstone pending; a failed-submission test records dataset and citation tombstones before a failing data release, and a closed-pool stage release stays pending until the retry clears it | Pass | Implementer (self-check) | 2026-12-03 | Postgres and route-unit failure injection |
| V05 | P3 stage fence | A stale attempt cannot overwrite or remove the live manifest | Two-attempt lease-steal test | Live term manifest intact | The worker writes term-scoped manifests; the lease-steal test claims term 2 while term 1 publishes, and term 1's cleanup leaves the term 2 manifest readable | Pass | Implementer (self-check) | 2026-12-03 | Memory worker test; Postgres retention tests pass |
| V06 | P4 ladder erase/hash | Erase removes derived ladders; corrupt cache is refused | Upload/read/archive/erase; corrupt cache test | Ladder keys gone; corrupt bytes refused | The cache is versioned and hash-verified; erase removes and tombstones every derived key; a corrupt cache is recomputed and replaced; the Postgres sweep retries a failed delete | Pass | Implementer (self-check) | 2026-12-03 | Memory and Postgres 17 tests |
| V07 | P4 config/ladder/ingest | Wrong-kind pack refused; rejected row does not mutate summary; I/O is 500 | `configs_v5`, `quantrule-data`, route I/O tests | All three hold | Wrong-kind upload returns `config.invalid`; invalid and overflow rows leave `LadderSummary` unchanged; a body read error returns 500 and malformed CSV still 400 | Pass | Implementer (self-check) | 2026-12-03 | Fast tests |
| V08 | P5 gateway deadline | `/api/v1` large transfers get 15 minutes | Mock upstream sleeps 31 s on `/api/v1/model/compute` and `/api/v1/catalog/datasets` | Success, not 503 | The documented base is normalized before the deadline match; the paused 31 s route test returns 200 on both official-base routes | Pass | Implementer (self-check) | 2026-12-03 | Gateway route test |
| V09 | P5 byte cap | A >8 MiB signal artifact resolves; typed JSON stays capped | Synthetic artifact through `HttpServiceClient` | Bytes read; JSON cap unchanged | A >8 MiB and >64 MiB signal read succeeds; pack `get_bytes` over 64 MiB is refused; a typed JSON body over 8 MiB is still refused | Pass | Implementer (self-check) | 2026-12-03 | Runtime transport tests; signal path is content-addressed and exempt from the pack cap |
| V10 | P6 minimum holding | A one-bar exit executes at the first eligible bar | Coupled and signal-mode fixture, `min_holding_bars = 3` | Exit fill at first eligible bar | The signal-mode one-bar exit fills at bar 5. The coupled parity test uses `min_holding_bars = 5` with an early time stop; the coupled decision carries `condition_bar_index < bar_index`, the stage consumes the decisions bundle, and both fills match | Pass | Quant Validator (fresh independent subagent recheck; earlier pass sequential) | 2026-12-03 | Coupled and stage parity; a true signal-artifact run also passes |
| V11 | P6 per-trade risk | Worst-case stop loss does not exceed `per_trade_risk` | Price-stop gap, entry-gap, high-slippage, and favorable-mark fixtures | Loss ≤ `equity * per_trade_risk` | A price stop under the cap is rejected with `unbounded_price_stop`; the ATR path sizes at the actual fill, includes entry/exit slippage, fees, and two commissions charged on the position's entry equity, and uses a guaranteed stop. Engine fixtures prove a next-open stop gap, a short gap, an entry gap, and a gapped bracket entry keep the realized loss inside the budget; a favorable mark before a stop cannot enlarge the exit commission. The earlier sequential Quant pass was followed by a fresh independent recheck | Pass | Quant Validator (fresh independent subagent recheck; earlier pass sequential) | 2026-12-03 | No new profitability claim; `per_trade_risk = 1.0` keeps the normal gap-fill convention |
| V12 | P7 model registry/events | Each row matches the chosen predicate | Four value fixtures; registry formula/matrix review | All four match | Compression context code, two-close VWAP break, symmetric gap continuation/fade, and strict concentration crossing are covered; registry formulas and the generated verification matrix are updated | Pass | Quant Validator (fresh independent subagent recheck; earlier pass sequential) | 2026-12-03 | Golden event fixture regenerated deliberately |
| V13 | P7 session | Contiguous session boundary has no cross-session range event | Two-day UTC fixture | Boundary correct; no cross-session event | A two-day 48-bar UTC fixture emits the prior session close at occurred 23/available 24 and the new session open at 24, with no cross-session range expansion | Pass | Quant Validator (fresh independent subagent recheck; earlier pass sequential) | 2026-12-03 | `session/row_tests` two-day fixture |
| V14 | P7 structure/panel | Structure/BOS/CHOCH use the current pivot; missing timestamp breaks comparison | Pivot-confirmation and non-consecutive fixtures | Correct events; no false divergence | The confirmation fixture emits structure break and BOS against the current pivot; the missing-timestamp panel fixture emits no divergence | Pass | Quant Validator (fresh independent subagent recheck; earlier pass sequential) | 2026-12-03 | Synthetic unit fixtures |
| V15 | P7 effective config | `parse_v4(effective_json(config))` succeeds | Round-trip unit test | Parses; schema valid | The effective document parses and reproduces readings, events, progression, and MACD state; the effective JSON is stable on a second pass | Pass | Implementer (self-check) | 2026-12-03 | `run-v5/model.json` fixture |
| V16 | P8 browser state | A slow A response cannot land under B; stage A cannot land under stage B | Deferred A/B Playwright and store tests | B remains selected; no A content | Deferred responses for Overview, Programme, Inspect, config inspection, and bulk archive keep B selected and post no A ID; stage event and explanation reads for A are dropped after B is selected | Pass | Implementer (self-check) | 2026-12-03 | Chromium e2e; no independent browser reviewer |
| V17 | P8 shell trades | The shell honors the contract's maximum | Parser and HTTP fixture for `--limit 500` | 500 parsed and sent | `--limit 500` and `--limit 1000` parse and reach the gateway; `1001` is refused with `1 and 1000` | Pass | Implementer (self-check) | 2026-12-03 | Shell HTTP fixture |
| V18 | P9 audit state/gate | One state machine; Open draft passes; Fixed fails release; Verified passes | `/tmp` fixtures for `audit-backlog` and `release-audit`; workflow review | All three hold | A `Status: Draft` audit with an `Open` Major passes `audit-backlog`; a published `Open` fails. A release note dated 2026-12-04 with a `Fixed` Critical fails `release-audit`; `Verified` and a dated human `Won't fix (YYYY-MM-DD, human)` pass; a bare `Won't fix` fails; the 2026-12-02 note is historical and carries the dated correction | Pass | Implementer (self-check); D1 approved with the plan | 2026-12-03 | Governance unit fixtures |
| V19 | P9 docs/records/PKI | `AGENTS.md` v3 record, counts, anchor, digest, `data_version`, PKI, supply-chain boundary, gate table, plan statuses agree | `qr-governance check --all`; `git tag`; `openssl x509`; record review | All agree | `AGENTS.md` names the v3 record; client conformance names 107 views; ADR-13 is superseded by the five-tier ADR; the registry anchor resolves and the links checker rejects a bad fragment; the Backtest Workflow lists `metrics.json`; `data_version` is the catalog digest with the config label named; the regenerated etcd client leaf is client-auth only; the supply-chain boundary is `v1.6.0`; the change-scope table separates the local full gate from the web suite; the 11-29 plan is `Superseded` and refactor 04/05/07 are `Verified` | Pass | Implementer (self-check) | 2026-12-03 | `governance check ok`; openssl leaf inspection |
| V20 | P10 closure | Every Critical/Major is `Verified` or dated `Won't fix`; 11-29 plan superseded; refactor V15 closed | Audit table; plan status; refactor V15 row; changelog; AI logs | No unresolved Critical/Major; records agree | The post-merge Improvement Verifier found seven Major findings that were not yet closable; the closure fixed the >64 MiB signal read, the run-blob grace window, the dated human `Won't fix` gate, the record drift, and the per-trade risk cap. The cap is now fill-resolved with a guaranteed stop and entry-equity commissions; the fresh Quant Validator passed all six Quant findings, and the Improvement Verifier recheck passed. All 31 findings are `Verified`; 0 `Open`/`Fixed`/`Triaged` | Pass | Improvement Verifier (fresh subagent); Quant Validator (fresh independent subagent recheck; the earlier V10–V14 pass was sequential on the same agent); Refactor Verifier (fresh subagent) | 2026-12-03 | All findings `Verified`; funding and the guaranteed-stop convention are disclosed model assumptions |
| V21 | P10 gate/browser/cleanup | Full gate and browser suite pass; worktrees/branches removed; board items stay | `tools/gate.sh`; `bun` suite; `git worktree list`; `git branch -a` | Pass; clean; board unchanged | Full gate `gate passed: full`; 204 `test result:` lines reported 3,848 passed, 0 failed, and 49 ignored; browser `check` 0/0, `bun test` 274, build, Chromium e2e 122; Postgres tier 15 targets plus the four-database bootstrap; composed v4/v5 parity; `governance check ok`. The disposable `quantrule-closure` stack and volumes were removed; the task worktree and branch are removed; the closure branch is merged and removed in the post-merge cleanup; no board item existed | Pass | Implementer (self-check); Release/Operations | 2026-12-03 | Cleanup complete; no board item |

## 9. Risks and recovery

- **Retention data loss.** The Critical fix changes the object-deletion path.
  A wrong sweep can delete more than before. Mitigate with the shared-blob,
  recreated-run, and failing-store tests, a reference query inside the sweep,
  and a dry-run diagnostic before enabling the sweep. Rollback is a revert of
  the sweep change; object bytes are content-addressed and the reference rows
  remain the source of truth.
- **Model/strategy behavior.** P6 and P7.1–P7.3 change published behavior and
  can invalidate accepted baselines. The Quant Researcher records the intended
  predicate before the change; the Quant Validator reproduces it; affected
  baselines are invalidated and re-baselined, not hidden. A change that needs a
  new hypothesis stops the plan.
- **Postgres dependency.** P1–P3 cannot be verified without a disposable
  Postgres. If it is unavailable, the phase stays `Blocked`; no claim of a pass
  is made.
- **Audit state model.** D1 is a methodology change. If the human rejects A,
  the plan stops at P9.1 and the audit findings stay `Triaged`; no release
  claim is made.
- **Record ownership.** The 11-29 plan and refactor V15 may need their original
  owners. If they cannot be reconciled, the human records the residual and the
  plan does not claim `Verified`.
- **Cleanup.** Worktrees and branches are removed only after merge, verification,
  and `qr-governance worktree check`; no board item is deleted.

## 10. Stop conditions

- A fix requires a new dependency, a schema change beyond the reference/retention
  migrations, a new command, or a new architecture decision.
- A model/strategy change needs a hypothesis, a threshold, or a baseline change
  outside the approved D5–D7 decisions.
- The disposable Postgres or the composed tier is unavailable for a required
  verification row.
- A test would have to be weakened, skipped, or removed.
- The audit status model (D1) is not approved.
- A worktree or branch cannot be cleaned safely, or a board item would be
  deleted or reopened.
- A fix changes more than the finding's scope or introduces an unrelated
  behavior change.

## 11. Human gates

| Gate | Human action |
|---|---|
| Plan approval | Approve this scope, order, decisions D1–D10, and verification table |
| Quant protocol | Approve the intended semantics for P6 and P7.1–P7.3 |
| Residual risk | Accept or reject any row that cannot reach `Pass` |
| Merge/release | The normal Git, review, merge, and release gates apply separately |
