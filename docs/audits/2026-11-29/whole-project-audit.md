# Whole-Project Audit — v1.6.3 Programme Closure

- Date: 2026-11-29 (UTC)
- Audit ID: `AUDIT-2026-11-29-whole-project`
- Status: Published; 2 Critical, 31 Major, 39 Minor, and 3 Info findings: 74 `Fixed`, 1 `Verified`, 0 `Triaged`; 0 `Open`. Closure evidence is in the v1.8.0 release note and readiness record.
- Baseline: `main` at `220f10b7a61a5b6d6787c7c8e32cc730e0eba217` (v1.6.3, clean working tree)
- Scope: the whole repository — data engine and data service, model engine and
  model service, backtest strategy/execution/portfolio and backtest service,
  shared application service, `quantrule.api/v1` and `quantrule.internal/v1`
  contracts, runtime adapters, gateway, the seven services (including strategy
  and simulation), command shell, browser client, the research and simulation
  planes, the gate, CI, release automation, configuration, data partitions, and
  the current documentation, workflows, plans, audits, and records.
- Workflow: [`audit-workflow.md`](../../workflows/audit-workflow.md)
- Claim type: program audit; no model, strategy, edge, or profitability claim.
- Auditor: Audit Agent (AI), read-only pass. Seven area passes were delegated to
  separate agent sessions; every included finding was re-read against the code
  and docs by the orchestrator. This is not an independent human review and is
  not claimed as exhaustive coverage.

## Summary

| Severity | Count |
|---|---:|
| Critical | 2 |
| Major | 31 |
| Minor | 39 |
| Info | 3 |

The baseline is a gated, clean tree. On `220f10b7`, `tools/gate.sh` printed
`gate passed: full`; the workspace suite reported 3,478 passed, 0 failed, and 37
ignored, and `qr-governance check --all` printed `governance check ok`. The
browser suite and the composed tier were not run in this audit.

The audit found two Critical defects:

1. **The CSV upload boundary accepts a seven-column OHLCV row and silently
   stores column 6 as volume.** A Yahoo-style `Date,Open,High,Low,Close,Adj
   Close,Volume` row is accepted because the parser rejects only fewer than five
   fields and always reads `fields[5]` as volume. A mid-file header-like row is
   also skipped in strict mode. The stored canonical bytes and the
   `data_version` carry a price as volume, and volume-based model families read
   it.
2. **A failed `research create` can release the dataset reference held by a live
   record.** The create loop treats any `already` error as its own failed
   attempt and releases the shared `research:<id>` reference. An archived-id
   collision is deterministic because `next_id` ignores archived records; a
   concurrent create is the same race. A dataset can then be erased while a
   research record still cites it.

The Major findings cover research ID reuse, the stage-erase command contract,
the baseline registry, simulation provenance and partition enforcement, stage
and artifact retention references, the audit-status and release-gate records,
the release index, stale current-release markers, config-mount scan cost, a
lost tolerant-upload quality report, the model ladder/progression/divergence/
registry contracts, the browser profile, simulation-selection, verdict, and
inputs parity gaps, the backtest config-identity, manifest-publish,
finalization, cash/funding, stage-policy, and publish-memory defects, and the
remote digest, readiness, and proxy-transfer gaps. The Minor findings cover the
signal-mode end-to-end test, legacy run identity, execution-plan attribution,
documentation length and contract drift, model service/registry/report details,
stage retry/sizing/failure attribution, `data_version` identity, the gateway
error/framing/config checks, and several data, evidence, and client edge cases.
The three Info observations cover the AGENTS workflow table, the ladder writer's
validation boundary, and the stale application-service module docs.

The audit is read-only. No code, test, registry, configuration, issue, or pull
request was changed. The only files added by this work item are this audit and
its AI transparency log.

## Gate evidence

| Check | Observed |
|---|---|
| Baseline | `git rev-parse HEAD` → `220f10b7a61a5b6d6787c7c8e32cc730e0eba217`; `git status --short --branch` → clean on the task branch based on `main`; `git diff --stat v1.6.3..220f10b7` → four documentation-only commits, no source difference |
| Full gate | `tools/gate.sh` → `gate passed: full` (worktree-local `target/gate`) |
| Test totals | 185 `test result:` lines; 3,478 passed, 0 failed, 37 ignored |
| Governance | `qr-governance check --all` → `governance check ok` |
| Browser | Not run: `apps/web/node_modules` is absent; no install was attempted |
| Composed tier | Not run: no Compose stack was started; 37 ignored tests include the live Postgres, RabbitMQ, and TLS/host suites |
| Delegated passes | Seven area passes launched; the orchestrator re-read every included finding against `220f10b7` |

