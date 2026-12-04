# Full-Application Audit — 2026-12-03

- Date: 2026-12-03 (UTC)
- Audit ID: `AUDIT-2026-12-03-full-application`
- Status: Published; 1 Critical, 16 Major, and 14 Minor findings are
  `Verified` on merged `main` at `0aec1306` plus the 2026-12-03 post-merge
  closure; 0 `Open`, 0 `Fixed`, 0 `Triaged`. The Stage 1 gate conflict is
  recorded as finding `AUD-2026-12-03-10`.
- Baseline: `main` at `2a43a789ff0d5a3892338d1cf31b041b1d15ee93` (clean
  working tree; `v1.8.0` plus seven commits, including the v1.8.1 DinD lab
  records)
- Scope: the whole repository — data engine and data service, model engine and
  model service, backtest strategy/execution/portfolio and backtest service,
  shared application service, `quantrule.api/v1` and
  `quantrule.internal/v1` contracts, runtime adapters, gateway, the seven
  services (including strategy and simulation), command shell, browser client,
  research and simulation planes, gate, CI, release automation, configuration,
  data partitions, and the current documentation, workflows, plans, audits, and
  records.
- Workflow: [`audit-workflow.md`](../../workflows/audit-workflow.md), stage 1
  (Audit).
- Claim type: program audit; no model, strategy, edge, or profitability claim.
- Auditor: Audit Agent (AI), read-only pass. Area passes were delegated to
  separate agent sessions; the orchestrator re-read every included finding
  against `2a43a789`. This is not an independent human review and is not
  claimed as exhaustive coverage.

## Summary

| Severity | Count |
|---|---:|
| Critical | 1 |
| Major | 16 |
| Minor | 14 |
| Info | 0 |

The baseline is a gated, clean tree. `tools/gate.sh` printed
`gate passed: full`; 200 `test result:` lines reported 3,787 passed, 0 failed,
and 39 ignored; `qr-governance check --all` printed `governance check ok`. The
browser suite passed `svelte-check` 0/0, 273 unit tests, 115 Chromium end-to-end
tests, 115 Firefox end-to-end tests, and the production build. The composed,
HA, live Postgres/RabbitMQ, and TLS tiers were not run; the 39 ignored tests
include those suites.

The Critical finding is a retention data-loss path: the deferred object-deletion
sweep deletes every key recorded by an erase event without rechecking whether a
live stage, run, or recreated record now owns that content-addressed object. A
stage that shares a blob with an erased stage, or a run resubmitted before the
sweep, can lose its bytes. A second path in the same lifecycle, stage TTL, has
no retention event at all, so a failed object delete cannot be retried.

The Major findings fall into five groups:

1. **Reference graph and retention.** Stage artifact citations can be inserted
   after the stage is deleted; stage/signal citation releases are best-effort
   and have no tombstone or reconciler; the stage manifest key is not
   lease-term scoped; dataset erase does not remove derived ladder objects, and
   the ladder cache is served without a hash check.
2. **Model and strategy semantics.** Several published event definitions still
   differ from the registry or the implemented predicate; session boundaries
   are missed when one session directly follows another; structure-break/BOS/
   CHOCH compare against the prior pivot level; panel divergences compare
   non-consecutive pivots when a timestamp is missing; `effective_json` is not
   a parseable v4 config; `min_holding_bars` discards a one-shot exit instead
   of delaying it; `per_trade_risk` is sized on the decision-bar close/ATR and
   ignores slippage and gaps.
3. **Transport and storage limits.** The documented 15-minute transfer deadline
   does not apply on the official `/api/v1` base, and the internal HTTP client
   caps all bodies at 8 MiB although a signal artifact may exceed 64 MiB.
4. **Clients.** Browser local panels are not uniformly cleared on a profile
   switch, and stage event/explain reads are not guarded against a later
   selection; the shell refuses `run trades --limit` above 200 while the
   contract, server, and browser allow 1000.
5. **Closure records.** The v1.8.0 release, the 2026-11-29 remediation plan, the
   2026-11-30 audit, and the 2026-11-29 refactor assessment do not share one
   definition of “closed”. Several prior `Fixed` findings also fail their own
   verification criteria.

Four prior `Fixed` findings are directly challenged by this audit:

- `AUD-2026-11-30-02` (stage citations outside the gate) — the gate was added,
  but the insert still does not verify that the stage exists;
- `AUD-2026-11-30-04` (shared-run citation release) — the release is attempted,
  but a failed release has no retry path;
- `AUD-2026-11-30-36` (session range across the boundary) — `last_inside_range`
  is cleared, but a contiguous session still compares through
  `previous_inside`;
- `AUD-2026-11-30-38` (registry formula drift) — `signal.compression_range`
  still names `coiling_atr`, which is not a parameter in the registry or the
  code.

The audit makes no claim that a model, strategy, or edge is profitable. The
model findings `AUD-2026-12-03-12` through `-15` and the strategy findings
`-05` and `-06` change published behavior and require the Quant Researcher,
Quant Developer, and Quant Validator before implementation. `-16` is a
serialization/provenance defect, not a change to the computed readings.

## Gate evidence

