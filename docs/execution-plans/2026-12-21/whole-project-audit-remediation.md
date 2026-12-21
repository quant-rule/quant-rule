# Whole-Project Audit Remediation — 2026-12-21

- Date: 2026-12-21 (UTC)
- Status: In Progress
- Baseline: `main` at `fe6b6678`
- Audit: [`docs/audits/2026-12-21/whole-project-audit.md`](../../audits/2026-12-21/whole-project-audit.md)
- Issue: [#1761](https://github.com/quant-rule/quant-rule/issues/1761); sub-issues #1762–#1781 (see Issue map)
- Claim type: Behaviour Claim
- AI log: [`docs/ai-transparency-log/2026-12-21/whole-project-audit-remediation.md`](../../ai-transparency-log/2026-12-21/whole-project-audit-remediation.md)
- Owner: Planner (plan), Engineering and named Quant roles (execution), Reviewer and Improvement Verifier (verification), Human (approval)

## Intent

Remediate the 44 confirmed findings from the 2026-12-21 whole-project audit without changing the product's trading premise. The intended outcome is contract-correct, deterministic data/model/strategy/report behavior; safe shell, browser, API, and deployment boundaries; working backup/DR and release/governance paths; and current living documentation.

Affected users are operators, agents, browser and shell users, researchers, and release/HA maintainers. The plan restores documented behavior and closes defects; it does not introduce a new strategy hypothesis, model feature, or profitability claim.

## Current state

- Audit baseline is `main` at `fe6b6678`; the working tree was clean when the audit started.
- The audit document contains 44 findings: 2 Critical, 24 Major, and 18 Minor. Planner code-read all 44 against the unchanged tree; none are stale or duplicate. `AUD-2026-12-21-38` contains two linked sub-defects (profile scoping and citation starvation) that will be handled in one reconciliation work package.
- Audit evidence and reproductions remain as recorded in the audit document. This plan does not rewrite that evidence.
- No fix issue, sub-issue, branch, commit, pull request, or implementation exists yet. The audit document moves to `Status: Published` and findings to `Triaged` when this plan is proposed; they move to `Planned` only after human approval and issue creation.
- Baseline gates observed during the audit: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, workspace tests (Postgres-only concurrency tests ignored without `QR_TEST_DATABASE_URL`), `cargo doc` with warnings denied, `qr-governance check --all`, `bun test` (336 passed), and `bun run check` all pass. Composed, multi-host, HA, Playwright, and production image/CVE tiers were not run.

## Scope

### Included

- All 44 findings in `docs/audits/2026-12-21/whole-project-audit.md`, mapped to 20 proposed work packages/sub-issues in the traceability table.
- Regression guards for every fix: a test that fails before the fix and passes after it, or a written reason why a fail-before test is impossible.
- Required migrations for profile-scoped reconciliation marks and atomic lineage submission, with migration and rollback/recovery tests.
- Contract, documentation, generated-label/contract updates, changelog, AI transparency log, and verification records required by the changed behavior.
- Quant validation records for model/strategy behavior changes in `REM-01`, `REM-02`, `REM-04`, and applicable parts of `REM-03` and `REM-05`.

### Excluded

- New strategy/model hypotheses, thresholds, optimization, or profitability claims.
- New product features, unrelated refactors, dependency additions without separate approval, or changes to released evidence.
- Releases, tags, deployments, commits, pushes, pull requests, or merges without the separate human gates in `AGENTS.md` section 9.
- Rewriting prior audit documents; this plan only uses the 2026-12-21 audit.
- Claims of live composed, multi-host, or HA verification unless the opt-in tier is actually run; unavailable tiers remain `Unverified` in the evidence.

## Assumptions and uncertainty

- The current contracts in `docs/architecture/`, `docs/config/`, `docs/model/`, and the registry are authoritative unless the human explicitly chooses an alternative in the Decisions table.
- Several findings require a contract choice rather than a purely mechanical fix: ELPM grid formula, ELPM code spaces, measured-move equality, promoted session events in v1 spec/report, browser mismatch blocking, restore bootstrap sequence, soak duration, file-size enforcement, simulation labels/actions, reconciliation marks, stage retry classification, and lineage atomicity. The recommended choices are recorded below; if the human rejects a recommendation, stop and revise this plan before implementation.
- Some fixes touch shared model/strategy behavior. They restore documented behavior and must be treated as Quant changes, not as silent output changes: existing golden fixtures may need deliberate regeneration with a Quant Validator record.
- Deploy/DR fixes can be statically tested, but live scratch DR, multi-host, or HA evidence requires opt-in infrastructure. Static tests do not prove a live lab run.
- Issue numbers and PR numbers are not invented in this plan; the traceability table uses `REM-xx` labels and records `Pending` for issue/PR links until created after approval.

## Decisions

| ID | Decision | Recommended option | Alternatives and consequence | Approval status |
|---|---|---|---|---|
| D1 | Close-timestamp convention handling | Propagate convention/metadata through data bucketing, availability, strategy alignment, reports, provenance, and calendar coverage | Reject close convention for derived ladders or normalize at ingestion; smaller code change but narrower support or hidden mutation | Approved |
| D2 | ELPM grid boundary formula | Implement contracted `B(k) = Q(A * r^k)` from the anchor with deterministic arithmetic and bound generation distance | Keep recursive quantization and amend contract/ADR; changes published model contract and needs explicit Quant/human decision | Approved |
| D3 | ELPM code spaces | Register distinct ELPM code maps, generate shell/browser labels, and remove hand-coded labels | Keep raw codes or rename fields; either preserves drift risk or breaks client display | Approved |
| D4 | Browser contract mismatch | Hard-gate app content and API calls on `mismatch`/`contract_mismatch` and show only the connection surface | Treat as warning and update conformance docs; stale clients keep issuing incompatible requests | Pending |
| D5 | Measured-move equality | Use inclusive invalidation touch so a bar touching origin and target is ambiguous state `2` and emits no hit | Define strict penetration in contract; requires changing the model contract and tests | Approved |
| D6 | Promoted session events in projections | Feed `all_events()` (including promoted session events) into flat report and v1 spec predicates | Keep v1 core-only and document the exclusion; report/spec remain inconsistent with `events.csv` | Approved |
| D7 | Restore after reset | Make restore bootstrap the four databases/roles on a fresh target, or provide one tested command sequence | Document manual bootstrap-then-restore; operators can still follow the broken current runbook | Pending |
| D8 | Soak release gate | Default to 48 hours, update preview/tests, and label longer runs as non-goal samples | Keep configurable default with explicit 48-hour docs; risk operators still treat 72 hours as the gate | Pending |
| D9 | File-size enforcement | Extend the checker to hand-maintained non-Rust sources with generated/test-table exemptions and split over-cap files | Narrow the documented rule to Rust; requires methodology change and leaves non-Rust files unenforced | Pending |
| D10 | Simulation labels and actions | Return numeric codes/structured failures, map in clients, derive actions from selection/mark state, and map `NoSelection` to a state/validation error | Keep server labels or auto-select windows; preserves contract drift or changes workflow semantics | Approved |
| D11 | Reconciliation marks | Include `profile_id` in the mark key and mark skipped citation rows terminal/exclude them from pending queries | Per-profile cursor or processed table; larger migration but same correctness requirement | Approved |
| D12 | Stage completion retry | Map transient store/object failures to 5xx, keep the manifest, and retry; keep definitive mismatch/cancel terminal | Worker retries all non-definitive failures; needs equivalent classification and error tests | Approved |
| D13 | Run lineage immutability | Compare/insert lineage atomically in the submission transaction and validate memory lineage before mutation/rollback on conflict | Insert-only lineage with documented immutability after insert; leaves existing-run conflict behavior undefined | Approved |
| D14 | Shell chart target safety | Refuse `.`, `..`, root, absolute paths, and existing non-empty targets; never delete an existing target; print `run_id` | Require `--force` for replacement; safer replacement UX but still needs path validation | Pending |

## Acceptance criteria

- Every finding in the audit is linked to a `REM-xx` work package and has a regression guard or a written reason a fail-before test is impossible.
- All Critical and Major findings are fixed and independently moved to `Verified`; no published audit leaves a Critical or Major finding `Open`.
- Close-convention fixtures prove derived bars, availability, strategy context, reports, provenance, and session coverage use the declared convention and never expose future data.
- Model changes (`REM-01`, `REM-02`, `REM-04`, applicable `REM-03`) have Quant Researcher/Developer/Validator records and deliberate golden-fixture evidence.
- API, shell, browser, deploy, DR, and governance fixes pass their focused tests plus the full gate; no test is weakened, skipped, or removed to obtain a pass.
- Migrations are tested for clean apply and recovery, with existing data preserved; memory/Postgres store conformance tests pass.
- Living docs, command/API references, changelog, AI transparency log, and generated labels/contracts match the changed behavior.
- Worktree/branch cleanup is complete before completion is reported; `Done` board items remain as history.

## Work breakdown

| Phase | Proposed sub-issue | Findings | Work | Roles | Primary paths and dependencies |
|---|---|---|---|---|---|
| REM-01 | Data close-timestamp convention end-to-end | 01, 03, 04 | Propagate convention/metadata into `TimeframeSet`, `LadderWriter`, `Bucket`, strategy context alignment, flat report, provenance, and session calendar; add close-convention golden/causality tests | Quant Researcher (contract ruling), Quant Developer, Quant Validator | `crates/quantrule-data/src/{timeframe_set,ladder,bucket,metadata}.rs`; `crates/quantrule-app/src/stages/{backtest,strategy/bundle}.rs`; `crates/quantrule-app/src/artifact/model_bundle/`; `crates/quantrule-model/src/{report/flat,calendar}.rs`; first wave |
| REM-02 | ELPM grid bounds and boundary formula | 05, 06 | Bound generation distance from anchor, reject unsafe spans, implement contracted direct boundary formula or record an ADR for an intentional change, freeze golden fixtures | Quant Researcher, Quant Developer, Quant Validator | `crates/quantrule-model/src/grid.rs`; `crates/quantrule-app/src/config/model_v5.rs`; `docs/model/2026-12-20/elpm.md`; wave 2; precedes REM-03 |
| REM-03 | Model bundle cache identity and ELPM code maps | 07, 08 | Include image identity in cache prefix/key, verify cached artifact hashes or rebuild on mismatch; register distinct ELPM code maps and generate shell/browser labels; remove hand-coded ELPM labels | Engineering; Quant Developer if published ELPM codes change | `crates/quantrule-model-service/src/{bundle,routes}.rs`; `crates/quantrule-model/src/elpm.rs`; `docs/registry/indicators.json`; label generator; shell/web ELPM renderers; after REM-02 |
| REM-04 | Model spec determinism and event edge contracts | 14, 17, 18, 19 | Rebuild panel in declared order and reject missing/extra instruments; inclusive measured-move invalidation; include promoted session events in report/v1 projections; strict POC-cross equality/direction | Quant Researcher, Quant Developer, Quant Validator | `crates/quantrule-model/src/{spec/v2,panel,readings/extended/domain_extra,events/extended/domain_events,events/extended/profile,report/flat,spec}.rs`; golden fixtures; wave 2 |
| REM-05 | Analytics metric correctness | 12, 13 | Use initial cash for first monthly/yearly return; fix trade-to-regime index mapping and warmup; add metric fixtures | Engineering; Quant Validator (metric fixture review) | `crates/quantrule-research/src/analysis/{metrics_helpers,metrics_cost_statistics}.rs`; tests; wave 2 |
| REM-06 | Simulation input and configuration validation | 15, 16 | Validate calendar dates/clock fields and documented UTC forms in `parse_utc`; checked horizon arithmetic and validation in public simulation config/check entry points | Engineering | `crates/quantrule-simulation/src/{bundle,exit,meta,check}.rs`; tests; wave 2 |
| REM-07 | Simulation service labels, actions, and error contract | 37, 42 | Return numeric codes/structured failures from meta/check; derive Draft actions from selection/mark state; map `NoSelection` to state/validation error; update API types and renderers | Engineering | `crates/quantrule-simulation/src/meta.rs`; `crates/quantrule-api/src/simulation.rs`; `crates/quantrule-simulation-service/src/{actions,research,postgres,routes}/`; shell/web simulation renderers; before REM-14 |
| REM-08 | Evidence reconciliation marks and citation backlog | 38 | Include `profile_id` in mark key via migration or encoded key; mark skipped citation rows terminal or exclude them; add shared-profile and >200 stale-citation tests | Engineering; database migration review | `crates/quantrule-evidence-service/src/reconcile.rs`; `migrations/0034_reconcile_marks_and_baseline_heads.sql` or new migration; run/research/stage Postgres and memory stores; tests |
| REM-09 | Evidence stage completion retry and action availability | 39, 41 | Map transient store/object failures to 5xx, keep manifest and retry; include citation state in stage views and omit protected delete | Engineering | `crates/quantrule-evidence-service/src/{routes/stage_internal,stage/verify,actions,routes/stages,stage/postgres,stage/memory}.rs`; `crates/quantrule-backtest-service/src/stage/worker.rs`; tests |
| REM-10 | Evidence HTTP error envelope | 40 | Use rejection-mapped `Result` query/path extractors for compare, trades, and programme-version routes; add malformed-input tests | Engineering | `crates/quantrule-evidence-service/src/routes/{runs/compare,runs/trades,governance}.rs`; tests |
| REM-11 | Evidence run lineage immutability | 43 | Compare/insert lineage atomically in the Postgres submission transaction; validate memory lineage before mutation or roll back on conflict; add store-conformance tests | Engineering; transaction review | `crates/quantrule-evidence-service/src/{postgres_runs,runs/memory,lineage}.rs`; tests |
| REM-12 | Shell chart extraction safety and output | 02, 25 | Refuse unsafe/existing non-empty chart targets and never delete existing content; extract through staging/atomic rename; print `run_id` in human output; regression tests | Engineering; Security review for destructive path | `crates/quantrule-shell/src/command/{dispatch/run,parse/run}.rs`; `crates/quantrule-shell/src/output/run.rs`; tests; first wave |
| REM-13 | Shell session recovery and API URL validation | 09, 23 | Defer stored-session parsing until no explicit/env token exists; allow auth recovery; validate absolute `http`/`https` `QUANTRULE_API_URL` before requests | Engineering | `crates/quantrule-shell/src/{session,auth_store,client}.rs`; tests; wave 2 |
| REM-14 | Client parity and contract conformance | 10, 11, 20, 21, 24 | Unify Markdown export formatting; hard-gate browser on contract mismatch; remove wall-clock expiry rendering; fix help docs links; replace invented `token.invalid`; parity/e2e tests | Engineering | `crates/quantrule-shell/src/output/export.rs`; `apps/web/src/lib/reportExport.ts`; `apps/web/src/lib/connection.ts`; `apps/web/src/lib/connection.svelte.ts`; `apps/web/src/lib/AccountPanel.svelte`; `apps/web/src/lib/HelpPanel.svelte`; `apps/web/src/App.svelte`; contract/error docs; after REM-03 and REM-07 |
| REM-15 | Deployment security: Patroni image and build context | 26, 30 | Reset Patroni image to `USER postgres` and make the rendered wrapper execute; exclude multi-host rendered secrets from `.dockerignore` and extend the build-context checker with tests | Security Reviewer, Release/Operations Verifier, Engineering | `deploy/v3/images/patroni/Dockerfile`; `crates/quantrule-deploy/src/render/infra.rs`; `.dockerignore`; `crates/quantrule-governance/src/checks/build_context.rs`; tests |
| REM-16 | Deployment and observability tooling correctness | 27, 32, 36 | Filter Ready managers in quorum metric; use `set -eu` and atomic remote copies; percent-encode v2 queue credentials; add shell/render tests | Engineering; Release/Operations Verifier | `tools/observability.sh`; `tools/stateful.sh`; `crates/quantrule-deploy/src/{render/v2,validate/v2}.rs`; tests |
| REM-17 | Backup, restore, and scratch DR procedures | 28, 29 | Remove premature `chmod` in scratch prepare; make restore bootstrap a fresh target or provide one tested sequence; update operations docs; shell/integration tests | Engineering; Release/Operations Verifier; live lab opt-in where required | `deploy/v3/dr/scratch.sh`; `deploy/v3/dr.sh`; `tools/restore.sh`; `Makefile`; `docs/architecture/operations.md`; tests |
| REM-18 | Release soak default | 31 | Change default to 48 hours, update preview/tests, and label longer runs as non-goal samples | Engineering; Release/Operations Verifier | `tools/soak.sh`; `crates/quantrule-governance/tests/soak_tool.rs`; release docs |
| REM-19 | Governance checker scopes and file-size enforcement | 34, 35 | Broaden or document py-guard reference scope; extend file-size checker to hand-maintained non-Rust sources and split over-cap files behavior-neutrally, or narrow the rule with human approval; add checker fixtures | Engineering; Refactor Verifier if splitting files | `crates/quantrule-governance/src/checks/{py_guard,file_size}.rs`; `tools/README.md`; `AGENTS.md`; `docs/workflows/refactor-workflow.md`; `deploy/v3/test.sh`; `apps/web/src/lib/SimulationChart.svelte`; before REM-20 |
| REM-20 | Living documentation drift | 22, 33, 44 | Update client counts/gap/route docs, multi-host backup/queue/firewall docs, and simulation registry version; add doc checks | Engineering | `apps/web/README.md`; `docs/architecture/{client,http-api}.md`; `docs/manual/10-gui-reference.md`; `deploy/multi-host/README.md`; `docs/workflows/simulation-research.md`; last wave after code changes |

## Verification

- Run `tools/gate.sh` with a target directory inside each worktree for every change; engine/shared changes require the full gate.
- Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast`, `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`, and `cargo run --quiet -p quantrule-governance -- check --all`.
- Run `cd apps/web && bun test`, `bun run check`, and `bun run build` for client changes; run relevant Playwright suites when the browser environment is available and record any unavailable tier as `Unverified`.
- Run focused crate tests named in the traceability table for each finding; every fix must include a regression guard that fails before and passes after, or a written reason why a fail-before test is impossible.
- Run migration tests for `REM-08` and `REM-11` on a disposable Postgres database (`QR_TEST_DATABASE_URL`); do not claim ignored Postgres tests ran.
- Run Quant Validator reproduction for `REM-01`, `REM-02`, `REM-04`, and applicable `REM-03`/`REM-05`; record commands, golden-fixture changes, causality/determinism evidence, and residual risk in the validation record.
- For deploy/DR fixes, run static checks and shell tests; run live composed/multi-host/HA/scratch-DR tiers only when the environment is available, and record `Unverified` rather than inferring success.

## Issue map

Parent issue: [#1761](https://github.com/quant-rule/quant-rule/issues/1761).

| Work package | Issue | Findings |
|---|---|---|
| REM-01 | [#1762](https://github.com/quant-rule/quant-rule/issues/1762) | 01, 03, 04 |
| REM-02 | [#1763](https://github.com/quant-rule/quant-rule/issues/1763) | 05, 06 |
| REM-03 | [#1764](https://github.com/quant-rule/quant-rule/issues/1764) | 07, 08 |
| REM-04 | [#1765](https://github.com/quant-rule/quant-rule/issues/1765) | 14, 17, 18, 19 |
| REM-05 | [#1766](https://github.com/quant-rule/quant-rule/issues/1766) | 12, 13 |
| REM-06 | [#1767](https://github.com/quant-rule/quant-rule/issues/1767) | 15, 16 |
| REM-07 | [#1768](https://github.com/quant-rule/quant-rule/issues/1768) | 37, 42 |
| REM-08 | [#1769](https://github.com/quant-rule/quant-rule/issues/1769) | 38 |
| REM-09 | [#1770](https://github.com/quant-rule/quant-rule/issues/1770) | 39, 41 |
| REM-10 | [#1771](https://github.com/quant-rule/quant-rule/issues/1771) | 40 |
| REM-11 | [#1772](https://github.com/quant-rule/quant-rule/issues/1772) | 43 |
| REM-12 | [#1773](https://github.com/quant-rule/quant-rule/issues/1773) | 02, 25 |
| REM-13 | [#1774](https://github.com/quant-rule/quant-rule/issues/1774) | 09, 23 |
| REM-14 | [#1775](https://github.com/quant-rule/quant-rule/issues/1775) | 10, 11, 20, 21, 24 |
| REM-15 | [#1776](https://github.com/quant-rule/quant-rule/issues/1776) | 26, 30 |
| REM-16 | [#1777](https://github.com/quant-rule/quant-rule/issues/1777) | 27, 32, 36 |
| REM-17 | [#1778](https://github.com/quant-rule/quant-rule/issues/1778) | 28, 29 |
| REM-18 | [#1779](https://github.com/quant-rule/quant-rule/issues/1779) | 31 |
| REM-19 | [#1780](https://github.com/quant-rule/quant-rule/issues/1780) | 34, 35 |
| REM-20 | [#1781](https://github.com/quant-rule/quant-rule/issues/1781) | 22, 33, 44 |

## Traceability

| Finding | Severity | Proposed sub-issue | Issue / PR | Verification |
|---|---|---|---|---|
| AUD-2026-12-21-01 | Critical | REM-01 | #1762 | Close-convention M1 fixture; `cargo test -p quantrule-data` |
| AUD-2026-12-21-02 | Critical | REM-12 | #1773 / PR #1782 | Unsafe target and non-empty directory tests; `cargo test -p quantrule-shell` |
| AUD-2026-12-21-03 | Major | REM-01 | #1762 | Close-convention strategy context fixture; `cargo test -p quantrule-app -p quantrule-backtest` |
| AUD-2026-12-21-04 | Major | REM-01 | #1762 | Close-convention report/provenance/session fixture; `cargo test -p quantrule-model -p quantrule-app` |
| AUD-2026-12-21-05 | Major | REM-02 | #1763 | Small-span far-from-anchor rejection; `cargo test -p quantrule-model grid`; `cargo test -p quantrule-app model_v5` |
| AUD-2026-12-21-06 | Major | REM-02 | #1763 | Boundary golden test at `k=5` and beyond; ELPM golden fixture; `cargo test -p quantrule-model` |
| AUD-2026-12-21-07 | Major | REM-03 | #1764 | Two-image-digest cache key test; `cargo test -p quantrule-model-service` |
| AUD-2026-12-21-08 | Major | REM-03 | #1764 | Registry/labels check and shell/browser ELPM parity; `qr-governance check --all`; `bun test` |
| AUD-2026-12-21-09 | Major | REM-13 | See issue map | Corrupt-session tests with explicit/env token and `auth login`; `cargo test -p quantrule-shell` |
| AUD-2026-12-21-10 | Major | REM-14 | See issue map | Shared Markdown export parity fixture; shell and browser tests |
| AUD-2026-12-21-11 | Major | REM-14 | See issue map | Stale-contract fixture/e2e asserts no data calls; `bun test` |
| AUD-2026-12-21-12 | Major | REM-05 | #1766 | Initial-cash monthly/yearly fixture; `cargo test -p quantrule-research` |
| AUD-2026-12-21-13 | Major | REM-05 | #1766 | Regime warmup/change fixture; `cargo test -p quantrule-research` |
| AUD-2026-12-21-14 | Major | REM-04 | #1765 | Reversed panel and extra-instrument tests; `cargo test -p quantrule-model` |
| AUD-2026-12-21-15 | Minor | REM-06 | #1767 | Invalid-date, negative-time, offset-less round-trip tests; `cargo test -p quantrule-simulation` |
| AUD-2026-12-21-16 | Minor | REM-06 | #1767 | `usize::MAX` horizon and validation tests; `cargo test -p quantrule-simulation` |
| AUD-2026-12-21-17 | Minor | REM-04 | #1765 | Equality edge tests for measured-move ambiguity and non-emission; `cargo test -p quantrule-model` |
| AUD-2026-12-21-18 | Minor | REM-04 | #1765 | Promoted opening-range event report/v1 tests; `cargo test -p quantrule-model` |
| AUD-2026-12-21-19 | Minor | REM-04 | #1765 | POC equality and crossing-direction tests; `cargo test -p quantrule-model` |
| AUD-2026-12-21-20 | Minor | REM-14 | See issue map | Fixed-clock expiry rendering test; `bun test` |
| AUD-2026-12-21-21 | Minor | REM-14 | See issue map | Link-resolution test for help docs; `bun test` |
| AUD-2026-12-21-22 | Minor | REM-20 | See issue map | Governance doc/route check and diff review |
| AUD-2026-12-21-23 | Minor | REM-13 | See issue map | Invalid/unsupported API URL usage-error tests; `cargo test -p quantrule-shell` |
| AUD-2026-12-21-24 | Minor | REM-14 | See issue map | Unknown-error-code conformance test; `bun test` and contract check |
| AUD-2026-12-21-25 | Minor | REM-12 | #1773 / PR #1782 | Printed `run_id` assertion in charts case; `cargo test -p quantrule-shell` |
| AUD-2026-12-21-26 | Major | REM-15 | See issue map | Image config `User`/`Entrypoint` and rendered-unit startup test; `cargo test -p quantrule-deploy` |
| AUD-2026-12-21-27 | Major | REM-16 | See issue map | Manager/worker metric fixture and alert threshold; `cargo test -p quantrule-deploy`; shell test |
| AUD-2026-12-21-28 | Major | REM-17 | See issue map | `dr_scratch_prepare` temp-root test; `bash -n deploy/v3/dr.sh deploy/v3/dr/scratch.sh` |
| AUD-2026-12-21-29 | Major | REM-17 | See issue map | Reset-stack restore test without manual bootstrap; `bash -n tools/restore.sh` |
| AUD-2026-12-21-30 | Major | REM-15 | See issue map | Build-context exclusion regression test; `qr-governance check --all` |
| AUD-2026-12-21-31 | Major | REM-18 | See issue map | Preview and governance test assert 48 hours; `cargo test -p quantrule-governance soak_tool` |
| AUD-2026-12-21-32 | Minor | REM-16 | See issue map | Fake-remote failed-copy non-zero test; `bash -n tools/stateful.sh tools/observability.sh` |
| AUD-2026-12-21-33 | Minor | REM-20 | See issue map | Documentation diff and `qr-governance check --all` |
| AUD-2026-12-21-34 | Minor | REM-19 | See issue map | `tools/` and `.github/` reference fixtures; `qr-governance check --all` |
| AUD-2026-12-21-35 | Minor | REM-19 | See issue map | Over-cap `.svelte`/`.sh` fixtures; `wc -l` at or below 1,000; `qr-governance check --all` |
| AUD-2026-12-21-36 | Minor | REM-16 | See issue map | URL-reserved queue password render test; `cargo test -p quantrule-deploy` |
| AUD-2026-12-21-37 | Major | REM-07 | #1768 | Numeric meta/check fixtures and client mapping; `cargo test -p quantrule-simulation-service`; `bun test` |
| AUD-2026-12-21-38 | Major | REM-08 | #1769 | Shared-profile and >200 stale-citation tests; `cargo test -p quantrule-evidence-service` |
| AUD-2026-12-21-39 | Major | REM-09 | #1770 | Failing-store retry/manifest test; `cargo test -p quantrule-evidence-service -p quantrule-backtest-service` |
| AUD-2026-12-21-40 | Minor | REM-10 | #1771 | Malformed query/path JSON-envelope tests; `cargo test -p quantrule-evidence-service` |
| AUD-2026-12-21-41 | Major | REM-09 | #1770 | Cited-stage `allowed_actions` and delete-409 tests; `cargo test -p quantrule-evidence-service` |
| AUD-2026-12-21-42 | Major | REM-07 | #1768 | Draft-state action and error-code tests; `cargo test -p quantrule-simulation-service` |
| AUD-2026-12-21-43 | Major | REM-11 | #1772 | Existing-run conflict and memory rollback tests; `cargo test -p quantrule-evidence-service` |
| AUD-2026-12-21-44 | Minor | REM-20 | See issue map | Documentation diff and `qr-governance check --all` |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | WP-01 REM-01 close convention | Close-convention M5/H1 bars, availability, strategy context, report/provenance, and session coverage are correct with no future data | `cargo test -p quantrule-data -p quantrule-model -p quantrule-app -p quantrule-backtest`; Quant Validator record | Focused fixtures pass and causality/determinism evidence is recorded | `cargo test -p quantrule-data -p quantrule-model -p quantrule-app -p quantrule-backtest` and related service tests passed; close-convention M5/H1 timestamp, close, availability, prefix causality, determinism, strategy context selection, report/provenance open times, and session coverage fixtures pass; `cargo clippy` and `tools/gate.sh` (`gate passed: full`) passed; sequential same-agent Quant Validator record at `docs/reports/2026-12-21/rem-01-close-timestamp-validation.md` | Pass | Sequential same-agent Quant Validator | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL` |
| V02 | WP-02 REM-02 ELPM grid | Unsafe far-anchor spans are rejected promptly; boundary formula matches the approved contract or ADR | `cargo test -p quantrule-model grid`; `cargo test -p quantrule-app model_v5`; Quant Validator record | Hang regression and boundary golden tests pass | `cargo test -p quantrule-model grid` (13 grid tests including far-anchor rejection and direct boundary formula) and `cargo test -p quantrule-app model_v5` (4 tests including far-anchor config rejection) passed; full model/app/model-service/shell suites passed with existing ELPM golden fixture unchanged; sequential same-agent Quant Validator record at `docs/reports/2026-12-21/rem-02-elpm-grid-validation.md` | Pass | Sequential same-agent Quant Validator | 2026-12-21 | Generation distance bounded by `MAX_GRID_BOUNDARIES`; anchor-outside-range support preserved |
| V03 | WP-03 REM-03 cache and ELPM codes | Image digest is part of cache identity; cached artifacts are safe; ELPM code maps are registered and generated | `cargo test -p quantrule-model-service -p quantrule-model`; `qr-governance check --all`; `bun test` | Distinct image keys, safe cache behavior, and generated label parity pass | `cargo test -p quantrule-model-service` (including distinct image keys, corrupted-cache rejection, and publish repair), `cargo test -p quantrule-shell`, `cargo test -p quantrule-app`, `cargo test -p quantrule-governance --lib labels`, `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`), `cd apps/web && bun test` (337 passed), `bun run check` (0 errors), and `bunx playwright test --project=chromium e2e/programme.e2e.ts` (4 passed) succeeded; `tools/gate.sh` (`gate passed: full`) passed | Pass | Engineering | 2026-12-21 | No Quant Validator record required; cache identity and presentation labels do not change model or strategy output |
| V04 | WP-04 REM-04 model spec/events | Panel order/set is deterministic; measured-move, POC-cross, and session-event projections match contracts | `cargo test -p quantrule-model -p quantrule-backtest`; Quant Validator record | Spec/event edge and golden tests pass | `cargo test -p quantrule-model` (642 unit tests plus integration/doctests), `cargo test -p quantrule-app` (473 unit tests plus integration/doctests), and `cargo clippy -p quantrule-model -p quantrule-app --all-targets -- -D warnings` passed; extended domain readings fixture deliberately updated at bars 66/67/121 for inclusive-origin invalidation; sequential same-agent Quant Validator record at `docs/reports/2026-12-21/rem-04-model-spec-event-validation.md`; `tools/gate.sh` (`gate passed: full`) passed | Pass | Sequential same-agent Quant Validator | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL` |
| V05 | WP-05 REM-05 analytics | First monthly/yearly return and trade-regime attribution are correct | `cargo test -p quantrule-research`; Quant Validator metric fixture record | Metric fixtures pass with recorded validation | `cargo test -p quantrule-research` (73 unit tests including initial-cash and regime warmup/change fixtures), `cargo clippy -p quantrule-research --all-targets -- -D warnings`, `cargo fmt --all -- --check`, and `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`) passed; sequential same-agent Quant Validator record at `docs/reports/2026-12-21/rem-05-analytics-metric-validation.md`; `tools/gate.sh` (`gate passed: full`) passed | Pass | Sequential same-agent Quant Validator | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL`; no golden fixture changed |
| V06 | WP-06 REM-06 simulation validation | Invalid dates/negative fields/offset-less forms and extreme horizons are handled without panic | `cargo test -p quantrule-simulation` | Parser and validation tests pass | `cargo test -p quantrule-simulation` (91 unit tests plus 6 port-parity tests including impossible-date, negative-field, offset-less/offset round-trip, and `usize::MAX` horizon regressions), `cargo clippy -p quantrule-simulation -p quantrule-simulation-service --all-targets -- -D warnings`, `cargo fmt --all -- --check`, and `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`) passed; `tools/gate.sh` (`gate passed: full`) passed | Pass | Engineering | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL`; no Quant Validator record required because the simulation research plane never feeds the signal path |
| V07 | WP-07 REM-07 simulation API/actions | Meta/check return numeric/structured codes; Draft actions and NoSelection errors match state | `cargo test -p quantrule-simulation-service -p quantrule-simulation`; `bun test` | API/action/error tests pass and clients map codes | `cargo test -p quantrule-simulation -p quantrule-simulation-service -p quantrule-api -p quantrule-shell` passed (simulation 91 unit + 6 port-parity; simulation-service route/action/meta/check suites; shell 105 unit + 133 HTTP tests; API tests); meta rows/cells return numeric codes/nulls, check failures are structured `{code, side}` objects mapped by shell and browser, generated label tables cover `ema_stack_states`, `rsi_zones`, and `atr_buckets`, and draft actions hide mark/unmark/oracle until selection; `cargo clippy -p quantrule-api -p quantrule-simulation -p quantrule-simulation-service -p quantrule-shell -p quantrule-governance --all-targets -- -D warnings` passed; `cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build` passed (337 tests, 0 errors); `bunx playwright test --project=chromium e2e/simulation-screens.e2e.ts` passed (18 tests); `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`) and `tools/gate.sh` (`gate passed: full`) passed | Pass | Engineering | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL`; no Quant Validator record required because the simulation research plane never feeds the signal path |
| V08 | WP-08 REM-08 reconciliation | Reconciliation marks are profile-scoped and stale citation rows cannot starve later batches | `cargo test -p quantrule-evidence-service`; migration test on disposable Postgres | Shared-profile and >200-row tests pass | Implemented in worktree `fix/1769-evidence-reconciliation`: additive migration `0043_profile_scoped_reconcile_marks` creates profile-scoped `runs.profile_reconcile_marks` while leaving legacy `runs.reconcile_registered` rows untouched for rollback; run/stage/research stores mark and query by profile; skipped citations receive terminal `run-citation-skipped` marks and are excluded from pending batches; shared-profile registration, >200 stale-citation starvation, migration registration, and disposable-Postgres upgrade tests added; `cargo test -p quantrule-evidence-service` passed (128 unit tests plus integration suites; Postgres-only migration test compiled and ignored without `QR_TEST_DATABASE_URL`), `cargo clippy -p quantrule-evidence-service --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`), and `tools/gate.sh` (`gate passed: full`) passed | Pass | Engineering | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL`; no Quant Validator record required because reconciliation marks do not change model or strategy output |
| V09 | WP-09 REM-09 stage retry/actions | Transient stage failures retry with manifest retained; protected stages do not advertise delete | `cargo test -p quantrule-evidence-service -p quantrule-backtest-service` | Failing-store and cited-stage tests pass | Implemented in worktree `fix/1770-evidence-stage-retry-actions`: `StageVerifyError` separates transient `Store`/`ObjectStore` failures from definitive missing/mismatch/artifact failures; `computed_stage` maps them to `404 stage.not_found`, `400 stage.invalid`, `500 internal`, and `503 service.unavailable`; worker tests assert 500/503 retry with the manifest retained and definitive 400 rejection removes it; stage summaries/details publish `cited` and omit `delete` when cited, with route delete `409 history.protected`; shared store conformance checks `artifact_cited` and cited list state; API contract/hash, generated client contract, shell/browser labels and fixtures, docs, and records updated; `cargo test -p quantrule-evidence-service -p quantrule-backtest-service -p quantrule-api -p quantrule-service-api -p quantrule-shell` passed, `cargo clippy` for those crates with `--all-targets -- -D warnings` passed, `cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build` passed (337 tests, 0 errors), `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`), and `tools/gate.sh` (`gate passed: full`) passed | Pass | Engineering | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL`; no Quant Validator record required because stage lifecycle and citation actions do not change model or strategy output |
| V10 | WP-10 REM-10 evidence envelope | Malformed query/path requests return the JSON error envelope | `cargo test -p quantrule-evidence-service` | Envelope tests pass for compare, trades, and programme version | Implemented in worktree `fix/1771-evidence-error-envelope`: compare and trades use `Result<Query<...>, QueryRejection>` mapped to `run.invalid`; programme version uses `Result<Path<(String, u32)>, PathRejection>` mapped to `research.invalid`; malformed `%FF` compare, non-numeric trades limit, and non-numeric programme version regression tests assert the JSON envelope; `cargo test -p quantrule-evidence-service` passed (131 unit tests plus integration suites, including 11 report and 8 governance tests), `cargo clippy -p quantrule-evidence-service --all-targets -- -D warnings` passed, `cargo fmt --all -- --check` passed, `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`), and `tools/gate.sh` (`gate passed: full`) passed | Pass | Engineering | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL`; no Quant Validator record required because HTTP error shaping does not change model or strategy output |
| V11 | WP-11 REM-11 lineage | Existing-run lineage conflicts are enforced and memory errors leave no partial state | `cargo test -p quantrule-evidence-service` | Store-conformance and rollback tests pass | Implemented in worktree `fix/1772-lineage-immutability`: `PgRunStore::submit` normalizes lineage before its transaction, locks the run row, compares any recorded set and refuses an empty or different supplied set, and inserts the first recorded set atomically in the submission transaction; `MemoryLineage::validate_and_apply` validates and records lineage while holding the lineage lock before `MemoryRuns::submit` mutates run, submission, or notification state; shared memory/Postgres submission conformance covers idempotent repeats and conflicts, and a memory regression asserts a failed conflict does not rearm the outbox notification; `cargo test -p quantrule-evidence-service` passed (132 unit tests plus integration suites, including 6 lineage tests with 2 Postgres-only ignored), `cargo clippy -p quantrule-evidence-service --all-targets -- -D warnings` passed, `cargo fmt --all -- --check` passed, `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`), and `tools/gate.sh` (`gate passed: full`) passed | Pass | Engineering | 2026-12-21 | Postgres-only tests ignored without `QR_TEST_DATABASE_URL`; no Quant Validator record required because lineage submission bookkeeping does not change model or strategy output |
| V12 | WP-12 REM-12 shell chart safety | Unsafe or populated chart targets are never deleted; human output includes run_id | `cargo test -p quantrule-shell` | Target safety and output tests pass | Implemented in worktree `fix/1773-shell-chart-extraction-safety`: `run charts` refuses absolute, `.`, `..`, traversal, symlink, file, and non-empty targets before any request, extracts through a fresh staging directory, and prints `run_id`; `cargo test -p quantrule-shell`, clippy, fmt, and `tools/gate.sh` passed; merged via PR #1782 (merge commit `88648cb8`) | Pass | Engineering | 2026-12-21 | Worktree/branches cleaned; findings AUD-2026-12-21-02 and -25 set Fixed |
| V13 | WP-13 REM-13 shell recovery | Corrupt session files do not block explicit tokens/auth login; invalid API URLs fail before transport | `cargo test -p quantrule-shell` | Recovery and URL-validation tests pass |  | Pending |  |  |  |
| V14 | WP-14 REM-14 client parity | Export formatting, contract mismatch blocking, deterministic expiry, docs links, and error codes agree | `cd apps/web && bun test`; `bun run check`; `cargo test -p quantrule-shell`; relevant Playwright suite if available | Parity and conformance tests pass; unavailable tiers recorded |  | Pending |  |  |  |
| V15 | WP-15 REM-15 deploy security | Patroni image is non-root with working entrypoint; build context excludes multi-host secrets | `cargo test -p quantrule-deploy -p quantrule-governance`; image config inspection | Static image/build-context checks pass |  | Pending |  |  |  |
| V16 | WP-16 REM-16 deploy tooling | Quorum metric counts managers; remote copy failures fail; queue URL encodes credentials | `cargo test -p quantrule-deploy`; `bash -n tools/observability.sh tools/stateful.sh` | Tooling and render tests pass |  | Pending |  |  |  |
| V17 | WP-17 REM-17 backup/DR | Scratch DR prepares successfully; restore-after-reset procedure works as documented | `cargo test -p quantrule-deploy`; `bash -n deploy/v3/dr.sh deploy/v3/dr/scratch.sh tools/restore.sh`; opt-in live tier if available | Script tests pass; live tier result recorded or `Unverified` |  | Pending |  |  |  |
| V18 | WP-18 REM-18 soak default | Default soak is 48 hours and longer runs are labeled non-goal samples | `cargo test -p quantrule-governance soak_tool`; `tools/soak.sh --preview` | Preview/tests assert 48 hours |  | Pending |  |  |  |
| V19 | WP-19 REM-19 governance checkers | Py-guard and file-size scopes match documented policy; over-cap files are resolved | `cargo test -p quantrule-governance`; `qr-governance check --all`; `wc -l` | Checker fixtures pass and files are at or below 1,000 lines |  | Pending |  |  |  |
| V20 | WP-20 REM-20 docs drift | Client, multi-host, and simulation docs match implemented surfaces | `qr-governance check --all`; documentation diff review | Documentation checks pass with no stale claims |  | Pending |  |  |  |
| V21 | CLOSE-01 audit status | Audit is `Status: Published`; findings move `Triaged` to `Planned` after approval and `Fixed` after merge | `qr-governance check --all`; audit document status review | No published Critical/Major finding remains `Open` |  | Pending |  |  |  |
| V22 | CLOSE-02 issues | Parent issue and `REM-xx` sub-issues are created after approval with one claim type, scope, acceptance criteria, and dependencies | Project board and issue links | Every finding has an issue/sub-issue mapping |  | Pending |  |  |  |
| V23 | CLOSE-03 pull requests | Each PR carries required fields, verification table, changelog, AI log, and quant validation where required | PR links and review records | PRs are merged only after human acceptance and green checks |  | Pending |  |  |  |
| V24 | CLOSE-04 gates | Full gate and relevant tiers pass on the merged tree | `tools/gate.sh` in each worktree; workspace fmt/clippy/test/doc/governance/web checks | All runnable checks pass; unavailable tiers recorded honestly |  | Pending |  |  |  |
| V25 | CLOSE-05 records | Changelog, AI transparency log, and quant validation records are current | `CHANGELOG.md`; `docs/ai-transparency-log/2026-12-21/`; validation records | Records match merged changes |  | Pending |  |  |  |
| V26 | CLOSE-06 cleanup | Worktrees and local/remote task branches are removed; `Done` board items remain | `qr-governance worktree check`; `git worktree list`; `git branch -a` | Cleanup complete and board history retained |  | Pending |  |  |  |

## Risks and recovery

- **Model/strategy behavior changes (`REM-01`, `REM-02`, `REM-04`, applicable `REM-03`/`REM-05`):** Golden fixtures may change intentionally. A Quant Validator must reproduce the change and record it before merge; if results are ambiguous or invalidate an improvement baseline, stop and route to the owning Quant/Improvement workflow. Revert the branch or revert the merge commit if a defect is found.
- **Schema migrations (`REM-08`, `REM-11`):** Use forward-only migration tests on a disposable database, preserve existing rows, and record recovery steps. Stop if the migration cannot be applied or rolled back safely without data loss.
- **Destructive shell path (`REM-12`):** The fix must remove deletion of existing targets and refuse unsafe paths before any write. Security review is required; if a compatibility need for replacement appears, stop and request an explicit `--force` design.
- **Deploy/security (`REM-15`, `REM-16`, `REM-17`):** Changes affect operator images/scripts and backup/DR. Static tests must pass; live lab claims require opt-in execution. Do not deploy or publish images in this plan.
- **Behavior-neutral splitting (`REM-19`):** If splitting `deploy/v3/test.sh` or `SimulationChart.svelte` changes observable behavior or grows beyond the approved scope, stop and route the structural work to the Refactor Workflow.
- **Parallel work:** One worktree/branch per sub-issue; do not edit the same file from parallel implementers. Integrate in the order above; conflicts are resolved by re-planning, not silent scope changes.
- **Unavailable tiers:** If Postgres, composed, multi-host, HA, Playwright, or live scratch-DR verification cannot run, record the limitation and leave the affected row `Unverified`/`Pending` rather than claiming closure.

## Stop conditions

- The human rejects a recommended decision in the Decisions table or requests a different scope, dependency, architecture, or methodology.
- A finding is found stale, duplicate, or requires a new finding outside the audit.
- A fix requires a new dependency, a contract change not covered by a decision, or a migration/rollback approach with unacceptable data risk.
- A Quant Validator finds that a model/strategy fix invalidates a baseline or requires a new hypothesis rather than contract restoration.
- A required gate fails and fixing it requires scope expansion, test weakening, or changing acceptance criteria.
- A worktree/branch cleanup is blocked, or a board item is missing a claim type or lifecycle state.
- Any request to commit, push, open/update a PR, merge, tag, release, deploy, or rewrite published evidence beyond allowed status/link updates lacks explicit human authorization.