The gate was run on the same commit in the primary worktree before the audit
worktree was created. The audit worktree is the same commit; no source file
differs. Ignored tests and the composed/HA tiers remain unverified in this
audit.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-11-29-01 | Critical | data/ingest | A seven-column OHLCV row is accepted and column 6 is stored as volume; a mid-file header-like row is skipped in strict mode | `crates/quantrule-data-service/src/ingest.rs:149-162,228-234`; `tolerant.rs:44-60`; `docs/workflows/data-lifecycle.md:67-68`; `docs/manual/02-data.md:44` | Silent wrong volume and a wrong `data_version`; volume-based readings receive a price series | A / B / C | A | A seven-column upload returns `dataset.invalid`; a mid-file header-like row is a row error; existing 5/6-column fixtures still pass | Fixed | [#1272](https://github.com/quant-rule/quant-rule/issues/1272), [#1274](https://github.com/quant-rule/quant-rule/pull/1274), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-02 | Critical | evidence/research | A failed `research create` releases the shared dataset reference on any `already` conflict, including an archived-id collision or a concurrent create | `crates/quantrule-evidence-service/src/routes/research/create.rs:75-112,368-392`; `research/ledger/postgres.rs:70-97`; `routes/research/mod.rs:209-233` | A live research record loses its dataset reference; the dataset can be erased while the record cites it | A / B | B + A | Two concurrent/archived-id creates leave the existing `research:<id>` reference present; dataset erase is refused | Fixed | [#1276](https://github.com/quant-rule/quant-rule/issues/1276), [#1277](https://github.com/quant-rule/quant-rule/pull/1277), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-03 | Major | evidence/research | `next_id` derives the sequence from the active list only; archived records cause ID reuse and erased IDs can be reissued | `routes/research/mod.rs:209-233`; `research/ledger/postgres.rs:410-418,592-600`; `docs/workflows/run-contract.md:67` | The assigned-once identity contract is violated; an archived record becomes invisible and a new create conflicts | A / B | A | Archive the newest id; the next create allocates a new id; an erased id is never reused | Fixed | [#1279](https://github.com/quant-rule/quant-rule/issues/1279), [#1280](https://github.com/quant-rule/quant-rule/pull/1280), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-04 | Major | shell/history | `history erase --kind stage` deletes the stage, then fails to decode the `204 No Content` response as a `StageRunSummary` | `crates/quantrule-evidence-service/src/routes/stages.rs:603`; `crates/quantrule-shell/src/command/dispatch/history.rs:215-221`; `crates/quantrule-shell/src/command/dispatch/mod.rs:316-320` | A destructive command reports failure after success; retry returns `stage.not_found`; automation cannot distinguish success | A / B | A | A shell/HTTP test prints the receipt and exits 0; a route test asserts a decodable body | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-05 | Major | evidence/baselines | Accepted decisions always write `supersedes: None`; `baseline show` and `compare` return the first row by sort, not the current baseline | `routes/research/decision.rs:80-94`; `routes/research/registry.rs:34-37`; `routes/research/compare.rs:89-100`; `research/ledger/postgres.rs:751-758`; `migrations/0016_research_ledger.sql:139-150` | A model comparison can use the oldest seeded baseline; the one-current-baseline rule is unenforced | A / B | A | A seeded test shows `baseline show model` returns the latest baseline; a second acceptance supersedes the first | Fixed | [#1282](https://github.com/quant-rule/quant-rule/issues/1282), [#1283](https://github.com/quant-rule/quant-rule/pull/1283), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-06 | Major | simulation/provenance | Simulation check and exit records hardcode model `M1.3` and registry `2026-11-10.2` instead of reading bundle provenance | `crates/quantrule-simulation/src/check.rs:673-675`; `exit.rs:589-590`; `crates/quantrule-simulation-service/src/bundle.rs:229-242`; `docs/workflows/simulation-research.md:63` | A bundle from another model is recorded as `M1.3`; the recorded research provenance is false | A / B | A | A bundle with another model either is refused or is recorded with its actual identity | Fixed | [#1285](https://github.com/quant-rule/quant-rule/issues/1285), [#1286](https://github.com/quant-rule/quant-rule/pull/1286), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-07 | Major | simulation/partition | Simulation create does not record or enforce the 2018–2019 label / 2020–2022 check windows or the model/data identity | `crates/quantrule-simulation-service/src/routes/runs.rs:195-235`; `criteria.rs:186-198,240-251`; `crates/quantrule-simulation/src/window.rs:318-323`; `docs/workflows/simulation-research.md:65-70` | A 2018–2025 bundle can select windows and run a check over 2023–2025; the run detail cannot name the input identity | A / B | A | A 2024/2025-covering bundle is refused or bounded to 2018–2022; the run names its identity | Fixed | [#1285](https://github.com/quant-rule/quant-rule/issues/1285), [#1286](https://github.com/quant-rule/quant-rule/pull/1286), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-08 | Major | evidence/retention | Stage retention serialises with a process-local mutex only; two evidence replicas can delete a blob after another replica's reference check | `crates/quantrule-evidence-service/src/main.rs:248-257`; `stage/retention.rs:117-118,203-213`; `stage/postgres.rs:827-835`; `deploy/v3/reference/three-az.json` | In HA, a newly recorded stage can cite a blob another replica has just deleted | A / B | A | A two-process/composed test keeps the new stage artifact readable; HA tier covers the interleaving | Fixed | [#1288](https://github.com/quant-rule/quant-rule/issues/1288), [#1289](https://github.com/quant-rule/quant-rule/pull/1289), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-09 | Major | evidence/retention | Stage submission registers no dataset reference and stage TTL/delete ignores run citations | `crates/quantrule-evidence-service/src/routes/stages.rs:321`; `stage/postgres.rs:693-825`; `docs/architecture/history-retention.md:40,70-75` | A dataset can be erased while a stage cites it; a promoted run's model stage can be deleted | A / B | A | A stage registers `stage:<id>`; a dataset erase is refused; a run-cited stage survives TTL/delete | Fixed | [#1288](https://github.com/quant-rule/quant-rule/issues/1288), [#1289](https://github.com/quant-rule/quant-rule/pull/1289), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-10 | Major | evidence/retention | Computed-artifact reference endpoints have no production caller; a signal is not protected by its model stage and a run is not protected by its cited signal | `crates/quantrule-data-service/src/artifacts/routes.rs:61-66`; `crates/quantrule-strategy-service/src/resolve.rs:64-100`; `crates/quantrule-evidence-service/src/routes/runs.rs:280-305`; `docs/architecture/research-artifacts.md:129-133` | After the 30-day window, a signal can cite a deleted model stage or a run can cite a deleted signal; new signal-mode runs fail | A / B | A | Create a signal/run, advance the retention clock, and assert the dependency survives and a new run submits | Fixed | [#1288](https://github.com/quant-rule/quant-rule/issues/1288), [#1289](https://github.com/quant-rule/quant-rule/pull/1289), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-11 | Major | release/audit | Release notes claim `AUDIT-2026-11-17-whole-project` is `Verified`; the audit document says all 53 findings are `Fixed` and the independent Verifier was waived | `docs/audits/2026-11-17/whole-project-audit.md:5,168-172`; `docs/releases/2026-11-29/v1.6.3.md:17`; `v1.6.2.md:19`; `v1.6.1.md:19`; `v1.6.0.md:19`; `docs/execution-plans/2026-11-26/rem-000-v1.6.1-remediation.md:387` | A release record asserts a verification that did not occur; the audit green criterion is not met | A / B | A | A dated correction names the waiver; no unverified `Verified` claim remains | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-12 | Major | gate/audit | The audit checkers accept the contradiction: `audit-backlog` passes a `Fixed` Major and `release-audit` trusts the note's word | `crates/quantrule-governance/src/checks/audit_backlog.rs:30-39,95-99`; `release_audit.rs:27-71`; `docs/workflows/audit-workflow.md:104-116` | The gate is green with unverified Critical/Major findings; a release can claim `Verified` without it | A / B / C | A + C | A fixture with a `Fixed` Major and a `Verified` note fails; a corrected record passes | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-13 | Major | release/process | The release index still requires a signed image and claims the workflow runs `tools/gate.sh`, contradicting ADR-PC-001 and the actual workflow | `docs/releases/README.md:213,217,248,271,279-280,301`; `docs/adr/2026-11-29/1230-programme-boundary.md:42-46`; `docs/workflows/release-operations.md:203`; `.github/workflows/release.yml:130-143,305-328` | An operator following the index attempts an unsupported signing step and expects a gate step the workflow does not run | A / B | A | The index template says `none (ADR-PC-001)`; no signing instruction remains; the boundary checker catches the words | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-14 | Major | docs/currency | Current-release markers are stale: `CHANGELOG.md` says v1.6.2, the release index says section 1.6.2, seven architecture documents say v1.6.2, and the command-surface header says v1.4.2 | `CHANGELOG.md:16`; `docs/releases/README.md:199`; `docs/architecture/{control-plane,data-plane,http-api,module-map,research-artifacts,services,user-journey}.md:3`; `command-surface.md:3`; `README.md:43` | The current release is inconsistent across the release record and the architecture index; a release operator cannot trust the marker | A / B | A | The stale-claim `rg` returns no match; a checker rejects a non-latest "current" claim | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-15 | Major | data/performance | Every `config list`, `config show`, and internal config fetch rescans the mount and upserts 583 records; one unreadable file fails all configs and runs | `crates/quantrule-data-service/src/routes.rs:345-395`; `configs/scan.rs:33-59`; `postgres.rs:650-708`; `compose.yaml:61,179` | O(583) file reads and write transactions per request; `internal_config` is on the run-submit path | A / B / C | A + C | A warm `internal_config` performs zero scans/upserts; one unreadable config does not block known configs | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-16 | Major | data/catalog | A tolerant upload's quality report is discarded when the accepted candles already exist | `crates/quantrule-data-service/src/routes.rs:261-280`; `catalog.rs:282-287`; `postgres.rs:156-168`; `docs/manual/02-data.md:58` | The record returns `200` with the first row's quality (often none); skipped-row evidence is lost | A / B / C | B | A strict-then-tolerant test returns the tolerant report; two variants are retrievable | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-17 | Minor | tests/backtest | Signal-mode v5 end-to-end coverage has one market-entry test; exit, bracket, min-holding, and cap paths are helper-level | `crates/quantrule-app/tests/run_v5_signal_e2e.rs:287`; `src/stages/signal_replay.rs:188-301`; `docs/reports/2026-11-28/v1.6.2-quant-validation.md:48-50` | A regression in exit replay or the policy caps passes the fast gate | A / B | A | E2E fixtures cover event exit, bracket, min-holding, and both caps | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-18 | Minor | evidence/legacy | A stored run with NULL `image_digest`/`config_hash` is exposed with synthetic `sha256("unknown-image")`/`unknown-config` | `crates/quantrule-evidence-service/src/postgres.rs:79-88,202-204`; `migrations/0009_run_submissions.sql:10-12` | A legacy run appears to carry a real build/config identity; the null-with-reason rule is violated | A / B / C | A | A NULL row reads as unavailable, not a digest; a real row is unchanged | Fixed | [#1291](https://github.com/quant-rule/quant-rule/issues/1291), [#1292](https://github.com/quant-rule/quant-rule/pull/1292), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-19 | Minor | execution-plans | The `Verified` v1.6.1 remediation plan has 32/32 verification rows with empty `Reviewer` and `Date` | `docs/execution-plans/2026-11-26/rem-000-v1.6.1-remediation.md:4,352-389`; `crates/quantrule-governance/src/checks/execution_plans.rs:232-273` | A `Verified` plan has no attributable reviewer or date; the verification table is weakened | A / B | A | The checker fails a blank reviewer/date row; the current plan is backfilled or downgraded | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-20 | Minor | governance/doc-length | The doc-length checker misses the 348-line release index and the 387-line run contract, and treats exactly-at-cap documents as passing despite "under" caps | `crates/quantrule-governance/src/checks/doc_length.rs:18-57`; `docs/releases/README.md` (348); `docs/workflows/run-contract.md` (387); `docs/architecture/*.md` (170) | Current reference documents exceed the stated cap; the checker's coverage is narrower than the rule | A / B | A | The checker covers the release index; an exactly-at-cap fixture fails or the wording is "at most" | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-21 | Minor | workflows/run-contract | The workflow index says the run contract is "v2 current"; the contract and registry say v3 is current | `docs/workflows/README.md:54`; `docs/workflows/run-contract.md:5`; `docs/improvement/README.md:5` | An agent selecting the run contract sees the refused v2 as current | A / B | A | The index says v3; a checker compares the index to the contract status | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-22 | Minor | registry/docs | The registry guide lists 5 taxonomies, 4 `affects` values, and signal subtypes 10–23; the registry has 13 taxonomies, 5 `affects` values, and subtype 24 | `docs/registry/README.md:52,98,111`; `crates/quantrule-governance/src/checks/registry.rs:83-98`; `docs/registry/indicators.json` | A contributor follows the wrong vocabulary and subtype range; subtype 24 is undocumented | A / B | A + B | A test compares the README lists to the registry; subtype 24 is listed | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-23 | Minor | manual | The manual says chapters 13–16 are six-section runnable procedures; chapter 13 lacks three sections and the checker only checks chapters ≤8 | `docs/manual/README.md:40-47`; `docs/manual/13-client-access.md:8-87`; `crates/quantrule-governance/src/checks/manual.rs:105-117` | Chapter 13 is presented as runnable but omits prerequisites, steps, and observed output | A / B | A | The six headings exist; a chapter-13 fixture missing one fails | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-24 | Minor | docs/http-api | The canonical HTTP contract omits `/catalog/packs`, `/runs/{id}/archive`, and the history archive/erase routes | `docs/architecture/http-api.md:38-52`; `crates/quantrule-gateway/src/server.rs:281,294-295`; `crates/quantrule-data-service/src/routes.rs:78`; `crates/quantrule-evidence-service/src/routes/mod.rs:66`; `crates/quantrule-shell/src/command/help.rs:415-437` | A client implementer cannot discover the pack registry or history routes from the contract | A / B | A + B | Every gateway route appears in the doc or a linked extension; a route test fails on a missing row | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-25 | Minor | docs/http-api | `http-api.md` says `provenance.model_version` is the run config's `model_id`; the renderer writes the package version, and the example is stale (`1.4.2`) | `docs/architecture/http-api.md:135-137`; `crates/quantrule-app/src/artifact/render_report/provenance.rs:50`; `Cargo.toml:24` | A client/reviewer looks for `model_id` in provenance and sees the package version | A / B | A | The doc matches the renderer; a fixture provenance names the package version | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-26 | Minor | docs/rustdoc | Six rustdoc/module comments still describe the pack registry, signal writer, strategy service, and signal computation as "later work items" | `crates/quantrule-app/src/config/run_v5.rs:14`; `config/run.rs:105-107`; `service.rs:132-134`; `pack/references.rs:9-10,213-214`; `crates/quantrule-data-service/src/packs/mod.rs:12`; `crates/quantrule-evidence-service/src/lineage.rs:7-9` | Module docs are the boundary contract; a developer believes the current surface is future work | A / B | A | The stale phrase is gone or names a genuinely future item; `cargo doc` passes | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-27 | Minor | data/configs | A v5 config upload marks the config valid without comparing the reference hash to the registry hash; the run later fails at load | `crates/quantrule-data-service/src/configs/references.rs:36-119`; `routes.rs:309-328`; `crates/quantrule-backtest-service/src/backtest/resolve.rs:65` | A config shown as valid fails at run time; the user is misled and a run is created to fail | A / B / C | A | A wrong-hash v5 upload returns `config.invalid`; a matching upload still succeeds | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-28 | Minor | data/history | Dataset erase rejects the bare-hex confirmation that `Digest::parse` accepts; the second comparison is dead code | `crates/quantrule-data-service/src/routes.rs:791-793,721-725`; `crates/quantrule-api/src/digest.rs:14-16,77-85`; `crates/quantrule-shell/src/command/parse/history.rs:49-55` | A bare-hex `--id/--confirm` pair passes the CLI but is rejected by the service | A / B | A | A bare-hex confirmation erases; the wire form still works | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-29 | Minor | data/catalog | Dataset lists are ordered by content hash, not creation time; a limited history list truncates an arbitrary subset | `crates/quantrule-data-service/src/catalog.rs:335-368`; `postgres.rs:233-278`; `docs/architecture/history-retention.md:153`; `docs/manual/02-data.md:33` | `history list --kind dataset --limit` does not return the newest records; the documented order is false | A / B / C | A | Upload A then B; the list and limited history return B | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-30 | Minor | docs/data | `data/README.md` names two non-existent Python tools and contradicts the no-Python invariant | `data/README.md:31,83,90`; `AGENTS.md:107,413`; `tools/README.md:16`; `git ls-files '*.py'` → 0 | An operator searches for missing Python scripts; the data guide violates the repository invariant | A / B | A | The stale names are gone; the cleanup command is `qr-governance worktree` | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-31 | Minor | docs/data-plane | The data-plane document says the data service's ladder is the run input; the model service builds its own ladder from the dataset | `docs/architecture/data-plane.md:25-28`; `crates/quantrule-model-service/src/bundle.rs:110`; `crates/quantrule-data-service/src/routes.rs:478-519` | A reviewer overestimates the data service's run role; the cached client ladder is not the run cache | A / B | A | The doc matches the model path; a model mock asserts the dataset object is read | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-32 | Minor | evidence/research | `research compare` reads candidate and baseline artifacts without re-verifying their byte length or SHA-256 | `crates/quantrule-evidence-service/src/routes/research/mod.rs:145-168`; `routes/research/compare.rs:64-72,110-125`; `routes/runs.rs:670-679` | A corrupted content key can produce comparison numbers that no longer match the canonical digest | A / B | A | A changed metrics blob makes compare fail; the run-artifact read path already verifies | Fixed | [#1291](https://github.com/quant-rule/quant-rule/issues/1291), [#1292](https://github.com/quant-rule/quant-rule/pull/1292), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-33 | Minor | simulation/window | Stratified selection can exceed `max_windows` when the bundle spans more years than the cap | `crates/quantrule-simulation/src/window.rs:365-383`; `:86-101`; the cap test at `:590-594` is single-year | A three-year bundle with `max_windows = 2` selects three windows; the pre-registered cap is violated | A / B | A | A three-year fixture with cap 2 selects at most 2; the single-year test still passes | Fixed | [#1291](https://github.com/quant-rule/quant-rule/issues/1291), [#1292](https://github.com/quant-rule/quant-rule/pull/1292), [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-34 | Info | docs/normative | The AGENTS workflow-selection table omits Simulation Research (and the Change-Scope Gate) while Stage 0 and the index include them | `AGENTS.md:900-918,1143-1148`; `docs/workflows/README.md:58,81,87` | An agent using the normative table can miss the chart-first research route | A / B | A | Every index selection row has an AGENTS counterpart or an explicit index link | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-35 | Info | data/ladder | `LadderWriter`/`LadderSummary` bypass candle validation while `TimeframeSet` validates; the parity claim is not enforced at the API boundary | `crates/quantrule-data/src/ladder.rs:3-5,52-127`; `timeframe_set.rs:283-294`; `crates/quantrule-data-service/src/inspect.rs:189-196` | A future caller can publish an invalid bar; no current service path does | A / B | A | A `high < low` push returns an error; both paths agree on a property test | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-36 | Major | model/artifact | A model bundle built with `model_timeframes` uses the data ladder for the report, result, CSVs, and manifest | `crates/quantrule-app/src/artifact/model_bundle/bundle.rs:38-44,91-102`; `pipeline.rs:145-151`; `model-service/src/bundle.rs:110-115`; `model-service/src/model/config.rs:32-39`; `report/flat.rs:289-300` | A subset model run publishes absent `bars: 0` frames and a manifest that says the full data ladder | A / B | A | A subset-ladder bundle has exactly the computed frames and `bars > 0`; the full-ladder fixture still passes | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-37 | Major | model/progression | A terminal invalidated leg publishes `stage_code = 5` even though its origin was never confirmed | `crates/quantrule-model/src/progression/leg.rs:376-380`; `progression/mod.rs:360-380`; `progression/tests.rs:358-361`; `AGENTS.md:162` | A strategy/report can select a terminal leg whose origin never existed; the contract says stage is null | A / B | A | The invalidated forming leg publishes `stage_code = None`; the test fails before the fix | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-38 | Major | model/divergence | Panel and extended divergence detectors skip intermediate pivots when a reading is missing, comparing non-consecutive pivots | `crates/quantrule-model/src/events/panel.rs:63-84`; `extended/divergence.rs:55-65`; `extended/flow.rs:209-220`; core RSI at `events/divergence.rs:183-205` | A missing middle reading emits a divergence between pivots that are not consecutive | A / B | A | A three-pivot test with a `None` middle value emits no event; one panel and one extended family | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-39 | Major | model/registry | Registry event formulas are not the implemented predicates and are marked verified | `docs/registry/indicators.json` (`level.test`, `level.cross`, `level.break`, `signal.climax_continuation`, `signal.compression_breakout`); `crates/quantrule-model/src/events/level.rs:328-350`; `extended/participation.rs:108-142`; `docs/model/2026-11-06/event-verification.md` | A researcher implementing the registry gets a different event set; the verification matrix claims formula evidence | A / B | A (docs) / human for any code semantic | A bar where the formula and code disagree asserts the chosen semantics; registry and matrix updated; Quant roles if code changes | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-40 | Minor | model/structure | `structure.scale: minor` changes readings and events whose contract is major-only | `crates/quantrule-model/src/timeframe.rs:152-157,275-283`; `readings/extended/structure.rs:171-194`; `events/extended/structure.rs:24`; `docs/model/2026-11-09/structure-state.md:11-19` | A supported config changes `structure_state`, pivots, and sequence events away from the registered major-only definition | A / B | A if major-only is intended | A minor-scale config cannot change the major-only outputs; or the docs/registry say "configured scale" | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-41 | Minor | model/verification | The verification manifest marks 46/49 indicators' availability `n/a` and all 49 math as a `tool` gate | `docs/registry/verification.json`; `crates/quantrule-governance/src/checks/verification.rs:30-31`; `docs/model/2026-11-06/indicator-verification.md:11-16` | The matrix can show full coverage while first-valid-bar and arithmetic have no row-level evidence cited | A / B / C | A or C | The checker requires availability for every indicator and a real math test, or the manifest says `n/a` consistently | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-42 | Minor | model/registry | `dmi` availability says `n closed bars`; the first DI is at `n+1` | `docs/registry/indicators.json:344,366`; `crates/quantrule-model/src/readings/adx.rs:83-97,354-361` | A consumer plans one bar too little and reads `null` | A / B | A | `dmi.availability` says `n+1`; a model test pins the first DI | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-43 | Minor | model-service/cache | The model-object cache key omits the engine/package identity and trusts an existing object | `crates/quantrule-model-service/src/routes.rs:340-381`; `crates/quantrule-app/src/artifact/render_report/json.rs:30`; `crates/quantrule-model-service/tests/model.rs:13-28` | A service upgrade can return a key holding older bytes while the response names the new hash; no current client fetches the key | A / B | A + B | A pre-seeded key yields a different key or bytes matching the response hash | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-44 | Minor | model-service/request | Explicit compute timeframes are validated against the data ladder, not the effective model ladder | `crates/quantrule-model-service/src/model/compute.rs:105-115`; `model/config.rs:32-39`; `crates/quantrule-api/src/model.rs:17` | A request can compute a timeframe the run's `model_timeframes` excludes | A / B | A | A request outside the model ladder returns `config.invalid`; a member succeeds | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-45 | Minor | model/report | The flat report counts known v4 signal subtypes 6–9 and 24 as `other` | `crates/quantrule-model/src/report/flat.rs:172-183,392-397,495-502`; `crates/quantrule-model/src/events/signal.rs:49-58` | A report consumer cannot distinguish known signal families; `other` is mislabeled | A / B | A | A report fixture with each v4 subtype names the counts and `other == 0` | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-46 | Major | browser/profile | The History screen keeps the previous profile's rows after a profile switch; its effect is not reactive | `apps/web/src/lib/HistoryPanel.svelte:22-33`; `apps/web/src/lib/api.ts:18-29`; `apps/web/src/lib/profileScope.svelte.ts:28-37`; `docs/manual/10-gui-reference.md:60` | Archive/Erase can send an old row id under the new profile; the screen is stale until refresh | A / B | B | A profile-switch e2e clears the old rows and loads the new profile without Refresh | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-47 | Major | browser/simulation | An out-of-order simulation `fetchRun` can replace the selected run; only window/mark reads are counted | `apps/web/src/lib/simulationRun.svelte.ts:91-119`; `apps/web/src/lib/SimulationRunDetail.svelte:50-52` | A delayed first response can overwrite the second run's detail; marks may post to the wrong run | A / B | A | A deferred A/B test keeps B selected and B's windows/marks | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-48 | Major | browser/simulation | The browser collapses the simulation check to passed/failed and renders `underpowered` as failed | `apps/web/src/lib/simulation.ts:92-103`; `apps/web/src/lib/SimulationCheckPanel.svelte:75-82`; `crates/quantrule-simulation-service/src/research.rs:199-208`; `crates/quantrule-simulation/src/check.rs:174-190` | A human can reject an underpowered hypothesis that the server did not call a failure; side verdicts are hidden | A / B | A | The panel renders `underpowered`, `no_pattern`, and `survives` exactly; a parity test matches the shell | Verified | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-49 | Major | browser/simulation | The browser requires `inputs` while the shell/API make it optional and it participates in `sim_id` | `apps/web/src/lib/simulation.ts:111-120`; `apps/web/src/lib/SimulationRunsPanel.svelte:76-79`; `crates/quantrule-shell/src/command/help.rs:359`; `crates/quantrule-api/src/simulation.rs:149-152,227-249`; `crates/quantrule-simulation-service/src/routes/runs.rs:187-194,334-345` | A browser-created run cannot be reproduced from the shell without changing the identity text | A / B | A | `canCreate` accepts empty inputs; both clients produce the same `sim_id` | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-50 | Minor | shell/history | `history erase` prints `bytes=0` for stage and simulation erases when no byte count is known | `crates/quantrule-shell/src/command/dispatch/history.rs:193-221`; `crates/quantrule-shell/src/output/history.rs:131-132`; `crates/quantrule-shell/src/command/help.rs:436-438` | A missing byte count is rendered as a valid zero; the numeric-output rule is violated | A / B | B (A if the server can report bytes) | A stage/simulation erase prints `bytes=none` or a real count, never an invented zero | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-51 | Minor | browser/history | The History screen cannot erase a stage, although the shell supports `history erase --kind stage` | `apps/web/src/lib/history.ts:31-33,53-61`; `apps/web/src/lib/HistoryPanel.svelte:198-216`; `crates/quantrule-shell/src/command/help.rs:430,436,442` | A documented history capability is unreachable from the browser; Workbench is the only workaround | A / B | A | A stage row shows Erase and calls `DELETE /stages/runs/{id}` after typed confirmation | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-52 | Minor | shell/help | Help output descriptions and the glossary drift from the renderers; the 12 new commands have no byte fixture | `crates/quantrule-shell/src/command/help.rs:56-60,330-334,522-526`; `output/signal.rs:38-45`; `help/topics.rs:20-23`; `tests/command_surface.rs` | A parsing user misses `kind=`/`created:`; the glossary names retired stage kinds; new help text is unpinned | A / B | A | The descriptions match; the glossary names model/strategy/portfolio; the fixture covers 61 commands | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-53 | Minor | docs/client | `client.md`, `apps/web/README.md`, and the browser package version are stale | `docs/architecture/client.md:3`; `docs/architecture/README.md:77`; `apps/web/README.md:28-50`; `apps/web/package.json:4` | The client page says most screens do not exist and names v1.6.2; the package is 1.5.2 | A / B | A | The status matches v1.6.3; the layout names every screen/store; the package version is aligned | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-54 | Minor | browser/labels | The Inspect screen shows raw event codes and four fields, bypassing the generated label table | `apps/web/src/lib/InspectPanel.svelte:182-188`; `apps/web/src/lib/chart/labels.ts:26-57`; `docs/architecture/client.md:95-99` | A human cannot see the event name, subtype word, direction, or measured values; the one-label-table rule is broken on this screen | A / B | A | The Inspect table uses the generated labels and shows the published fields | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-55 | Minor | shell/security | The artifact-name traversal guard accepts a Windows drive prefix and is duplicated | `crates/quantrule-shell/src/command/dispatch/path.rs:36-47`; `crates/quantrule-shell/src/command/stage_commands.rs:380-391` | On Windows, a `C:` segment can escape the chosen directory; a fix in one copy can miss the other | A / B | A | A shared helper rejects `C:/`, `C:`, `..`, `/`, and `\`; both fetch paths use it | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-56 | Major | backtest/provenance | The materialized workspace rewrites `data.json`, so artifact provenance names a different `config_hash` than the run record | `crates/quantrule-backtest-service/src/backtest/workspace.rs:79-103`; `crates/quantrule-app/src/config/run.rs:267-270`; `stages/backtest.rs:497-500,535-538`; `docs/workflows/run-contract.md:98-99` | A result's artifact provenance names a configuration the catalog never recorded; a verifier sees a mismatch | A / B / C | A | A worker test asserts the artifact config ids equal the run record's original hash; it fails before the fix | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-57 | Major | control-plane/publish | The run worker writes `runs/{id}/manifest.json` before `computed` and never removes it on cancel/fail/lease loss/missing run | `crates/quantrule-backtest-service/src/backtest/worker.rs:353-380,440-449,668-703`; `docs/architecture/data-plane.md:82-85`; `docs/architecture/control-plane.md:160-161` | A cancelled/failed/erased run can leave a visible manifest and full blobs no row owns | A / B / C | C + A | A test injects a cancel after the manifest write; no manifest and no succeeded row remain | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-58 | Major | evidence/finalization | A transient object-store read error during finalization is treated as a permanent missing manifest and fails a valid run | `crates/quantrule-evidence-service/src/evidence/artifacts.rs:29-32,52-56`; `evidence/finalize.rs:84-88`; `evidence/mod.rs:25-34`; `docs/architecture/data-plane.md:84` | A transient S3/network error marks a valid run failed; the run id is terminal and cannot be retried | A / B / C | A | A `StoreFailsOnce` fake keeps the run `Running` and the second delivery succeeds | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-59 | Major | portfolio/accounting | The cash-account invariant is checked only on entry; funding can drive cash negative, and a full-notional entry with commission aborts the run | `crates/quantrule-backtest/src/portfolio/ledger.rs:203-208,331-344,391-446`; `crates/quantrule-app/src/stages/backtest.rs:385`; `docs/config/2026-10-30/policy-and-strategy.md:99`; `docs/audits/2026-11-17/whole-project-audit.md:114` | A supported config can produce negative cash/equity (funding) or a terminal run failure on first entry (costs) | A / B / C | A | A ledger funding/full-notional test keeps cash >= 0 or records a typed margin breach; the run-level fixture does not exhaust | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-60 | Major | stage/portfolio | `stage run portfolio` ignores `max_exposure`, `per_trade_risk`, `min_holding_bars`, and sizes from initial cash | `crates/quantrule-backtest-service/src/stage/portfolio.rs:158-171`; `crates/quantrule-app/src/stages/execution/run.rs:244-263`; `docs/config/2026-11-22/research-artifact-packs.md:256-259`; `docs/architecture/stage-surface.md:99-104` | The Workbench Portfolio tab can show materially different fills/P&L from the coupled run for the same config | A / B / C | A | A `max_exposure=0.5` stage fill is <= 0.5 * equity; a `min_holding_bars=5` exit waits; the coupled comparison matches | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-61 | Major | performance/publish | Artifact publishing holds the entire run bundle in memory and clones every file for upload | `crates/quantrule-backtest-service/src/backtest/worker.rs:720-776,620-653`; `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs` (readings header); `docs/config/2026-10-30/policy-and-strategy.md:152` | A full-size run can require hundreds of MB per worker; four workers can exceed a core node; the model bundle is duplicated into every run | A / B / C | A + B | A benchmark reports peak RSS; a synthetic large file is streamed, not retained; the model bundle is referenced | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-62 | Minor | stage/control-plane | `stage_computed` errors are all retried; a stale/cancelled stage is retried and can leave a manifest | `crates/quantrule-backtest-service/src/stage/worker.rs:183-202,363-411`; `crates/quantrule-evidence-service/src/routes/stage_internal.rs:152-160` | A stale/cancelled stage consumes a consumer for 30 s and leaves an orphan manifest | A / B / C | A | A cancel after the last pre-CAS check leaves no manifest and no 25 s retry | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-63 | Minor | backtest/sizing | Typed `SizingRejection` is discarded; the execution artifact reports only `missing_quantity` | `crates/quantrule-app/src/stages/backtest.rs:431,454`; `crates/quantrule-app/src/stages/execution/run.rs:263`; `crates/quantrule-backtest/src/portfolio/sizing.rs:267-322` | A no-trade run cannot distinguish halted, below-one-step, non-finite price, or invalid fraction | A / B | A | A fixed-notional-below-step run reports `below_one_step`; a halted ledger reports `halted` | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-64 | Minor | control-plane/diagnostics | Every worker failure is reported as the Backtest stage, including config, dataset, and model failures | `crates/quantrule-backtest-service/src/backtest/worker.rs:798-816`; `crates/quantrule-service-api/src/run.rs:135-140,210-227` | `run status`/browser show Backtest failed and Data/Model pending for a missing config or dataset | A / B / C | A | Unknown config shows Data failed; a model mismatch shows Model failed; a strategy error shows Backtest failed | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-65 | Minor | provenance/docs | `data_version` is a config label in artifacts and a content digest in the run record | `crates/quantrule-service-api/src/run.rs:123`; `crates/quantrule-app/src/config/data.rs:27`; `stages/backtest.rs:498,536,680,713`; `stages/portfolio/run.rs:441,480` | A verifier comparing run detail with artifact provenance sees two identities under one name | A / B / C | A | Artifact provenance carries the digest or a distinct label field; `run status`/`fetch` agree | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-66 | Major | deploy/control-plane | `tools/remote.sh` starts the stack without `QR_IMAGE_DIGEST`, so every run and stage submission is refused | `Makefile:34-43`; `tools/remote.sh:109-110`; `crates/quantrule-evidence-service/src/routes/runs.rs:206-214`; `routes/stages.rs:194-202`; `docs/architecture/deployment.md:119` | The documented remote profile is healthy but cannot submit a run or stage | A / B / C | A | `make remote` records a non-empty digest; `/version` reports it; `POST /runs` returns 202/200 | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-67 | Major | services/health | `/ready` omits request-time dependencies in the model, evidence, strategy, and backtest services | `model-service/src/main.rs:41-55`; `evidence-service/src/main.rs:130-148`; `strategy-service/src/main.rs:42-60`; `backtest-service/src/main.rs:90-110`; `docs/architecture/operations.md:19-21` | A service reports ready while its data/model/object/queue dependency is down; the gateway routes to a service that cannot serve | A / B / C | A | Stopping `data` makes model/evidence/strategy `/ready` 503; stopping MinIO/RabbitMQ makes backtest 503 | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-68 | Major | gateway/transport | The proxy "transfer deadline" bounds response headers only, not the streamed body | `crates/quantrule-runtime/src/client/http.rs:196-215`; `crates/quantrule-gateway/src/server.rs:208-216,943-963`; `gateway/tests/proxy.rs:129-155` | A stalled candle/artifact/signal body can hold a gateway connection and upstream task indefinitely | A / B / C | A | A stalled body closes within the deadline and releases the connection | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-69 | Minor | gateway/errors | Disallowed proxy paths return HTTP 404 with the `internal` error code (defined as 500) | `crates/quantrule-gateway/src/server.rs:538-545,669-676,747-754,825-832`; `crates/quantrule-api/src/error.rs:204-208` | Status and code disagree; retry logic/metrics can misclassify a rejected route as a server defect | A / B / C | A | A rejected path returns 404 with a 404-mapped route code, never `internal` | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-70 | Minor | gateway/framing | The synthesized event-inspection GET forwards a client `Content-Length` onto an empty body | `crates/quantrule-gateway/src/server.rs:621-627,909-910` | The model service can receive a request advertising a body the gateway discarded; framing hazard | A / B / C | A + B | A `GET /inspect/events` with `Content-Length: 100` reaches the upstream with no length and an empty body | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-71 | Minor | runtime/config | `Config::from_env` calls `std::env::vars()`, which panics on a non-UTF-8 variable | `crates/quantrule-runtime/src/config.rs:562-566`; `AGENTS.md` §3 | One unrelated non-UTF-8 variable crashes the service before a typed config error | A / B / C | A | A child-process test returns a typed error or starts cleanly, never panics | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-72 | Minor | api/tests | The `ErrorCode` completeness test's `ALL` fixture has 35 entries for 36 variants; `RunModelArtifactInvalid` is omitted | `crates/quantrule-api/src/error.rs:67,263-299` | The "every code" test does not cover every code; a future token/status change can pass | A / B / C | A + B | The enum/fixture comparison reports no missing variant; the test covers `run.model_artifact_invalid` | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-73 | Minor | deploy/security | Duplicate `sslmode` parameters are accepted; the runtime reads the first and sqlx applies the last | `crates/quantrule-runtime/src/config/tls.rs:155-165`; `crates/quantrule-deploy/src/validate/secrets.rs:270-279`; `crates/quantrule-runtime/src/adapters/postgres.rs:57-62` | Validation can accept `verify-full&sslmode=disable` while the driver sees `disable`; the adapter's forced mode currently mitigates | A / B | A | A duplicate-mode URL is refused by runtime and deploy validation; a single `verify-full` passes | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-74 | Minor | gateway/profiles | Profile "counts" are a 200-row page and a 404 maps to zero, not an exact count | `crates/quantrule-runtime/src/client/counts.rs:23-70`; `crates/quantrule-gateway/src/profile/routes.rs:24-36`; `docs/architecture/http-api.md:34` | A profile with 201+ runs reports 200; a missing route or transient 404 reports zero | A / B / C | A + B | 201 runs returns 201 or an explicit truncation; a missing route fails visibly | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |
| AUD-2026-11-29-75 | Info | app/docs | `quantrule-app` module docs describe a removed desktop UI and say the shell calls the use cases directly | `crates/quantrule-app/src/lib.rs:1-14`; `service.rs:5-6`; `stages/mod.rs:4`; `artifact/mod.rs:1`; `docs/architecture/client.md` | A reader looks for a nonexistent desktop crate or assumes the shell shares an in-process layer; the boundary docs are stale | A / B | A | The app docs name the browser and shell-through-gateway boundary; `rg desktop crates/quantrule-app/src` is clean | Fixed | [plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md) |

## Detail

### AUD-2026-11-29-01 — the CSV boundary accepts an extra column as volume

- **Expected invariant:** The data lifecycle requires the expected OHLCV header,
  every row parsed, and a rejected file on the first invalid row
  (`docs/workflows/data-lifecycle.md:67-68`; `docs/manual/02-data.md:44`). A
  non-six-column OHLCV file is invalid input, not a silently reduced series.
- **Observed:** `ingest.rs:149-162` splits on commas, skips a header-like line,
  rejects only `fields.len() < 5`, and always reads `fields.get(5)` as volume.
  A seven-column `Date,Open,High,Low,Close,Adj Close,Volume` row is accepted;
  the adjusted close becomes volume and the real volume at column 7 is ignored.
  `is_header` (`:228-234`) is called on every line, so a mid-file row whose first
  cell is all alphabetic, such as `null`, is skipped rather than rejected. The
  tolerant path has the same two behaviors (`tolerant.rs:44-60`), and it does not
  count the skipped header-like line in `rows_read`.
- **Root cause:** The parser is positional and arity-loose; it never validates
  the header or the exact column count, and it treats "header-like" as "header"
  without a first-line restriction.
- **Impact:** A supported upload path silently stores wrong volume bytes and a
  wrong `data_version`. `rvol`, `obv`, `cmf`, `mfi`, and every volume filter read
  a price series. A mid-file malformed row is silently dropped, so the strict
  "every row parses" contract is false.
- **Affected contracts/docs:** `docs/workflows/data-lifecycle.md`,
  `docs/manual/02-data.md`, the data service ingest/tolerant tests.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Require the first non-empty line to equal the exact expected header and the
  exact arity (6 columns, or 5 without volume); reject extra/missing columns with
  `dataset.invalid`.
  B. Parse by header name into a declared OHLCV mapping; reject unknown,
  duplicate, or missing columns; support an explicit headerless mode.
  C. Keep positional parsing but reject `fields.len() != 6` (or 5) and reject a
  header-like line after the first header.
- **Recommendation:** A, with C for mid-file rows.
- **Verification:** A seven-column Yahoo-style upload returns `400
  dataset.invalid` and creates no catalog row; a mid-file `null` row is a row
  error in strict mode and a counted skipped row in tolerant mode; the existing
  six-column and five-column fixtures still upload.
- **Links:** [#1272](https://github.com/quant-rule/quant-rule/issues/1272), [#1274](https://github.com/quant-rule/quant-rule/pull/1274), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1274 (commit `0c4e2723`, merged as
  `560d0827`). The ingest boundary requires the exact five- or six-column
  header/arity, refuses a seven-column header or row, and treats a mid-file
  header-like row as a strict error or a counted tolerant skip. The full gate
  passed: 3,486 passed, 0 failed, 37 ignored. The finding is `Fixed`, not
  `Verified`; the Improvement Verifier owns closure.

### AUD-2026-11-29-02 — a failed research create can release a live dataset reference

- **Expected invariant:** A dataset reference is registered before the consumer
  record and released only when that consumer no longer cites the dataset
  (`docs/architecture/history-retention.md`; `docs/workflows/run-contract.md`).
  A live research record must keep its `research:<id>` reference.
- **Observed:** `create.rs:75-112` computes `improvement_id` from the active
  list, registers `research:<id>`, then calls `store.create`. Any error whose
  text contains `already` is treated as this attempt's failed create and
  `release_failed_reference` (`:368-392`) deletes the shared
  `(profile, data_version, research:<id>)` row. The Postgres store returns
  `"the improvement id already names another manifest"` when the row exists with
  a different manifest (`research/ledger/postgres.rs:70-97`). `next_id`
  (`routes/research/mod.rs:209-233`) lists only active records, so an archived
  record with the newest id makes the collision deterministic; a concurrent
  create is the same race.
- **Root cause:** The release path has no ownership check; the reference id is
  derived from the improvement id, which is not unique across archived/erased
  records.
- **Impact:** A live or archived research record loses its dataset reference. The
  data service then counts zero references and permits a dataset erase while the
  record still cites it. The record becomes irreproducible, and the
  register-before-use/release-before-erase invariant is defeated.
- **Affected contracts/docs:** `docs/architecture/history-retention.md`,
  `docs/workflows/run-contract.md`, `docs/architecture/research-artifacts.md`.
- **Dependencies:** AUD-2026-11-29-03 is the deterministic trigger. **Effort:**
  Medium.
- **Options:**
  A. On any create conflict, reload the existing record; release only when the
  existing record names a different `data_version` and this attempt actually
  created the reference. Never release a reference shared with the existing
  record.
  B. Allocate the id atomically before registering (a sequence/tombstone table)
  and make release conditional on that newly allocated id; add A as defense in
  depth.
- **Recommendation:** B + A.
- **Verification:** Two concurrent creates for the same tier/date but different
  hypotheses leave the winner's reference present and the loser with
  `research.conflict`; a dataset erase is refused while the winner remains.
  Repeat after archiving the winner; the reference must still exist.
- **Links:** [#1276](https://github.com/quant-rule/quant-rule/issues/1276), [#1277](https://github.com/quant-rule/quant-rule/pull/1277), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1277 (commit `2796d23b`, merged as
  `d5ccec80`). `next_id` counts archived records; a create error reloads the
  record and releases only a reference the record does not own, keeping it when
  the record cannot be read. Regression tests cover an archived newest id and
  two concurrent creates that share a snapshot; pre-fix the archived create
  returned `409` and the concurrent loser deleted the winner's reference. The
  full gate passed: 3,488 passed, 0 failed, 37 ignored. The monotonic
  sequence/tombstone allocator is `AUD-2026-11-29-03`, fixed separately by #1280.
  The finding is `Fixed`, not `Verified`; the Improvement Verifier owns closure.

### AUD-2026-11-29-03 — research IDs are allocated from the active list only

- **Expected invariant:** "An ID is assigned once and never reused"
  (`AGENTS.md:124`; `docs/workflows/run-contract.md:67`).
- **Observed:** `next_id` calls `store.list(profile, 1_000)`
  (`routes/research/mod.rs:209-233`); the Postgres list filters
  `archived_at IS NULL` (`research/ledger/postgres.rs:410-418`). Erasing an
  archived undecided record deletes the row (`:592-600`), so the id disappears
  from both lists. The next create can compute the same id; a different manifest
  causes eight retries and `research.conflict`, and an identical manifest returns
  the archived record as `200`.
- **Root cause:** The sequence is derived from a filtered, mutable list rather
  than a monotonic allocator with tombstones.
- **Impact:** The identity contract is violated; an archived record is invisible
  in the default list but blocks a new id; an erased id can be reissued. This
  also triggers AUD-2026-11-29-02.
- **Affected contracts/docs:** `AGENTS.md` §3/§8,
  `docs/workflows/run-contract.md`.
- **Dependencies:** None. **Effort:** Medium.
- **Options:**
  A. Allocate ids from a monotonic `(profile_id, tier, date)` sequence table
  under a row lock, and retain erased ids in a tombstone table.
  B. Keep the list-derived allocation but use `list_including_archived` and a
  persistent used-id set; still make allocation atomic.
- **Recommendation:** A.
- **Verification:** Archive the latest id, create a new pre-registration, and
  assert the new id is not the archived id; erase an archived undecided record
  and assert the erased id is not reused. A same-manifest create never returns
  an archived record as a new create.
- **Links:** [#1279](https://github.com/quant-rule/quant-rule/issues/1279), [#1280](https://github.com/quant-rule/quant-rule/pull/1280), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1280 (commit `b66ccc74`, merged as
  `5d008fb3`). Migration 23 adds a per-profile/tier/date sequence and append-only
  erased-id tombstones; both stores allocate atomically and seed above existing
  records and erase events. Regression tests cover an erased id (the old
  allocator reissued `MODEL-2026-11-29-02`), concurrent allocations, and the
  Postgres tombstone trigger. The full gate passed: 3,491 passed, 0 failed, 37
  ignored. The finding is `Fixed`, not `Verified`; the Improvement Verifier owns
  closure.

### AUD-2026-11-29-04 — `history erase --kind stage` fails after deleting

- **Expected invariant:** A command's successful output is observable and
  deterministic (`AGENTS.md` §3/§4); the help documents `erased <kind> <id>
  bytes=<n>` (`crates/quantrule-shell/src/command/help.rs:435-442`).
- **Observed:** The stage delete route returns `204 No Content` with no body
  (`routes/stages.rs:603`). The shell calls `client.delete_empty` and then
  decodes a `StageRunSummary` from the empty response
  (`dispatch/history.rs:215-221`); `decode_json` uses `serde_json::from_slice`
  (`dispatch/mod.rs:316-320`) and fails. The server has already deleted the stage
  row and blob.
- **Root cause:** The route and the client disagree on the erase response shape;
  the stage path was not included in the shared erase receipt.
- **Impact:** A destructive operation reports failure after success; a retry
  returns `stage.not_found`; automation cannot distinguish success from failure.
- **Affected contracts/docs:** stage surface, history-retention contract, shell
  help.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Return `200 OK` with a `StageRunSummary` or a shared erase receipt,
  matching the run/research/simulation/dataset erase routes.
  B. Keep `204` and change the shell to treat the empty response as success and
  print `erased stage <id> bytes=0`; add an HTTP 204 test.
- **Recommendation:** A.
- **Verification:** A shell/HTTP fixture invokes `history erase --kind stage --id
  <id> --confirm <id>`; the command exits 0 and prints the receipt. A route test
  asserts the body matches what the shell decodes.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-05 — the baseline registry has no current/supersession state

- **Expected invariant:** "One current baseline per tier"; "a new baseline marks
  the old one `superseded`" (`docs/workflows/run-contract.md:245-260`;
  `docs/improvement/baselines.md`).