| Check | Observed |
|---|---|
| Baseline | `git rev-parse HEAD` → `2a43a789ff0d5a3892338d1cf31b041b1d15ee93`; `git status --short --branch` → clean on `main`; `git describe --tags` → `v1.8.0-7-g2a43a789` |
| Full gate | `tools/gate.sh` → `gate passed: full with CARGO_TARGET_DIR=target/gate` |
| Test totals | 200 `test result:` lines; 3,787 passed, 0 failed, 39 ignored |
| Governance | `qr-governance check --all` → `governance check ok` on the baseline before this document was written |
| Format and lints | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS=-D warnings` passed inside the gate |
| Browser type check | `bun run check` → 0 errors, 0 warnings |
| Browser unit | `bun test` → 273 pass, 0 fail, 5,175 expectations |
| Browser build | `bun run build` → success; Vite reports one chunk over 500 kB |
| Browser e2e | `bun run e2e` → 115 Chromium pass; `bunx playwright test --project=firefox` → 115 Firefox pass |
| Composed tier | Not run: no Compose stack was started; the 39 ignored Rust tests include the live Postgres, RabbitMQ, and TLS/host suites |
| HA tier | Not run: no Swarm or DinD lab was deployed |
| Windows | Not run: the audit host is Linux |

The gate was run on the same commit before the audit document was written. The
only files added by this work item are this audit and its AI transparency log.
No code, test, registry, configuration, issue, or pull request was changed.

## Prior findings rechecked

The 2026-11-30 audit records 43 findings `Fixed`; the 2026-11-29 audit records
74 `Fixed` and 1 `Verified`. Neither document claims independent `Verified`
status for the remainder. This audit re-read the paths most relevant to the
retention, session, and registry findings above and found four incomplete
closures (`AUD-2026-11-30-02`, `-04`, `-36`, `-38`). They are recorded as new
findings, not as reversals of the prior documents; the prior documents remain
the authority for findings not re-read here.

The 2026-11-29 remediation plan is still `In Progress` with 43 `Pending`
verification rows; the 2026-11-30 plan says its 63 `Triaged` findings remain the
larger backlog; the 2026-11-29 refactor assessment marks REF-04/05/07
`Verified` while the independent Refactor Verifier row V15 is `Pending`. These
record defects are consolidated in `AUD-2026-12-03-10`.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-03-01 | Critical | evidence/retention | The deferred object-deletion sweep deletes every key recorded by an erase event without rechecking live references; stage TTL deletes rows without a retention event | `crates/quantrule-evidence-service/src/stage/postgres.rs:752-772`; `stage/retention.rs:257-268`; `object_deletions.rs:50-64`; `postgres_runs.rs:465-519`; `stage/postgres.rs:822-934` | A live shared stage/run or a recreated run can lose its bytes; a failed TTL object delete is unrecoverable | A / B / C | A + B | A two-stage shared-blob erase followed by `sweep_once` keeps the second stage readable; a recreated run keeps its manifest; a failed TTL delete leaves a pending event; a recent run event waits 15 minutes so a different run's upload can commit | Verified | — |
| AUD-2026-12-03-02 | Major | evidence/retention | A stage artifact citation can be inserted after the stage is deleted because the insert never checks that the artifact exists | `crates/quantrule-evidence-service/src/stage/postgres_artifact_refs.rs:15-42`; `stage/postgres.rs:981-989`; `migrations/0025_stage_artifact_references.sql:8-18`; `routes/runs.rs:423-442`; `routes/stage_internal.rs:194-205` | A live run or signal can cite a deleted model stage; the run's provenance dangles and a later signal-mode run fails | A / B / C | A + B | An interleaving test pauses the citation insert, deletes the stage, resumes the insert, and asserts either `stage.not_found` or the stage survives | Verified | [AUD-2026-11-30-02](../2026-11-30/whole-project-audit.md) |
| AUD-2026-12-03-03 | Major | evidence/retention | Stage and signal citation releases are best-effort; a failed release is logged but has no tombstone or reconciler | `crates/quantrule-evidence-service/src/routes/runs.rs:208-268,747-769`; `postgres_runs.rs:438-452`; `reconcile.rs:29-164`; `releases.rs:1-40` | A transient stage/data failure leaves a citation forever, blocking stage delete/TTL and signal-artifact collection | A / B / C | A + B | A failing release during erase is retried by the sweep and the citation row is gone; a stage then deletes | Verified | [AUD-2026-11-30-04](../2026-11-30/whole-project-audit.md) |
| AUD-2026-12-03-04 | Major | stage/fencing | The stage manifest key is not lease-term scoped, so a stale attempt can overwrite or delete the live attempt's manifest | `crates/quantrule-service-api/src/stage.rs:519-523`; `crates/quantrule-backtest-service/src/stage/worker.rs:198-224,360-374`; `crates/quantrule-service-api/src/manifest.rs:118-126` | A stale cleanup can remove the live manifest; `stage fetch` and `stage_computed` fail for a succeeded stage | A / B / C | A | A two-attempt lease-steal test writes term 1, claims term 2, and proves term 1's cleanup cannot remove term 2's manifest | Verified | — |
| AUD-2026-12-03-05 | Major | strategy/execution | `min_holding_bars` suppresses a one-shot strategy exit instead of delaying it; the exit is forgotten | `crates/quantrule-app/src/stages/execution/policy.rs:124-134`; `crates/quantrule-app/src/stages/backtest.rs:410-426`; `crates/quantrule-backtest/src/portfolio/config.rs:545-549`; `docs/architecture/research-artifacts.md:58-60` | A strategy can hold a position its rule closed, including into a later stop-out; coupled and signal-mode runs both lose the exit | A / B / C | A | A one-bar event exit with `min_holding_bars = 3` exits at the first eligible bar; the current code never exits | Verified | — |
| AUD-2026-12-03-06 | Major | risk/portfolio | `per_trade_risk` is sized on the decision-bar close/ATR and ignores slippage, fees, and gap risk, so the actual stop loss can exceed the declared fraction | `crates/quantrule-app/src/stages/execution/policy.rs:63-121`; `crates/quantrule-backtest/src/portfolio/config.rs:537-543`; `crates/quantrule-backtest/src/execution/engine/exit.rs:188-193` | A declared risk cap can be exceeded by a price-stop gap or high slippage; the portfolio contract says it cannot | A / B / C | A | A price-stop gap is rejected under the cap; an ATR stop with a next-open gap fills at the guaranteed stop and the realized loss, including fees and entry-equity commissions, stays within the budget; an entry gap is sized at the actual fill | Verified | — |
| AUD-2026-12-03-07 | Major | gateway/transport | The 15-minute transfer deadline is not applied on the official `/api/v1` base because the proxy rewrites the URI before matching the deadline table | `crates/quantrule-gateway/src/server/proxy/mod.rs:30-49,53-60`; `proxy/data.rs:53-63`; `proxy/model.rs:52-63`; `docs/architecture/http-api.md:109-111`; `crates/quantrule-gateway/src/server/tests.rs:7-60` | A large upload, download, or model compute can fail with `503 service.unavailable` after 30 seconds on the client's documented base | A / B / C | A | A mock upstream that sleeps 31 seconds succeeds on `/api/v1/model/compute`; the existing test covers only the unprefixed path | Verified | — |
| AUD-2026-12-03-08 | Major | runtime/transport | The internal HTTP client caps every collected body at 8 MiB, rejecting valid signal artifacts that the contract allows to exceed 64 MiB | `crates/quantrule-runtime/src/client/http.rs:23-26,299-307,489-508`; `crates/quantrule-runtime/src/client.rs:434-448`; `docs/config/2026-11-22/signal-artifact.md:225`; `docs/adr/2026-11-22/1082-research-artifact-layer.md:100` | A valid >8 MiB signal artifact returns `ClientError::InvalidResponse` during model/backtest resolution; the signal was already registered | A / B / C | A + B | A synthetic >8 MiB and >64 MiB signal artifact resolves through `HttpServiceClient`; the current call fails | Verified | — |
| AUD-2026-12-03-09 | Major | data/retention | Dataset erase removes only the source object; derived ladder objects survive, and cached ladder bytes are served without a hash check | `crates/quantrule-data-service/src/routes/datasets.rs:391-410`; `routes/mod.rs:238-283`; `routes/inspect.rs:51-73`; `routes/mod.rs:183-192`; `docs/architecture/history-retention.md:31-33` | An erased dataset leaves derived candle data; a corrupt cache is served as a valid ladder with an ETag over the corrupt bytes | A / B / C | A + B | Archive and erase a dataset after a ladder read; the ladder key is gone or the contract says it is retained; a corrupt ladder cache is refused | Verified | [AUD-2026-11-30-32](../2026-11-30/whole-project-audit.md) |
| AUD-2026-12-03-10 | Major | governance/records | The audit, release, plan, refactor, and quant records do not share one definition of “closed”; the gates accept `Fixed` as closure and reject the `Open` status the workflow requires | `docs/workflows/audit-workflow.md:27,102-107`; `crates/quantrule-governance/src/checks/audit_backlog.rs:30-38,87-98`; `crates/quantrule-governance/src/checks/release_audit.rs:90-94,110-115`; `docs/releases/2026-12-02/v1.8.0.md:16,57-58`; `docs/execution-plans/2026-11-29/whole-project-audit-remediation.md:3,328`; `docs/refactors/2026-11-29/whole-project-refactor.md:4`; `docs/execution-plans/2026-11-30/refactor-followups.md:158` | The release claims audit closure while 74 findings are `Fixed`, not `Verified`; the 11-29 plan is `In Progress`; the refactor assessment is `Verified` while its verifier row is `Pending`; Stage 1 cannot publish an `Open` Critical/Major | A / B / C | A | An `Open` draft passes `audit-backlog`; a `Fixed` Critical fails `release-audit`; every release audit status is `Verified` or a dated human `Won't fix`; the plan/refactor statuses agree | Verified | [v1.8.0 note](../../releases/2026-12-02/v1.8.0.md) |
| AUD-2026-12-03-11 | Major | docs/workflow | `AGENTS.md` still defines an improvement run as the retired v2 local folder, while the current contract is the v3 evidence-service record | `AGENTS.md:368-374,995-1000`; `docs/workflows/run-contract.md:4-6,25-31`; `docs/workflows/README.md:182` | Agents following the normative entry point write evidence in a format the current service does not own | A / B | A | `AGENTS.md` names the v3 `research.improvement_runs` record, or marks the local folder historical v2; the doc check passes | Verified | [run-contract](../../workflows/run-contract.md) |
| AUD-2026-12-03-12 | Major | model/registry | Published event semantics still differ from the registry or the implemented predicate in four active rows | `docs/registry/indicators.json:2188,2252-2270,3980`; `crates/quantrule-model/src/events/compression.rs:400-419`; `crates/quantrule-model/src/events/extended/vwap.rs:61-80`; `crates/quantrule-model/src/events/extended/signals.rs:487-514`; `crates/quantrule-model/src/events/extended/profile.rs:189-205` | A researcher implementing the registry gets a different event set; `gap_fade` publishes a continuation; `profile_concentration` emits on equality | A / B / C | A + C | Each row has a value fixture: compression uses `context_code=2`; VWAP break names its two-close predicate or emits on one close; gap fade is gap-against-body; concentration emits only on a strict crossing | Verified | [AUD-2026-11-30-38](../2026-11-30/whole-project-audit.md) |
| AUD-2026-12-03-13 | Major | model/session | A contiguous session boundary is invisible: session open/close are not emitted and the range comparison still uses the prior session | `crates/quantrule-model/src/events/session.rs:59-64,66-96,134-141`; `crates/quantrule-model/src/sessions.rs:170-181`; [AUD-2026-11-30-36](../2026-11-30/whole-project-audit.md) | 24/7 UTC and contiguous session data miss boundary context and can emit false range expansion/contraction | A / B / C | A | A two-day contiguous UTC fixture emits the boundary events (or the contract says they do not apply) and emits no cross-session range event | Verified | [AUD-2026-11-30-36](../2026-11-30/whole-project-audit.md) |
| AUD-2026-12-03-14 | Major | model/structure | `level.structure_break`, `level.bos`, and `level.choch` compare the previous close against the previous bar's pivot level, not the current pivot level named by the registry | `crates/quantrule-model/src/events/extended/levels.rs:143-235`; `docs/registry/indicators.md:143,203-204` | False negatives and false positives on pivot-confirmation bars; a strategy can condition on these context events | A / B / C | A | A confirmation fixture with the previous close between the old and new pivot level emits the break/BOS event; the current code does not | Verified | — |
| AUD-2026-12-03-15 | Major | model/panel | Panel divergence skips a pivot whose timestamp is absent from the common panel and compares the next pivot with the one before it, not a consecutive pivot | `crates/quantrule-model/src/events/panel.rs:63-89` | False `divergence.rs_*`, `divergence.lead_lag_*`, and `divergence.breadth_*` events for instruments with different sessions, gaps, or listing histories | A / B / C | A | Three confirmed pivots with the middle timestamp removed; no divergence is emitted; the current code compares the outer pivots | Verified | — |
| AUD-2026-12-03-16 | Major | model/provenance | `effective_json` is labeled `quantrule.model/v4` but is not parseable as a v4 config: it omits `defaults`, writes root `structure_scale`, and writes MACD keys the parser rejects | `crates/quantrule-app/src/config/model_v4.rs:23-34,71-81,354-368,705-795` | `result.json` and provenance carry a model config a verifier cannot reload; the effective configuration is not reproducible from the artifact | A / B / C | A | `parse_v4(&effective_json(&config))` round-trips; a unit test fails on the current tree | Verified | — |
| AUD-2026-12-03-17 | Major | browser/state | Browser local state is not uniformly cleared on a profile switch, and stage event/explain reads are not guarded against a later selection | `apps/web/src/lib/OverviewPanel.svelte:14-35`; `InspectPanel.svelte:53-67,97-118`; `stages.svelte.ts:298-315,392-445`; `RunsPanel.svelte:50-63,153-167`; `profileScope.svelte.ts:28-37`; `docs/architecture/client.md:83-94` | A slow A response can repopulate B's Overview/Programme/Inspect/Config view; stage A's events can render under stage B; bulk archive can target A's IDs under B | A / B / C | A | Deferred A/B Playwright tests for each panel keep B selected and post no A ID; stage event/explain unit tests drop A after `select(B)` | Verified | — |
| AUD-2026-12-03-18 | Minor | shell/contract | The shell caps `run trades --limit` at 200 while the contract, server, and browser allow 1000 | `contracts/client-surface.json` (`run trades` `max: 1000`); `crates/quantrule-shell/src/command/parse/mod.rs:412-421`; `crates/quantrule-evidence-service/src/routes/runs/trades.rs:17-19`; `apps/web/src/lib/RunTrades.svelte:74-79` | The agent-facing client cannot read trades 201–1000 that the browser can read | A / B | A | `run trades … --limit 500` parses and reaches the gateway; a parser test asserts `Some(500)` | Verified | — |
| AUD-2026-12-03-19 | Minor | data/config | Config upload accepts a pack of the wrong kind and catalogs the config as valid; run submit rejects it later | `crates/quantrule-data-service/src/configs/references.rs:35-64`; `crates/quantrule-data-service/src/routes/configs.rs:50-66`; `crates/quantrule-api/src/research.rs:167-176` | The catalog advertises a valid config that cannot be submitted; the error is delayed from upload to run submission | A / B | A | A frozen portfolio pack assigned to `strategy_pack` returns `config.invalid` at upload; a correct strategy pack passes | Verified | — |
| AUD-2026-12-03-20 | Minor | data/ladder | `LadderSummary::push` records gap state and advances `last_timestamp` before the writer validates the row, so a rejected row mutates the summary | `crates/quantrule-data/src/ladder.rs:217-238`; `crates/quantrule-data/src/ladder.rs:52-139` | A failed push leaves a gap/missing count and a timestamp that later rows inherit; the public `Result` API is not failure-atomic | A / B | A | A valid minute 0, an invalid OHLC row at minute 10, then minutes 1–4; the summary stays `gaps=0` and the M5 bar is complete | Verified | — |
| AUD-2026-12-03-21 | Minor | data/errors | Spool and ingest I/O failures are mapped to `400 dataset.invalid` instead of a server error | `crates/quantrule-data-service/src/routes/datasets.rs:40-95`; `crates/quantrule-data-service/src/ingest.rs:34-35,144-147`; `crates/quantrule-data-service/src/upload.rs:21-30` | A disk/read failure tells the client to repair a valid file and hides an operational fault | A / B | A | A request body that yields an `io::Error` returns `500 internal`; a malformed CSV still returns `400 dataset.invalid` | Verified | — |
| AUD-2026-12-03-22 | Minor | deploy/TLS | The etcd client leaf is issued with `serverAuth,clientAuth`; `deploy/v3/pki/README.md` documents it as `clientAuth` | `tools/pki.sh:151-157`; `deploy/v3/pki/README.md:24` | The Patroni client certificate can impersonate an etcd server, and the PKI contract and code disagree | A / B | A | `openssl x509 -text` on a regenerated client leaf shows only `TLS Web Client Authentication`; the README matches | Verified | — |
| AUD-2026-12-03-23 | Minor | gate/docs | `docs/workflows/change-scope.md` says `full` includes the full web suite and that all `docs/**` are docs-only, but `tools/gate.sh` full skips the web suite and the classifier special-cases `docs/registry/indicators.json` as full | `docs/workflows/change-scope.md:23-28,41-44`; `tools/gate.sh:58-64,74-85`; `crates/quantrule-governance/src/gate.rs:223-235` | A developer can run the documented full gate and believe the browser suite ran; the registry path table is stale | A / B | A | `tools/gate.sh` full runs the web suite, or the doc says it does not; the path table lists the compiled registry | Verified | — |
| AUD-2026-12-03-24 | Minor | release/checker | The supply-chain baseline is the never-released version `v1.5.10`; the tags jump from `v1.5.2` to `v1.6.0` | `docs/releases/README.md:238-239`; `docs/releases/checker.md:8,14`; `crates/quantrule-governance/src/checks/releases/mod.rs:23`; `git tag --list 'v1.5.*'` | A future `v1.5.x` tag would be exempt from the supply-chain fields; the boundary is not resolvable from the tag history | A / B | A | The boundary is `v1.6.0`, or the sentinel is documented; a `v1.5.3` fixture is not exempt | Verified | — |
| AUD-2026-12-03-25 | Minor | docs/client | `client-conformance.md` says the conformance test loops 78 `ViewSpec` entries; the contract and test have 107 views | `docs/architecture/client-conformance.md:20`; `apps/web/src/lib/conformance.test.ts:116`; `contracts/client-surface.json` | A current architecture evidence page understates browser coverage by 29 views | A | A | The prose says 107; a checker or test compares the count | Verified | — |
| AUD-2026-12-03-26 | Minor | docs/test-tiers | ADR-13 (`Accepted`) and `characteristics.md` define three test tiers; `AGENTS.md` and `tools/test_tiers.sh` define five | `docs/adr/2026-11-14/13-three-tier-testing.md:1-23`; `docs/architecture/characteristics.md:45-50`; `AGENTS.md:165`; `tools/test_tiers.sh:2-8` | Reviewers and agents receive two conflicting test contracts | A / B | A | ADR-13 is superseded by a five-tier decision, or the current docs link the three-tier decision consistently | Verified | — |
| AUD-2026-12-03-27 | Minor | docs/links | `reference-topologies.md` links to `registry.md#11-infrastructure-pins`, but `registry.md` has no section 11; the links checker ignores fragments | `docs/config/2026-11-24/reference-topologies.md:241`; `docs/config/2026-11-24/registry.md:15-127`; `crates/quantrule-governance/src/checks/links.rs:95-105` | A reader cannot reach the claimed pin inventory; broken local anchors are invisible to the gate | A / B | A | The link points to an existing section; `check --checker links` fails a broken local fragment | Verified | — |
| AUD-2026-12-03-28 | Minor | records/execution-plan | The v1.8.1 DinD plan is `Verified` while the plan itself says human review is pending; every verification row names `Orchestrator` | `docs/execution-plans/2026-12-03/v1.8.1-dind-lab.md:4,97-110`; `docs/workflows/execution-plan.md:47,124` | A merged plan claims a gate the workflow says has not been met; implementer self-verification is normalized | A / B | A | The plan is `In Review` until a human row passes, or a dated human acceptance row is added | Verified | — |
| AUD-2026-12-03-29 | Minor | backtest/provenance | Coupled strategy provenance records the run config hash as the model source config id; the model bundle's `config_hash` is the model-input hash | `crates/quantrule-app/src/stages/backtest.rs:525-540`; `crates/quantrule-app/src/stages/strategy/artifacts.rs:174-180`; `crates/quantrule-app/src/artifact/model_bundle/bundle.rs:250-269`; `crates/quantrule-backtest-service/src/backtest/worker.rs:702-716` | A verifier cannot tie the strategy decisions to the model artifact from the published provenance; coupled and standalone provenance differ | A / B | A | `strategy/provenance.json` source model config id equals `model/provenance.json` `config_hash`; the worker guard requires that value | Verified | — |
| AUD-2026-12-03-30 | Minor | docs/backtest | The Backtest Workflow's canonical-digest definition omits `metrics.json`; the manual and the manifest include it | `docs/workflows/backtest.md:112-114`; `docs/manual/06-backtest.md:106-113`; `crates/quantrule-service-api/src/manifest.rs:177-200` | A reviewer following the workflow can compute a different digest for the same run | A | A | The workflow lists `metrics.json`; a doc check compares the three lists | Verified | — |
| AUD-2026-12-03-31 | Minor | docs/data | `data-lifecycle.md` defines `data_version` both as a caller-set source/coverage identity and as a service-computed SHA-256 of canonical bytes | `docs/workflows/data-lifecycle.md:54-58,192-204`; `crates/quantrule-app/src/config/data.rs:26-27`; `crates/quantrule-data-service/src/routes/datasets.rs:121-137` | Agents and operators can cite the wrong identity in a manifest; the run digest and the config label are confused | A / B | A | The document names one identity and, if both exist, names the config label separately | Verified | — |

## Critical detail

### AUD-2026-12-03-01 — object deletion can remove live bytes

- **Expected invariant:** An object is deleted only when no live stage, run, or
  recreated record owns it. An erase that cannot delete an object leaves a
  durable pending deletion; a shared object survives one consumer's erase.
- **Observed:** `stage.delete` records every artifact hash of the deleted stage
  in `stage.retention_events` (`crates/quantrule-evidence-service/src/stage/postgres.rs:752-772`).
  The immediate `remove_expiry` correctly skips a hash still referenced by
  another stage (`stage/retention.rs:257-268`), but the deferred
  `object_deletions::sweep_once` reads the same event's `object_keys` and deletes
  every key without checking `artifact_referenced`
  (`crates/quantrule-evidence-service/src/object_deletions.rs:50-64`). A second
  stage that shares the blob then loses its bytes.
- **Run path:** `erase` records only blobs whose `runs.artifacts` count is zero at
  erase time (`crates/quantrule-evidence-service/src/postgres_runs.rs:465-519`).
  A failed or cancelled run can be erased and resubmitted with the same
  content-addressed id before the 60-second sweep; the new run writes the same
  manifest/blob keys, and the old event's sweep deletes them.
- **Stage TTL:** `purge_expired` deletes the stage rows and objects without
  inserting a `stage.retention_events` row (`stage/postgres.rs:822-934`). If the
  object store is unavailable, the rows are gone and no event names the keys;
  the object-deletion sweep cannot retry.