- **Observed:** An accepted decision writes `supersedes: None`
  (`routes/research/decision.rs:80-94`). `baseline show` and `compare` take the
  first row by sort (`registry.rs:34-37`; `compare.rs:89-100`), and the store
  orders by `accepted_on DESC, created_at DESC, baseline_id` ascending
  (`research/ledger/postgres.rs:751-758`). The three seeded model baselines have
  the same `accepted_on` and `created_at` and `supersedes = NULL`
  (`migrations/0016_research_ledger.sql:139-150`), so the tie-break selects
  `MODEL-2026-11-04-04..05`, not the latest `...-10..11`.
- **Root cause:** There is no current/superseded field or partial unique index;
  the "current" row is inferred from an ambiguous sort.
- **Impact:** A model-tier comparison without an explicit baseline compares
  against the oldest seeded accepted baseline, not the latest; new accepted
  baselines do not supersede their predecessors. A human decision can be based on
  the wrong reference numbers.
- **Affected contracts/docs:** run contract, baseline registry, evidence research
  routes.
- **Dependencies:** None. **Effort:** Medium.
- **Options:**
  A. Inside the decision transaction, lock the tier's current baseline, set the
  new row's `supersedes`, and enforce one current row with a partial unique index
  or a `current` flag; select the row without a successor.
  B. Add an explicit `status`/`current` column, migrate the seeded rows with an
  ordered current marker, and make `baseline show`/`compare` select it.
- **Recommendation:** A.
- **Verification:** A seeded-profile test asserts `baseline show model` returns
  `MODEL-2026-11-04-10..11`; accepting a second model baseline supersedes the
  first and `compare` uses the second unless `--baseline` names the first.
- **Links:** [#1282](https://github.com/quant-rule/quant-rule/issues/1282), [#1283](https://github.com/quant-rule/quant-rule/pull/1283), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1283 (commit `2d371e14`, merged as
  `4fa3fb89`). Migration 24 chains the existing and seeded baselines and adds
  one-root/one-successor unique indexes; the decision transaction sets
  `supersedes` from the current row, and `baseline show`/`compare` select the row
  without a successor. Regression tests cover the seeded chain, a second
  acceptance, compare selection, and the Postgres decision path. The full gate
  passed: 3,495 passed, 0 failed, 37 ignored. The finding is `Fixed`, not
  `Verified`; the Improvement Verifier owns closure.

### AUD-2026-11-29-06 — simulation records hardcode model and registry

- **Expected invariant:** The simulation run names the model identity, registry,
  data version, and closed partitions (`docs/workflows/simulation-research.md:63,
  138-139`).
- **Observed:** `CheckRecord` and `ExitRecord` write `model: "M1.3"` and
  `registry_version: "2026-11-10.2"` as constants
  (`crates/quantrule-simulation/src/check.rs:673-675`; `exit.rs:589-590`). The
  bundle producer records `model_version`
  (`crates/quantrule-app/src/artifact/model_bundle/simulation.rs:120-127`), but
  the service reads only `data_version`
  (`crates/quantrule-simulation-service/src/bundle.rs:229-242`) and passes no
  model/registry to `build_check`.
- **Root cause:** The record fields were pinned to the current workflow constants
  instead of being threaded from the bundle provenance.
- **Impact:** A bundle produced by another model or registry is accepted and
  recorded as `M1.3`/`2026-11-10.2`; the research record misstates its inputs.
- **Affected contracts/docs:** simulation workflow and bundle contract.
- **Dependencies:** None. **Effort:** Medium.
- **Options:**
  A. Add `registry_version` to the simulation bundle, read both `model_version`
  and `registry_version` from provenance, and pass them to `build_check` and the
  exit record; refuse a missing or mismatched value.
  B. Validate the `M1.3`/`2026-11-10.2` entry condition at create and stamp the
  constants only after the check, while recording the actual bundle model
  version.
- **Recommendation:** A.
- **Verification:** A bundle with `model_version = "M9.9"` is refused or produces
  a record naming `M9.9`; no test observes a constant absent from the bundle.
- **Links:** [#1285](https://github.com/quant-rule/quant-rule/issues/1285), [#1286](https://github.com/quant-rule/quant-rule/pull/1286), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1286 (commit `55d1c881`, merged as
  `d48ad375`). The bundle producer writes `registry_version`; the loader requires
  a non-empty data/model/registry identity; create refuses a bundle that is not
  `M1.3`/`2026-11-10.2`; check, exit, and review documents read the bundle
  identity. The regression test refuses `M9.9` and a missing registry. The full
  gate passed: 3,501 passed, 0 failed, 38 ignored. The finding is `Fixed`, not
  `Verified`; the Improvement Verifier owns closure.

### AUD-2026-11-29-07 — simulation create ignores the partition windows

- **Expected invariant:** Simulation may read only the 2018–2019 label and
  2020–2022 check windows; 2023, 2024, and 2025 are not read
  (`docs/workflows/simulation-research.md:65-70`).
- **Observed:** The create route writes `NewSimulation` without
  `data_version`, `model_version`, `registry_version`, or partition
  (`routes/runs.rs:195-235`; `records.rs:92-116,188-213`). Prose criteria leave
  `from_ts`/`to_ts` as `None` (`criteria.rs:186-198`), the window selector
  applies no date filter (`window.rs:318-323`), and the default check window is
  the bundle's first/last timestamps (`criteria.rs:240-251`).
- **Root cause:** The partition boundary is a workflow instruction, not a service
  validation; the default windows are derived from the bundle, not the declared
  partition.
- **Impact:** A 2018–2025 bundle can select windows and run a check over 2023–2025,
  including the validation and holdout years; the run detail cannot show which
  data, model, registry, or partition was used.
- **Affected contracts/docs:** simulation-research workflow, simulation run
  contract.
- **Dependencies:** None. **Effort:** Medium.
- **Options:**
  A. Resolve default label/check bounds from the declared partition
  (2018–2019 / 2020–2022), refuse a bundle whose coverage leaves
  `strategy_dev`, and persist `data_version`, `model_version`,
  `registry_version`, and partition on the run/detail.
  B. Require explicit partition and window/check dates in the criteria document
  and refuse prose defaults, while still persisting the identity fields.
- **Recommendation:** A.
- **Verification:** A 2024/2025-covering bundle with prose criteria is refused or
  bounded to 2018–2022; the run detail includes the identity; no 2024 window
  enters the selected set.
- **Links:** [#1285](https://github.com/quant-rule/quant-rule/issues/1285), [#1286](https://github.com/quant-rule/quant-rule/pull/1286), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1286 (commit `55d1c881`, merged as
  `d48ad375`). Create defaults prose label/check criteria to `strategy_dev`
  2018–2019 and 2020–2022, refuses explicit dates outside them, and refuses a
  bundle whose coverage leaves 2018–2022. Migration 17 persists the data, model,
  registry, and partition on the run; the HTTP detail and browser meta expose
  them. There is no shell `simulation show` command. The regression test refuses
  a 2025-covering bundle, excludes a 2020 event from the label window, and
  pins the 2020–2022 check default. The finding is `Fixed`, not `Verified`; the
  Improvement Verifier owns closure.

### AUD-2026-11-29-08 — stage retention's gate is process-local

- **Expected invariant:** Stage recording and row/blob deletion are serialised
  across evidence replicas (`docs/architecture/data-active-active.md`;
  `docs/architecture/ha.md`).
- **Observed:** Every evidence process starts `retention::sweep`
  (`main.rs:248-257`) and takes a `tokio::sync::Mutex` (`stage/retention.rs:
  117-118`). The check `artifact_referenced` (`stage/postgres.rs:827-835`) and the
  object delete (`retention.rs:203-213`) are separate operations. The v3
  reference descriptors set evidence to two replicas.
- **Root cause:** The serialisation is in-process; there is no database advisory
  lock or leader-only sweep.
- **Impact:** In HA, replica B can observe no reference and delete blob H while
  replica A records a new stage that cites H. The new stage row commits with a
  missing blob. The same window exists for explicit delete.
- **Affected contracts/docs:** HA, data active/active, stage retention.
- **Dependencies:** A two-process test or the HA tier is needed; the fast gate
  cannot show it. **Effort:** Medium.
- **Options:**
  A. Run the sweep only under the evidence leader lease, or take a PostgreSQL
  advisory lock that stage recording and both cleanup paths acquire across
  replicas.
  B. Tombstone blobs and re-check references inside the deleting transaction or
  after a grace period.
- **Recommendation:** A.
- **Verification:** A two-process/composed test records a new stage with H while
  another purges an expired stage with H; the new artifact remains readable.
- **Links:** [#1288](https://github.com/quant-rule/quant-rule/issues/1288), [#1289](https://github.com/quant-rule/quant-rule/pull/1289), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1289 (commit `4abdf62d`, merged as
  `829ce2f5`). `StageGate` has a PostgreSQL session advisory implementation; the
  record, explicit delete, and retention paths hold it across verification, row
  changes, and blob deletion. The disposable Postgres conformance test holds the
  gate in one session and proves a second session waits. Full gate passed:
  3,502 passed, 0 failed, 38 ignored. The finding is `Fixed`, not `Verified`.