- **Root cause:** The retry sweep treats an erase event as an unconditional key
  list, while the immediate path treats the same keys as reference-checked. The
  event does not record whether a key was shared or actually deleted.
- **Impact:** A live stage's manifest or artifact bytes can disappear, making
  `stage fetch` and `stage_computed` fail for a succeeded stage. A recreated run
  can lose its manifest and blobs. A TTL deletion can leak bytes permanently.
  This is data loss, not a cosmetic retention defect.
- **Options:**
  A. Make the sweep revalidate every key against the live stage/run artifact
  tables and the object's content-addressed references before deleting it.
  B. Record only keys the erase actually owns (unshared at the moment of the
  event) and never enqueue a shared key; delete shared bytes through a
  reference-counted collector.
  C. Add a content-addressed refcount/grace-period collector that serializes
  writes and deletes.
- **Recommendation:** A + B now; C as the long-term owner.
- **Verification:** Create two stages that share one blob; erase one; run
  `object_deletions::sweep_once`; assert the second stage still reads its blob.
  Erase a failed run, resubmit it, run the sweep, and assert the new run's
  manifest and blobs survive. Run `run_cleanup` with a failing object store and
  assert a pending `stage.retention_events` row names the keys. These require a
  disposable Postgres; they were not run in this audit.
- **Links:** [`history-retention.md`](../../architecture/history-retention.md);
  [`cross-database-consistency.md`](../../architecture/cross-database-consistency.md);
  [AUD-2026-11-30-05](../2026-11-30/whole-project-audit.md).

## Major detail

### AUD-2026-12-03-02 — a citation can outlive the stage it cites

- **Expected:** A citation insert either fails when the artifact is gone or the
  delete sees the citation and protects the artifact.
- **Observed:** `stage.delete` and stage/retention take the cross-replica
  `StageGate`; the citation routes also take it, but
  `pg_add_artifact_reference` unconditionally inserts
  (`crates/quantrule-evidence-service/src/stage/postgres_artifact_refs.rs:15-42`).
  The table has no foreign key
  (`migrations/0025_stage_artifact_references.sql:8-18`). Run submission
  validates the stage with `find_by_artifact` before taking the gate
  (`routes/runs.rs:350-442`); a delete can acquire the gate first, remove the
  stage, release, and then the insert succeeds. The data service's artifact
  reference insert already does the correct `SELECT ... FOR UPDATE` and returns
  `NotFound` (`crates/quantrule-data-service/src/artifacts/postgres.rs:152-211`).
- **Impact:** A live run or signal cites a deleted model stage; its provenance
  dangles and a later signal-mode run fails.
- **Options:** A. Check `stage.artifacts` under `FOR UPDATE` and return
  `StageNotFound`. B. Add a foreign key with `ON DELETE RESTRICT` and handle the
  conflict. C. Re-check existence while holding the gate and hold it through the
  run row write.
- **Recommendation:** A + B.
- **Verification:** An interleaving test pauses the citation insert, deletes the
  stage, resumes the insert, and asserts either `stage.not_found` or that the
  stage survives. The current test only adds before delete.
- **Links:** [AUD-2026-11-30-02](../2026-11-30/whole-project-audit.md).

### AUD-2026-12-03-03 — a failed citation release has no retry path