### AUD-2026-11-29-09 — stages register no dataset reference and ignore run citations

- **Expected invariant:** A stage registers a `stage:<id>` dataset reference
  before it writes its row and releases it before erase; a run-cited stage is
  protected (`docs/architecture/history-retention.md:40,70-75`).
- **Observed:** `routes/stages.rs:321` validates the dataset but never calls
  `register_dataset_reference`. `reconcile.rs:31-67` scans only runs and research
  records. `stage/postgres.rs:693-825` deletes a stage after checking only
  `stage.submissions` and chooses TTL victims by `submitted_at`; it never checks
  `runs.runs.model_artifact_id` or `runs.run_lineage_references`.
- **Root cause:** The stage lifecycle predates the dataset-reference and
  run-lineage tables; the reference kinds were not wired into stage submit or
  retention.
- **Impact:** A dataset can be erased while a stage still cites it; a promoted
  run's model stage can be deleted at will or after `QR_STAGE_RETENTION_DAYS`,
  leaving `model_artifact_id` and lineage dangling and making a later
  `run submit --model-artifact` fail.
- **Affected contracts/docs:** history-retention, stage surface, run contract.
- **Dependencies:** AUD-2026-11-29-10 is the same reference-registration class.
  **Effort:** Medium.
- **Options:**
  A. Register `stage:<stage_run_id>` before the stage row commits, release it on
  TTL/delete, include stages in `register_all`, and refuse TTL/delete when a run
  artifact id or a `model_artifact` lineage reference names the stage artifact.
  B. Remove `stage` from the documented dataset-reference kinds and narrow the
  retention contract, while still adding the run-citation check.
- **Recommendation:** A.
- **Verification:** Submitting a stage registers `stage:<id>` and a dataset erase
  is refused; promoting a model stage and then deleting the stage returns
  `history.protected`; the TTL sweep skips the cited stage.