- **Expected:** A release is durable and retried, like the dataset-reference
  tombstone written in the erase transaction.
- **Observed:** `release_unowned_run` releases stage and signal citations with
  direct calls and only `tracing::warn!` on failure
  (`crates/quantrule-evidence-service/src/routes/runs.rs:208-268`); `erase_run`
  does the same (`:747-769`). The erase transaction writes
  `runs.dataset_reference_releases` for the dataset only
  (`postgres_runs.rs:438-452`). `reconcile.rs` registers missing references and
  releases dataset tombstones, but has no stage/signal release sweep
  (`reconcile.rs:29-164`); `releases.rs` is dataset-only (`releases.rs:1-40`).
- **Impact:** A transient stage or data failure leaves a permanent
  `run:<id>`/`signal:<id>` citation; stage delete/TTL and signal-artifact
  collection stay blocked and the operator has no durable retry record.
- **Options:** A. Extend the release log to artifact citations and write a
  tombstone in the consumer delete transaction. B. Add a reconciler that
  releases citations whose `(profile, reference_id)` has no live owner. C. Add a
  synchronous retry queue with a durable item per release.
- **Recommendation:** A + B.
- **Verification:** Inject a failing stage/data release during a failed
  submission and during erase; run the sweep; the citation is gone and the
  stage deletes. The current test suite does not inject a release failure.
- **Links:** [AUD-2026-11-30-04](../2026-11-30/whole-project-audit.md);
  [`history-retention.md`](../../architecture/history-retention.md).

### AUD-2026-12-03-04 — the stage manifest is not term-fenced

- **Expected:** Each attempt writes its own manifest key, and only the winning
  term is read by the finalizer, as the run manifest does
  (`crates/quantrule-service-api/src/manifest.rs:118-126`).
- **Observed:** `StageManifest::key` is `stages/{stage_run_id}/manifest.json`
  with no term (`crates/quantrule-service-api/src/stage.rs:519-523`); the worker
  puts that shared key (`stage/worker.rs:360-374`). A stale attempt that loses
  its lease returns without touching the key, but a terminal `stage_computed`
  failure calls `remove_manifest` (`:198-224`), which deletes the shared key.
  The evidence verifier reads the same key (`stage/verify.rs:90-101`).
- **Impact:** A stale attempt can remove the live attempt's manifest, leaving a
  succeeded stage whose `stage fetch`/verification fails; the comment that a
  stale attempt "must not touch the new owner's key" is false.
- **Options:** A. Add a term to `StageManifest::key`, mirroring
  `RunManifest::term_key`. B. Write each attempt under an attempt directory and
  let the finalizer select the winning term. C. Make cleanup conditional on the
  row's current term.
- **Recommendation:** A.
- **Verification:** A two-attempt lease-steal test writes term 1's manifest,
  claims term 2, and proves term 1's cleanup cannot remove term 2's manifest.
- **Links:** [`stage-surface.md`](../../architecture/stage-surface.md).

### AUD-2026-12-03-05 — `min_holding_bars` forgets a one-shot exit

- **Expected:** The contract says a strategy exit "must wait" for the minimum
  (`crates/quantrule-backtest/src/portfolio/config.rs:545-549`) and the research
  artifacts doc calls it a "delay".
- **Observed:** `enforce_min_holding` returns `Decision::Hold` when the exit
  arrives too early (`crates/quantrule-app/src/stages/execution/policy.rs:124-134`).
  The coupled runner applies it to one bar's decision and keeps no pending
  exit (`crates/quantrule-app/src/stages/backtest.rs:410-426`). If the exit
  condition is true on only one bar, it is discarded; the position remains open
  until a later event or stop. The unit test only checks the helper's immediate
  return, not the next bar.
- **Impact:** A strategy can hold a position its rule closed, including into a
  later stop-out. Both coupled and signal-mode runs lose the exit. This is a
  strategy behavior change and needs the Quant roles.
- **Options:** A. Latch the first exit and execute it at the first eligible bar.
  B. Change the contract to say "suppresses" and record that a one-shot exit is
  intentionally lost. C. Reject a pack that combines one-shot exits with a
  nonzero minimum.
- **Recommendation:** A.
- **Verification:** A one-bar event exit with `min_holding_bars = 3` exits at
  the first eligible bar; the current code never exits.
- **Links:** [`research-artifacts.md`](../../architecture/research-artifacts.md).

### AUD-2026-12-03-06 — the per-trade risk cap is not a worst-case cap

- **Expected:** The portfolio contract says `per_trade_risk` caps the entry so
  the stop loss "cannot exceed this fraction"
  (`crates/quantrule-backtest/src/portfolio/config.rs:537-543`), including the
  actual fill and the documented gap convention.
- **Observed:** `cap_entry_quantity` computes `equity * per_trade_risk / distance`
  where `distance` is the decision-bar ATR multiple or `|close - price|`
  (`crates/quantrule-app/src/stages/execution/policy.rs:63-121`). Stop and target
  fills apply slippage (`crates/quantrule-backtest/src/execution/engine/exit.rs:188-193`);
  a price stop can gap. Fees and commission add to the loss. The actual
  worst-case loss per unit is larger than `distance`.
- **Impact:** A position can lose more than the declared per-trade risk; a
  price-stop gap can exceed it materially. The path is reachable through a
  signal artifact with a price stop and through ATR stops with nonzero slippage.
- **Options:** A. Size on the worst-case fill including slippage, fees, and the
  gap convention. B. Reject a price stop when the cap is enabled and the gap
  cannot be bounded. C. Rename the field to an approximate target and document
  the divergence.
- **Recommendation:** A + B.
- **Verification:** A price-stop fixture with a next-open gap and
  `per_trade_risk` enabled is rejected with `unbounded_price_stop`. An ATR-stop
  fixture with a next-open gap fills at the guaranteed stop; the realized loss,
  including fees and commission, stays within the budget. Both commissions are
  charged on the position's entry equity, so a favorable mark before the stop
  cannot enlarge the exit commission. An entry gap is sized on the actual fill
  and also stays within the budget.
- **Links:** —.

### AUD-2026-12-03-07 — the transfer deadline is bypassed by `/api/v1`

- **Expected:** A candle download, artifact download, dataset upload, model
  compute, signal create, or signal-byte download gets the 15-minute transfer
  deadline (`docs/architecture/http-api.md:109-111`).
- **Observed:** `proxy_deadline` matches unprefixed paths such as
  `/catalog/datasets` and `/model/compute`
  (`crates/quantrule-gateway/src/server/proxy/mod.rs:30-49`). The data and model
  proxies replace the forwarded URI with `OriginalUri`, which is
  `/api/v1/...` on the documented client base
  (`proxy/data.rs:53-63`; `proxy/model.rs:52-63`). `forward_upstream` then calls
  `proxy_deadline` on the rewritten path, so the long routes get the 30-second
  default. The test only covers unprefixed paths
  (`crates/quantrule-gateway/src/server/tests.rs:7-60`).
- **Impact:** Large uploads, downloads, and model computes fail after 30 seconds
  with `503 service.unavailable` for the clients that use `/api/v1`, while the
  unprefixed route works.
- **Options:** A. Normalize `/api/v1` before matching, or match the path suffix.
  B. Move the deadline decision into the route table so the nested path is known.
  C. Raise the global timeout (not sufficient).
- **Recommendation:** A + B.
- **Verification:** A mock upstream that sleeps 31 seconds succeeds on
  `/api/v1/model/compute` and `/api/v1/catalog/datasets`; the same test on the
  unprefixed path already passes.
- **Links:** [`http-api.md`](../../architecture/http-api.md).

### AUD-2026-12-03-08 — the internal client caps a valid signal at 8 MiB

- **Expected:** A signal artifact is a content-addressed object; the 64 MiB HTTP
  request cap does not apply to its stored bytes, and a stored signal may exceed
  64 MiB (`docs/config/2026-11-22/signal-artifact.md:225`;
  `docs/adr/2026-11-22/1082-research-artifact-layer.md:100`).
- **Observed:** `MAX_INTERNAL_BODY` is 8 MiB
  (`crates/quantrule-runtime/src/client/http.rs:23-26`); every collected
  response is wrapped in `Limited` (`:299-307`), including `get_bytes`
  (`:489-508`). `signal_bytes` uses `get_bytes` for the full artifact
  (`crates/quantrule-runtime/src/client.rs:434-448`). A signal above 8 MiB
  returns `ClientError::InvalidResponse` after it was registered.
- **Impact:** A valid v5 signal run fails during model/backtest resolution; the
  catalog row and object are valid but the consumer cannot read the bytes.
- **Options:** A. Give `get_bytes` a separate, larger limit from the typed JSON
  limit. B. Stream the object instead of collecting it. C. Raise the cap to 64
  MiB and keep the typed cap at 8 MiB.
- **Recommendation:** A + B.
- **Verification:** A synthetic >8 MiB and a >64 MiB signal artifact resolve
  through `HttpServiceClient`; the current call fails with `InvalidResponse`.
- **Links:** [`signal-artifact.md`](../../config/2026-11-22/signal-artifact.md).

### AUD-2026-12-03-09 — the ladder cache is outside erase and verification

- **Expected:** An erased dataset removes its bytes, including derived ladder
  objects (`docs/architecture/history-retention.md:31-33`), and a cached ladder
  is verified before it is served, as dataset bytes are
  (`crates/quantrule-data-service/src/routes/mod.rs:183-192`).
- **Observed:** Dataset erase deletes only `outcome.record.object_key`
  (`crates/quantrule-data-service/src/routes/datasets.rs:391-410`;
  `routes/mod.rs:238-283`). Ladders are stored under
  `ladder/{data_version_hex}/full/{code}` (`routes/inspect.rs:51-73`) and are
  never deleted. A ladder read that loaded the dataset before erase can write a
  ladder after erase. The cached bytes are returned without a hash check
  (`routes/inspect.rs:56-66`).
- **Impact:** An erased dataset leaves derived candle data; a corrupt or
  replaced cache object is served with a 200 and an ETag over the corrupt bytes.
- **Options:** A. Include the derived ladder keys in the erase scope and
  tombstone. B. Key the ladder by a derivation version and hash, and verify it
  before serving. C. Recompute the ladder when the cache is not verifiable.
- **Recommendation:** A + B.
- **Verification:** Upload, read a ladder, archive, erase; the ladder key is
  gone or the contract says it is retained. A corrupt ladder cache is refused.
- **Links:** [`history-retention.md`](../../architecture/history-retention.md);
  [AUD-2026-11-30-32](../2026-11-30/whole-project-audit.md).

### AUD-2026-12-03-10 — “closed” means different things in the records

- **Expected:** The Audit Workflow says a Critical/Major finding is `Verified`
  or a dated human `Won't fix`; Stage 1 publishes findings `Open`; `Fixed` is
  explicitly not `Verified` (`docs/workflows/audit-workflow.md:27,99-107`).
- **Observed:**
  - The v1.8.0 note says the 43 findings are `Fixed`, the 75 are "closed
    (74 Fixed, 1 Verified)", and "no finding is open"
    (`docs/releases/2026-12-02/v1.8.0.md:16,57-58`).
  - The 2026-11-30 audit says no finding is independently `Verified`
    (`docs/audits/2026-11-30/whole-project-audit.md:5-7`).
  - The 2026-11-29 remediation plan is still `In Progress` with 43 `Pending`
    rows (`docs/execution-plans/2026-11-29/whole-project-audit-remediation.md:3,328`).
  - The 2026-11-29 refactor assessment marks REF-04/05/07 `Verified` while the
    independent V15 row is `Pending`
    (`docs/refactors/2026-11-29/whole-project-refactor.md:4`;
    `docs/execution-plans/2026-11-30/refactor-followups.md:158`).
  - The v1.8.0 note admits the Quant validation was a "sequential pass by the
    implementing agent; independent review not claimed"
    (`docs/releases/2026-12-02/v1.8.0.md:58`); the plan's V18–V20 reviewers are
    `Implementer (self-check)`.
  - `audit-backlog` fails only `Open` (`crates/quantrule-governance/src/checks/audit_backlog.rs:30-38`);
    `release-audit` treats `Fixed` as not open
    (`crates/quantrule-governance/src/checks/release_audit.rs:90-115`).
  - A fixture with a Critical `Fixed` and `Status: Released` passes
    `release-audit`; a Critical `Triaged` fails. The Stage 1 document with an
    `Open` Major fails `audit-backlog`.
- **Impact:** The release's “audit closure” is not the workflow's closure; 74
  findings and the model behavior changes have no independent verification, and
  the next release can repeat the claim. Stage 1 cannot be published with the
  status the workflow requires.
- **Options:** A. Define one state machine: `Open` is a draft ignored by the
  gate; `Triaged`/`Planned` after plan approval; `Fixed`; release requires
  `Verified` or dated human `Won't fix`; update both checkers and the records.
  B. Keep the gates and change the workflow to accept `Fixed`; the human records
  the residual risk. C. Run the Improvement Verifier and independent Quant
  Validator now, then reconcile the plan/refactor/release records.
- **Recommendation:** A + C.
- **Verification:** An `Open` Stage 1 audit passes `audit-backlog`; a `Fixed`
  Critical fails `release-audit`; every release audit status is `Verified` or a
  dated `Won't fix`; the 11-29 plan is `Superseded` and the refactor V15 is
  closed.
- **Links:** [`audit-workflow.md`](../../workflows/audit-workflow.md);
  [`v1.8.0.md`](../../releases/2026-12-02/v1.8.0.md);
  [2026-11-29 plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md);
  [2026-11-29 refactor](../../refactors/2026-11-29/whole-project-refactor.md).

### AUD-2026-12-03-11 — `AGENTS.md` still defines the v2 run record

- **Expected:** The normative entry point names the current v3
  `research.improvement_runs` record, or explicitly labels the local folder
  historical v2.
- **Observed:** `AGENTS.md:368-374` says an improvement run is a dated folder
  under `data/improvement/...` with `manifest.json`, `config/`, `artifacts/`,
  `results.json`, `review.md`, and `decision.md`; `:995-1000` repeats that the
  run store records under the same folder. The current run contract says
  `quantrule.improvement-run/v3` is current and v2 is historical, and the v3
  record is a profile-scoped evidence-service table
  (`docs/workflows/run-contract.md:4-6,25-31`); the record map labels the local
  path “historical v2” (`docs/workflows/README.md:182`).
- **Impact:** An agent following AGENTS writes evidence in a format the current
  service does not own; the audit/plan records and the actual research memory
  diverge.
- **Options:** A. Update AGENTS to the v3 record and retain one sentence that
  the local folder is historical v2. B. If the folder is still required as an
  export, document it as an export of v3, not the record itself.
- **Recommendation:** A.
- **Verification:** `AGENTS.md` and `run-contract.md` name the same record; a
  docs check catches a `data/improvement` “current” claim.
- **Links:** [`run-contract.md`](../../workflows/run-contract.md).

### AUD-2026-12-03-12 — four published events still disagree with their contract

- **Expected:** The registry `formula` is the exact arithmetic condition that
  emits the event (`docs/registry/README.md:76`).
- **Observed:**
  - `signal.compression_range` says "the context coiling code (range <=
    coiling_atr*ATR)" (`docs/registry/indicators.json:2188`), but the code uses
    `context_code == COILING_CODE`, where coiling is `ATR14 < SMA20(ATR14)` and
    `RVOL20 < 1` (`crates/quantrule-model/src/events/compression.rs:400-419`;
    `crates/quantrule-model/src/context.rs:18-19`). `coiling_atr` is not a
    parameter anywhere.
  - `level.vwap_break` says a close that clears VWAP by the break distance
    (`docs/registry/indicators.md:86`), but the code requires the previous close
    to be beyond the band too (`crates/quantrule-model/src/events/extended/vwap.rs:61-80`).
  - `signal.gap_fade` says a gap against the close direction
    (`docs/registry/indicators.md:182`), but a gap down with a red body is
    emitted as a fade (`crates/quantrule-model/src/events/extended/signals.rs:487-514`);
    that is the continuation mirror.
  - `signal.profile_concentration` says `cross_up/cross_down(CO, 0.5)`
    (`docs/registry/indicators.md:104`), but equality at 0.5 emits an event
    because `signum(0)` differs from `signum(+0.1)`
    (`crates/quantrule-model/src/events/extended/profile.rs:189-205`).