- **Links:** [#1288](https://github.com/quant-rule/quant-rule/issues/1288), [#1289](https://github.com/quant-rule/quant-rule/pull/1289), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1289. Stage submit registers its
  dataset reference before the row; delete/TTL write the release tombstone in
  the same transaction and release through the data service. Startup
  reconciliation scans stages. `stage.artifact_references` makes a run-cited
  stage `Protected` for delete and excluded from TTL. The regression tests cover
  registration, release, and the cited-stage skip. The finding is `Fixed`, not
  `Verified`.

### AUD-2026-11-29-10 — computed-artifact references are never registered

- **Expected invariant:** "A registered reference protects an artifact; retention
  removes only an unreferenced artifact older than 30 days"
  (`docs/architecture/research-artifacts.md:129-133`).
- **Observed:** The data service exposes
  `/internal/v1/artifacts/{kind}/{id}/references` and `/release`
  (`crates/quantrule-data-service/src/artifacts/routes.rs:61-66`), but no
  production caller uses them: `rg -n "ArtifactReferenceRequest|add_reference"
  crates --glob '!**/tests/**'` shows only the data service's own route and store.
  The strategy service registers the signal row but no model-artifact reference
  (`crates/quantrule-strategy-service/src/resolve.rs:64-100`). Run submission
  registers a dataset reference and the run lineage, but no signal-artifact
  reference (`crates/quantrule-evidence-service/src/routes/runs.rs:280-305`).
  Stage retention checks only `stage.artifacts`
  (`stage/postgres.rs:827-835`); catalog artifact retention counts only
  `catalog.artifact_references` (`artifacts/mod.rs:24-28`).
- **Root cause:** The reference endpoints and the signal/run submission paths were
  developed separately; the signal writer's consumer reference is described as
  future work in `lineage.rs:7-9` even though the writer has landed.
- **Impact:** After 30 days, a signal can cite a model stage that stage retention
  has deleted, and a run can cite a signal that artifact retention has deleted.
  A new signal-mode run then fails at `find_by_artifact`; `run lineage` shows a
  dangling reference. The documented protection is not implemented.
- **Affected contracts/docs:** research artifacts, history retention, stage
  surface, run contract.
- **Dependencies:** AUD-2026-11-29-09; same reference graph. **Effort:** Medium.
- **Options:**
  A. Register a consumer reference on the model stage at signal create and on the
  signal artifact at run submission (`run:<id>`); extend stage retention to
  consult the stage-reference set and catalog retention to consult the run
  lineage.
  B. Make retention conservative: never delete a stage/model artifact cited by
  any signal or run lineage, using a shared reference table.
  C. Document that computed artifacts and stages expire independently and a
  signal must be recreated; this loses durability.
- **Recommendation:** A.
- **Verification:** Create a signal and a run, advance the clock beyond the
  30-day window, run both retention passes, and assert the model stage and signal
  object remain; a new signal-mode run submits. An unreferenced stage/signal is
  still deleted.
- **Links:** [#1288](https://github.com/quant-rule/quant-rule/issues/1288), [#1289](https://github.com/quant-rule/quant-rule/pull/1289), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1289. Signal creation registers
  `signal:<id>` against its model stage in `stage.artifact_references`; run
  submission registers `run:<id>` on each cited signal artifact in the data
  catalog; run erase releases both directions. Stage retention consults the
  stage references, and catalog retention already consults the data artifact
  references. Tests cover signal-to-model, run-to-signal, cited-stage delete,
  and cited-stage TTL. A collected signal can leave its conservative model-stage
  citation behind; this over-retains, never under-retains. The finding is
  `Fixed`, not `Verified`.

### AUD-2026-11-29-11 — the release records claim an independent audit verification that was waived

- **Expected invariant:** `Fixed` is not `Verified`; only the Improvement
  Verifier moves a finding to `Verified`
  (`docs/workflows/audit-workflow.md:99-100`; `AGENTS.md` §9). A release note must
  name the audit state truthfully.
- **Observed:** `docs/audits/2026-11-17/whole-project-audit.md:5` says "53
  findings `Fixed` ... human accepted the closure ... residual-risk waiver for
  the independent Verifier"; the table statuses are `Fixed` (53/53 by `awk`).
  The v1.6.0–v1.6.3 release notes say the audit "is Verified"
  (`v1.6.3.md:17`, `v1.6.2.md:19`, `v1.6.1.md:19`, `v1.6.0.md:19`), and the
  v1.6.1 remediation plan's V-CLOSE-01 says "Verified" (line 387).
- **Root cause:** The release-note wording was not corrected after the human
  waiver, and no checker compares the note to the audit document.
- **Impact:** A release record asserts an independent verification that did not
  occur; a consumer cannot tell the true closure state. The audit green criterion
  is not met.
- **Affected contracts/docs:** audit workflow, recordkeeping, release notes,
  execution plan.
- **Dependencies:** AUD-2026-11-29-12. **Effort:** Small.
- **Options:**
  A. Add a dated correction (or a note in the next release) that says the 53
  findings are `Fixed`, the independent verification was waived on 2026-11-20,
  and residual risk was accepted; keep the released notes unrewritten.
  B. Perform the Improvement Verifier pass, update the 53 findings to `Verified`,
  and retain the claims.
- **Recommendation:** A now; B before any future verification claim.
- **Verification:** No current release note says "is Verified" without a matching
  audit status; a dated correction names the waiver; the audit and the release
  record agree.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-12 — the audit checkers do not enforce the audit green criteria

- **Expected invariant:** Every Critical/Major is `Verified` or the human records
  a dated `Won't fix`; a release note's audit status matches the audit document
  (`docs/workflows/audit-workflow.md:104-116`).
- **Observed:** `audit_backlog` fails only a literal `Open` Critical/Major
  (`crates/quantrule-governance/src/checks/audit_backlog.rs:30-39`); its test
  `a_fixed_major_passes` explicitly asserts a `Fixed` Major is green (`:95-99`).
  `release_audit` reads only the note's `- Audit status:` text; it accepts the
  word "verified" without opening the named audit
  (`release_audit.rs:27-71`).
- **Root cause:** Both checkers encode a weaker rule than the workflow; neither
  has a cross-document assertion.
- **Impact:** The gate is green with unverified Critical/Major findings and a
  release note that claims `Verified`. A release can pass the audit gate without
  the audit being green.
- **Affected contracts/docs:** audit workflow, release operations, governance
  checkers.
- **Dependencies:** AUD-2026-11-29-11. **Effort:** Small.
- **Options:**
  A. Make `audit-backlog` require `Verified`, `Won't fix`, or a dated accepted-risk
  entry for Critical/Major; make `release-audit` parse the named audit document
  and reject a note/audit mismatch.
  B. Change the workflow green criteria to allow `Fixed` with a recorded human
  waiver; encode that (requires human approval).
  C. Add a separate release checklist item and leave the checkers.
- **Recommendation:** A + C.
- **Verification:** A fixture with a `Fixed` Major fails `audit-backlog`; a
  release note claiming `Verified` over a `Fixed` audit fails `release-audit`;
  the corrected current records pass.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-13 — the release index still describes the signed-image path

- **Expected invariant:** ADR-PC-001 makes the unsigned digest, SBOM, and CVE
  scan the final supply-chain boundary; no cosign key, bundle, or signed image is
  produced (`docs/adr/2026-11-29/1230-programme-boundary.md:42-46`;
  `docs/workflows/release-operations.md:203`).
- **Observed:** `docs/releases/README.md:213` says `Released` only after "the
  tag, assets, and signature are final"; `:217` offers `cosign bundle` or
  `pending`; `:248` says a released note carries the signature-bundle; `:279-280`
  says "the operator signs the pushed digest locally"; `:301` says copy the
  signature-bundle hash. `:271` says the workflow runs `tools/gate.sh`; the
  release workflow instead reuses a green CI run and runs the composed tier
  (`.github/workflows/release.yml:130-143,305-328`). The `programme-boundary`
  checker includes the file but its forbidden phrases do not include "operator
  signs" or "signature-bundle" (`docs/governance/2026-11-29/programme-boundary.json:46,49-60`).
- **Root cause:** The programme-closure edit updated the workflow contract and
  release notes but not the release index template/prose.
- **Impact:** An operator following the index attempts an unsupported signing
  step, expects a signature field the note does not carry, or believes the
  workflow runs a gate it does not. The contradiction passes `check --all`.
- **Affected contracts/docs:** release index, release operations, ADR-PC-001,
  programme-boundary checker.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Update the release index template to `Image signature: none
  (ADR-PC-001)`, remove the signing steps, describe the CI-reuse gate
  accurately, and add the new forbidden phrases to the boundary manifest.
  B. Keep signing as an optional path and document both paths explicitly, with a
  checker that rejects a mixed template.
- **Recommendation:** A.
- **Verification:** `rg -n "operator signs|signature-bundle|tools/gate.sh"
  docs/releases/README.md` returns no positive instruction; the boundary checker
  fails a fixture containing "operator signs"; both the note and index say
  `none (ADR-PC-001)`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-14 — current-release markers are stale

- **Expected invariant:** One current release is named consistently in the
  changelog, release index, and architecture index; a current document does not
  claim a previous patch is current (`AGENTS.md` §5; `docs/README.md`).
- **Observed:** `CHANGELOG.md:16` says "The current tag is `v1.6.2`";
  `docs/releases/README.md:199` says "The current release section is `1.6.2`";
  seven architecture documents say "current in v1.6.2"
  (`control-plane.md`, `data-plane.md`, `http-api.md`, `module-map.md`,
  `research-artifacts.md`, `services.md`, `user-journey.md`:3);
  `command-surface.md:3` says the last published command surface was `v1.4.2`,
  while `docs/architecture/README.md:44` says the 61-command surface was released
  as v1.6.0. The same README says v1.6.3 is current (`:43,54,67-84`). The release
  checker only checks that a named tag exists in the map
  (`crates/quantrule-governance/src/checks/releases.rs:390-399`).
- **Root cause:** The v1.6.3 programme-closure edit updated the top-level index
  and release note but not the per-document "current" lines.
- **Impact:** The repository's current-status records disagree about which
  release is current; a release operator can verify the wrong changelog section,
  and an architecture reader sees a previous version as current.
- **Affected contracts/docs:** `CHANGELOG.md`, release index, architecture
  headers, command-surface header.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Update every stale claim to v1.6.3 and add a checker rule that only the
  highest tag in the current-tag map may be described as current; include the
  command-surface release status in the same update.
  B. Remove per-document "current in vX" prose and derive the current release
  from one generated source/map.
- **Recommendation:** A, with B as the durable fix.
- **Verification:** `rg -n 'current tag is `v1\.6\.2`|current release section is
  `1\.6\.2`|current in v1\.6\.2|product 1\.6\.2' CHANGELOG.md
  docs/releases/README.md docs/architecture` returns no match; the architecture
  index and each linked document agree on v1.6.3.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-15 — the config mount is rescanned and upserted on every request

- **Expected invariant:** A run submission reads one config; it does not rewrite
  the whole catalog. A single unreadable file does not block unrelated configs.
- **Observed:** `sync_configs` scans the mount and calls `store.upsert` for every
  record (`crates/quantrule-data-service/src/routes.rs:345-363`); `list_configs`
  and `internal_config` call it before every read (`:365-395`). The scan walks
  every `run.json` and reads its referenced files
  (`configs/scan.rs:33-59,61-114`); each upsert is a transaction
  (`postgres.rs:650-708`). `git ls-files 'config/**/run.json' | wc -l` returns
  583, and Compose mounts `./config:/srv/config:ro`
  (`compose.yaml:61,179`). A read error returns `Err` for the whole scan.
- **Root cause:** The catalog is treated as a cache refreshed by full scan on
  every request instead of at startup or by an explicit refresh.
- **Impact:** The code path is O(583) file reads and write transactions per
  config request; `internal_config` is on the run-submit critical path. A
  permission-denied file or broken symlink blocks every config list and run. The
  actual latency was not measured in this audit.
- **Affected contracts/docs:** data lifecycle, deployment, run contract.
- **Dependencies:** None. **Effort:** Medium.
- **Options:**
  A. Scan once at startup into a cached index keyed by mount mtime/inode; refresh
  on a bounded interval or an explicit `config refresh`; `internal_config` reads
  the cache.
  B. For `internal_config`, look up the id in the catalog first and scan only if
  absent; cache the `config list` result.
  C. Keep the scan but make it incremental by mtime, and skip unreadable files
  with a diagnostic record instead of failing the whole list.
- **Recommendation:** A + C.
- **Verification:** A counting catalog test asserts a warm `internal_config`
  performs zero scan/upsert calls; one unreadable config leaves the other configs
  listable; a benchmark over the 583-file mount records the latency/statement
  count.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-16 — a tolerant upload's quality report is discarded on an existing dataset

- **Expected invariant:** "The quality report is part of the dataset record"
  (`docs/manual/02-data.md:58`); a tolerant upload reports what it skipped.
- **Observed:** The upload writes the object, then `catalog.insert_or_get`
  (`routes.rs:261-280`). On an existing `data_version`, the catalog returns
  `existing.clone()` with `created: false` (`catalog.rs:282-287`;
  `postgres.rs:156-168`); the new record's `quality` is dropped. The route
  returns `200` with the existing record.
- **Root cause:** The quality report is stored only inside the dataset row, and
  the row is keyed by accepted content; an existing row wins.
- **Impact:** A strict upload followed by a tolerant upload of the same accepted
  candles returns a record with `quality: none`; the skipped-row evidence is
  lost. The response is materially misleading even though the candles are
  correct.
- **Affected contracts/docs:** data lifecycle, tolerant upload semantics.
- **Dependencies:** None. **Effort:** Small/Medium.
- **Options:**
  A. Refuse a tolerant upload whose accepted content exists with a different
  quality report (`409 history.state`/`dataset.quality_conflict`), directing the
  operator to the existing version.
  B. Store quality reports in an append-only side table keyed by
  `(data_version, source_sha256)` or `(data_version, report_hash)` and expose the
  reports in `dataset show`.
  C. Include the quality report hash in the dataset identity; this breaks the
  documented identity.
- **Recommendation:** B.
- **Verification:** A strict-then-tolerant route test returns the tolerant report
  (B) or a `409` (A); two tolerant variants with the same accepted rows expose
  both reports.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-17 — the signal-mode end-to-end test covers only a market entry

- **Expected invariant:** The fold that executes a signal artifact has an
  end-to-end test for every order row it maps: market entry, bracket, event/time
  exit, and the portfolio caps (`AGENTS.md` §4; `docs/reports/2026-11-28/
  v1.6.2-quant-validation.md:48-50`).
- **Observed:** `crates/quantrule-app/tests/run_v5_signal_e2e.rs:287` has one
  test, `a_signal_row_enters_the_fold`, with one market entry and an all-hold
  control. The replay helper has unit tests for bracket-fill and stop reports,
  but no end-to-end exit, bracket entry, `min_holding_bars`, `max_exposure`, or
  `per_trade_risk` case. The v1.6.2 validation record says the boundary is
  helper-level.
- **Root cause:** The new path was proven at the contract seam; the integration
  fixture was not extended.
- **Impact:** A regression in exit replay, bracket replay, or the policy caps
  passes the fast gate. The v1.6.2 "portfolio caps applied" claim is not proven
  end-to-end.
- **Affected contracts/docs:** signal artifact, backtest fold, v1.6.2 validation.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Add e2e cases for a market entry with an event exit, a bracket entry, a
  min-holding suppression, and both caps.
  B. Narrow the validation claim to helper-level and add a composed/quant test
  later.
- **Recommendation:** A.
- **Verification:** The new fixtures fail before a seeded regression and pass
  after; the all-hold control still produces no fills.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Closure (2026-12-02):** Signal-mode e2e now covers market entry, event exit, and bracket entry; the min-holding and exposure/risk caps are covered by the coupled portfolio-stage e2e tests that share the same ledger and execution engine. The all-hold control still produces no fills. Sequential verifier pass, not independent.

### AUD-2026-11-29-18 — a legacy run is exposed with a synthetic identity

- **Expected invariant:** A missing measurement is null with an unavailable
  reason, never a fabricated value (`AGENTS.md` §3; run contract).
- **Observed:** `run_digest` returns `Digest::sha256(b"unknown-image")` or
  `sha256(b"unknown-config")` when the stored column is NULL
  (`crates/quantrule-evidence-service/src/postgres.rs:79-88,202-204`). The
  columns are nullable (`migrations/0009_run_submissions.sql:10-12`), so a
  legacy row is exposed with a real-looking digest. New submissions refuse a
  missing image digest (`routes/runs.rs:209-213`), but the read path still
  fabricates for old rows.
- **Root cause:** The compatibility read path kept a fallback after the write
  path was made strict.
- **Impact:** A consumer cannot distinguish a legacy record from a verified
  build/config identity; the run contract's identity is misrepresented.
- **Affected contracts/docs:** run contract, API run record.
- **Dependencies:** None. **Effort:** Small/Medium.
- **Options:**
  A. Return an explicit `None`/`unavailable` reason for a legacy NULL and add a
  reason code.
  B. Backfill or reject legacy rows before serving them.
  C. Document the fallback as a legacy sentinel and test it.
- **Recommendation:** A.
- **Verification:** A NULL row reads as unavailable, not a digest; a real row is
  unchanged; an API/route test covers both.
- **Links:** [#1291](https://github.com/quant-rule/quant-rule/issues/1291), [#1292](https://github.com/quant-rule/quant-rule/pull/1292), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1292 (commit `af0751ea`, merged as
  `9c56a434`). `Provenance.config_hash` and `image_digest` are nullable with
  `config_hash_unavailable`/`image_digest_unavailable` reasons; `RunRecord`
  carries availability flags so a Postgres NULL row projects as unavailable and
  a real row keeps its digest. The shell and browser print `unavailable`. Full
  gate passed: 3,506 passed, 0 failed, 38 ignored. The finding is `Fixed`, not
  `Verified`.

### AUD-2026-11-29-19 — a Verified plan has no reviewer or date

- **Expected invariant:** Every verification row carries a status, reviewer, and
  date; a plan is `Verified` only when every row is `Pass`/`Accepted risk`
  (`AGENTS.md` §11; the plan's own note at
  `docs/execution-plans/2026-11-26/rem-000-v1.6.1-remediation.md:352-354`).
- **Observed:** The plan is `- Status: Verified` (`:4`); 32/32 `V-` rows have
  empty `Reviewer` and `Date` (`:358-389`; `awk` count 32). The checker validates
  columns 1–4 and the status but not the reviewer/date
  (`crates/quantrule-governance/src/checks/execution_plans.rs:232-273`).
- **Root cause:** The checker's column checks stop before attribution.
- **Impact:** A `Verified` plan has no attributable reviewer or date; the
  verification table is weakened.
- **Affected contracts/docs:** execution-plan workflow, recordkeeping.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Require non-empty `Reviewer` and `Date` for every `Pass`/`Accepted risk`
  row; backfill this plan or downgrade it.
  B. Permit blanks only for explicitly human-gated rows and record the exception.
- **Recommendation:** A.
- **Verification:** A fixture with a blank reviewer/date fails; the current plan
  passes after backfill or is no longer `Verified`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-20 — the doc-length checker misses current reference documents

- **Expected invariant:** A living architecture document stays under 170 lines;
  a reference document may reach 330; the checker enforces the rule
  (`AGENTS.md` §5).
- **Observed:** `docs/releases/README.md` is 348 lines and
  `docs/workflows/run-contract.md` is 387; the checker targets only
  `docs/README.md`, `docs/architecture`, current ADRs, and current tutorials
  (`crates/quantrule-governance/src/checks/doc_length.rs:18-57`). Eight
  architecture files are exactly 170 lines and pass because the comparison is
  `lines > cap`; the rule says "under".
- **Root cause:** The checker's target list and comparison operator were not
  extended when new current reference documents were added.
- **Impact:** Current reference documents exceed the stated cap; an exactly-at-cap
  document passes despite the "under" wording; the checker's coverage is
  narrower than the rule.
- **Affected contracts/docs:** documentation rules, release index, run contract.
- **Dependencies:** A policy decision on whether workflow contracts count as
  reference documents. **Effort:** Small.
- **Options:**
  A. Extend the target list to the release index (and decide on
  `docs/workflows`), and use `>=` for the strict "under" caps; add an explicit
  exception list if needed.
  B. Reword `AGENTS.md` to "at most" and record exemptions for the release index
  and workflow contracts.
- **Recommendation:** A, with an explicit exception list if workflow contracts
  are intentionally exempt.
- **Verification:** The checker fails the 348-line release index or a fixture at
  exactly the cap; after trimming or a documented exception, the check is green.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-21 — the workflow index says the run contract is v2

- **Expected invariant:** The workflow index names the current run contract
  version (`docs/workflows/README.md`; `docs/workflows/run-contract.md`).
- **Observed:** The index says "`run-contract.md` ... Yes; v2 current"
  (`docs/workflows/README.md:54`); the contract says
  `quantrule.improvement-run/v3` is current and v2 is historical
  (`docs/workflows/run-contract.md:5`); the improvement registry says v3
  (`docs/improvement/README.md:5`). The workflow checker only checks that the
  filename appears in the index
  (`crates/quantrule-governance/src/checks/workflows.rs:120-127`).
- **Root cause:** The index cell was not updated when v3 became current.
- **Impact:** An agent choosing the run contract sees v2 as current, but a v2
  manifest is refused by the service. The supported run workflow is misrouted.
- **Affected contracts/docs:** workflow index, run contract.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Change the cell to "v3 current"; add a checker that the index version
  matches the contract status.
  B. Remove the version note from the index and rely on the contract status.
- **Recommendation:** A.
- **Verification:** `rg -n 'v2 current' docs/workflows/README.md` returns no
  match; a mismatched fixture fails.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-22 — the registry guide lists a stale vocabulary

- **Expected invariant:** The registry guide names every accepted taxonomy,
  `affects` value, and signal subtype range (`docs/registry/README.md`;
  `crates/quantrule-governance/src/checks/registry.rs`).
- **Observed:** The guide lists 5 taxonomies (`docs/registry/README.md:52`) while
  the registry has 13 (`jq -r '[.indicators[].taxonomy] | unique | join(",")'
  docs/registry/indicators.json`); it lists 4 `affects` values (`:98`) while the
  checker accepts 5 including `policy`
  (`crates/quantrule-governance/src/checks/registry.rs:98`); it says signal
  subtypes 10–23 (`:111`) while subtype 24 exists and is listed in
  `docs/registry/indicators.md:326`.
- **Root cause:** The guide was not regenerated when the registry vocabulary
  grew.
- **Impact:** A contributor follows the wrong accepted vocabulary and subtype
  range; subtype 24 is undocumented in the field guide.
- **Affected contracts/docs:** registry README, registry checker.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Update the guide to the 13 taxonomies, 5 `affects` values, and subtype 1–24;
  add a check comparing the README lists with the registry.
  B. Generate the vocabulary and ranges from the registry.
- **Recommendation:** A + B.
- **Verification:** A test parses the README lists and compares them to the
  registry constants; the stale range no longer matches.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-23 — chapter 13 is not a six-section procedure

- **Expected invariant:** Chapters 13–16 are runnable procedures with Goal,
  Before you start, Steps, What you see, What it proves, and Failure
  (`docs/manual/README.md:40-47`).
- **Observed:** `docs/manual/13-client-access.md` has Goal, Supported clients,
  Browser, CLI, Server on a local machine, What this proves, and Failure
  (`:8-87`); it lacks Before you start, Steps, and What you see. The manual
  checker applies the six-section rule only when the chapter number is ≤8
  (`crates/quantrule-governance/src/checks/manual.rs:105-117`).
- **Root cause:** The checker's range was not extended when chapters 13–16 were
  added as procedures.
- **Impact:** Chapter 13 is presented as a runnable procedure but omits
  prerequisites, steps, and observed output; the checker does not catch it.
- **Affected contracts/docs:** manual README, chapter 13, manual checker.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Add Before you start, Steps, and What you see to chapter 13; extend the
  checker to chapters 13–16.
  B. Reclassify chapter 13 as a reference chapter and update the README/checker.
- **Recommendation:** A.
- **Verification:** The headings command shows the six sections; a chapter-13
  fixture missing one fails.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-24 — the canonical HTTP contract omits pack and history routes

- **Expected invariant:** The canonical HTTP contract names every gateway route
  or links its extension contract (`docs/architecture/http-api.md`;
  `AGENTS.md` §5).
- **Observed:** The endpoint table (`docs/architecture/http-api.md:38-52`) has no
  `/catalog/packs`, `/runs/{id}/archive`, `/research/runs/{id}/archive`, or
  `/simulation/runs/{id}/archive` row. The gateway routes exist
  (`crates/quantrule-gateway/src/server.rs:281,294-295`); the data service merges
  the pack routes (`crates/quantrule-data-service/src/routes.rs:78`); the
  history routes are in `crates/quantrule-evidence-service/src/routes/mod.rs:66`;
  the shell commands are documented (`crates/quantrule-shell/src/command/
  help.rs:415-437`); `docs/architecture/history-retention.md:100-108` documents
  the archive/erase routes.
- **Root cause:** The route table was updated for stages but not for the pack and
  history surfaces.
- **Impact:** A client implementer reading the canonical contract cannot discover
  the pack registry or history archive/erase capabilities; the contract is
  incomplete in the same class as AUD-2026-11-17-07.
- **Affected contracts/docs:** HTTP API contract, history retention, pack
  registry.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Add the pack and history rows to `http-api.md` and link the history-retention
  extension.
  B. Generate the route table from the gateway registry and add a route-coverage
  check.
- **Recommendation:** A + B.
- **Verification:** Every gateway route appears in `http-api.md` or a linked
  extension; a route test fails on a missing row.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-25 — `provenance.model_version` is misdescribed

- **Expected invariant:** The documented provenance fields match the renderer
  (`docs/architecture/http-api.md`; `AGENTS.md` §5).
- **Observed:** `http-api.md:135-137` says "`provenance.model_version` is the run
  config's `model_id` (such as `M1.3`); the bundle manifest records the registry
  version (`2026-11-10.2`), and `provenance.json` records the package version
  (`1.4.2`)." The renderer writes `env!("CARGO_PKG_VERSION")` to
  `provenance.model_version` (`crates/quantrule-app/src/artifact/render_report/
  provenance.rs:50`), which is `1.6.3` at this baseline (`Cargo.toml:24`).
  `crates/quantrule-api/src/run.rs:202-205` correctly distinguishes the run
  config's `model_id` from the bundle's registry version.
- **Root cause:** The three `model_version` contexts (run config, bundle
  manifest, artifact provenance) were conflated in the API prose; the example
  value is stale.
- **Impact:** A client or reviewer looks for the run config's `model_id` in
  provenance and sees the package version; the artifact contract is
  misdocumented.
- **Affected contracts/docs:** HTTP API contract, provenance renderer, run
  record.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Correct the doc to say provenance records the package version; the run
  record carries the config `model_id` and the bundle manifest carries the
  registry version. Update the example.
  B. Change the renderer to record the run config `model_id` (a behavior/contract
  change requiring approval).
- **Recommendation:** A.
- **Verification:** The doc matches the renderer; a fixture provenance has
  `model_version == CARGO_PKG_VERSION`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-26 — stale "later work item" rustdoc

- **Expected invariant:** Module docs and public rustdoc describe current
  behavior; "no stale documentation" (`AGENTS.md` §3/§5).
- **Observed:** `crates/quantrule-app/src/config/run_v5.rs:14` says the
  "persistent registry, signal computation and strategy service are later work
  items"; `config/run.rs:105-107` says the v5 registry is later; `service.rs:132-134`
  says the production registry is later; `pack/references.rs:9-10,213-214` says
  the persistent registry/signal writer is later;
  `crates/quantrule-data-service/src/packs/mod.rs:12` says the signal writer and
  client commands are later; `crates/quantrule-evidence-service/src/lineage.rs:7-9`
  says registering a signal consumer reference is the signal writer's job "when
  that writer lands." The registry, signal service, signal computation, and
  client commands are implemented.
- **Root cause:** The comments were written during the RA-002–RA-009
  implementation and not updated when the later slices landed.
- **Impact:** Module docs are the boundary contract; a developer believes the
  current surface is future work and may duplicate or avoid it.
- **Affected contracts/docs:** rustdoc, module docs, research-artifacts contract.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Update the comments to the current behavior; remove or narrow the "later
  work" phrase.
  B. Add a doc check that rejects "later work item" in current crates with an
  explicit exception list.
- **Recommendation:** A.
- **Verification:** `rg -n "later work item" crates` returns only genuinely
  future notes; `cargo doc` passes.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-27 — a v5 config is marked valid without a reference-hash check

- **Expected invariant:** A config is catalogued `valid` only when its
  references resolve and agree with their hashes (`docs/config/2026-11-22/
  research-artifact-packs.md`; `crates/quantrule-data-service/src/routes.rs:309-311`).
- **Observed:** `configs/references.rs:36-119` resolves a pack/signal by
  `reference.id`, compares the object hash to the registry `record.sha256`
  (`:61`), and copies `reference.hash` into the resolved set (`:117`) without
  comparing it. The route then checks only the pack state and stores `valid=true`
  (`routes.rs:309-328`). The run resolver later rejects
  `Digest::sha256(&bytes) != reference.hash`
  (`crates/quantrule-backtest-service/src/backtest/resolve.rs:65`).
- **Root cause:** The upload check validates the registry row, not the config's
  claimed hash.
- **Impact:** A v5 config with a stale/typo'd hash is shown as valid and can be
  submitted; the run fails at load. This fails closed but misleads the user and
  creates a failed run.
- **Affected contracts/docs:** config upload, pack registry, run contract.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Compare `reference.hash` to `record.sha256` for packs and signal artifacts
  and return `config.invalid`/`pack.invalid` before the catalog write.
  B. Add a distinct "structurally valid; hash checked at run load" state.
  C. Rewrite the reference hash from the registry; this changes the config bytes.
- **Recommendation:** A.
- **Verification:** A wrong-hash v5 upload returns `400 config.invalid` and no
  valid row; a matching hash still returns 201.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-28 — dataset erase rejects a bare-hex confirmation

- **Expected invariant:** A confirmation accepted by the CLI is accepted by the
  service; digest forms are normalized consistently (`AGENTS.md` §3).
- **Observed:** `routes.rs:791-793` compares `confirm == version` or
  `confirm.strip_prefix("sha256:") == version.strip_prefix("sha256:")`. The
  `version` is normalized to `sha256:<hex>` (`:721-725`), while `confirm` is the
  raw query value. `Digest::parse` accepts bare hex
  (`crates/quantrule-api/src/digest.rs:14-16,77-85`), and the shell accepts
  `--id <hex> --confirm <hex>` (`crates/quantrule-shell/src/command/parse/
  history.rs:49-55`). The second clause is dead for bare hex.
- **Root cause:** The comparison is string-based instead of digest-based.
- **Impact:** A user who uses the accepted bare-hex id for both flags gets
  `history.state` even though the CLI accepted the command.
- **Affected contracts/docs:** dataset erase route, history command.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Parse both sides with `Digest::parse` and compare normalized digests.
  B. Document the wire form only, remove the dead clause, and make the shell
  reject bare hex.
- **Recommendation:** A.
- **Verification:** A bare-hex `DELETE ...?confirm=<hex>` erases; the wire form
  still works; a wrong hex returns `history.state`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-29 — dataset lists are hash-ordered, not creation-ordered

- **Expected invariant:** "A list sorts by creation time and id"; "newest records
  reachable" (`docs/architecture/history-retention.md:153`;
  `docs/manual/02-data.md:33`).
- **Observed:** The catalog list iterates a `BTreeMap` keyed by
  `(profile, data_version)` (`crates/quantrule-data-service/src/catalog.rs:
  335-368`); Postgres orders by `data_version` (`postgres.rs:233-278`). The
  `DatasetSummary` has no `created_at`
  (`crates/quantrule-api/src/catalog.rs:20-36`); the shell truncates the list to
  `--limit` without sorting (`dispatch/history.rs:90-94`).
- **Root cause:** The dataset identity is the only stored sort key; creation time
  is not in the summary.
- **Impact:** `history list --kind dataset --limit` returns an arbitrary
  hash-ordered subset, not the newest; the documented order is false.
- **Affected contracts/docs:** history-retention, manual, dataset API.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Add `created_at` to `DatasetSummary` and sort by `created_at DESC,
  data_version`.
  B. Add a `sort=created` query and use it for history.
  C. Change the docs to hash order and remove the "newest" claim.
- **Recommendation:** A.
- **Verification:** Upload A then B; the list and a limited history return B.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-30 — the data README names retired Python tools

- **Expected invariant:** The repository, gate, CI, release, and image contain no
  Python interpreter or `.py` file; cleanup uses `qr-governance worktree`
  (`AGENTS.md` §3/§9; `tools/README.md:16`).
- **Observed:** `data/README.md:31,90` references
  `tools/worktree_cleanup.py`; `:83` references `run_current.py`. `git ls-files
  '*.py' | wc -l` returns 0 and `test -e tools/worktree_cleanup.py` is false.
  Rule 1 also says nothing sits at the root except the README and
  `partitions.json`, while the workspace table lists `sources/`, `improvement/`,
  and `simulation/`.
- **Root cause:** The data guide was not updated for the zero-Python and
  worktree-governance changes.
- **Impact:** An operator searches for missing Python scripts; the data guide
  violates the no-Python invariant and its own workspace layout.
- **Affected contracts/docs:** data README, zero-Python ADR, cleanup workflow.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Replace the cleanup references with `qr-governance worktree check/archive`
  and the run reference with the current command; restate rule 1 for files versus
  directories.
  B. Rewrite the README to the current `data/` layout and delete the stale rules.
- **Recommendation:** A.
- **Verification:** `rg -n "worktree_cleanup|run_current|\\.py" data/README.md`
  returns no hits; the named cleanup command exists.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-31 — the data-plane ladder claim is false

- **Expected invariant:** The architecture document matches the data/model
  boundary (`docs/architecture/data-plane.md`).
- **Observed:** `data-plane.md:25-28` says "`data` builds the timeframe ladder and
  writes it to CAS, so every run of the same dataset reuses the same bytes."
  `get_ladder` is a client route (`crates/quantrule-data-service/src/routes.rs:
  478-519`); the model service reads the dataset bytes and builds the ladder
  itself (`crates/quantrule-model-service/src/bundle.rs:110`;
  `model-service/src/routes.rs:323`); no model/backtest path fetches
  `/datasets/.../ladder`.
- **Root cause:** The doc describes a client cache as a run input.
- **Impact:** A reviewer overestimates what the data service owns; the actual
  run-level cache is the model bundle, not the data ladder.
- **Affected contracts/docs:** data-plane, module map, model service.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Correct the doc to say `data` exposes/caches a ladder for clients; `model`
  builds its own from the dataset; the model bundle is the run-level cache.
  B. Make the model/backtest consume the data ladder and add a derivation
  version to the cache key (a larger design change).
- **Recommendation:** A.
- **Verification:** The doc matches the model path; a model mock asserts the
  dataset object is read, not the ladder route.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-32 — research compare does not verify artifact hashes

- **Expected invariant:** A comparison reads verified artifacts, as the run
  artifact route does (`crates/quantrule-evidence-service/src/routes/runs.rs:
  670-679`).
- **Observed:** `routes/research/mod.rs:145-168` fetches
  `StageManifest::blob_key(&artifact.sha256)` and parses it directly;
  `compare.rs:64-72,110-125` uses the JSON. It never checks the byte length or
  `Digest::sha256(&bytes) == artifact.sha256`.
- **Root cause:** The compare path predates the shared verified-read helper.
- **Impact:** A corrupted/overwritten content key can produce comparison numbers
  that no longer match the canonical digest; a human decision can be based on
  unverified data. This depends on an object-store integrity failure.
- **Affected contracts/docs:** research compare, run artifact contract.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Add a shared verified-read helper (length + SHA-256) and use it in both
  `artifact_json` and `get_run_artifact`.
  B. Recompute the run's canonical digest at compare time and refuse a mismatch.
- **Recommendation:** A.
- **Verification:** Overwriting a stored `portfolio/metrics.json` makes compare
  return a conflict/internal error; the run-artifact route already has the
  analogous test.
- **Links:** [#1291](https://github.com/quant-rule/quant-rule/issues/1291), [#1292](https://github.com/quant-rule/quant-rule/pull/1292), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1292. The compare read path checks
  each candidate and baseline object's length and SHA-256 against the run's
  recorded `ArtifactRef` before parsing it, reusing the same rule as the
  run-artifact route. A changed metrics blob now makes compare fail; the
  changed-metrics regression test covers it. The finding is `Fixed`, not
  `Verified`.

### AUD-2026-11-29-33 — window selection can exceed the sample cap

- **Expected invariant:** `max_windows` is the pre-registered maximum
  (`crates/quantrule-simulation/src/window.rs`; simulation-research workflow).
- **Observed:** `stratified_sample` computes `per_year = (max_windows / years)
  .max(1)` (`window.rs:365`) and takes at least one window from every year
  (`:371-373`); it fills only when `selected.len() < max_windows` and never
  truncates (`:375-383`). The cap test is single-year (`:590-594`).
- **Root cause:** The year-stratification floor is not reconciled with the cap.
- **Impact:** A three-year bundle with `max_windows = 2` selects three windows;
  the pre-registered sample and the check statistics change.
- **Affected contracts/docs:** simulation window contract.
- **Dependencies:** None. **Effort:** Small.
- **Options:**
  A. Stop adding after `max_windows` (cap the per-year take and the fill), or
  sample globally after year stratification.
  B. Reject a spec whose `max_windows` is smaller than the number of distinct
  years and document the constraint.
- **Recommendation:** A.
- **Verification:** A three-year fixture with `max_windows = 2` selects at most 2;
  the single-year cap test still passes.
- **Links:** [#1291](https://github.com/quant-rule/quant-rule/issues/1291), [#1292](https://github.com/quant-rule/quant-rule/pull/1292), [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Execution note (2026-11-29):** Fixed by #1292. `stratified_sample` limits
  each year's take to the remaining `max_windows` budget and truncates the final
  selection after sorting. A three-year bundle with a cap of two now selects at
  most two windows; the multi-year regression test covers it, and the
  single-year test still passes. The finding is `Fixed`, not `Verified`.

### AUD-2026-11-29-34 — the AGENTS workflow table omits Simulation Research

- **Expected invariant:** The normative selection table routes every current
  workflow (`AGENTS.md` §11; `docs/workflows/README.md`).
- **Observed:** The table (`AGENTS.md:900-918`) has no Simulation Research or
  Change-Scope Gate row; Stage 0 includes Simulation Research
  (`AGENTS.md:1143-1148`), and the workflow index includes both
  (`docs/workflows/README.md:58,81,87`).
- **Impact:** An agent using the normative table can miss the chart-first
  research route or the docs/governance gate.
- **Options:**
  A. Add the Simulation Research row (and Change-Scope Gate if intended) to the
  AGENTS table.
  B. Replace the table with a direct link to the workflow index and keep only the
  selection principles.
- **Recommendation:** A.
- **Verification:** Every index selection row has an AGENTS counterpart or an
  explicit "see the index" note; a docs comparison test passes.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-35 — LadderWriter bypasses candle validation

- **Expected invariant:** The ladder writer and `TimeframeSet` accept the same
  candles (`crates/quantrule-data/src/ladder.rs:3-5`).
- **Observed:** `LadderWriter::push` validates finished/timestamp range/
  alignment/ordering but never calls `Candle::new`
  (`crates/quantrule-data/src/ladder.rs:52-127`); `TimeframeSet::push_values`
  does (`timeframe_set.rs:283-294`). The current inspect path validates before
  feeding the writer (`crates/quantrule-data-service/src/inspect.rs:189-196`).
- **Impact:** A future public caller can publish `high < low`, a negative
  volume, or `NaN`; the parity claim is not enforced at the API boundary. No
  current client path triggers it.
- **Options:**
  A. Validate in `LadderWriter::push` via `Candle::new` and return a typed error.
  B. Accept a validated `Candle` and document the precondition; remove or
  qualify the parity claim.
- **Recommendation:** A.
- **Verification:** A `high < low` push returns an error; a property test shows
  both paths agree.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-36 — a model bundle uses the data ladder, not the model ladder

- **Expected invariant:** `model_timeframes` makes the model compute only the
  listed frames, and the bundle's report/result/manifest describe those frames
  (`docs/config/2026-11-06/engine-artifacts.md:150-155`;
  `docs/config/2026-11-11/run-v3-and-portfolio-constraints.md:39`).
- **Observed:** `model_bundle_from` always passes
  `config.data.available_timeframes` to `model_bundle_with`
  (`crates/quantrule-app/src/artifact/model_bundle/bundle.rs:38-44`), while the
  model run is computed over `config.model_ladder`
  (`crates/quantrule-app/src/pipeline.rs:145-151`). The model service computes
  the effective model ladder (`model-service/src/bundle.rs:110-115`;
  `model-service/src/model/config.rs:32-39`) and then calls
  `model_bundle_from`; `FlatReport::compute_with_session` inserts
  `FlatTimeframe::absent` (`bars: 0`) for every data-ladder frame not in the run
  (`crates/quantrule-model/src/report/flat.rs:289-300`). The manifest ladder is
  the passed data ladder (`bundle.rs:258`). The bundle test only covers a full
  data ladder (`model-service/tests/bundle.rs:46-54`).
- **Root cause:** The effective model ladder is not threaded through the bundle
  writer; the data ladder is used as a display calendar.
- **Impact:** A supported `model_timeframes: ["5m","1h"]` run over a four-frame
  data ladder publishes a two-frame model with `report.json`/`result.json`/
  `summary.txt`/CSV rows for four frames, two of them `bars: 0`; a reader cannot
  distinguish "not computed" from "no data"; the bundle contradicts its manifest.
- **Options:** A. Thread the effective ladder through `model_bundle_from`/`with`
  and use it for the report, result, summary, CSVs, and simulation artifacts;
  add a subset-ladder test. B. Remove `model_timeframes` support and make the
  data ladder always the model ladder (a contract change).
- **Recommendation:** A.
- **Verification:** A subset-ladder bundle test asserts the manifest/result
  ladder equals the computed frames and every entry has `bars > 0`; the
  full-ladder fixture still passes.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-37 — a terminal leg with an unconfirmed origin publishes stage 5

- **Expected invariant:** "A leg's stage is null while its origin is unconfirmed
  or its target is unstable" (`AGENTS.md:162`).
- **Observed:** `update_stage` checks `lifecycle.is_terminal()` first and sets
  `stage = Some(5)` (`crates/quantrule-model/src/progression/leg.rs:376-380`).
  `progression/mod.rs:360-380` can invalidate a still-forming, unconfirmed
  candidate when its lookback closes. The test asserts the violation:
  `lifecycle_code == 3`, `origin_confirmed_code == 0`,
  `origin_available_at == None`, `stage_code == Some(5)`
  (`progression/tests.rs:358-361`).
- **Root cause:** The terminal branch precedes the origin-confirmation guard; the
  test codified the observed behavior instead of the contract.
- **Impact:** A leg created from a candidate that never confirmed can publish a
  terminal stage 5. It is retained in the per-scale ledger and can be selected by
  `published()`; a strategy or report sees a terminal leg whose origin never
  existed.
- **Options:** A. Return `stage = None` whenever `!origin_confirmed`, before the
  terminal branch; update the test and add a bar-level invariant. B. Amend the
  progression contract and `AGENTS.md` to allow terminal stage 5 (a
  human-approved methodology change).
- **Recommendation:** A.
- **Verification:** The invalidated forming leg publishes `stage_code = None`;
  the updated test fails before the fix; a bar-level test asserts
  `origin_confirmed_code == 0` implies `stage_code.is_none()`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-38 — panel and extended divergence skip intermediate pivots

- **Expected invariant:** A panel divergence compares "consecutive confirmed
  price pivots" (`crates/quantrule-model/src/events/panel.rs:3-7`); the core RSI
  detector builds the pivot state even when the reading is missing and only the
  comparison returns `None` (`events/divergence.rs:183-205`).
- **Observed:** `panel.rs:63-84` does `let Some(value) = metric.get(position)
  .copied().flatten() else { continue };` before
  `previous_high.replace(state)`/`previous_low.replace(state)`. The same pattern
  is in `extended/divergence.rs:20-25` (VWAP), `:58-64` (POC), `:114-120` (ATR
  ratio), and `extended/flow.rs:211-218`.
- **Root cause:** The missing-value guard is before the state replacement, so a
  pivot with no reading is not remembered as the previous pivot.
- **Impact:** If the middle pivot has no reading but the outer pivots do, the
  detector compares the outer pivots as if they were consecutive and can emit a
  divergence; the record does not expose the skipped pivot.
- **Options:** A. Always update `previous_*` for every confirmed pivot and emit
  only when both values are `Some`, mirroring the core RSI detector; add a
  three-pivot test. B. Define the comparison as "the last pivots that both have
  a value" and update the module docs/registry (weakens "consecutive").
- **Recommendation:** A.
- **Verification:** A three-pivot test with the middle value `None` emits no
  event for one panel and one extended family; the test fails before the fix.
  This is a model behavior change and needs the Quant roles.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-39 — registry event formulas are not the implemented predicates

- **Expected invariant:** The registry `formula` is "the exact arithmetic
  condition that emits the event" (`docs/registry/README.md:76`); the
  verification matrix's Formula column is evidence.
- **Observed:** Several formulas differ from the detector:
  - `level.test`: registry `abs(C - L) <= test_atr * ATR`
    (`docs/registry/indicators.json:1782`) vs code
    `low <= level + band && high >= level - band`
    (`crates/quantrule-model/src/events/level.rs:328-350`).
  - `level.cross`: registry compares `C[t]-L[t]` with `C[t-1]-L[t-1]`
    (`indicators.json:1810`) vs code comparing the previous close with the
    **current** level (`events/level.rs:332-337`).
  - `level.break`: registry requires the close beyond the level on two bars
    (`indicators.json:1838`) vs code requiring a cross on the previous close
    plus the current close beyond `level + break_distance`
    (`events/level.rs:338-345`).
  - `signal.climax_continuation`: registry direction `sign(C-O)`
    (`indicators.json:2742`) vs code direction `+1`/`-1` from the close position
    (`extended/participation.rs:108-142`).
  - `signal.compression_breakout`: registry `range <= coiling_atr*ATR`
    (`indicators.json:2159`) vs code requiring the published `COILING_CODE` and
    no `coiling_atr` parameter (`extended/compression/...`).
  The matrix marks the Formula column ✅
  (`docs/model/2026-11-06/event-verification.md:11-13`); the registry/verification
  checkers do not compare arithmetic.
- **Root cause:** The formulas were written as design prose and the detectors
  evolved; the verification matrix copied the prose.
- **Impact:** A researcher or strategy author implementing the registry gets a
  different event set than the model publishes; the drift is invisible in
  review. `level.break` is named in the SR12 charter with two-bar semantics the
  detector cannot emit.
- **Options:** A. Make the registry and matrix match the implemented predicates,
  add a formula-level test/generated table, and correct the affected charters.
  B. Change the detectors to the published formulas; this is a model behavior
  change requiring the Quant Researcher/Developer/Validator and re-baselining.
- **Recommendation:** A for the documentation/evidence drift; the human/Quant
  decides whether an individual code semantic should change under B.
- **Verification:** A test constructs a bar where the published formula and the
  code disagree (e.g. a wide `level.test` bar; a bearish bar with `CP >= 0.8`)
  and asserts the chosen semantics; registry and matrix updated; the registry
  and verification checkers pass. Quant roles required for any code change.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-40 — `structure.scale: minor` changes major-only outputs

- **Expected invariant:** `structure_state` and the pivot-sequence counts are
  defined from confirmed **major** pivots
  (`docs/model/2026-11-09/structure-state.md:11-19`;
  `docs/model/2026-11-10/model-m1.3.md:29-32`; the registry formulas).
- **Observed:** The configured `structure_scale` is passed into the extended
  readings and event config (`crates/quantrule-model/src/timeframe.rs:152-157,
  275-283`); `readings/extended/structure.rs:171-194` uses it for
  `structure_state`, `last_pivot_high/low`, and the sequence counts;
  `events/extended/structure.rs:24` uses it for the sequence events. The config
  accepts `minor` (`docs/model/2026-11-05/model-spec-v2.md:116`;
  `crates/quantrule-app/src/config/model_v4.rs:71-81`).
- **Root cause:** The scale was plumbed into readings that the contract defines
  as major-only.
- **Impact:** A supported minor config changes `structure_state`, the sequence
  counts, and their events; a strategy receives a different measurement than the
  registry promises. The default (`major`) is unaffected.
- **Options:** A. Force `Major` for these outputs and leave `structure.scale` to
  level/divergence selection; add a test. B. Update the docs/registry to "the
  configured scale, default major" and add a minor-case test.
- **Recommendation:** A if the major-only contract is intended; B if the
  configuration is intended to override it. This is a human/Quant contract
  decision.
- **Verification:** A minor-scale test asserts the chosen output; docs/registry
  match.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-41 — the verification manifest overclaims availability and math

- **Expected invariant:** The verification manifest names the test that proves
  each class, including first-valid-bar availability and arithmetic
  (`AGENTS.md` §4; `docs/registry/README.md:142-158`).
- **Observed:** 46/49 indicators mark `availability` scope `n/a`; all 49 mark
  `math` scope `tool` pointing at the registry/validation checkers
  (`docs/registry/verification.json`). The checker does not require
  `availability` (`crates/quantrule-governance/src/checks/verification.rs:30-31`);
  the matrix shows `—` for EMA/RSI/ATR availability
  (`docs/model/2026-11-06/indicator-verification.md:11-16`). The existing
  first-valid-bar test is not cited.
- **Root cause:** The manifest's evidence classes were filled at the family
  level; the checker's required set omits availability.
- **Impact:** The matrix can display full coverage while first-valid-bar and
  arithmetic have no row-level evidence cited. A future availability regression
  can pass the manifest review.
- **Options:** A. Require availability for every indicator and point at the
  existing first-valid-bar tests or add per-row tests; repoint math to a
  numeric/golden test or mark it `n/a`. B. Document the `n/a` classes and remove
  the availability field. C. Extend the checker.
- **Recommendation:** A or C.
- **Verification:** The verification checker rejects an indicator with
  `availability: n/a`; a wrong first-valid bar fails the cited test.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-42 — `dmi` availability is one bar early

- **Expected invariant:** The registry availability matches the first published
  reading (`docs/registry/indicators.json`).
- **Observed:** `dmi.availability` says "n closed bars" (`:344,366`); the Wilder
  seed at bar `period` publishes the first `+DI`/`-DI` at index `period`
  (`crates/quantrule-model/src/readings/adx.rs:83-97`), which is `n+1` closed
  bars; the test asserts `get(13) == None` and `get(14).is_some()` for period 14
  (`:354-361`).
- **Root cause:** The availability string was written from the period rather than
  the first published value.
- **Impact:** A consumer plans one bar too little and reads `null`.
- **Options:** A. Change the availability string to `n+1 closed bars` and
  regenerate the docs/matrix. B. Change the seed to publish at `n` (a numeric
  behavior change; Quant roles).
- **Recommendation:** A.
- **Verification:** A registry/doc assertion pins `n+1`; a model test pins the
  first DI.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-43 — the model-object cache key omits the engine identity

- **Expected invariant:** A content-addressed object key resolves to the bytes
  named by the response (`docs/architecture/data-plane.md`;
  the model-service contract).
- **Observed:** The key is `model/<data>/<config>/<model_version>/<ladder>.json`
  (`crates/quantrule-model-service/src/routes.rs:351-357`); `model_version` is a
  registry constant, not the package/image identity. The route checks `exists`
  and writes only when absent (`:358-367`), then returns the newly computed
  `sha256`/`bytes` while `object_key` may hold older bytes. The model object
  embeds `env!("CARGO_PKG_VERSION")`
  (`crates/quantrule-app/src/artifact/render_report/json.rs:30`); the test notes
  v1.6.0–v1.6.3 objects differ while the key's registry component is unchanged
  (`model-service/tests/model.rs:17-26`). The bundle writer includes the image
  digest in its key for this reason (`model-service/src/bundle.rs:138-159`).
- **Root cause:** The public object cache predates the bundle key hardening.
- **Impact:** Across an upgrade, a pre-existing key returns old bytes under a new
  hash; no current shell/browser fetches the key, so the impact is latent, but
  the published reference is not content-addressed.
- **Options:** A. Include the image/package digest in the key and verify an
  existing object's hash. B. On `exists`, read and compare; overwrite or return a
  fresh key. A+B is the robust form.
- **Recommendation:** A, with B as defense.
- **Verification:** A pre-seeded key with different bytes yields a different key
  or bytes matching the response hash.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-44 — explicit compute timeframes use the data ladder

- **Expected invariant:** A requested timeframe is a subset of the configured
  model ladder (`crates/quantrule-api/src/model.rs:17`).
- **Observed:** `model/compute.rs:105-115` validates against
  `config.data.available_timeframes`, not `config.ladder`
  (`model/config.rs:32-39`). The default path uses `config.ladder`.
- **Root cause:** The validation uses the data ladder because the public compute
  route predates `model_timeframes`.
- **Impact:** A request can compute a timeframe the run's `model_timeframes`
  excludes; the response names a frame the run contract does not include.
- **Options:** A. Validate against `config.ladder` and keep the data-ladder check
  as a second guard. B. Change the API text to "any data-ladder timeframe"
  (weakens the contract).
- **Recommendation:** A.
- **Verification:** A request outside `model_timeframes` returns
  `config.invalid`; a member succeeds.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-45 — known v4 signal subtypes are counted as `other`

- **Expected invariant:** `FlatSubtypeCounts.signal` names known v4 subtypes; the
  `other` field is for an unknown subtype
  (`crates/quantrule-model/src/report/flat.rs:172-183`).
- **Observed:** `flat.rs:495-502` increments `other` for any subtype outside
  1..=5; known v4 subtypes 6 (trend continuation), 7/8/9 (compression
  breakout/range/onset), and 24 (breakout retest hold) are defined at
  `events/signal.rs:49-58` and are counted as `other`. The source filter includes
  the trend/compression/DMI families (`flat.rs:392-397`).
- **Root cause:** The subtype histogram was not extended when the v4 signal
  families landed.
- **Impact:** A report consumer cannot distinguish known signal families; the
  field name and doc are wrong for those rows. Type counts remain correct.
- **Options:** A. Extend the report schema and mapping for 6–9 and 24. B. Rename
  `other` to "all other signal subtypes" and add a per-event-code histogram.
- **Recommendation:** A if the report contract can change; otherwise B.
- **Verification:** A report fixture with each v4 subtype names the counts and
  `other == 0`; the schema and client labels are updated.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-46 — the History screen keeps the previous profile's rows

- **Expected invariant:** A profile switch clears profile-scoped rows before the
  next read (`docs/manual/10-gui-reference.md:60`;
  `apps/web/src/lib/profileScope.svelte.ts`).
- **Observed:** `HistoryPanel.svelte:22` initializes `profile = $state(
  currentProfile())` and runs an `$effect` that calls `currentProfile()`; that
  function returns a plain module variable (`api.ts:18-29`), so the effect does
  not rerun when `setProfile` changes it. `clearProfileScope` resets datasets,
  configs, runs, research, simulations, stages, packs, and signals, but not
  history (`profileScope.svelte.ts:28-37`); the entries are panel-local.
- **Root cause:** History was not moved into a profile-scoped store and the
  panel's effect is not reactive to the active profile.
- **Impact:** With History open, switching profiles leaves the old rows; Archive/
  Erase can send an old row id under the new profile header, and a shared id can
  act on the new profile's record.
- **Options:** A. Make the panel reactive to the profile and clear/reload on
  change; add a request generation. B. Move history into `history.svelte.ts` and
  add `resetHistory` to `clearProfileScope`.
- **Recommendation:** B (A as a hotfix).
- **Verification:** A profile-switch e2e clears the old rows and loads the new
  profile without Refresh; a delayed response cannot overwrite the new profile.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-47 — an out-of-order simulation response can replace the selection

- **Expected invariant:** A detail read belongs to the selected simulation id; a
  late response for A cannot overwrite B
  (the prior `AUD-2026-11-17-28` class).
- **Observed:** `simulationRun.svelte.ts:91-95` resets only `windowRequest` and
  `marksRequest`; `openRun` awaits `fetchRun(simId)` and writes
  `current.run` without checking the id or a run-request token (`:108-119`).
  `loadWindows`/`loadMarks` guard only their own counters (`:122-168`), so a
  later first-run continuation can get a higher counter and win.
- **Root cause:** The simulation store was not covered by the selection-race
  fix applied to runs/stages/research.
- **Impact:** A delayed first response can overwrite the second run's detail;
  the screen can show one run while the chart posts marks to another; `locked`
  and window indexes are wrong.
- **Options:** A. Add `runRequest`/`requestedSimId`, increment in `reset`/
  `openRun`, and discard after every await unless both match; check the sim id
  in the window/mark loads. B. Key the detail by `simId` and abort in-flight
  reads on unmount/prop change; keep A for the store.
- **Recommendation:** A (B as defense).
- **Verification:** A deferred A/B test keeps B selected and B's windows/marks;
  a Playwright route holds A, opens B, releases A, and asserts B remains.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-48 — the browser renders `underpowered` as failed

- **Expected invariant:** The browser renders the server's exact simulation
  verdict, as the shell does (`crates/quantrule-shell/src/output/simulation.rs:
  48-55,76-88`).
- **Observed:** The local `SimulationCheck` type has no `verdict`, `thresholds`,
  or `sides` (`apps/web/src/lib/simulation.ts:92-103`); the panel renders
  `passed ? "passed" : "failed"` and colours every non-pass red
  (`SimulationCheckPanel.svelte:75-82`). The service returns `underpowered`,
  `survives`, `no_pattern`, thresholds, and sides
  (`simulation-service/src/research.rs:199-208`;
  `quantrule-simulation/src/check.rs:174-190`). The browser fixture uses
  `verdict: "pass"`, a value the service never emits.
- **Root cause:** The browser type was written to the boolean `passed` field and
  not updated for the verdict contract.
- **Impact:** An underpowered check is presented as a red failure; a human may
  reject a hypothesis the server says is not yet testable; side verdicts and
  thresholds are invisible.
- **Options:** A. Add `verdict`, `thresholds`, and `sides` to the type; render the
  exact word with neutral/warn/ok styling and the side table; keep `passed` as a
  secondary boolean. B. Make the service and shell boolean-only (a contract
  decision; loses the underpowered distinction).
- **Recommendation:** A.
- **Verification:** A unit/e2e fixture with `underpowered` shows `underpowered`,
  not `failed`; the browser and shell render the same verdict word.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).
- **Closure (2026-12-02):** Verified by the client workstream: the browser type, panel, shared fixture, shell parity test, and Chromium/Firefox e2e pass. This is a sequential Improvement Verifier pass, not an independent review.

### AUD-2026-11-29-49 — the browser requires simulation inputs the API makes optional

- **Expected invariant:** Both clients reach one use case and produce the same
  `sim_id` for the same inputs (`AGENTS.md` §3; the prior
  `AUD-2026-11-17-30` fix).
- **Observed:** `canCreate` requires `inputs.trim().length > 0`
  (`apps/web/src/lib/simulation.ts:111-120`); the form refuses without it
  (`SimulationRunsPanel.svelte:76-79`). The shell usage is
  `[--inputs <text>]` (`shell/src/command/help.rs:359`); the API treats
  absent/short inputs as valid (`quantrule-api/src/simulation.rs:149-152,
  227-249`); the service normalizes an empty value to `"unspecified"` and
  includes it in `sim_id` (`simulation-service/src/routes/runs.rs:187-194,
  334-345`).
- **Root cause:** The browser form was made mandatory while the wire contract is
  optional.
- **Impact:** The browser cannot create the shell's unspecified-inputs run
  without the magic value `unspecified`; any placeholder changes `sim_id`, so a
  browser-created run is not reproducible from the shell command.
- **Options:** A. Remove the requirement from `canCreate`; send `""`/omit; the
  server normalizes. Update the form error/test. B. Make `--inputs` required in
  the shell/API (a contract change; breaks existing invocations).
- **Recommendation:** A.
- **Verification:** `canCreate({...inputs:""}) === true`; both clients produce the
  same `sim_id` for the same premise/bundle/seed/criteria with empty inputs.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-50 — `history erase` prints `bytes=0` for unknown counts

- **Expected invariant:** A missing measurement is null/none, never zero
  (`AGENTS.md` §3).
- **Observed:** The simulation erase path calls `output::erased(..., 0)`
  (`shell/src/command/dispatch/history.rs:193-200`); the stage path calls it with
  a literal `0` (`:215-221`). `output/history.rs:131-132` always prints `bytes=
  {bytes}`; the help promises `bytes=<n>` (`help.rs:436-438`). Run/research/
  dataset paths use real receipt bytes.
- **Root cause:** The stage/simulation erase responses have no byte field, and
  the renderer substitutes zero.
- **Impact:** An unavailable count is presented as a valid zero; an operator may
  believe nothing was freed, and a parser records 0.
- **Options:** A. Add a real `bytes` field to the stage/simulation responses and
  print it. B. Print `bytes=none`/omit for those kinds and update the help.
- **Recommendation:** B as the minimum; A if the server can report the freed
  bytes.
- **Verification:** A shell test with a stage/simulation erase fixture prints
  `bytes=none` or a real count, never an invented zero.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-51 — the History screen cannot erase a stage

- **Expected invariant:** A capability reachable from the shell is reachable
  from the browser (`AGENTS.md` §2/§3; parity).
- **Observed:** `canArchive` is false for stage and a stage entry has
  `archivedAt: null` (`apps/web/src/lib/history.ts:31-33,53-61`); Archive
  requires `archivedAt === null && canArchive` and Erase requires
  `archivedAt !== null` (`HistoryPanel.svelte:198-216`), so a stage row shows
  neither. The shell supports `history erase --kind stage`
  (`shell/src/command/help.rs:430,436,442`).
- **Root cause:** The stage row was excluded from both action predicates.
- **Impact:** The documented `history erase --kind stage` path is unreachable
  from History; the Workbench Delete button is a workaround. The client-docs
  checker only proves the test id exists in the component.
- **Options:** A. Render Erase for stage rows (`canErase = kind === "stage" ||
  archivedAt !== null`) and call `erase("stage", id, id)`. B. Remove stage from
  `history erase`/History and route through Workbench.
- **Recommendation:** A.
- **Verification:** A Playwright History stage tab shows Erase, enables on typed
  confirmation, and calls `DELETE /stages/runs/{id}`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-52 — help descriptions and the glossary drift

- **Expected invariant:** The command help output description matches the
  renderer; the glossary uses the current terms (`AGENTS.md` §3/§5).
- **Observed:** `help.rs:522-526` says `signal list` prints `signal_id, bytes,
  created_at`; `output/signal.rs:38-45` prints `signal_id kind=... bytes=...
  created=...`. `help.rs:56-60,330-334` omit the `created:` line printed by
  `dataset upload`/`profile create`. `help/topics.rs:20-23` says a stage is
  "data, model, backtest, or evidence"; the live stage kinds are
  model/strategy/portfolio diagnostic. The byte fixture covers only the 49
  pre-RA-009 commands (`shell/tests/command_surface.rs`).
- **Root cause:** The help text and glossary were not updated with the RA-009
  and stage-kind changes.
- **Impact:** A parsing user misses fields; the glossary names retired stage
  kinds; new help text is unpinned.
- **Options:** A. Correct the descriptions/glossary and extend the byte fixture
  to 61 commands. B. Add a checker that extracts renderer fields and compares
  them to the help.
- **Recommendation:** A.
- **Verification:** `help signal list` contains `kind`; `dataset upload`/
  `profile create` contain `created`; the glossary names model/strategy/
  portfolio diagnostic; the fixture covers 61 commands.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-53 — client docs and browser package version are stale

- **Expected invariant:** Current client documents match the v1.6.3 screen set
  and version (`docs/architecture/README.md:77`; `README.md:8`).
- **Observed:** `docs/architecture/client.md:3` says "product 1.6.2, current tag
  `v1.6.2`"; `apps/web/README.md:49-50` says the connection and datasets screens
  are implemented (13 screens and the components exist); its layout table lists
  18 files while `src/lib` has 24 `.svelte` components plus the new stores;
  `apps/web/package.json:4` says `1.5.2`.
- **Root cause:** The client docs and package version were not updated with the
  RA/HA screens and the release.
- **Impact:** A contributor is told most screens do not exist; the architecture
  index and client page disagree on the version; the package is three minor
  releases behind. Documentation drift, not a runtime defect.
- **Options:** A. Update the version/status lines and layout table; bump or remove
  the package version; add a status-line check. B. Generate the layout/version
  from `capabilities.ts` and release metadata.
- **Recommendation:** A.
- **Verification:** The stale version/screen text is gone; the layout names every
  screen/store; the client-docs check passes.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-54 — the Inspect screen bypasses the label table

- **Expected invariant:** "The gateway returns codes. The client maps them using
  `labels.generated.ts` ... A code with no mapping renders as
  `unknown(<code>)`" (`docs/architecture/client.md:95-99`).
- **Observed:** `InspectPanel.svelte:182-188` prints
  `eventNumber(event, "event_type", "type")` and `source` as numbers, with only
  Type, Source, Occurred bar, and Available bar; it does not import
  `chart/labels`. The chart uses the generated table
  (`apps/web/src/lib/chart/labels.ts:26-57`). `event_code`, `event_subtype`,
  `direction`, `reference_code`, `primary_value`, and `reference_value` are not
  shown.
- **Root cause:** The Inspect table predates the generated label table and was
  not migrated.
- **Impact:** A human inspecting a dataset cannot see the event name, subtype
  word, direction, or measured values; the screen breaks the one-label-table rule
  for its own table.
- **Options:** A. Reuse `chart/labels` in Inspect and show the full published
  fields; use `unknown(<code>)` for an unmapped code. B. Declare Inspect a
  raw-code surface and update the client contract/manual.
- **Recommendation:** A.
- **Verification:** An e2e fixture with type 3/source 4/event_code 8 shows
  "Signal", "RSI", and the event name plus the measured fields.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-55 — the artifact-name guard accepts a Windows drive prefix

- **Expected invariant:** An artifact name cannot escape the chosen output
  directory on Windows or Linux (`AGENTS.md` §3; the shell help's traversal
  refusal).
- **Observed:** `dispatch/path.rs:36-47` rejects empty, a leading `/`, any `\`,
  and `.`/`..`, but not `:` or a segment such as `C:`. `stage_commands.rs:380-391`
  is an identical private copy. On Windows, `PathBuf::push` replaces the base
  when the path has a prefix; an artifact name `C:/...` or `C:evil` passes the
  guard. This is a code inspection on Linux; the server normally supplies
  generated names.
- **Root cause:** The guard checks path components but not Windows prefix/ADS
  syntax; the logic is duplicated.
- **Impact:** On the supported Windows platform, a server-supplied artifact name
  with a drive prefix can write outside the chosen directory; a fix in one copy
  can miss the other.
- **Options:** A. Replace both copies with one helper that accepts only
  `Component::Normal` segments and rejects `:`; use it in both fetch paths.
  B. After joining, canonicalize and verify containment before writing (defense
  in depth).
- **Recommendation:** A, with B as a second layer.
- **Verification:** Unit tests with `C:/temp/x`, `C:evil`, `..`, `/`, `a//b`, and
  `a\b`; a Windows CI job; both fetch paths use the helper.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-56 — the materialized workspace changes the artifact config identity

- **Expected invariant:** "`config_hash` is one SHA-256 over the ordered config
  bytes; the app, catalog, and stage provenance use the same value"
  (`docs/workflows/run-contract.md:98-99`); the run id derives from it (`:95`).
- **Observed:** The worker materializes the bundle into a temporary workspace and
  rewrites `data.json`: `workspace.rs:89` sets `source.path = "candles.csv"` and
  `:98-103` re-serializes the document. `RunConfig::load_with` hashes the raw
  file bytes (`crates/quantrule-app/src/config/run.rs:267-270`); `run_stages`
  writes that materialized `config.config_hash` into the strategy, execution,
  backtest, and portfolio provenance (`stages/backtest.rs:497-500,535-538,680,
  713`; `stages/portfolio/run.rs:441,480`). The worker checks only the **bundle's**
  hash against the record (`worker.rs:167-174`), never the materialized hash.
- **Root cause:** The workspace rewrite is necessary to bind the dataset bytes,
  but the config identity is not carried across the rewrite.
- **Impact:** A result's artifact provenance names a configuration the catalog
  never recorded. A qualification/verifier comparing
  `RunDetail.provenance.config_hash` with `backtest/manifest.json` or
  `portfolio_config_id` sees a mismatch; the auditability claim is not met. The
  existing worker test compares against a coupled baseline built from the same
  workspace, so it cannot detect the drift.
- **Options:** A. Preserve the catalog identity: write the rewritten data
  document to a separate local file and pass the catalog `config_hash` into the
  run/provenance, or add a `config_hash_override` to `RunConfig::load_with` that
  the worker sets from `record.config_hash`. B. Canonicalize the config hash over
  parsed fields and update every stage together. C. Rename the artifact field to
  `materialized_config_hash` and record both.
- **Recommendation:** A.
- **Verification:** A worker integration test asserts `backtest/manifest.json`,
  `execution/provenance.json`, `portfolio/summary.txt`, and the strategy
  provenance all equal `fixture.config_hash` (the original); the test fails on
  the current tree.
- **Links:** AUD-2026-11-17-21 (prior config-identity finding).

### AUD-2026-11-29-57 — the run manifest is published before the authoritative term check

- **Expected invariant:** The manifest is the atomic publish point; a cancelled
  run finalizes no artifact (`crates/quantrule-service-api/src/manifest.rs:3-5`;
  `docs/architecture/data-plane.md:82-85`;
  `docs/architecture/control-plane.md:160-161`).
- **Observed:** The worker checks `stopped` at `worker.rs:341-343`, uploads blobs
  at `:344-349`, checks again at `:353-355`, writes
  `runs/{id}/manifest.json` at `:356-366`, then calls `computed` at `:367-376`.
  A cancel/lease loss/erased run between `:353` and `:367` makes `computed`
  return a non-Running record; `:378-380` returns `Skipped` without deleting the
  manifest. `stopped` treats `get_run -> None` as not stopped (`:443-448`).
  `exhaust`/`fail` (`:668-703`) never delete the manifest. The stage worker
  removes its manifest on the analogous paths (`stage/worker.rs:141,169,201,
  363-411`); the run path has no `remove_manifest`.
- **Root cause:** The visible manifest write stayed in the worker while the
  stage worker moved its removal into the worker's terminal paths.
- **Impact:** A cancelled, failed, or erased run can leave `runs/{id}/manifest.
  json` and full blobs no run row owns; a stale worker can overwrite a newer
  attempt's manifest; evidence finalization can compare against a stale set.
- **Options:** A. Mirror the stage worker: delete the manifest on every
  non-success exit; treat `get_run -> None` as stopped; add a fifth cancellation
  boundary. B. Write the manifest under a term-scoped key. C. Move the visible
  manifest write into `evidence.computed` after the term check.
- **Recommendation:** C, with A as immediate containment.
- **Verification:** A test injects a cancel after `worker.rs:353` and asserts no
  manifest and no succeeded row; a `computed` failure after the manifest write
  leaves no manifest; a missing run leaves no manifest.
- **Links:** AUD-2026-11-29-02 (stage analogue).

### AUD-2026-11-29-58 — a transient store error fails finalization

- **Expected invariant:** "After artifacts, before finalization | `running`;
  finalization retries" (`docs/architecture/data-plane.md:84`); a run is
  `succeeded` only when every artifact is present and verified (`:87-88`).
- **Observed:** `evidence/artifacts.rs:29-32` maps any `objects.get` error for the
  manifest to `EvidenceError::MissingManifest`; `:52-56` maps any blob read error
  to `EvidenceError::Missing`. `evidence/finalize.rs:84-88` fails the run on any
  `Err`. `EvidenceError::Store` exists (`evidence/mod.rs:33-34`) but is unused;
  the `ObjectStore` get result has no not-found distinction.
- **Root cause:** The verifier collapses transport and not-found errors into one
  missing-artifact outcome.
- **Impact:** An S3/network timeout during finalization marks a valid run
  `failed`; the run id is terminal and a retry of `run.computed` skips. The
  diagnostic stage has the same pattern.
- **Options:** A. Add a typed not-found outcome to `ObjectStore`/`StoreError`
  and return `EvidenceError::Store` for other errors; `finalize` retries on
  `Store` and fails only on a genuine missing/changed/manifest mismatch.
  B. Add a bounded retry/backoff around `artifacts::verify`. C. Include the
  manifest bytes in the `RunComputed` payload; blobs still need A.
- **Recommendation:** A.
- **Verification:** A `StoreFailsOnce` fake fails the first manifest read and
  succeeds on the second; the run remains `Running` and the second delivery
  succeeds. A stage equivalent returns `Retry`, not `Failed`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-59 — funding can drive cash negative; an all-in entry aborts the run

- **Expected invariant:** The capital model is a cash account; leverage above
  `1.0` is not modelled (`crates/quantrule-backtest/src/portfolio/ledger.rs:9-12`;
  `docs/config/2026-10-30/policy-and-strategy.md:99`). The prior
  `AUD-2026-11-17-20` fix rejects an entry that makes cash negative.
- **Observed:** `PortfolioLedger::open` checks `cash < 0` after entry costs
  (`ledger.rs:331-344`); `apply_funding` subtracts `signed` from cash with no
  check (`:203-208`); `close` sets cash with no check (`:391-446`). A long at full
  notional has cash `0` after entry; the first funding charge makes cash negative.
  A full-notional entry plus the 0.1% commission is refused by `open`; the run
  propagates `BacktestRunError::Ledger` (`stages/backtest.rs:385`) and the worker
  retries it as transient before failing. The `valid/portfolio.json` fixture has
  `fixed_notional = initial_cash` and `commission.rate = 0.001`.
- **Root cause:** The cash check was added only to the entry fill; funding and
  exit cash movements do not share the invariant, and the runner has no
  preflight for entry costs.
- **Impact:** A supported config can produce negative cash/equity (silent
  accounting violation) or a terminal run failure on the first entry (supported
  workflow cannot execute).
- **Options:** A. Reserve entry costs in the cap, enforce non-negative cash on
  every cash movement (`apply_funding`, `close`), record a typed margin breach
  and halt rather than abort; add a submission preflight
  (`fixed_notional + entry costs <= initial_cash`). B. Add a margin/liquidation
  model (out of scope for v1). C. Refuse configs that cannot fund their first
  entry and document the restriction.
- **Recommendation:** A.
- **Verification:** A ledger test with `initial_cash=1000`, full-notional long,
  `funding=0.01 H8`, `max_drawdown=None` keeps `cash >= 0` or records a typed
  breach; a run-level test with the fixture enters without
  `InsufficientCash`/exhaustion.
- **Links:** AUD-2026-11-17-20.

### AUD-2026-11-29-60 — the diagnostic portfolio stage ignores the policy

- **Expected contract:** The fold applies `per_trade_risk`/`max_exposure` entry
  caps and `min_holding_bars`
  (`docs/config/2026-11-22/research-artifact-packs.md:256-259`); the stage
  surface documents only a strategy-position divergence, not a policy divergence
  (`docs/architecture/stage-surface.md:99-104`).
- **Observed:** `PortfolioStageExecutor` runs the standalone execution and
  portfolio use cases (`crates/quantrule-backtest-service/src/stage/portfolio.rs:
  158-171`). The standalone execution sizes from `initial_cash`
  (`crates/quantrule-app/src/stages/execution/run.rs:244-263`) and never reads
  `max_exposure`, `per_trade_risk`, or `min_holding_bars`; the coupled fold does
  (`stages/backtest.rs:421-430` and `enforce_min_holding`). The stage provenance
  omits the caps/holding field.
- **Root cause:** The diagnostic stage uses the standalone execution path, which
  was not updated with the v1.6.2 policy application.
- **Impact:** A `stage run portfolio` with `max_exposure=0.5` fills at 100% of
  initial cash, not 50% of current equity; `per_trade_risk` and
  `min_holding_bars` are ignored. The Workbench Portfolio tab can show materially
  different P&L, drawdown, and exposure from the coupled run for the same config.
- **Options:** A. Apply the policy in the standalone execution path (size from
  current equity, apply both caps and the holding delay), or route the stage
  through the coupled fold. B. Mark the stage artifact
  `portfolio_policy_applied: false` and document the divergence. C. Refuse a
  stage config with a policy the stage cannot apply.
- **Recommendation:** A.
- **Verification:** A stage test with `max_exposure=0.5` asserts every fill
  notional is `<= 0.5 * equity`; a `min_holding_bars=5` exit waits; the coupled
  comparison over the same decisions matches.
- **Links:** v1.6.2 completeness plan.

### AUD-2026-11-29-61 — artifact publishing holds the whole bundle in memory

- **Expected characteristic:** A full run is batch-oriented and bounded by
  `max_candles: 600000` (`docs/config/2026-10-30/policy-and-strategy.md:152`);
  the model readings CSV has 122 columns and is copied into every run bundle
  (`crates/quantrule-app/src/stages/backtest_from_model.rs:84`).
- **Observed:** `publish_artifacts` calls `walk`, which reads every file into a
  `Vec<(String, Vec<u8>)>` (`worker.rs:724-776`), retains all bytes while
  uploading, and calls `objects.put(&key, bytes.clone())` (`:735`), so peak
  memory is the whole artifact set plus one clone. `load_model_artifacts`
  (`:620-653`) and the stage worker (`stage/worker.rs:290-340`) hold every model
  artifact byte in memory too.
- **Root cause:** The object-store API takes `Vec<u8>` and the publisher collects
  first; no streaming path.
- **Impact:** A 600k 1m series plus 5m/15m/1h can produce hundreds of MB of
  `readings.csv`; four workers can exceed the 8 GiB core-node minimum. The model
  bundle is duplicated into every run bundle, adding storage/IO.
- **Options:** A. Stream the walk and upload one file at a time, retaining only
  `ArtifactRef`; add a `put_path` streaming path. B. Do not copy the model bundle
  into the run bundle; reference the model artifact id. C. Preflight the size
  against a worker memory budget and cap concurrency.
- **Recommendation:** A + B for the long-term duplication.
- **Verification:** A 600k-row four-timeframe benchmark reports peak RSS of
  `publish_artifacts`; a synthetic large file is streamed, not retained; the
  model bundle is referenced rather than copied.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-62 — stale/cancelled stages are retried and can leave a manifest

- **Expected contract:** A terminal stage is never claimed; a cancelled stage
  writes nothing (`docs/architecture/control-plane.md:108,142-144`). The stage
  worker removes the manifest on its normal non-success paths
  (`stage/worker.rs:194-202,411`).
- **Observed:** `stage/worker.rs:183-193` sends every `stage_computed` error to
  `retry_or_exhaust`; `routes/stage_internal.rs:152-160` maps every
  `StageVerifyError` to `StageInvalid`. A cancel between the last pre-CAS check
  and `stage_computed` returns 409; the error path does not call
  `remove_manifest`, so the manifest from `publish_artifact` remains.
- **Root cause:** Error classification is coarse; the manifest removal is only on
  the `Ok` path.
- **Impact:** A stale/cancelled stage occupies a consumer for 30 s and leaves an
  orphan manifest; a genuine mismatch is retried instead of failed.
- **Options:** A. Return a typed outcome (`Succeeded`, `Stale`, `Cancelled`,
  `Invalid`, `Store`); skip on stale/cancelled after removing the manifest, fail
  on invalid, retry only on store/5xx. B. Classify 4xx terminal and 5xx
  retryable; remove the manifest on every terminal path. C. Keep the retry but
  remove the manifest on every error.
- **Recommendation:** A.
- **Verification:** A cancel after the last pre-CAS check leaves no manifest and
  no 25 s retry; a `StoreFailsOnce` stage returns `Retry`; a mismatch fails
  without a retry.
- **Links:** AUD-2026-11-29-57, AUD-2026-11-29-58.

### AUD-2026-11-29-63 — the typed sizing rejection is discarded

- **Expected contract:** "A quantity below one step is a rejection rather than a
  zero"; "a rejection is a typed reason, not a zero quantity"
  (`crates/quantrule-backtest/src/portfolio/sizing.rs:5-6,267-270`);
  `SizingRejection::code` is a stable report code (`:304-322`).
- **Observed:** `run_stages` calls `ledger.size_entry(candle.close()).ok()` for
  market and bracket entries (`crates/quantrule-app/src/stages/backtest.rs:431,
  454`); the standalone execution path does the same
  (`stages/execution/run.rs:263`). `usable_quantity` maps `None` to
  `RejectReason::MissingQuantity`
  (`crates/quantrule-backtest/src/execution/engine/records.rs:119-125`), and the
  artifact writes `missing_quantity`; `SizingRejection::code` is unused.
- **Root cause:** The runner discards the error to keep the loop on `Option`.
- **Impact:** A no-trade run cannot distinguish halted, below-one-step,
  non-finite price, or invalid fraction; the strategy/execution artifact loses
  the cause.
- **Options:** A. Add a `sizing_rejection` code to the decision/order record or
  the execution rejection and map the typed reason to `rejections.csv`. B. Write
  the code into the artifact summary/provenance and the decision record.
- **Recommendation:** A.
- **Verification:** A fixed-notional-below-step run reports `below_one_step`; a
  halted ledger reports `halted`, not `missing_quantity`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-64 — every worker failure is attributed to Backtest

- **Expected contract:** Stage progress is per stage
  (`crates/quantrule-service-api/src/run.rs:135-140,210-227`); the control plane
  has distinct Data, Model, Backtest, and Evidence stages
  (`docs/architecture/control-plane.md:11-26`).
- **Observed:** `failed_stages()` always returns `Backtest = Failed` and
  `Data/Model/Evidence = Pending`
  (`crates/quantrule-backtest-service/src/backtest/worker.rs:798-816`). It is
  used by every `fail`/`exhaust`, including unknown/invalid config, config-hash
  drift, unknown dataset, dataset-byte mismatch, and model mismatch.
- **Root cause:** The failure helper has no failed-stage parameter.
- **Impact:** A missing config or dataset shows Backtest failed and Data/Model
  pending in `run status` and the browser; the error string is present but the
  stage view misattributes the failure.
- **Options:** A. Pass the failed stage to `fail`/`exhaust` (Data for
  config/dataset, Model for model bundle, Backtest for strategy/execution/
  portfolio, Evidence for finalization). B. Add a `failed_stage` field. C.
  Document that all pre-Evidence failures are attributed to Backtest.
- **Recommendation:** A.
- **Verification:** Unknown config shows `Data: Failed`; a model mismatch shows
  `Model: Failed`; a strategy error shows `Backtest: Failed`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-65 — `data_version` has two identities

- **Expected contract:** `data_version` is "returned by the dataset upload";
  the run output is a pure function of `(data_version, config_hash,
  model_version, image_digest)` (`docs/workflows/run-contract.md:375-378`;
  `docs/architecture/data-plane.md:68-72`); every result names the data version
  (`docs/architecture/characteristics.md:29`).
- **Observed:** `RunRecord.data_version` is a `Digest`
  (`crates/quantrule-service-api/src/run.rs:123`); `DataConfig.data_version` is a
  `String` label (`crates/quantrule-app/src/config/data.rs:27`). `run_stages`
  writes the config label into strategy/execution/backtest/portfolio provenance
  (`stages/backtest.rs:498,536,680,713`; `stages/portfolio/run.rs:441,480`).
  The fixture label is a source description; the run record's value is the
  dataset SHA-256.
- **Root cause:** The field name was reused for the config label and the catalog
  identity.
- **Impact:** A verifier comparing `RunDetail.provenance.data_version` with
  `backtest/manifest.json` or `portfolio/provenance.json` sees two identities; the
  artifact cannot be tied to the dataset by its own provenance.
- **Options:** A. Record both `data_version` (catalog digest) and
  `data_version_label` (config string) and update the readers/docs. B. Make the
  config loader's `data_version` the digest (changes byte identity). C. Document
  the two meanings.
- **Recommendation:** A.
- **Verification:** Artifact provenance carries the digest or a distinct label
  field; `run status`/`run fetch` agree; a worker test cross-checks both.
- **Links:** AUD-2026-11-29-56.

### AUD-2026-11-29-66 — `make remote` starts without an image digest

- **Expected invariant:** A run or stage submission names the build that
  executed it; a server without `QR_IMAGE_DIGEST` refuses the submission
  (`docs/architecture/deployment.md:119`;
  `crates/quantrule-evidence-service/src/routes/runs.rs:206-214`).
- **Observed:** `make up` builds, reads the gateway image id, and exports
  `QR_IMAGE_DIGEST` before `compose up` (`Makefile:34-43`). `tools/remote.sh:109-
  110` runs `compose up -d --build --wait` without doing so; `rg
  QR_IMAGE_DIGEST tools/remote.sh` returns no match. With the variable unset,
  `docker compose -f compose.yaml config` prints `QR_IMAGE_DIGEST: null`.
- **Root cause:** The remote launcher was not updated when the evidence service
  began requiring the build identity.
- **Impact:** The documented remote profile becomes healthy and accepts
  token-authenticated requests, but every `run submit` and stage submission
  returns `500 internal: the server has no image digest`. The remote profile is
  unusable for its core research workflow.
- **Options:** A. Mirror `make up`: build, read `compose images -q gateway`,
  export `QR_IMAGE_DIGEST` before `up`; fail fast if empty. B. Require the
  variable in `tools/remote.sh` and fail with a clear message. C. Embed a
  compile-time identity (larger contract change).
- **Recommendation:** A.
- **Verification:** Run `tools/remote.sh` with no digest; `/version` reports a
  non-null digest, `POST /runs` returns 202/200, and `/health` reports the same
  digest.
- **Links:** AUD-2026-11-17-04 (prior image-digest finding).

### AUD-2026-11-29-67 — `/ready` omits request-time dependencies

- **Expected invariant:** `/ready` is the routing authority; it returns 503 when
  a dependency is down (`docs/architecture/operations.md:19-21`).
- **Observed:** The model service registers only `object-store`
  (`model-service/src/main.rs:41-55`) but calls `data` for every compute
  (`model-service/src/routes.rs:193-260`). Evidence registers `object-store` and
  `queue` (`evidence-service/src/main.rs:130-148`) but calls `data` for
  config/dataset validation (`routes/runs.rs:80-150`). Strategy registers only
  `object-store` (`strategy-service/src/main.rs:42-60`) but signal create needs
  `data` and `model`. Backtest registers `data`, `model`, and `evidence`
  (`backtest-service/src/main.rs:90-110`) but not its object store or queue.
- **Root cause:** The health registries were populated with startup dependencies,
  not the request-time clients.
- **Impact:** A service reports ready while its upstream, object store, or queue
  is down; the gateway routes to a service that cannot serve. In v3 the task
  healthcheck uses `/health`, so a healthy task can keep receiving traffic while
  unable to compute or persist.
- **Options:** A. Register every request-time dependency in the same registry.
  B. Narrow `/ready` to local dependencies and remove the authority claim. C.
  Have the gateway probe transitively (does not fix internal consumers).
- **Recommendation:** A.
- **Verification:** Stopping `data` makes model/evidence/strategy `/ready` 503;
  stopping MinIO/RabbitMQ makes backtest 503; gateway `/ready` aggregates the
  same.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-68 — the proxy deadline does not bound the response body

- **Expected invariant:** A streaming upload/download, model compute, or signal
  create gets a bounded transfer (`crates/quantrule-gateway/src/server.rs:208-
  216`).
- **Observed:** `forward_with_deadline` wraps `transport.send` in
  `tokio::time::timeout` (`crates/quantrule-runtime/src/client/http.rs:196-215`).
  Hyper resolves that future when response headers arrive; the returned body is
  streamed through the gateway (`server.rs:943-963`) without a body deadline.
  The proxy test only covers a slow header response
  (`gateway/tests/proxy.rs:129-155`).
- **Root cause:** The timeout is around the header future, not the body stream.
- **Impact:** A slow/stuck upstream body on a candle, artifact, or signal
  download can hold a gateway connection and upstream task indefinitely despite
  the 15-minute bound. Availability/contract failure, not data corruption.
- **Options:** A. Wrap the returned body in a timeout-aware body or per-chunk
  deadline. B. Configure a hyper client read timeout/connection deadline. C.
  Document the header-only behavior and bound the client.
- **Recommendation:** A.
- **Verification:** A fake upstream sends headers then stalls the body; the
  gateway closes within the deadline and releases the connection; repeat for
  candles and artifacts.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-69 — a rejected proxy path carries the `internal` code

- **Expected invariant:** The HTTP status and error code agree
  (`crates/quantrule-api/src/error.rs:204-208`).
- **Observed:** Four proxy path guards return `StatusCode::NOT_FOUND` with
  `ErrorEnvelope::of(ErrorCode::Internal, ...)`
  (`crates/quantrule-gateway/src/server.rs:538-545,669-676,747-754,825-832`).
  `ErrorCode::Internal` maps to 500 (`error.rs:208`).
- **Root cause:** The guards reused the generic internal envelope for a route
  rejection.
- **Impact:** A client receives a 404 carrying a code that means "unclassified
  server defect"; retry logic and metrics can misclassify a rejected route.
- **Options:** A. Add a stable `route.not_found` 404 code and document it in the
  error table. B. Return the same 404 without the shared envelope. C. Treat the
  path as a malformed request with a 400 `*.invalid` code.
- **Recommendation:** A.
- **Verification:** A disallowed path returns 404 with a 404-mapped route code,
  never `internal`; the error table and status test include it.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-70 — the synthesized event GET forwards `Content-Length`

- **Expected invariant:** A rewritten request's framing matches its body.
- **Observed:** `proxy_request_headers` allowlists `content-length`
  (`crates/quantrule-gateway/src/server.rs:909-910`); `forward_events` builds a
  new `GET /internal/v1/events` with `Body::empty()` (`:621-627`) and copies the
  allowlisted headers. A client can send `Content-Length` on the original
  `GET /inspect/events`.
- **Root cause:** The general proxy header allowlist is applied to a synthesized
  empty-body request.
- **Impact:** The model service can receive a request advertising a body the
  gateway discarded; depending on the HTTP stack it may wait, mis-frame, or
  reject. Combined with AUD-2026-11-29-68, it can pin a connection. It is a
  request-framing hazard.
- **Options:** A. Build the synthesized request with a header set that excludes
  `content-length` and other framing headers. B. Stop forwarding `content-length`
  generally and let hyper set it for body-carrying forwards. C. Reject a GET with
  a body.
- **Recommendation:** A + B.
- **Verification:** `GET /inspect/events` with `Content-Length: 100` and no body
  reaches the upstream with no content-length and an empty body.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-71 — `Config::from_env` can panic on a non-UTF-8 variable

- **Expected invariant:** Library code must not panic on invalid input
  (`AGENTS.md` §3).
- **Observed:** `Config::from_env` builds a map with `std::env::vars()`
  (`crates/quantrule-runtime/src/config.rs:562-566`). Rust documents that
  `vars()` panics when any key/value is not valid Unicode; `vars_os()` is the
  non-panicking API.
- **Root cause:** The environment reader uses the UTF-8-only iterator.
- **Impact:** One unrelated non-UTF-8 variable crashes the service before logging
  or returning a `ConfigError`; the container enters a crash loop without an
  actionable message.
- **Options:** A. Use `vars_os()` and skip non-UTF-8 entries or return a typed
  `ConfigError` naming the variable. B. Catch the panic at the binary boundary.
  C. Require a UTF-8-only environment in the deployment contract.
- **Recommendation:** A.
- **Verification:** A child-process test sets a non-UTF-8 value and calls
  `Config::from_env`; a typed error or clean startup, never a panic.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-72 — the ErrorCode completeness test omits a variant

- **Expected invariant:** The `every_code_has_a_dotted_token_and_a_status` test
  covers every `ErrorCode` variant (`crates/quantrule-api/src/error.rs:301-310`).
- **Observed:** The enum has 36 variants including `RunModelArtifactInvalid`
  (`error.rs:67`); `ALL` has 35 entries and omits it (`:263-299`).
- **Root cause:** The fixture was not extended with the v5 model-artifact code.
- **Impact:** A future token/status change for `run.model_artifact_invalid` can
  pass the completeness test; the uniqueness assertion also misses it.
- **Options:** A. Add the variant to `ALL` and assert the array length matches.
  B. Generate the list from an exhaustive macro or compile-time check. C. Add a
  separate explicit test.
- **Recommendation:** A + B.
- **Verification:** The enum/fixture comparison reports no missing variant; the
  token/status test covers `run.model_artifact_invalid`.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-73 — duplicate `sslmode` parameters are accepted

- **Expected invariant:** A TLS database URL has exactly one effective
  `sslmode=verify-full` when a CA is configured
  (`crates/quantrule-runtime/src/config/tls.rs`; deploy validation).
- **Observed:** `ssl_mode` returns the first `sslmode` pair
  (`tls.rs:155-165`), despite the comment saying a duplicate is refused. Deploy
  validation accepts any query containing one `verify-full` pair
  (`crates/quantrule-deploy/src/validate/secrets.rs:270-279`). sqlx applies pairs
  in order, so the last duplicate wins. The adapter re-applies `VerifyFull` when
  a CA is configured (`adapters/postgres.rs:57-62`), mitigating an immediate
  downgrade.
- **Root cause:** The validator reads the first pair; the driver reads the last.
- **Impact:** Validation can accept `verify-full&sslmode=disable` while the
  driver sees `disable`; today the adapter's forced mode prevents plaintext, so
  this is a preflight/latent TLS bypass.
- **Options:** A. Reject duplicate/unknown keys and require exactly one
  `sslmode=verify-full` in both runtime and deploy validation. B. Parse through
  the driver's `PgConnectOptions` and compare the effective mode.
- **Recommendation:** A.
- **Verification:** A duplicate-mode secret is refused by runtime and deploy
  validation; a single `verify-full` passes.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-74 — profile counts are a capped page and a 404 maps to zero

- **Expected invariant:** `/profiles` and `profile list` report counts
  (`docs/architecture/http-api.md:34`;
  `docs/architecture/command-surface.md:87`).
- **Observed:** `COUNT_PAGE = 200`; `page_count` returns `rows.len()`, maps any
  404 to `0`, and uses `ServiceClient::send` without the retry path
  (`crates/quantrule-runtime/src/client/counts.rs:23-70`). The gateway puts the
  values in `ProfileSummary.runs`/`.simulations`
  (`crates/quantrule-gateway/src/profile/routes.rs:24-36`).
- **Root cause:** The count is a list-page length, not an exact count; a missing
  route is treated as an empty profile.
- **Impact:** A profile with 201+ runs reports 200; a missing route or transient
  404 reports zero; a transient 503 is not retried.
- **Options:** A. Add exact count routes to evidence and simulation (data has
  one). B. Return an explicit `truncated`/`limit` field and map a missing route
  to a typed error. C. Raise the page size (not exact).
- **Recommendation:** A, with B as a defensive contract change.
- **Verification:** 201 runs returns 201 or an explicit truncation; a missing
  route fails visibly; a 503-then-200 is retried.
- **Links:** [remediation plan](../../execution-plans/2026-11-29/whole-project-audit-remediation.md).

### AUD-2026-11-29-75 — the application-service docs describe a removed desktop client

- **Expected invariant:** Module docs describe the current client boundary
  (`AGENTS.md` §3/§5; `docs/architecture/client.md`).
- **Observed:** `crates/quantrule-app/src/lib.rs:4-11` says the command shell and
  desktop UI call the service and the desktop keeps its window/IPC/rendering;
  `service.rs:5-6`, `stages/mod.rs:4`, and `artifact/mod.rs:1` repeat the
  desktop claim. The repository has only `apps/web`; the shell depends on
  `quantrule-api`, `serde_json`, and `ureq`, not `quantrule-app`.
- **Root cause:** The module docs were not updated when the desktop distribution
  was retired.
- **Impact:** A reader looks for a nonexistent desktop crate or assumes the shell
  shares an in-process use-case layer; the boundary argument is stale.
- **Options:** A. Rewrite the docs to name the browser client, the
  shell-through-gateway boundary, and the data/model/backtest/strategy service
  adapters. B. Remove the client enumeration and link to the architecture.
- **Recommendation:** A.
- **Verification:** `rg -n "desktop" crates/quantrule-app/src` returns no current
  client claim; the docs match the Cargo graph and `client.md`.
- **Links:** AUD-2026-11-29-26.

## Coverage and limitations

| Area | Examined | Result |
|---|---|---|
| Data engine and data service | Ingest, tolerant upload, catalog, configs, packs, datasets, partitions, ladder, artifacts | Two Critical/Major ingest and catalog findings; config-scan and reference-hash findings; no reproduced candle-math defect |
| Model engine and model service | Readings, events, levels, progression, registry, bundles, model tests | Major ladder, progression, divergence, and registry-contract findings; Minor structure/verification/cache/report findings; no reproduced default-config non-determinism |
| Backtest, execution, portfolio | Strategy, signal replay, fills, brackets, ledger, sizing, worker, promotion | Major config-identity, manifest-publish, finalization, cash/funding, stage-policy, and publish-memory findings; signal-replay e2e gap; no reproduced fill-price defect |
| Evidence and research | Run/stage/lineage, research ledger, baselines, retention, digest, simulation | Critical research-reference release; ID reuse, baseline, retention, and compare findings |
| App, API, runtime, gateway | V5 config load, contracts, routes, auth, health, migrations, deploy | Major remote-digest, readiness, and proxy-body findings; Minor gateway error/framing/config/count findings; V5 reference-hash/config findings; route-contract and provenance docs findings |
| Clients | Shell command contracts, help, history, browser parity/docs | Major profile/selection/verdict/inputs findings; Minor history/help/docs/path findings |
| Gate, CI, release, records | Gate, checkers, CI/release workflows, docs, audits, plans, logs, changelog | Audit-status, release-index, release-marker, plan-attribution, and doc-length findings |

Limitations:

- The browser suite (`bun run check`, `bun test`, `bun run build`, Playwright)
  was not run: `apps/web/node_modules` is absent and no install was attempted.
- The composed tier (Postgres, RabbitMQ, MinIO, gateway, services) was not run;
  the 37 ignored tests and the HA/two-replica interleavings remain unverified.
- Seven area passes were delegated to separate agent sessions; the orchestrator
  re-read every included finding, but this is not an independent human review and
  is not a claim that every file was read line by line.
- The GitHub Project board, issues, pull requests, and Actions logs were not
  queried; release-workflow evidence is static code reading.
- Historical records under `docs/improvement/`, `docs/reports/`,
  `docs/analytics/`, `docs/course/`, and pre-reset experiment directories were
  sampled for link/table integrity, not re-audited as current behavior.
- Performance findings name code paths and counts, not measured latency; no
  benchmark was run.
- The data ingest Critical was reproduced by code reading, not by an executed
  upload; the fix should carry the route test named in its verification.

## Planner note (2026-11-29)

The human approved the remediation plan
[`docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`](../../execution-plans/2026-11-29/whole-project-audit-remediation.md)
on 2026-11-29. All 75 findings are mapped exactly once in that plan; twelve are
now `Fixed`, 63 remain `Triaged`, and none is `Verified`. The plan is `In
Progress` after P1.1 merged as `560d0827`, P1.2 merged as `d5ccec80`, P2.1 merged
as `5d008fb3`, P2.2 merged as `4fa3fb89`, P2.3 merged as `d48ad375`, P2.4
merged as `829ce2f5`, and P2.5 merged as `9c56a434`; the V02 through V08
evidence is recorded and the reviewer status remains `Pending`. Both Critical
findings and the research-id, baseline, simulation-identity, retention, and
evidence-edge findings are now `Fixed`; the remaining Major findings are the
next priority.

## Recommended next step

Both Critical findings (`AUD-2026-11-29-01` and `-02`) are now `Fixed`: the data
boundary no longer accepts silent volume corruption, and a research create no
longer releases a live record's dataset reference. With the retention cluster
(`-08`–`-10`) fixed, the backtest
config-identity/manifest/finalization/cash cluster (`-56`–`-59`) and the model
progression/divergence/registry cluster (`-37`–`-39`) follow because they
determine whether a research result can be reproduced and trusted. The browser
profile/selection/verdict cluster (`-46`–`-49`) and the
remote-digest/readiness/proxy cluster (`-66`–`-68`) are the next operational
priorities. The release/audit records (`-11`–`-14`) determine whether the next
release can be called verified.

This audit makes no model, strategy, edge, or profitability claim.