- **Impact:** A researcher or strategy implementing the registry gets a
  different event set; `gap_fade` publishes a continuation; equality publishes
  a direction that is not a cross. The compression mismatch is the same class
  as the prior `Fixed` finding [AUD-2026-11-30-38](../2026-11-30/whole-project-audit.md).
- **Options:** A. Correct the registry/matrix to the implemented predicate for
  rows where the code is intended; B. change the detector where the registry
  semantics are intended (model behavior; Quant roles); C. add a generated
  formula table and a checker so a prose formula cannot drift silently.
- **Recommendation:** A + C, with the Quant roles deciding the VWAP and gap
  semantics.
- **Verification:** One value fixture per row; the four rows assert the chosen
  semantics and the registry names the real predicate.
- **Links:** [AUD-2026-11-30-38](../2026-11-30/whole-project-audit.md).

### AUD-2026-12-03-13 — a contiguous session boundary is not a boundary

- **Expected:** A new session at `session_age == 0` starts a new range
  comparison; the prior session's range is never reused across the boundary.
- **Observed:** `session_open` requires `inside && !previous_inside` and
  `session_close` requires `!inside && previous_inside`
  (`crates/quantrule-model/src/events/session.rs:59-96`). When the first bar of
  a new session directly follows the last bar of the prior session,
  `previous_inside` is true, so no open/close is emitted. The range comparison
  uses `session_range_atr[bar-1]` whenever `previous_inside`, even though
  `last_inside_range` was cleared at `session_age == 0`
  (`:134-141`; `sessions.rs:170-181`). A 24/7 UTC session resets daily, so every
  midnight is this case.
- **Impact:** Missing session boundary context and false range
  expansion/contraction on session-only or contiguous data. This is the
  remaining half of [AUD-2026-11-30-36](../2026-11-30/whole-project-audit.md).
- **Options:** A. Use `session_age == 0` as the boundary and reset
  `previous_inside`/the comparison state. B. Publish an explicit session
  boundary reading and consume it. C. Document that a contiguous 24/7 session
  has no boundary and remove the reset.
- **Recommendation:** A.
- **Verification:** A two-day contiguous UTC fixture emits the boundary events
  (or the contract says they do not apply) and emits no cross-session range
  event.
- **Links:** [AUD-2026-11-30-36](../2026-11-30/whole-project-audit.md).

### AUD-2026-12-03-14 — structure breaks use the prior pivot level

- **Expected:** `C > last_pivot_high[t]` and `C_prev <= last_pivot_high[t]` for
  a break, as the registry formula says
  (`docs/registry/indicators.md:143,203-204`).
- **Observed:** The code reads `high = last_pivot_high[bar]` but compares
  `previous_close` with `previous_high = last_pivot_high[bar - 1]`
  (`crates/quantrule-model/src/events/extended/levels.rs:143-235`). On a bar
  that confirms a new pivot, the previous close is compared with the old level,
  not the level the current close is breaking.
- **Impact:** False negatives and false positives for
  `level.structure_break`, `level.bos`, and `level.choch` on pivot-confirmation
  bars. A strategy can condition on these context events.
- **Options:** A. Compare the previous close with the current pivot level. B.
  Change the registry to the prior-level semantics. C. Add a value fixture and
  a generated formula check.
- **Recommendation:** A + C.
- **Verification:** A confirmation fixture with the previous close between the
  old and new pivot level emits the break/BOS event; the current code does not.
- **Links:** —.

### AUD-2026-12-03-15 — panel divergence skips a missing timestamp, not the pivot

- **Expected:** A pivot whose panel value is unavailable breaks the consecutive
  comparison, exactly as a missing middle reading does.
- **Observed:** `events/panel.rs` finds the pivot timestamp in the common panel
  and `continue`s when the timestamp is absent (`:65-89`). The `previous_high` /
  `previous_low` state is not updated on that path, so the next common-timestamp
  pivot is compared with the pivot before the missing one. The comment at
  `:76-79` says the state is remembered for a missing reading; the timestamp
  path was not covered.
- **Impact:** False `divergence.rs_*`, `divergence.lead_lag_*`, and
  `divergence.breadth_*` events for instruments with different sessions, gaps,
  or listing histories.
- **Options:** A. Clear the previous pivot state when the timestamp is absent.
  B. Require both pivots to be present in the common panel. C. Document the
  outer-pivot comparison as intentional.
- **Recommendation:** A.
- **Verification:** Three confirmed pivots at bars 5/15/25 with the middle
  timestamp removed; no divergence is emitted. The current code compares 5 and
  25.
- **Links:** —.

### AUD-2026-12-03-16 — `effective_json` is not a valid v4 config

- **Expected:** The model config serialized into `result.json` and provenance
  is parseable by the same parser that accepts the input, or it carries a
  different schema and a documented replay path.
- **Observed:** `parse_v4` allows only `schema`, `defaults`, `timeframes`, and
  `structure`, and requires `defaults`
  (`crates/quantrule-app/src/config/model_v4.rs:23-34`); the structure scale is
  read from `structure.scale` (`:71-81`). `effective_json` writes
  `schema`, root `structure_scale`, and `timeframes`, with no `defaults`
  (`:705-795`). It also writes `macd_line_signal_cross`,
  `macd_histogram_slope_flip`, and `macd_zero_cross` under `signal`, while
  `v4_signal` accepts a `macd` object (`:354-368`).
- **Impact:** The published effective configuration cannot reconstruct or replay
  the model; a verifier that reloads it fails. This is a provenance defect, not
  a change to the computed readings.
- **Options:** A. Make `effective_json` round-trip through `parse_v4`. B. Emit a
  separate `quantrule.model-effective/v1` document with its own replay path.
  C. Add a round-trip test and a schema check.
- **Recommendation:** A + C.
- **Verification:** `parse_v4(&effective_json(&config))` succeeds for a fixture
  with MACD, structure scale, and a timeframe ladder.
- **Links:** —.

### AUD-2026-12-03-17 — browser state is not profile/selection guarded

- **Expected:** A read started under profile A is dropped when B is active, and
  a stage event/explain read is dropped when another stage is selected
  (`docs/architecture/client.md:83-94`).
- **Observed:**
  - `OverviewPanel` clears data then awaits `fetchOverview()` with no
    profile/generation check (`apps/web/src/lib/OverviewPanel.svelte:14-35`);
    `ProgrammePanel` and `InspectPanel` use the same pattern
    (`ProgrammePanel.svelte:13-34`; `InspectPanel.svelte:53-67,97-118`).
  - `ConfigsPanel` clears `selected` but not `inspected` on a profile change;
    `inspect()` assigns the response unconditionally
    (`ConfigsPanel.svelte:108-131`).
  - `stages.svelte.ts::select` resets event/explain fields but does not bump
    `generation`; `loadEvents`/`explain` check only `generation`, not the
    selected stage id (`stages.svelte.ts:298-315,392-445,529-577`).
  - `RunsPanel` keeps local `filters`, `selected`, `baselineId`, and
    `comparison` across a profile switch; `archiveSelected` can post A's IDs
    under B (`RunsPanel.svelte:50-63,153-167`).
- **Impact:** A slow A response can repopulate B's Overview/Programme/Inspect/
  Config view; stage A's events/explanation can render under stage B; a bulk
  archive can target A's IDs under B. Profiles are organisational, not a
  security boundary, but the documented isolation promise is false.
- **Options:** A. Add a captured-profile/generation guard to every panel read and
  clear every local panel state in the central profile-scope reset. B. Move the
  panel data into the shared stores that already carry generation counters.
  C. Add deferred A/B Playwright cases for each panel and stage.
- **Recommendation:** A + C.
- **Verification:** Deferred A/B Playwright tests keep B selected and post no A
  ID; stage event/explain unit tests drop A after `select(B)`.
- **Links:** [`client.md`](../../architecture/client.md);
  [`10-gui-reference.md`](../../manual/10-gui-reference.md).

## Minor detail

| ID | Observed | Expected | Verification |
|---|---|---|---|
| AUD-2026-12-03-18 | `run trades --limit 500` is rejected by the shell at 200; the contract, server, and browser allow 1000 | The shell honors the contract's 1000 | A parser test returns 500 and the HTTP fixture reaches the gateway |
| AUD-2026-12-03-19 | A frozen portfolio pack assigned to `strategy_pack` is cataloged valid, then rejected at run submit | Upload rejects wrong-kind pack references | A `configs_v5` test returns `config.invalid` |
| AUD-2026-12-03-20 | A rejected ladder row still increments `gaps`/`missing` and advances `last_timestamp` | A rejected push leaves the summary unchanged | A valid minute 0, an invalid row at 10, then 1–4; `gaps=0` and the M5 bar is complete |
| AUD-2026-12-03-21 | Spool/ingest I/O failures return `400 dataset.invalid` | Storage/read failures return `500 internal` | A body yielding `io::Error` returns 500; a malformed CSV still returns 400 |
| AUD-2026-12-03-22 | The etcd client leaf has `serverAuth,clientAuth`; the PKI README says `clientAuth` | The client leaf is client-auth only, or the README records dual use | `openssl x509 -text` on a regenerated leaf; the README matches |
| AUD-2026-12-03-23 | `full` says it runs the web suite but `tools/gate.sh` full does not; the path table omits the compiled registry | The doc and script agree | `tools/gate.sh` full runs Bun, or the doc says it does not; the table lists the registry |
| AUD-2026-12-03-24 | The supply-chain baseline is `v1.5.10`, which is not a tag | The boundary is a released version or a documented sentinel | `git tag --list 'v1.5.*'`; a `v1.5.3` fixture is not exempt |
| AUD-2026-12-03-25 | `client-conformance.md` says 78 views; the contract/test have 107 | The prose says 107 | `jq '.views|length' contracts/client-surface.json`; the prose matches |
| AUD-2026-12-03-26 | ADR-13 and `characteristics.md` say three tiers; AGENTS and `test_tiers.sh` say five | One current decision | A five-tier ADR supersedes ADR-13, or the docs link the three-tier decision consistently |
| AUD-2026-12-03-27 | `reference-topologies.md` links to `registry.md#11-infrastructure-pins`, but the heading does not exist; the links checker ignores fragments | The anchor resolves and the checker validates fragments | `rg '^## ' docs/config/2026-11-24/registry.md`; a broken-anchor fixture fails `check --checker links` |
| AUD-2026-12-03-28 | The v1.8.1 plan is `Verified` while the plan says human review is pending; all rows are Orchestrator | `In Review` until a human row passes | The plan status and a human reviewer row |
| AUD-2026-12-03-29 | Coupled strategy provenance records the run config hash as the model source config id; the model bundle's `config_hash` is the model-input hash | The source config id equals the model bundle's `config_hash` | Compare `strategy/provenance.json` and `model/provenance.json` after a coupled run |
| AUD-2026-12-03-30 | The Backtest Workflow digest list omits `metrics.json`; the manual and manifest include it | The workflow lists every `metrics.json` | A doc check compares the three lists |
| AUD-2026-12-03-31 | `data-lifecycle.md` defines `data_version` as a caller label and as a canonical byte hash | One definition, with a separate label if both exist | `sed -n '54,58p;192,204p' docs/workflows/data-lifecycle.md` |

## Limitations and unexamined areas

- The composed tier, HA tier, live Postgres, RabbitMQ, TLS/host tests, and the
  39 ignored Rust tests were not run. The Critical retention finding is
  code-read; its regression test needs a disposable Postgres and was not
  executed. The Stage 3 verification must run it.
- The browser suite was run against mocked network responses, not a live
  gateway. The profile/selection races are static findings with proposed
  deferred-response tests; the visible stale render is timing-dependent.
- The model and strategy findings were code-read and test-read, not re-run
  through a backtest. They change published behavior and require the Quant
  Researcher, Quant Developer, and Quant Validator before implementation.
- No Windows runtime was available. The audit host is Linux. The `run trades`
  limit and browser findings are platform-independent.
- The audit is a sequential AI pass, not an independent human review. The area
  passes were delegated to separate agent sessions; every included finding was
  re-read by the orchestrator, but the sessions are not independent model
  judgments.
- At Stage 1 publication the findings were `Open`, as the Audit Workflow
  requires. The Planner re-read all 31 at `2a43a789`, found none stale or
  duplicate, and moved them to `Triaged` under the proposed remediation plan.
  The historical gate conflict (`Open` versus `audit-backlog`, and `Fixed`
  versus the release gate) remains finding `AUD-2026-12-03-10`.
- Known residuals not re-filed: a failed simulation mark-mirror delete remains
  best-effort (the prior `AUD-2026-11-30-05` erase-durability finding), and the
  collected-signal conservative citation over-retention recorded by
  `AUD-2026-11-29-10` remains. They are noted for the Planner rather than counted
  twice.
- No code, test, registry, configuration, issue, or pull request was changed.
  No commit, push, pull request, merge, board change, release, or deployment was
  made.

## Planner note (2026-12-03)

The Planner re-read all 31 findings at `2a43a789`. None is `Stale` or
`Duplicate`. The findings are mapped in
[`docs/execution-plans/2026-12-03/full-application-audit-remediation.md`](../../execution-plans/2026-12-03/full-application-audit-remediation.md),
which is `Verified`; the findings are `Verified` on merged `main` at `0aec1306`
plus the 2026-12-03 post-merge closure. The model and strategy findings
`AUD-2026-12-03-05`, `-06`, and `-12` through `-15` were independently
reproduced by a fresh Quant Validator session after the fill-resolved risk and
gap fixes. The Improvement Verifier recheck and the final gate are recorded in
the AI log.

## Conclusion

The tree is gated and the clients pass, but the audit found one Critical data-loss
path in object retention, two incomplete reference-graph transitions, a
lease-fencing gap in stage manifests, two strategy/risk behavior defects, a
transport deadline and body-cap mismatch, a dataset/ladder retention gap, and a
cluster of model/event contract defects. It also found that the release's
“audit closure” language is not supported by the workflow's own `Verified`
requirement, and that the 2026-11-29 plan and refactor assessment still record
unfinished verification.

The next gate is human review of this audit. No remediation plan, fix issue, or
implementation is proposed here.

- **Links:** [`audit-workflow.md`](../../workflows/audit-workflow.md);
  [`audits/README.md`](../README.md); [`AGENTS.md`](../../../AGENTS.md) sections
  8–13.

## Closure (2026-12-03)

The approved P1–P10 remediation merged as `0aec1306`. The post-merge closure
fixed the remaining verification gaps: content-addressed signal reads are exempt
from the 64 MiB pack cap, a database run erase defers blob deletion through a
15-minute grace window, `release-audit` requires a dated human `Won't fix`, the
registry/session/decision records agree, and `per_trade_risk` is a fill-resolved
cap with a guaranteed protective stop. Both operation commissions use the
position's entry equity, so a favorable mark before a gap cannot enlarge the
exit commission.

The fresh Quant Validator reproduced the no-gap, stop-gap, entry-gap,
favorable-mark, and bracket-entry cases within the 100.00 budget. The
Improvement Verifier recheck, full gate, browser suite, disposable Postgres
tier, composed tier, and governance check are recorded in the
[AI transparency log](../../ai-transparency-log/2026-12-03/full-application-audit-remediation.md).
All 31 findings are `Verified`; 0 are `Open`, `Fixed`, or `Triaged`.

Residual model assumptions are disclosed, not hidden: the capped stop is a
guaranteed execution convention, not a venue guarantee; funding remains a
separate holding cost outside the initial-stop sizing budget; and
`per_trade_risk = 1.0` keeps the normal gap-fill convention.
