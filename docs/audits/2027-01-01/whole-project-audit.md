# Whole-Project Audit — 2027-01-01

- Date: 2027-01-01 (UTC)
- Status: Published
- Scope: documents, README, tests, code, tooling, and deployment configuration
- Baseline: `c0346d85` (`main`) checked out in the task worktree
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md)
- Plan: [fresh-whole-project-audit-remediation](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md)
- Claim type: Behaviour Claim

## 1. Method and baseline evidence

This is a fresh, read-only whole-project audit. No earlier audit document was
consulted; findings below were derived from the current tree and reproduced from
code or executed commands. The working tree was clean at baseline; no code,
test, issue, or pull request was modified by the audit.

Observed on the baseline worktree:

| Check | Command | Observed |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | pass |
| Governance | `cargo run -p quantrule-governance -- check --all` | `governance check ok` |
| Tooling | `bash tools/tooling-checks.sh` | pass |
| Full gate | `bash tools/gate.sh` | exit 0; `gate passed: full`; Rust tests, clippy, rustdoc, 398 Bun tests, svelte-check, and Vite build passed |
| Gate classifier probe | `cargo run --quiet -p quantrule-governance -- gate plan --files docs/model/2027-01-06/price-core.md --root .` | `mode: docs` |
| Formatting probes | `cd apps/web && bun -e 'import { formatInteger, formatDecimal } from "./src/lib/format.ts"; console.log(formatInteger(1.9)+"d", formatDecimal(10000,2), formatDecimal(1.5,3));'` | `1d 10,000 1.5` |

The green gate does not cover the contract, timeout-classification, capacity, and
large-input paths recorded below. Those paths were verified by code reading and
targeted commands.

## 2. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2027-01-01-01 | Major | shell | Gateway applies the 30 s default deadline to compute-heavy GET routes, including the full-model ELPM report and run analysis/chart exports | `proxy_deadline` allowlist `crates/quantrule-gateway/src/server/proxy/mod.rs:93-117`; ELPM route recomputes liquidity model `crates/quantrule-model-service/src/routes/elpm.rs:111-134`; route table `crates/quantrule-gateway/src/server/routes.rs:56-60,105-108`; documented model compute bound `docs/architecture/http-api.md:97` | A browser or shell call can receive `503 service.unavailable` after ~30 s on a valid large dataset even though the same recomputation is a 15-minute transfer route elsewhere | A: add the routes to the long-route matcher and tests; B: derive deadlines from one shared route contract; C: cache/move heavy recomputation out of the GET | A | Unit tests assert long deadlines for each route; gateway integration test with an upstream stalled >30 s returns 200 for `/model/elpm/report`, `/runs/{id}/analysis`, and `/runs/{id}/charts.zip`; docs updated | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-02 | Major | model | `inspect events` hard-codes the legacy 100,000-candle cap and rejects valid datasets accepted up to 600,000 candles | `crates/quantrule-model-service/src/routes/events.rs:111` uses `MAX_SERIES`; `crates/quantrule-data/src/window.rs:18,31`; upload cap and config max `crates/quantrule-app/src/config/data.rs:206-214`; compute/ELPM use config `max_candles` `crates/quantrule-model-service/src/routes/compute.rs:45` and `elpm.rs:111` | `inspect events` fails with `dataset.invalid` for every timeframe when the source has more than 100,000 M1 rows, while upload, inspection, model compute, and example full-year configs accept 600,000 | A: raise event inspection to `EXTENDED_SERIES` with a regression test; B: align all dataset-consuming routes on one shared limit and document it; C: reject >100k datasets at upload (not viable for supported full-year runs) | A | Route test loads a synthetic dataset with >100,000 rows and returns an event batch; same dataset succeeds through `/inspect/candles` and `/model/compute`; full gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-03 | Major | store | The 128 MiB inline artifact limit blocks `/runs/{id}/analysis` and `/runs/{id}/charts` for large supported runs because `model/readings.csv` is an exhaustive 178-column CSV | Cap and refusal `crates/quantrule-evidence-service/src/routes/runs/artifact.rs:10,32-38`; analysis reads `model/readings.csv` `analysis.rs:42,119`; charts read it `charts.rs:231`; legacy price-core bundle writes all 178 columns `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs:21,63-70`, legacy branch `bundle.rs:166,208,268`; measured fixture `awk` on generated `model/readings.csv`: 2,612-byte header, 1,516.3-byte mean row, 260 rows; full-year fixture 527,040 bars `docs/reports/2026-12-09/all-runs-verification.md:49-50` | A permitted full-year run publishes artifacts that the analysis and chart routes later refuse with `400 run.invalid`; the derived evaluation and charts screen are unavailable for the large runs the system explicitly supports | A: stream `readings.csv` and project only needed columns instead of buffering the whole blob; B: publish a compact benchmark/analysis artifact and read that; C: raise the cap and document the memory cost | A | `cargo test -p quantrule-app --test report_spec_isolation` then inspect generated `readings.csv`; analysis/charts tests with a >128 MiB valid artifact return 200 with bounded memory; full-year analysis succeeds | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-04 | Minor | docs | Documented shell and artifact-download deadlines contradict the shell transport constants | `docs/architecture/client.md:70-73` says artifact downloads use 300 s per attempt; `crates/quantrule-shell/src/client.rs:81` uses `DOWNLOAD_TIMEOUT = retry::REQUEST_DEADLINE`; `crates/quantrule-shell/src/retry.rs:23` is 900 s; `docs/manual/08-operations.md:172-174` says shell GET deadline is 15 s while `client.rs:260` uses `retry::REQUEST_DEADLINE`; `docs/architecture/http-api.md:97` says 15 minutes | Operators and agents reason from wrong timeout boundaries; the manual conflates the internal runtime retry deadline (`crates/quantrule-runtime/src/retry.rs:31`, 15 s) with the shell deadline | A: correct both docs to the actual 900 s shell per-attempt deadline and keep internal/runtime 15 s distinct; B: change the shell constants if 15 s/300 s was intended, updating tests and contract docs | A | `rg -n "300 s\|15 s deadline" docs/architecture/client.md docs/manual/08-operations.md` returns no stale statement; `tools/gate.sh` passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-05 | Minor | shell | Gateway strips the `Content-Length` header promised for document PDF exports | Promise `docs/architecture/http-api.md:56`; upstream sets header `crates/quantrule-evidence-service/src/routes/documents.rs:111` and `crates/quantrule-simulation-service/src/routes/review_pdf.rs:79`; gateway allowlist omits it `crates/quantrule-gateway/src/server/http.rs:140-158`; forwarded body is an unknown-size stream `crates/quantrule-runtime/src/client/http.rs:244-267` | Public PDF responses are chunked without the documented `Content-Length`; the gateway PDF test also uses the non-production schema token `quantrule.run-report-pdf/v1` (`crates/quantrule-gateway/tests/evidence_proxy.rs:622`) and does not assert the header | A: forward `content-length` in `proxy_response`, fix the test schema, and assert the header over a real HTTP gateway test; B: remove the `Content-Length` promise from `http-api.md` and document chunked PDF responses | A | Gateway test over TCP asserts `content-length` equals the PDF byte length and uses `RUN_REPORT_DOCUMENT_SCHEMA`; `tools/gate.sh` passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-06 | Minor | security | Shell default-profile write uses a predictable temp path and `fs::write` (follows symlinks) instead of a private exclusive temp file | `crates/quantrule-shell/src/profile.rs:96-112` writes `profile.tmp` with `fs::write` and renames; `crates/quantrule-shell/src/auth_store.rs:38-49,147-169` uses `create_new` mode 600 and explicit temp removal for the session writer | A pre-existing symlink at `$QUANTRULE_HOME/profile.tmp` can redirect the write to another user-writable file; the write is not race-safe across concurrent shell invocations | A: reuse the private exclusive temp writer (`create_new`, mode 600, explicit stale-temp handling) and test symlink refusal; B: use a unique per-process temp name with `create_new` and cleanup | A | Test plants `profile.tmp` as a symlink to a sentinel file, runs `profile use`, asserts sentinel bytes unchanged and stored profile valid; full gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-07 | Critical | model | `chaikin_oscillator` publishes a carried value across a zero-range bar and seeds later EMAs with it | Function `crates/quantrule-model/src/readings/extended/oscillators.rs:150-180`, especially `:162-171`; module contract `:1-3`; registry contract `docs/registry/contracts.json:1824-1827`; shared flow `crates/quantrule-model/src/readings/extended/flow.rs:62-76` | A bar with `high == low` must be unavailable (zero denominator); the code skips the flow update but still writes `Some(running)` to AD, so the Chaikin oscillator is published and every later value is contaminated | A: treat `span <= 0` as unavailable and stop the AD series until a valid input; B: compute AD through the shared `money_flow` helper so zero-range and missing-volume inputs both yield null; C: document carried AD behavior and update the contract (rejected: violates null-on-unavailable invariant) | B | New unit test feeds valid bars plus a zero-range bar at bar 0 and mid-series; asserts `chaikin_oscillator` is `None` at and after the zero-range bar; row-contract and edge-case tests pass; full gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-08 | Critical | model | `confirmed_pivot_rejection` tests only the most recently confirmed pivot of either kind, suppressing valid rejections against the opposite kind | `crates/quantrule-model/src/readings/extended/domain_extra.rs:268-292`, especially `.last()` at `:270-274`; registry formulas `docs/registry/indicators.json:2601-2625,6925-6965`; event publication `crates/quantrule-model/src/events/extended/domain_events.rs:167-195` | A confirmed major high remains known after a later confirmed major low; a later high wick rejecting the old high never sets the reading or emits `signal.confirmed_pivot_rejection_high` (and the symmetric low case) | A: query the latest confirmed major high and latest confirmed major low separately, evaluate each formula, and define a deterministic same-bar tie rule; B: evaluate every confirmed major pivot as of the bar and publish the most recent qualifying rejection with a documented tie rule; C: split the single reading into kind-specific readings (requires a new model contract) | A | Series with a confirmed high, later confirmed low, then a rejection of the old high yields `Some(-1.0)` and event 171; symmetric low yields `Some(1.0)` and event 172; causality and determinism tests pass; full gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-09 | Major | tooling | Change-scope classification and a Rust contract test still pin the superseded `2027-01-05` price-core contract, so edits to the current `2027-01-06` contract run only the docs gate | `crates/quantrule-governance/src/gate.rs:223-240,331-352`; `docs/workflows/change-scope.md:42-60`; `crates/quantrule-model/tests/session_scope_events.rs:36-48`; current contract `docs/model/README.md:14`; command probe above returned `mode: docs` for `docs/model/2027-01-06/price-core.md` and `mode: full` for the old path | A change to the current frozen model contract skips the full Rust gate, and the existing contract test never reads the current contract; the full gate can pass while the current model contract is unverified | A: replace the hard-coded `2027-01-05` path with `2027-01-06` in the classifier, its test, change-scope docs, and the session test; B: classify every `docs/model/**/price-core.md` as full or derive the path list from actual includes; C: remove the stale path and test the current contract through the current file path in the model test | A | `gate plan --files docs/model/2027-01-06/price-core.md --root .` reports `mode: full`; model test reads `docs/model/2027-01-06/price-core.md`; full gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-10 | Major | web | Browser command palette navigates to the owning section's default tab and never reaches most bound controls or records | `apps/web/src/lib/CommandPalette.svelte:163-207`; bindings `apps/web/src/lib/screens.ts:60-85,104-106`; default tabs `apps/web/src/lib/WorkbenchPanel.svelte:14-15` (Diagnostics defaults to Data), `apps/web/src/lib/ProfileHubPanel.svelte:33-38` (Profile defaults to Account) | Choosing `stage run model`, `stage run strategy`, `stage list`, `profile list`, or a run-detail command lands on the default tab/list; `focusControl` polls for 60×50 ms and silently gives up, so the promised exact control is not reached and the user sees no error | A: add the required tab and record target to the screen binding/route handler and use it from the palette; B: map each command to its concrete component/tab/record opener in one browser route table shared by palette/Help; C: have screens subscribe to a command-open request and reveal the tab/record | A | Playwright tests choose `stage run model`, `profile list`, and `run status` from the palette and assert the expected tab/control is visible and focused; palette e2e passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-11 | Minor | web | Overview accepted-baseline "Open" action discards the baseline id | `apps/web/src/lib/OverviewPanel.svelte:276-287` navigates to `research?baseline=<id>`; `apps/web/src/lib/ResearchPanel.svelte:136` reads only `step`; `apps/web/src/lib/recordRoute.svelte.ts:38-49` opens only a path record id; `docs/architecture/client.md:13` promises every row opens its record | Clicking Open navigates to the Research screen without opening the baseline detail; the baseline table/detail remains closed until the operator searches and selects it again | A: have ResearchPanel read the `baseline` query, match the id in `view.baselines`, and call `showBaseline(tier)`; B: route the baseline id through the path record route and add baseline record handling to the panel | A | E2E test clicks Open on the overview baseline row and asserts `baseline-detail` shows the selected baseline id | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-12 | Minor | web | Help "Start by intention" links hard-code sections that disagree with their command bindings | `apps/web/src/lib/HelpPanel.svelte:27-34,214-221`; `apps/web/src/lib/screens.ts:80,101`; `apps/web/src/lib/WorkbenchPanel.svelte:14-15` | "Check data readiness" (`inspect coverage`) opens Datasets instead of Inspect; "Diagnose one stage" (`stage list`) opens Diagnostics' default Data tab instead of the stage table | A: derive each intention's section/query from `SCREEN_BINDINGS` and use the same tab-aware navigation as the palette; B: correct the hard-coded sections/tabs and add an e2e assertion | A | E2E clicks both intentions and asserts `#/inspect` with `inspect-coverage` and `#/workbench?tab=...` with `stage-table` visible | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-13 | Major | web | Browser and shell format the same analysis metrics differently | Browser `apps/web/src/lib/dashboard.ts:52-75` calls `formatInteger` for days and trims decimals `apps/web/src/lib/format.ts:13-42`; shell fixed precision `crates/quantrule-shell/src/output/run.rs:405-444`; contract `docs/design.md:225`; Bun probe above rendered `1d 10,000 1.5` for `days=1.9`, `currency=10000`, `ratio=1.5` while the shell formats `1.9d`, `10000.00`, `1.500` | The same published metric shows different precision and values between the dashboard/analysis tab and CLI; days are truncated (`1.9` becomes `1`), and grouping differs | A: define one precision contract (days 1, currency 2, ratio 3, bars 0, bps 2, counts 0) and implement it in both shell and browser without trimming; B: allow compact browser display only when the exact value remains inspectable and explicitly document the display-only exception; C: generate both formatters from one contract table | A | Add cross-client formatter fixtures for `1.9 days`, `10000 currency`, `1.5 ratio`, and `0.124 fraction`; both clients print identical strings; full gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-14 | Minor | web | Strategy stage notice names a frozen decisions artifact, but the stage consumes a frozen model artifact | `apps/web/src/lib/StrategyStagePanel.svelte:84-89,99-109`; generated contract `crates/quantrule-shell/src/command/generated.rs` / `apps/web/src/lib/generated/contract.ts` strategy command says `model_artifact_id`; `PortfolioStagePanel.svelte:116-121` correctly names decisions | Operators reading the Strategy stage notice may supply or expect a decisions artifact instead of the required frozen model artifact; the form itself asks for Model artifact id | A: correct the notice to say it replays a frozen model artifact and produces decisions; B: generate the notice from the command description | A | Text assertion or review confirms the notice matches the Strategy stage input; web unit/e2e pass | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-15 | Minor | shell | Shell and browser disagree on the default `history list --kind dataset` limit | Contract default 50 `contracts/client-surface.json:5591-5599`; browser caps datasets at the contract default `apps/web/src/lib/history.ts:51-70,168-171`, test `history.test.ts:182-220`; shell only truncates when `--limit` is explicit `crates/quantrule-shell/src/command/dispatch/history.rs:89-104` | Omitting `--limit` returns all datasets from the shell but 50 from the browser, breaking command/GUI parity | A: apply the generated default limit in the shell dataset branch as well; B: change the contract to make dataset limit unbounded for both clients (not recommended; leaks unbounded list) | A | Shell test with >50 datasets and no `--limit` prints 50 rows and matches browser fixture; full gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-16 | Minor | docs | Manual instructions use stale screen names and a removed standalone Profiles screen | Generated navigation `apps/web/src/lib/generated/contract.ts:6886-6892` names Diagnostics, Backtests, and Profile; manual examples `docs/manual/01-first-run.md:31-36,75`, `02-data.md:31-32`, `03-model.md:27`, `04-strategy.md:26`, `05-portfolio.md:27`, `08-operations.md:46-47`; `10-gui-reference.md:56,120` still lists Profiles and Workbench tab behavior | Operators following the manual cannot find the named navigation items; the Profile screen owns the Profiles tab rather than a standalone Profiles screen | A: replace stale names and remove the standalone Profiles row/renamed Workbench heading; B: generate manual navigation labels from the contract so drift fails the checker | A | `rg -n "Workbench|Profiles|Runs" docs/manual` shows only historical/intentional references; manual checker passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-17 | Minor | docs | Config defaults README says `strategy.json` is retired, contradicting required v4 run configs and examples | `config/defaults/README.md:14-21`; v4 schema requires `strategy` `crates/quantrule-app/src/config/run.rs:698-706`; examples `config/examples/verify-mini/run.json:11`, `config/examples/btcusd-2024-strategy/run.json:11`; contract `docs/config/2026-11-13/run-v4-strategy.md:29-45` | An operator following the defaults README may remove `strategy.json`, producing an invalid v4 config; the documentation conflicts with the run loader and examples | A: correct the defaults README to say v4 requires `strategy.json` and only v3 omits it; v5 uses a strategy pack; B: remove the statement and link to the v4 strategy contract | A | README reviewed against `RunConfig::load` and examples; governance/manual checks pass | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-18 | Minor | docs | Qualification documentation says there is no current fixture while a current fixture is checked in | `config/README.md:16` and `config/qualification/README.md:1-5` say no current fixture; `config/qualification/STRATEGY-2026-12-15-01-DEV.json:1-3` exists and is referenced by `docs/governance/2026-12-15/strategy-rvol-expansion-charter.md:9` | Operators and reviewers may overlook or delete the fixture because the index denies its existence | A: update both READMEs to name the checked-in qualification fixture and its role; B: move the fixture under the relevant historical record and update links | A | Both READMEs and the charter link agree; link/checker gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-19 | Major | deploy | Scratch DR gives `qr_app` a policy scoped to `quantrule`, while the scratch bucket is `quantrule-dr-<drill>` | Scratch bucket `deploy/v3/dr/scratch.sh:50-57`; compose overrides all app buckets to `QR_DR_BUCKET` `deploy/v3/dr/compose.scratch.yaml:27-57`; app user attaches `$DR_RENDER/minio-policy.json` `scratch.sh:222-248`; renderer hard-codes `MINIO_BUCKET = "quantrule"` and policy resources `crates/quantrule-deploy/src/render/minio.rs:46-47,171-205` | Every scratch app service authenticates as `qr_app` and receives S3 `AccessDenied` against the scratch bucket; the restored stack cannot serve objects and digest verification cannot succeed | A: parameterize the MinIO policy renderer by bucket and generate a scratch policy for `QR_DR_BUCKET`, attach it to `qr_app`; B: create a distinct scratch MinIO user with a policy scoped to the scratch bucket; C: run scratch with bucket name `quantrule` in its isolated MinIO (still requires policy-compatible naming and risk review) | A | Scratch DR preflight creates a policy whose resources name `quantrule-dr-<drill>/*`; an object put/get through the scratch API or `mc` as `qr_app` succeeds; scratch drill digest completes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-20 | Major | deploy | A clean scratch restore is always marked `queue=Unverified` because evidence logs reconciliation only when work is pending | `deploy/v3/dr/scratch.sh:323-336` marks queue Unverified when no reconcile log line appears; evidence logs only when `inserted > 0 || rearmed > 0` `crates/quantrule-evidence-service/src/outbox.rs:223-232` and `crates/quantrule-evidence-service/src/stage/outbox.rs:169-178`; finalizer requires `queue=Measured` `deploy/v3/dr/digest.sh:116-151`; in-place handles clean restore `deploy/v3/dr/inplace.sh:262-283` | A restored backup with no pending outbox rows has nothing to rearm, emits no log line, and therefore reports `queue=Unverified`; the drill exits 3 even when the restore and digest are correct | A: mirror the in-place rule: when evidence is running and `/ready` is healthy with zero rearm lines, record `queue=Measured` with a no-pending-outbox basis; B: emit an explicit startup reconciliation result line even for zero inserted/rearmed, and parse it; C: make queue a measured metric from the outbox store rather than log-presence inference | A | Scratch drill over a clean restored backup reports `queue=Measured` with basis `no pending outbox rows` and exits 0 when other rows pass; regression script or lab check covers both pending and clean cases | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-21 | Major | tooling | Queue bootstrap reads the remote descriptor secret path on the operator host, so queue rebuild and lab provisioning fail without a manual override | `tools/stateful.sh:601-610` defaults to `.secrets.files.queue_url`; checked-in descriptors use `/etc/quantrule/secrets/queue_url` `deploy/v3/deploy.example.json:352`, `deploy/v3/deploy.lab.json:321`; callers omit override `tools/queue-rebuild.sh:238-239`, `deploy/v3/lab.sh:293-294`; workaround only in `deploy/v3/dr/inplace.sh:245-246` | On a normal operator host the `/etc/quantrule/secrets/queue_url` path does not exist locally; queue rebuild step 2 and lab provisioning fail with `cannot read the queue_url file /etc/quantrule/secrets/queue_url` unless the operator exports the rendered path manually | A: default queue-bootstrap to `$OUT/secrets/queue_url` when the descriptor path is not locally readable, keeping `QR_STATEFUL_QUEUE_URL` override; B: update every caller to pass `$OUT/secrets/queue_url` explicitly and document the requirement; C: copy the rendered secret into the descriptor path locally | A | Run `tools/stateful.sh queue-bootstrap` with the lab descriptor and render output; it reads `$OUT/secrets/queue_url` without a host `/etc` file; queue-rebuild/lab tests pass | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-22 | Major | tooling | Soak queue-depth check and evidence are inert because it samples `/health`, which never reports queue depth | `tools/soak.sh:179-186` samples `$api_url/health` and defaults `.queue_depth // 0`; gateway `/health` is local only `crates/quantrule-gateway/src/server/probe.rs:22-25`; queue depth aggregation exists only in `/ready` `:51-82`; soak fail condition `tools/soak.sh:228-231` | The 48-hour soak can never fail on queue backlog and records `queue_depth: 0` regardless of actual queue depth; the stated queue-depth gate is blind | A: sample `/ready` (after AUD-2027-01-01-23 includes the backtest worker) for queue depth/workers while keeping `/health` for liveness; B: add queue-depth aggregation to `/health` or a dedicated metrics endpoint; C: query RabbitMQ/backtest metrics directly in the soak | A | A soak sample against a fixture `/ready` with queue depth >0 records it and triggers the failure branch; soak script test passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-23 | Major | shell | Gateway `/ready` omits the backtest worker, its readiness and its run-queue depth | `crates/quantrule-gateway/src/server/probe.rs:54-82` probes data, model, evidence, simulation, optional strategy only; `Service::Backtest` and `QR_BACKTEST_HEALTH_URL` exist `crates/quantrule-runtime/src/client.rs:45-83`; gateway binary constructs no backtest client `crates/quantrule-gateway/src/bin/qr_gateway.rs:135-161`; backtest exposes internal health/ready and queue workers `crates/quantrule-backtest-service/src/main.rs:124-132,300-331` | `/ready` returns 200 and the dashboard reports no backtest worker while the backtest worker is down; aggregate `queue_depth`/`workers` omit the main run queue, and queued runs can appear healthy with no consumer | A: add an optional `backtest_upstream` to gateway state, construct it from `QR_BACKTEST_HEALTH_URL`, probe it in `compute_ready`, include its workers/queue depth, and set the URL in Compose; B: route backtest health through the evidence service's config/health surface (requires new contract); C: keep `/ready` unchanged and add a separate backtest readiness endpoint used by operators/soak (does not fix single readiness contract) | A | Gateway readiness test with an unreachable backtest returns 503 and includes `backtest`; healthy fixture returns 200 with its queue depth and workers; Compose env includes `QR_BACKTEST_HEALTH_URL` | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-24 | Minor | runtime | Compute admission-limit variables are read directly but missing from the configuration allowlist, producing a false “ignoring unknown” warning | `crates/quantrule-model-service/src/state.rs:59-62` reads `QR_MODEL_COMPUTE_LIMIT`; `crates/quantrule-strategy-service/src/state.rs:81-84` reads `QR_STRATEGY_COMPUTE_LIMIT`; allowlist `crates/quantrule-runtime/src/config/variables.rs:41-108` omits both; warning `variables.rs:191-202` | Operators setting the limits see `warning: ignoring unknown QR_* variable ...` even though the service uses the value, undermining confidence that limits took effect | A: add both names to `KNOWN_VARIABLES` and document them; B: move compute-limit parsing into typed runtime config so the allowlist and docs stay in one place | A | Runtime config test asserts both names are known and produce no warning; service starts with each variable set and uses it; full gate passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-25 | Major | tooling | `object-archive.sh --restore` does not reverse source and target; it only relabels the archive mirror as restore mode | Usage promise `tools/object-archive.sh:17-26,179`; mode assignment only `:163-164`; mode gates checks `:196-199,291-299`; defaults `:58-63`; target default falls back to archive target `:203-206`; mirror still source→target `:304-308`; evidence mode `:352-393`; DR callers work around with explicit env `deploy/v3/dr/scratch.sh:198-210` | A standalone `--restore` invocation without overrides archives the live `quantrule` bucket into the archive target again while recording `mode=restore`; it neither restores from the archive nor rejects the wrong direction | A: in restore mode derive defaults from the archive target and require a distinct scratch target bucket/endpoint/credentials, keeping explicit env overrides; B: remove the reverse-direction promise and require all source/target options explicitly in restore mode; C: add a dedicated restore subcommand with explicit source archive and destination | A | Restore preview/live test with descriptor defaults shows source = archive target bucket and target = scratch bucket, refuses same-bucket, and writes `mode=restore`; DR scratch path passes | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |
| AUD-2027-01-01-26 | Major | deploy | Scratch DR waits only for local gateway `/health` and reads evidence logs/verifies before upstream readiness | `deploy/v3/dr/scratch.sh:292-310` polls `http://127.0.0.1:$DR_SCRATCH_PORT/health`; gateway `/health` is local liveness `crates/quantrule-gateway/src/server/probe.rs:22-25`; queue log read immediately after `scratch.sh:323-336`; digest follows `scratch.sh:345-359`; in-place waits `/ready` `deploy/v3/dr/inplace.sh:303-321` | On a slow restore, scratch declares startup complete while evidence/backtest/other services are still starting, then reads empty logs and runs digest verification before workers are ready; a correct restore can fail or be marked Unverified spuriously | A: after local `/health`, poll `/ready` until 200 before returning from `dr_scratch_start_app`; B: move readiness polling into `tools/verify.sh` and delay queue-log inspection until evidence is ready; C: keep local health wait and retry queue/digest phases with bounded readiness polling | A | Scratch DR startup waits for `/ready` before `startup=Measured` and before `dr_scratch_queue_counts`; a test with delayed upstream readiness passes only after readiness; live scratch drill reports measured rows | Planned | [Plan](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md) |

## 3. Detail

### AUD-2027-01-01-01 — Compute-heavy GET routes use the 30-second default deadline

- Expected invariant: Every route that performs model compute or emits a
  long-running derived document gets the documented 15-minute transfer deadline.
  `docs/architecture/http-api.md:97` assigns 15 minutes to model compute, and
  `docs/architecture/stage-surface.md:123` assigns the same 900 s bound to a
  model bundle compute.
- Observed: `proxy_deadline` gives the long deadline only to the listed POST
  routes and to GET paths starting `/datasets/`, containing `/artifacts/`,
  ending `/report.pdf`, `/comparison.pdf`, `/review.pdf`, or `/signals/.../bytes`.
  `GET /model/elpm/report` is not matched and receives `REQUEST_TIMEOUT` (30 s,
  `crates/quantrule-runtime/src/client/http.rs:25`). The handler loads the
  config's `max_candles` and runs
  `quantrule_app::pipeline::model_run_from_set_with_ladder_scoped` for the
  liquidity line inside the request (`crates/quantrule-model-service/src/routes/elpm.rs:111-134`).
  `GET /runs/{id}/analysis` and `GET /runs/{id}/charts.zip` also fall to 30 s:
  analysis runs `quantrule_research::analysis::evaluate` with 5,000 bootstrap
  resamples and 5,000 Monte Carlo paths (`analysis.rs:223-235`; constants
  `crates/quantrule-research/src/analysis/mod.rs:31-33`), and the chart ZIP renders
  15 charts including the Monte Carlo chart (`charts.rs:50-70,150-180,639-660`).
  The same matcher leaves `/inspect/events` at 30 s even though that route runs
  the model engine too (`crates/quantrule-model-service/src/routes/events.rs:110-117`).
  The runtime documents that a 600,000-candle model compute measured about 353 s
  and therefore has a 900 s bound (`crates/quantrule-runtime/src/client/http.rs:28-34`).
- Root cause: Deadline selection is a hand-maintained path matcher in the
  gateway; compute-heavy GET routes added after the original transfer routes were
  not added to it, and the shell's `post_deadline` duplicates the same list.
- Impact: A valid large dataset or run can fail the ELPM diagnostic report,
  analysis, or chart export with a 503 gateway timeout; retries repeat the same
  30 s work. The documented 15-minute model-compute behavior does not hold for
  the ELPM recompute route.
- Affected contracts/docs: `docs/architecture/http-api.md` sections 2 and 3;
  `docs/architecture/client.md` section 3; shell `post_deadline`
  (`crates/quantrule-shell/src/client.rs:87-106`).
- Dependencies: gateway proxy, model service, evidence service, shell and browser
  transport.
- Effort: small to medium.

#### Options
A. Add the compute/render GET routes (`/model/elpm/report`, `/runs/{id}/analysis`,
`/runs/{id}/charts`, `/runs/{id}/charts.zip`, `/inspect/events`) to
`proxy_deadline` and add route-level tests.
B. Replace the hand-maintained matcher with one shared route-to-deadline table
used by gateway, shell, and tests, and classify any compute route in that table.
C. Move ELPM/report/chart/analysis recomputation into cached artifacts or
background work so the HTTP reads fit the 30 s default.

#### Recommendation
A now, with the shared-table refactor (B) as the follow-up that prevents the next
route from repeating the omission.

#### Verification
Add gateway tests asserting `LONG_REQUEST_TIMEOUT` for each route, including the
`/api/v1` form. Add an integration test with an upstream that sleeps past 30 s
(same pattern as the existing long-route test) and assert 200 rather than 503.
Run `bash tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-02 — `inspect events` rejects valid datasets above 100,000 M1 bars

- Expected invariant: A dataset accepted by upload and configured with
  `max_candles` up to 600,000 is readable by the inspection endpoints; the model
  service's model compute, ELPM report, and bundle routes all use
  `model.data.max_candles` (`crates/quantrule-model-service/src/routes/compute.rs:45`,
  `elpm.rs:111`, `bundle.rs:145`).
- Observed: `event_batch` calls `series(&bytes, quantrule_data::MAX_SERIES)`
  (`crates/quantrule-model-service/src/routes/events.rs:111`), where `MAX_SERIES`
  is 100,000 (`crates/quantrule-data/src/window.rs:18`). `MAX_SERIES` is the
  legacy cap; `EXTENDED_SERIES` is 600,000 (`window.rs:31`) and the upload path
  accepts up to `EXTENDED_SERIES` (`crates/quantrule-app/src/config/data.rs:206-214`).
  A source dataset is parsed into the `TimeframeSet` before the requested
  timeframe is selected, so any dataset with more than 100,000 M1 rows fails
  `inspect events` for every timeframe, including coarser ones. Example configs
  declare `max_candles: 600000` (`config/examples/btcusd-2024/data.json:17`) and
  the repository's own full-year validation fixture records 527,040 bars
  (`docs/reports/2026-12-09/all-runs-verification.md:49-50`).
- Root cause: The inspection route was left on the old shared `MAX_SERIES`
  constant while the model/config paths moved to configurable `max_candles` up
  to `EXTENDED_SERIES`.
- Impact: The Events inspection command and browser screen fail with
  `dataset.invalid` on valid full-year datasets even though candles, timeframes,
  coverage, and model compute work on the same dataset. The error is a capacity
  refusal, not a missing-data note.
- Affected contracts/docs: `docs/architecture/command-surface.md` (`inspect
  events`); `docs/config/2026-10-30/data-v3.md` (`max_candles` 1..=600000);
  `docs/manual/02-data.md` inspect journey.
- Dependencies: model service, data engine `TimeframeSet` limit.
- Effort: small.

#### Options
A. Use `EXTENDED_SERIES` (600,000) in `event_batch` and add a regression test
that builds a >100,000-row canonical dataset and calls the route.
B. Introduce one shared configurable inspection limit (or pass the dataset's
configured `max_candles` through an overlay) and use it for event inspection
while keeping the 600,000 refusal bound documented.
C. Reject datasets over 100,000 at upload or document a lower bound for
inspection and hide the command for those datasets (not acceptable for the
supported full-year workflow).

#### Recommendation
A, with a test that also confirms the same fixture succeeds through
`/inspect/candles` and `/model/compute`.

#### Verification
Add a model-service route test with a generated >100,000-row dataset; assert
`200` and a non-empty event batch, and assert `inspect candles` succeeds on the
same dataset. Run `bash tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-03 — Exhaustive `readings.csv` exceeds the 128 MiB inline analysis cap on supported runs

- Expected invariant: Any succeeded run over an accepted dataset and config has
  the documented derived analysis (`/runs/{id}/analysis`) and chart read models
  (`/runs/{id}/charts`, `/runs/{id}/charts.zip`). `docs/architecture/http-api.md:44`
  lists these GETs and `docs/config/2026-11-06/engine-artifacts.md:406` says the
  derived analysis reads `model/readings.csv`.
- Observed: `artifact::read` refuses every artifact larger than
  `MAX_INLINE_ARTIFACT_BYTES = 128 * 1024 * 1024` with `400 run.invalid`
  (`crates/quantrule-evidence-service/src/routes/runs/artifact.rs:10,32-38`).
  `/analysis` reads `model/readings.csv` (`analysis.rs:42,119`), and both chart
  routes read it through `load_data` (`charts.rs:231`). For a legacy
  `price-core` config, `candidate_model_line` returns `None` because
  `price-core` is not a domain-model candidate (`bundle.rs:166,438-444`), so the
  legacy branch writes the exhaustive 178-column `READINGS_HEADER`
  (`artifacts.rs:21,63-70`; `bundle.rs:268`), one row per bar per ladder
  timeframe. A generated fixture from
  `cargo test -p quantrule-app --test report_spec_isolation` (the test uses
  `model:price-core@2026-12-12`) has a 2,612-byte header and 260 rows totalling
  397,112 bytes, mean 1,516.3 bytes/row:
  `awk 'NR==1{h=length($0)} NR>1{s+=length($0); n++} END{print n,h,s/n}' target/gate/tmp/report-spec-isolation/isolation-rsi/model/readings.csv`.
  The repository's full-year dataset has 527,040 M1 bars alone
  (`docs/reports/2026-12-09/all-runs-verification.md:49-50`); at that row size
  the M1 rows alone are approximately 0.8 GB, before the derived timeframes, so
  the 128 MiB cap is reached long before the supported 600,000-candle bound.
- Root cause: The inline read path buffers the whole exhaustive model reading
  artifact even though analysis and charts need only a narrow column projection
  (OHLCV/close benchmark), and the cap was set below the size of supported
  full-year artifacts.
- Impact: The canonical run can succeed and publish a digest, yet the Analysis
  and Charts views return a 400 error and the dashboard loses derived evaluation
  for large runs. The cap is not documented in the HTTP, artifact, or manual
  contracts.
- Affected contracts/docs: `docs/architecture/http-api.md` run detail and
  analysis/charts routes; `docs/manual/06-backtest.md` and Dashboard/Analysis
  tabs; `docs/config/2026-11-06/engine-artifacts.md` derived analysis.
- Dependencies: evidence object-store reader, model bundle artifact shape,
  analysis/chart parsers.
- Effort: medium; option B would change the model bundle artifact contract and
  golden expectations.

#### Options
A. Stream `model/readings.csv` from object storage and project only the needed
columns (`timestamp`, execution-timeframe OHLCV/close, plus row count) into the
analysis/chart readers; verify the full object hash during streaming and keep a
row cap.
B. Publish a compact deterministic artifact (for example
`model/benchmark.csv` or the execution-timeframe OHLCV slice) in the model bundle
as the analysis/chart input, leaving `readings.csv` for download and retaining
the inline cap for diagnostics.
C. Raise the inline cap to cover the maximum supported artifact and document the
memory cost; this still buffers a multi-hundred-MB string per request and is a
weaker guard than streaming.

#### Recommendation
A: stream and project the artifact; it removes the failure without changing the
canonical artifact set or digest.

#### Verification
Run `CARGO_TARGET_DIR=$PWD/target/gate cargo test -p quantrule-app --test
report_spec_isolation`, then verify the measured header/row sizes with the `awk`
command above. Add an evidence-service route test with a valid
`model/readings.csv` larger than 128 MiB whose required analysis columns are
small, asserting `/runs/{id}/analysis` and `/runs/{id}/charts` return 200 and the
streaming read is bounded; run `bash tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-04 — Documented shell deadlines do not match the transport

- Expected invariant: `docs/architecture/client.md` and
  `docs/manual/08-operations.md` describe the same retry policy and per-attempt
  deadline implemented by `crates/quantrule-shell/src/client.rs` and
  `crates/quantrule-shell/src/retry.rs`.
- Observed: `docs/architecture/client.md:70-73` correctly states the shell's
  900 s GET deadline, then says artifact downloads use "a 300 s per-attempt
  deadline"; `crates/quantrule-shell/src/client.rs:81` sets `DOWNLOAD_TIMEOUT =
  retry::REQUEST_DEADLINE`, and `retry.rs:23` sets `REQUEST_DEADLINE = 900 s`.
  `docs/manual/08-operations.md:172-174` says the shell retries a GET with a
  "15 s deadline", while `client.rs:260` passes `retry::REQUEST_DEADLINE` (900 s)
  to `timeout_global` for every GET. The 15 s value belongs to the internal
  runtime retry policy (`crates/quantrule-runtime/src/retry.rs:31`,
  `TOTAL_DEADLINE = 15 s`).
- Root cause: The shell deadline was raised to 900 s for long gateway routes,
  and the documentation kept the older 300 s/15 s descriptions.
- Impact: Operators and agents misjudge timeout behavior and retry budgets;
  readers may believe artifact downloads use a shorter or longer deadline than
  the client actually uses.
- Affected contracts/docs: `docs/architecture/client.md` section 3;
  `docs/manual/08-operations.md` "Drain and retries".
- Dependencies: none.
- Effort: small.

#### Options
A. Update both documents to state the shell GET and artifact-download deadline is
900 s per attempt and keep the internal runtime 15 s total deadline clearly
labelled as runtime-only.
B. If 15 s/300 s was intended, change the shell constants and tests and update
the HTTP API document; this would reverse the long-route behavior.

#### Recommendation
A: the constants and tests intentionally require at least 900 s
(`retry.rs:62`), so the text is stale.

#### Verification
Confirm with `rg -n "300 s|15 s deadline" docs/architecture/client.md
docs/manual/08-operations.md` that no stale deadline remains; compare with
`crates/quantrule-shell/src/retry.rs:23` and `client.rs:81,260`; run
`tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-05 — Gateway drops `Content-Length` from PDF exports

- Expected invariant: `docs/architecture/http-api.md:56` promises that
  `/runs/{id}/report.pdf`, `/research/runs/{id}/comparison.pdf`, and
  `/simulation/runs/{id}/review.pdf` each reply with `Content-Length` along with
  the documented type, disposition, schema, renderer, and digest headers.
- Observed: Evidence and simulation handlers insert `CONTENT_LENGTH`
  (`crates/quantrule-evidence-service/src/routes/documents.rs:111`,
  `crates/quantrule-simulation-service/src/routes/review_pdf.rs:79`). The
  gateway's `proxy_response` rebuilds the header map from an eight-name
  allowlist that omits `content-length`
  (`crates/quantrule-gateway/src/server/http.rs:140-158`), and the forwarded body
  is reconstructed as `Body::from_stream` with no size hint
  (`crates/quantrule-runtime/src/client/http.rs:244-267`). The public PDF
  response is therefore chunked without `Content-Length`. The gateway PDF test
  asserts the identity headers but not `Content-Length` and uses a fictional
  schema token `quantrule.run-report-pdf/v1`
  (`crates/quantrule-gateway/tests/evidence_proxy.rs:622,650-680`) instead of
  `quantrule_api::RUN_REPORT_DOCUMENT_SCHEMA` (`quantrule.run-report-document/v1`).
- Root cause: The response allowlist was written for streaming proxy responses
  and the PDF header promise was added to the contract without extending the
  allowlist or the integration test.
- Impact: The public response violates the documented PDF header contract;
  clients or intermediaries that inspect the header cannot see the declared
  length, and the gateway test would not catch a contract change in the header
  name.
- Affected contracts/docs: `docs/architecture/http-api.md` section 2.1; gateway
  proxy response boundary.
- Dependencies: runtime forwarding and gateway header filtering.
- Effort: small.

#### Options
A. Add `content-length` to `proxy_response` when the upstream supplied it, fix
the gateway test to use the production schema constant, and assert the header
over a real TCP gateway request.
B. Remove `Content-Length` from the documented PDF response contract and state
that proxied documents use chunked transfer encoding.

#### Recommendation
A: preserve the upstream framing header and strengthen the test; if streaming
without a declared length is a deliberate design choice, B is the alternative
but would weaken the documented response identity.

#### Verification
Add a gateway test that sends a real HTTP response through the gateway and
asserts `content-length` equals the PDF byte length and
`x-quantrule-document-schema` equals `RUN_REPORT_DOCUMENT_SCHEMA`; run
`tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-06 — Default-profile temp write follows symlinks and is not exclusive

- Expected invariant: Local shell state writes under `$QUANTRULE_HOME` are
  atomic and cannot be redirected through a pre-existing temp path; the session
  writer establishes that pattern with `create_new` and mode 600
  (`crates/quantrule-shell/src/auth_store.rs:38-49,147-169`).
- Observed: `profile::store` writes the fixed path
  `$QUANTRULE_HOME/profile.tmp` with `fs::write` before renaming
  (`crates/quantrule-shell/src/profile.rs:96-112`). `fs::write` follows an
  existing symlink and truncates the target; the directory is created with the
  default umask rather than the private directory mode used by `auth_store`.
  A concurrent `profile use` also races on the same fixed temp name.
- Root cause: The older profile writer predates the private-state helper and
  was not migrated when `auth_store` gained symlink-safe exclusive writes.
- Impact: Limited to a user who can place a symlink in the shell's state
  directory (shared-home, pre-existing symlink, or concurrent process); the
  write can clobber an unrelated file with a validated profile id and newline,
  and concurrent calls can lose the update. The profile id is not a secret, so
  this is a hardening defect rather than a credential disclosure.
- Affected contracts/docs: `docs/architecture/command-surface-reference.md`
  section 4 (local state files); shell profile storage.
- Dependencies: none.
- Effort: small.

#### Options
A. Reuse the private exclusive-store pattern (`create_new`, mode 600, explicit
stale-temp removal, Windows rename handling) for `profile.rs`, and add a test
that plants a symlink at `profile.tmp` and asserts the sentinel target is
untouched.
B. Use a per-process unique temp name with `create_new` and clean stale files,
without sharing code immediately.

#### Recommendation
A: one helper for both profile and session temp writes removes the duplicate
logic and closes the symlink/race window.

#### Verification
Plant a symlink at `$QUANTRULE_HOME/profile.tmp` pointing to a sentinel file;
run `profile use` against the fixture gateway; assert the sentinel bytes are
unchanged and the profile is stored. Run `cargo test -p quantrule-shell` and
`bash tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-07 — `chaikin_oscillator` carries values across zero-range bars

- Expected invariant: The module contract says the oscillators return null on a
  missing or zero denominator (`crates/quantrule-model/src/readings/extended/oscillators.rs:1-3`);
  the registry contract's edge case for `chaikin_oscillator` says zero-range
  inputs return null (`docs/registry/contracts.json:1824-1827`). The shared
  `money_flow` helper treats a zero-range bar as unavailable and leaves the AD
  line null from there on (`crates/quantrule-model/src/readings/extended/flow.rs:62-76`).
- Observed: `chaikin_oscillator` computes `span = high - low`; when `span <= 0`
  it skips the running-flow increment but still executes `ad[bar] = Some(running)`
  (`oscillators.rs:162-171`). The EMA helper (`ema_series`, `:11-47`) then seeds
  and propagates from that synthetic carried value, and the final difference is
  published (`:173-180`). If the zero-range bar is the first bar, AD is seeded
  at 0 and later EMAs are built from it; if it occurs mid-series, every later
  Chaikin value continues the carried AD.
- Root cause: The zero-range guard protects only the arithmetic update, not the
  availability of the AD observation; `complete` is reserved for missing volume.
- Impact: Silent wrong model output for any series containing a zero-range bar
  (flat/limit/no-trade bar). The reading has role `context`, so a strategy may
  read an output whose value should be unavailable, and the contract's
  null-on-unavailable invariant is broken.
- Affected contracts/docs: `docs/registry/indicators.json:2476-2506`,
  `docs/registry/contracts.json:1805-1831`, model `flow` domain contract, and
  model golden/row fixtures.
- Dependencies: model readings engine and artifact serializers.
- Effort: small.

#### Options
A. Treat `span <= 0` as an unavailable AD input: set availability false and
leave `ad[bar]` and all later AD/Chaikin values null until a new valid series
boundary.
B. Compute AD in `chaikin_oscillator` through the existing `money_flow` helper
in `flow.rs`, so missing volume and zero range share one null policy and one
implementation.
C. Keep the carried AD and update the indicator contract to document carry
across zero-range bars (rejected: it contradicts the missing-is-null rule and
the shared flow behavior).

#### Recommendation
B: reuse the shared money-flow semantics; it removes the duplicate arithmetic
and makes zero-range handling consistent with `ad_line`.

#### Verification
Add a unit test in `oscillators.rs` and a row-contract test in
`per_row_extended_indicators` with valid nonzero-range bars followed by a
positive-volume zero-range bar (and the symmetric first-bar-zero-range case);
assert `chaikin_oscillator` is `None` at and after the zero-range bar and no
NaN appears. Update any intentionally changed golden fixture through its
documented regeneration path, then run `cargo test -p quantrule-model` and
`bash tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-08 — `confirmed_pivot_rejection` ignores the opposite confirmed pivot kind

- Expected invariant: The indicator contract defines separate formulas for a
  wick beyond a confirmed pivot high (bearish) and a wick beyond a confirmed
  pivot low (bullish) (`docs/registry/indicators.json:2601-2625`); the two
  events are `signal.confirmed_pivot_rejection_high` (171) and low (172) with
  kind-specific formulas (`:6925-6965`). Both must be evaluated against the
  relevant confirmed major pivot.
- Observed: `domain_extra.rs:268-292` takes
  `readings.pivots.confirmed_as_of(PivotScale::Major, bar).last()`: the most
  recent confirmed major pivot of either kind. It then matches only that
  pivot's kind. If a confirmed high is followed later by a confirmed low, the
  older high is no longer considered for bearish rejection; conversely a newer
  high suppresses the older low's bullish rejection. The reading remains null
  and `domain_events.rs:167-195` emits neither event.
- Root cause: One shared `last()` selector is used for two independent
  kind-specific predicates.
- Impact: Missing `confirmed_pivot_rejection` reading and missing 171/172
  signal events. The model silently omits valid observations from its signal
  surface, and any strategy reading the signal/context event sees an
  incomplete series.
- Affected contracts/docs: `docs/registry/indicators.json` indicator 70 and
  events 171/172; `docs/model/2026-12-17/model-constructs.md:108-109`; model
  `liquidity` domain artifact.
- Dependencies: confirmed pivot series and ATR inputs.
- Effort: small to medium.

#### Options
A. Select the latest confirmed major pivot high and latest confirmed major
pivot low independently; evaluate the high formula against the high and the low
formula against the low; define and test a deterministic same-bar precedence
when both trigger.
B. Evaluate every confirmed major pivot as of the bar and publish the most
recent qualifying rejection, with an explicit tie rule and a documented
same-bar precedence in the model contract.
C. Split the reading into separate high and low output columns (requires a new
model contract/edition and changes artifact columns).

#### Recommendation
A: it matches the registry formulas directly and keeps the current single
reading shape; document the same-bar precedence in the contract before coding.

#### Verification
Add a model reading/event test: construct candles with a confirmed major high,
then a later confirmed major low, then a bar whose high pierces the old high and
closes back below it within ATR; assert `confirmed_pivot_rejection == Some(-1.0)`
and event code 171. Add the symmetric low case asserting `Some(1.0)` and code
172, plus causality/determinism checks. This changes model behavior and needs
the Quant Researcher/Developer/Validator route and a new frozen model edition
per the Model Change workflow before merge.

#### Links
—

### AUD-2027-01-01-09 — Gate scope pins the superseded model contract

- Expected invariant: The change-scope classifier must return the full gate
  for a file that is a Rust test/build input, including the current model
  contract. `docs/workflows/change-scope.md:53` names the model contract as a
  Rust-test input.
- Observed: `crates/quantrule-governance/src/gate.rs:233` and `:332` list
  `docs/model/2027-01-05/price-core.md`; the current contract is
  `docs/model/2027-01-06/price-core.md` (`docs/model/README.md:14`). The
  contract test at `crates/quantrule-model/tests/session_scope_events.rs:38`
  embeds the 2027-01-05 file. Running the probe above returns `mode: docs` for
  the current contract and `mode: full` for the old one.
- Root cause: The hard-coded path list and include path were not updated when
  the model edition advanced; nothing derives the classifier list from actual
  source/test reads.
- Impact: A pull request editing the current model contract can run only the
  docs checker and skip Rust tests, clippy, and rustdoc; the contract test
  continues checking the superseded file instead of the current one.
- Affected contracts/docs: `docs/workflows/change-scope.md:42-60`;
  `crates/quantrule-governance/src/gate.rs`; model contract test.
- Dependencies: change-scope classifier, model test include path.
- Effort: small.

#### Options
A. Replace the old path with `docs/model/2027-01-06/price-core.md` in the
classifier, its unit test, change-scope docs, and the model contract test; keep
the old file only if an explicit historical test needs it.
B. Classify all `docs/model/**/price-core.md` as full or derive the full-gate
path list from `include_str!`/test file references in source so new editions
cannot be missed.

#### Recommendation
A now, followed by B as a drift guard. Verify the probe prints `mode: full` for
the current file.

#### Verification
Run `cargo run --quiet -p quantrule-governance -- gate plan --files
docs/model/2027-01-06/price-core.md --root .` and assert `mode: full`; update
`gate.rs` tests and `session_scope_events.rs`; run the model test and
`tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-10 — Command palette does not apply tab or record context

- Expected invariant: `docs/design.md:89` says the GUI command palette
  discovers commands and the generated binding names the owning screen and exact
  control; `CommandPalette.svelte` documentation says a selection navigates to
  the screen and focuses the exact control named by the binding.
- Observed: `CommandPalette.svelte:187-197` calls `navigate(binding.section)`
  with no query or record id, then calls `focusControl(binding.testId)`. Many
  bindings live in a non-default tab or a record detail:
  `stage.run.model` targets `stage-submit` in workbench (`screens.ts:76`), but
  `WorkbenchPanel.svelte:14-15` defaults to the Data tab; `profile.list` targets
  `profile-table` in profile (`screens.ts:104`), but `ProfileHubPanel.svelte:33-38`
  defaults to Account; `run.status` targets `run-status` in a run detail while
  the palette opens the run list without selecting a record. `focusControl`
  polls for 60 × 50 ms and silently stops if the control never appears.
- Root cause: Screen bindings carry only section/component/control/test id; the
  command route has no tab or record target, and the palette ignores the
  component's required route state.
- Impact: The advertised keyboard discovery surface fails silently for a large
  set of commands, dropping the operator on an unrelated default tab/list.
- Affected contracts/docs: `docs/design.md:89,219`; generated browser bindings;
  `CommandPalette.svelte`; screen route tables.
- Dependencies: screen binding metadata, router, tabbed panels.
- Effort: medium.

#### Options
A. Extend the browser binding/route metadata with an optional tab/query and
record-open target for each command, and have the palette navigate with that
target before focusing the control.
B. Add a central route-table in the web client that maps each command id to a
concrete screen route and opener, shared by the palette and Help, with a
conformance test against `screens.ts`.
C. Have each screen register a command-reveal handler that switches tab/opens
the record on a navigation event; the palette sends the command id.

#### Recommendation
A: keep the route metadata next to `SCREEN_BINDINGS` so the generated contract
and browser binding remain one source; add a binding coverage test so every
tab/record-dependent command has a target.

#### Verification
Add Playwright tests choosing `stage run model`, `profile list`, and `run status`
from the palette; assert the URL includes the required tab or record route, the
bound control is visible, and `document.activeElement` is the bound test id.
Keep the existing palette e2e tests passing and run `bash tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-11 — Overview baseline action drops the baseline id

- Expected invariant: `docs/architecture/client.md:13` states every Overview row
  opens the record it names; Overview renders the accepted-baseline table and
  its action is labeled Open.
- Observed: `OverviewPanel.svelte:276-287` navigates to
  `research?baseline=<baseline_id>`. `ResearchPanel.svelte:136` reads only the
  `step` query, and `useRecordRoute` (`recordRoute.svelte.ts:38-49`) reacts only
  to a path record id. `ResearchBaselines.svelte:47` is the only caller of
  `showBaseline`, so the baseline detail renders only after the operator
  manually selects a tier in the table.
- Root cause: The baseline query was added to the Overview link without a
  matching reader in the Research panel.
- Impact: Clicking Open navigates to Research but leaves the baseline detail
  closed; the requested record is not shown and the operator has to reopen it
  manually.
- Affected contracts/docs: `docs/architecture/client.md:13`;
  `docs/manual/10-gui-reference.md:57`; Overview/Research route handling.
- Dependencies: web router and research store.
- Effort: small.

#### Options
A. Read the `baseline` query in `ResearchPanel`, find the matching baseline in
`view.baselines`, and call `showBaseline(tier)`; clear or normalize the query on
navigation.
B. Route the baseline id as a record path and add baseline record handling to
the Research panel.

#### Recommendation
A: the baseline table is already loaded by the screen, so one query-driven
effect is sufficient and keeps the list view.

#### Verification
Add an overview/research e2e test: click Open on a baseline row and assert the
URL carries the baseline query and `baseline-detail` shows the selected baseline
id.

#### Links
—

### AUD-2027-01-01-12 — Help intentions ignore their own command bindings

- Expected invariant: The Help screen's "Start by intention" control jumps to the
  owning screen of the named command and keeps the equivalent CLI command
  visible (`HelpPanel.svelte:208-221`).
- Observed: `HelpPanel.svelte:27-34` hard-codes the `section` values:
  "Check data readiness" uses command `inspect coverage` but section `datasets`,
  while `SCREEN_BINDINGS["inspect.coverage"].section` is `inspect` (`screens.ts:101`);
  "Diagnose one stage" uses `stage list`, whose binding is `workbench` with
  test id `stage-table`, but navigation opens `workbench` with its default Data
  tab instead of focusing the stage table (`WorkbenchPanel.svelte:14-15`).
- Root cause: The intention table predates the screen bindings and duplicates
  section choices by hand; it also does not use the palette's focus/tab route.
- Impact: Two primary discovery shortcuts misroute operators to the wrong
  screen/tab; the command shown below the label is not the destination.
- Affected contracts/docs: `docs/design.md:89`; Help screen and generated
  command bindings.
- Dependencies: screen binding metadata and tabbed navigation.
- Effort: small.

#### Options
A. Derive each intention's section and target route from the named command's
binding, using the same tab-aware navigation as the palette.
B. Correct the hard-coded section/tab values and add an e2e assertion for each
intention.

#### Recommendation
A: it removes the duplicate mapping and makes Help and palette consistent.

#### Verification
Add e2e assertions: clicking "Check data readiness" lands on `#/inspect` with
`inspect-coverage` visible/focused; clicking "Diagnose one stage" opens the
stages view and focuses `stage-table`. Keep the existing help e2e checks passing.

#### Links
—

### AUD-2027-01-01-13 — Browser and shell analysis metric formatting diverge

- Expected invariant: `docs/design.md:225` requires consistent precision and
  formatting across both interfaces and says the same value must not be rounded
  differently unless a compact form is explicitly display-only and the full
  value remains inspectable.
- Observed: Browser `formatMetric` (`apps/web/src/lib/dashboard.ts:52-75`) uses
  `formatInteger` for `days` and `formatDecimal` for `currency`/`ratio`; the
  formatters (`format.ts:13-42`) use grouping, `Math.trunc` for integers, and
  trim trailing zeros. Shell `metric_text`
  (`crates/quantrule-shell/src/output/run.rs:405-444`) uses fixed precision
  (`{:.1}` days, `{:.2}` currency, `{:.3}` ratio) with no grouping. The Bun
  probe in section 1 produced `1d 10,000 1.5` for inputs `1.9 days`,
  `10000`, `1.5`; the shell prints `1.9d`, `10000.00`, `1.500`.
- Root cause: The browser applies a compact display formatter while the shell
  implements a separate fixed-precision formatter; neither is generated from one
  metric-format contract.
- Impact: The same published analysis value is displayed differently in the
  Dashboard/Analysis tab and CLI, and fractional `days` values are truncated in
  the browser (1.9 becomes 1), which is materially misleading when comparing
  holding or drawdown durations.
- Affected contracts/docs: `docs/design.md:225`;
  `docs/manual/21-metric-dictionary.md`; dashboard/run-analysis output and shell
  analysis output.
- Dependencies: web `format.ts`, shell `output/run.rs`, contract metric
  definitions.
- Effort: small to medium.

#### Options
A. Define one precision/format contract (for example fraction 2 decimals,
currency 2, days 1, bars 0, bps 2, ratio 3, count 0) and implement it in both
clients without trimming or integer truncation; add cross-client fixtures.
B. Keep a compact browser display only if the exact published value remains
inspectable in the same screen and document the display-only exception in
`docs/design.md`; align the shell for the non-compact form.
C. Generate both Rust and TypeScript metric formatters from a single contract
table checked by the gate.

#### Recommendation
A now; C as the durable guard once the precision table is agreed.

#### Verification
Add fixtures for fractional days, large currency, ratios, counts, fractions,
and bars; assert the browser `formatMetric` and shell `metric_text` render the
same string. The Bun probe should produce the agreed `1.9d`, `10000.00`,
`1.500` (or the contract's chosen canonical forms) and the full gate should
pass.

#### Links
—

### AUD-2027-01-01-14 — Strategy stage notice names the wrong input artifact

- Expected invariant: The browser Strategy stage control mirrors
  `stage run strategy <model_artifact_id> <config_id>` and its generated
  contract says it submits a diagnostic strategy stage over a frozen model
  artifact (`apps/web/src/lib/generated/contract.ts` strategy command block;
  `StrategyStagePanel.svelte:53-65,99-109`).
- Observed: `StrategyStagePanel.svelte:88` says "This stage replays a frozen
  decisions artifact for inspection", contradicting its own form labels
  (`model_artifact_id: "Model artifact id"`) and the portfolio stage notice
  (`PortfolioStagePanel.svelte:116-121`), which correctly says a decisions
  artifact is replayed by portfolio.
- Root cause: Stale prose copied from the portfolio-stage description.
- Impact: Misleads operators about which frozen artifact the Strategy stage
  requires; a user may submit a decisions artifact id and receive an
  `artifact.not_found` rejection.
- Affected contracts/docs: `docs/manual/04-strategy.md`; browser Strategy stage
  panel; generated browser binding.
- Dependencies: none.
- Effort: trivial.

#### Options
A. Correct the notice to say the strategy stage consumes a frozen model artifact
and publishes diagnostic decisions.
B. Generate the notice from the command description so it cannot drift.

#### Recommendation
A.

#### Verification
Review/assert the rendered Strategy stage notice matches the form and command
contract; run web unit/e2e checks and `bash tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-15 — `history list` default dataset limit differs between clients

- Expected invariant: The generated contract declares `--limit` default `50`
  for `history list` with range 1..200 (`contracts/client-surface.json:5591-5599`);
  the browser and shell should use the same default for every history kind.
- Observed: Browser `historyListLimit` resolves the contract default and the
  dataset branch slices `rows.slice(0, safeLimit)`
  (`apps/web/src/lib/history.ts:56-70,168-171`; e2e unit case
  `history.test.ts:182-220` asserts 50). Shell `history_list` receives `limit:
  Option<usize>` from the parser; when omitted, the dataset branch reads
  `/catalog/datasets` without a limit and only truncates `if let Some(limit)`
  (`crates/quantrule-shell/src/command/dispatch/history.rs:89-104`), while other
  kinds rely on server defaults. Thus `history list --kind dataset` returns all
  datasets in the shell and 50 in the browser.
- Root cause: The shell relies on server-side defaulting for server kinds, but
  the dataset endpoint has no limit parameter; the dataset branch forgot to
  apply the generated default locally.
- Impact: Client parity breach; large catalogues produce an unbounded shell
  output and different row counts between shell and browser.
- Affected contracts/docs: `contracts/client-surface.json` `history.list`;
  `docs/manual/09-command-reference.md`; shell history dispatch.
- Dependencies: shell parser/limit helper, contract default.
- Effort: small.

#### Options
A. In the shell dataset branch, apply the generated default limit when
`--limit` is absent (`limit.unwrap_or(50)` from the contract), then truncate;
add a >50-dataset test.
B. Change the contract and browser to leave datasets unbounded by default; this
would make both clients return unbounded rows and contradict the existing
browser test and paging intent.

#### Recommendation
A.

#### Verification
Add a shell test fixture with more than 50 datasets and run `history list --kind
dataset`; assert 50 rows, matching the browser test; full gate passes.

#### Links
—

### AUD-2027-01-01-16 — Manual uses retired screen names and a standalone Profiles screen

- Expected invariant: The user manual must use the generated navigation labels
  and the current screen structure; `docs/design.md:19,74` requires one
  vocabulary and the generated navigation is authoritative.
- Observed: Generated navigation labels are `Diagnostics`, `Backtests`, and
  `Profile` (`apps/web/src/lib/generated/contract.ts:6886-6892`). The manual
  still instructs `Profiles`, `Workbench`, and `Runs` in `01-first-run.md:31-36,75`,
  `02-data.md:31-32`, `03-model.md:27`, `04-strategy.md:26`, `05-portfolio.md:27`,
  and `08-operations.md:46-47`. `docs/manual/10-gui-reference.md:56` lists a
  standalone Profiles screen and `:120` titles the section "Workbench tab
  behavior", while the current Profile screen owns the Profiles tab.
- Root cause: Navigation labels and screen composition changed without
  regenerating or updating the manual references.
- Impact: Operators cannot find the named navigation items; the manual checker
  does not catch the semantic drift because the old names remain strings.
- Affected contracts/docs: all listed manual chapters; `docs/manual/10-gui-reference.md`;
  generated navigation labels.
- Dependencies: manual source and generated contract.
- Effort: small.

#### Options
A. Replace stale labels (`Profiles` → `Profile` / Research profiles tab,
`Workbench` → `Diagnostics`, `Runs` → `Backtests`) and remove the standalone
Profiles row; rename the Workbench heading.
B. Generate navigation labels in the manual from the contract and fail the
checker when a retired label appears.

#### Recommendation
A now; B as a drift guard if the manual is regenerated.

#### Verification
`rg -n "Workbench|Profiles|Runs" docs/manual` shows only intentional/historical
references; manual checker and full gate pass.

#### Links
—

### AUD-2027-01-01-17 — Defaults README wrongly retires `strategy.json`

- Expected invariant: `RunConfig::load` requires `strategy` for
  `quantrule.run/v4` (`crates/quantrule-app/src/config/run.rs:698-706`), and the
  examples include `strategy.json` (`config/examples/verify-mini/run.json:11`,
  `config/examples/btcusd-2024-strategy/run.json:11`). The v4 contract says
  strategy is required (`docs/config/2026-11-13/run-v4-strategy.md:29-45`).
- Observed: `config/defaults/README.md:14-17` says "`strategy.json` and
  `analytics.json` are retired and are not part of a current run." The v4
  examples and loader contradict this; only v3 is model-only and v5 uses a
  strategy pack.
- Root cause: The defaults README was not updated when v4 strategy became
  required; it states a v3-era rule.
- Impact: An operator following the defaults README may remove `strategy.json`
  from a v4 run, producing an invalid config and failed upload/submission.
- Affected contracts/docs: `config/defaults/README.md`,
  `docs/config/2026-11-13/run-v4-strategy.md`, example configs.
- Dependencies: none.
- Effort: small.

#### Options
A. Update the README to say v4 requires `strategy.json`, v3 omits it, and v5
uses a strategy pack; link the v4 strategy contract.
B. Remove the retired-file sentence and rely on the config contract link.

#### Recommendation
A.

#### Verification
Read the corrected README against `RunConfig::load` and the examples; run
`bash tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-18 — Qualification README denies the checked-in fixture

- Expected invariant: `config/README.md:16` and
  `config/qualification/README.md:1-5` describe the current qualification
  boundary and its files; a referenced fixture should be indexed.
- Observed: Both READMEs say there is no current fixture (or "no current
  fixture"), while `config/qualification/STRATEGY-2026-12-15-01-DEV.json:1-3`
  exists and is linked from
  `docs/governance/2026-12-15/strategy-rvol-expansion-charter.md:9`.
- Root cause: The READMEs were written at the earlier reset and not updated
  when the fixture was added/retained.
- Impact: Reviewers and operators may overlook or delete a referenced fixture,
  breaking the charter link and losing the documented qualification example.
- Affected contracts/docs: `config/README.md`, `config/qualification/README.md`,
  governance charter link.
- Dependencies: none.
- Effort: trivial.

#### Options
A. Update both READMEs to name the checked-in qualification fixture and its
role.
B. Move the fixture to a historical location and update the charter link if it
is no longer current.

#### Recommendation
A: the file is linked from a current governance record.

#### Verification
Both READMEs and the charter link agree; link checker and full gate pass.

#### Links
—

### AUD-2027-01-01-19 — Scratch DR policy is scoped to the wrong bucket

- Expected invariant: Every app service in the scratch DR stack uses
  `QR_OBJECT_BUCKET=$DR_SCRATCH_BUCKET` (`deploy/v3/dr/compose.scratch.yaml:27-57`),
  so its `qr_app` credentials must have read/write access to that bucket.
- Observed: `DR_SCRATCH_BUCKET=quantrule-dr-$DR_DRILL_ID`
  (`deploy/v3/dr/scratch.sh:50-57`), while `dr_scratch_app_user` attaches
  `$DR_RENDER/minio-policy.json` to `qr_app` (`scratch.sh:222-248`). The
  renderer writes `bucket_policy()` with resources
  `arn:aws:s3:::quantrule` and `arn:aws:s3:::quantrule/*` from the fixed
  `MINIO_BUCKET = "quantrule"` (`crates/quantrule-deploy/src/render/minio.rs:46-47,171-205`).
  The scratch bucket is therefore outside the policy. The app secrets copied by
  scratch are the render's `object_store_access_key`/`secret_key` for `qr_app`.
- Root cause: The DR code reuses the production policy file without rendering a
  policy for the isolated scratch bucket.
- Impact: Every app object read/write in the scratch stack returns S3
  `AccessDenied`; the restored stack cannot verify the canonical digest or serve
  artifacts, so the scratch DR drill fails for a valid restore.
- Affected contracts/docs: `deploy/v3/dr/scratch.sh`,
  `deploy/v3/dr/compose.scratch.yaml`,
  `crates/quantrule-deploy/src/render/minio.rs`,
  `docs/config/2026-11-24/backup-restore.md` scratch DR description.
- Dependencies: MinIO policy renderer, scratch DR orchestration.
- Effort: small.

#### Options
A. Parameterize the policy renderer by bucket name and generate a scratch
`minio-policy.json` for `DR_SCRATCH_BUCKET`; attach that policy to `qr_app`.
B. Create a separate scratch MinIO user and policy scoped to the scratch
bucket.
C. Use the fixed `quantrule` bucket name inside the isolated scratch MinIO
container (requires a deliberate decision and check that the isolated stack
cannot touch live data).

#### Recommendation
A: keeps the least-privilege model and uses the existing renderer.

#### Verification
After scratch MinIO starts, `mc admin policy info` shows resources for
`quantrule-dr-<drill>/*`; an object `put`/`get` as `qr_app` succeeds; scratch
drill preflight/digest test passes.

#### Links
—

### AUD-2027-01-01-20 — Clean scratch restore is always `queue=Unverified`

- Expected invariant: A clean restore with no pending outbox rows is a valid
  Measured result; in-place DR explicitly handles this case
  (`deploy/v3/dr/inplace.sh:262-283`).
- Observed: `dr_scratch_queue_counts` treats zero occurrences of
  `run notifications reconciled` and `stage notifications reconciled` in the
  evidence logs as `queue_status=Unverified` (`deploy/v3/dr/scratch.sh:323-336`).
  The evidence service logs those lines only when `report.inserted > 0 ||
  report.rearmed > 0` (`crates/quantrule-evidence-service/src/outbox.rs:223-232`,
  `crates/quantrule-evidence-service/src/stage/outbox.rs:169-178`). A clean restored backup has zero pending
  rows, so no line is emitted. `dr_finalize` requires `queue=Measured` and exits
  3 when any required row is Unverified (`deploy/v3/dr/digest.sh:116-151`).
- Root cause: Scratch infers queue state from the presence of a reconciliation
  log line, an event that only occurs when work exists; in-place has a
  `/ready`-based clean-restore rule.
- Impact: A correct clean scratch restore can never pass the DR gate and always
  reports `Unverified`, masking whether the restore or digest actually failed.
- Affected contracts/docs: `docs/config/2026-11-24/backup-restore.md`,
  `deploy/v3/README.md` scratch DR rows; scratch DR scripts.
- Dependencies: evidence outbox logging, scratch DR orchestrator.
- Effort: small.

#### Options
A. Mirror the in-place rule: if scratch evidence is running and `/ready` is
healthy with zero rearm lines, record `queue=Measured` with basis `no pending
outbox rows; evidence running and /ready healthy`.
B. Emit an explicit reconciliation result log even when inserted=0/rearmed=0
and parse that line in scratch and in-place.
C. Measure outbox count directly from the store/metrics rather than logs.

#### Recommendation
A: the in-place path already encodes the accepted clean-restore semantics; align
scratch rather than changing the log contract.

#### Verification
Run a scratch drill against a clean backup with no pending outbox rows; assert
`queue=Measured` with the documented basis and exit 0 when other rows pass. Keep
a pending-row fixture asserting rearmed counts are still parsed. Add a shell
test/harness check where practical.

#### Links
—

### AUD-2027-01-01-21 — Queue bootstrap reads a remote secret path locally

- Expected invariant: The v3 stateful tools resolve rendered local secret files
  from the render output (`OUT`) or an explicit environment override; they must
  not assume a remote host path exists on the operator machine.
- Observed: `tools/stateful.sh:601-610` defaults `queue_url` to
  `.secrets.files.queue_url` from the descriptor. The checked-in descriptors set
  that to `/etc/quantrule/secrets/queue_url`
  (`deploy/v3/deploy.example.json:352`, `deploy/v3/deploy.lab.json:321`), the
  path copied onto remote hosts. `tools/queue-rebuild.sh:238-239` and
  `deploy/v3/lab.sh:293-294` invoke `queue-bootstrap` without setting
  `QR_STATEFUL_QUEUE_URL`; only `deploy/v3/dr/inplace.sh:245-246` supplies
  `$DR_RENDER/secrets/queue_url`. `stateful.sh copy` copies files to remote
  hosts, not to the operator's `/etc`.
- Root cause: The default reads the descriptor's remote path instead of the
  local rendered secret (`$out/secrets/queue_url`), and callers were not given
  an override except in one DR path.
- Impact: Queue rebuild step 2 and lab provisioning fail on a normal operator
  host with `cannot read the queue_url file /etc/quantrule/secrets/queue_url`
  unless the operator manually exports the rendered path.
- Affected contracts/docs: `tools/stateful.sh`, `tools/queue-rebuild.sh`,
  `deploy/v3/lab.sh`, descriptor secret maps, `deploy/v3/README.md`.
- Dependencies: render output layout and queue bootstrap script.
- Effort: small.

#### Options
A. Default queue-bootstrap to `$OUT/secrets/queue_url` when the descriptor path
is not locally readable, while preserving `QR_STATEFUL_QUEUE_URL` override; pass
the render output path from queue-rebuild/lab explicitly.
B. Require callers to pass `QR_STATEFUL_QUEUE_URL` everywhere and document the
operator override.
C. Copy rendered secrets to `/etc/quantrule/secrets` locally as part of the
workflow (requires privileges and is not portable).

#### Recommendation
A: the render output is the authoritative local source and already used by the
in-place DR path.

#### Verification
Run `tools/stateful.sh queue-bootstrap` with the lab descriptor and render
output while no `/etc/quantrule/secrets/queue_url` exists locally; assert it
reads `$OUT/secrets/queue_url`. Exercise `tools/queue-rebuild.sh` step 2 in the
lab harness or a stubbed test; shell syntax and tooling checks pass.

#### Links
—

### AUD-2027-01-01-22 — Soak queue-depth check is inert

- Expected invariant: The soak script fails when queue depth is non-zero and
  records the measured queue depth in each cycle's evidence
  (`tools/soak.sh:224-231,245-256`).
- Observed: `sample()` reads `$api_url/health` and extracts
  `.queue_depth // 0` (`soak.sh:179-186`). Gateway `/health` is only local
  liveness (`crates/quantrule-gateway/src/server/probe.rs:22-25`); upstream
  queue depth is aggregated only by `/ready` (`probe.rs:51-82`), and the gateway
  never sets local queue depth. Therefore `queue` is always `0` (or missing
  defaults to `0`), the failure condition at `soak.sh:228-231` cannot trigger,
  and the recorded JSON always reports `queue_depth: 0`.
- Root cause: Soak samples the liveness endpoint instead of the readiness
  endpoint (or metrics) that computes queue depth.
- Impact: The 48-hour soak evidence is blind to queue backlogs, contradicting
  its stated fail condition; a backed-up run queue can pass soak.
- Affected contracts/docs: `tools/soak.sh`, `docs/config/2026-11-24/chaos-matrix.md`
  or soak evidence contract, `docs/architecture/observability.md`.
- Dependencies: gateway `/ready` (and backtest worker inclusion from
  AUD-2027-01-01-23), queue depth metrics.
- Effort: small.

#### Options
A. Sample `/ready` for queue depth/workers/state (and keep `/health` for local
liveness), after adding the backtest worker to `/ready`.
B. Add upstream queue-depth aggregation to `/health` or expose a dedicated
metrics endpoint for soak.
C. Query RabbitMQ queue depth directly in the soak script.

#### Recommendation
A: uses the documented readiness authority and avoids duplicating queue logic.

#### Verification
Add a soak-script fixture with `/ready` returning `queue_depth > 0` and assert
the sample records the value and the cycle fails; run the soak script test and
`tools/gate.sh`.

#### Links
—

### AUD-2027-01-01-23 — Gateway readiness omits the backtest worker

- Expected invariant: `/ready` is the dependency authority and aggregates every
  deployed service (`docs/architecture/http-api.md:29,73-86`,
  `docs/architecture/services.md:21`); the backtest worker serves `/health`,
  `/ready`, workers, and run/stage queue depth on its internal listener
  (`crates/quantrule-backtest-service/src/main.rs:124-132,300-331`).
- Observed: `compute_ready` probes data, model, evidence, simulation, and
  optional strategy only (`crates/quantrule-gateway/src/server/probe.rs:54-82`).
  `Service::Backtest` and `QR_BACKTEST_HEALTH_URL` exist in the runtime client
  (`crates/quantrule-runtime/src/client.rs:45-83`) but the gateway binary never
  constructs a backtest client or stores one in `AppState`
  (`crates/quantrule-gateway/src/bin/qr_gateway.rs:135-161`,
  `crates/quantrule-gateway/src/server/mod.rs:161-221`). Compose does not set a
  gateway backtest health URL; its gateway `depends_on` also omits the backtest
  worker (`compose.yaml:140-160`).
- Root cause: The worker's internal health surface was added without registering
  it with the gateway readiness aggregator and deployment environment.
- Impact: `/ready` stays 200 with no backtest entry while the worker is down;
  aggregate `queue_depth` and `workers` exclude the main run queue and consumer,
  so queued runs can appear healthy with no consumer. The Connection/Operations
  screens inherit the incomplete report.
- Affected contracts/docs: `docs/architecture/http-api.md` `/ready`;
  `docs/architecture/deployment.md` service env; `docs/manual/08-operations.md`;
  `compose.yaml`, multi-host/v3 renderers.
- Dependencies: gateway state/client, backtest health listener, deployment env.
- Effort: medium.

#### Options
A. Add an optional `backtest_upstream` client in the gateway (constructed from
`QR_BACKTEST_HEALTH_URL`), probe it in `compute_ready`, include its state,
workers, and queue depth, set the variable in Compose and renderers, and add
readiness tests for unreachable/healthy worker.
B. Route the backtest worker's health through the evidence service and have the
gateway probe evidence only (requires a new service contract).
C. Keep `/ready` as-is and add a separate backtest readiness endpoint used by
operators and soak (does not fix the single readiness contract).

#### Recommendation
A: it completes the readability of the seven-service deployment and makes the
aggregate queue depth meaningful.

#### Verification
Gateway test with a fake backtest `/ready`:
- unreachable or `down` → gateway `/ready` returns 503 and includes `backtest`;
- healthy → returns 200, includes `backtest`, sums its `workers` and
  `queue_depth`.
Run compose config validation and the full gate.

#### Links
—

### AUD-2027-01-01-24 — Compute-limit variables are missing from the allowlist

- Expected invariant: Every `QR_*` variable a service reads is in the runtime
  allowlist; unknown names produce the documented warning. The runtime registry
  says `KNOWN_VARIABLES` lists every `QR_*` variable read directly or through
  helpers (`crates/quantrule-runtime/src/config/variables.rs:35-41`).
- Observed: `ModelState::with_services` reads `QR_MODEL_COMPUTE_LIMIT`
  (`crates/quantrule-model-service/src/state.rs:59-62`) and
  `StrategyState::with_services` reads `QR_STRATEGY_COMPUTE_LIMIT`
  (`crates/quantrule-strategy-service/src/state.rs:81-84`). Neither is in
  `KNOWN_VARIABLES` (`variables.rs:41-108`). `check_unknown_variables` prints
  `warning: ignoring unknown QR_* variable ...` for non-secret unknowns
  (`variables.rs:191-202`), so an operator setting either limit sees a warning
  that suggests the value was ignored even though the service later reads it.
- Root cause: Direct `std::env::var` reads in service state bypassed the
  runtime config allowlist.
- Impact: Misleading startup warning and unlisted configuration; an operator
  may remove the variable, or a typo could go unnoticed alongside a valid
  warning.
- Affected contracts/docs: `docs/architecture/deployment.md` configuration
  table; `crates/quantrule-runtime/src/config/variables.rs`; service state.
- Dependencies: runtime configuration and model/strategy state.
- Effort: small.

#### Options
A. Add both names to `KNOWN_VARIABLES` and document their defaults/bounds.
B. Move compute-limit parsing into typed runtime configuration so the allowlist
and docs stay in one place.

#### Recommendation
A now; B if the limits become deployment-wide tuning parameters.

#### Verification
Runtime config test asserts both names are known; start each service with the
variable set and assert no unknown-variable warning and the expected semaphore
limit. Run full gate.

#### Links
—

### AUD-2027-01-01-25 — `object-archive.sh --restore` does not reverse direction

- Expected invariant: The usage contract says `--restore` reverses direction
  for a DR target: mirror the archive into a fresh scratch bucket before rows
  (`tools/object-archive.sh:17-26,179`; `docs/config/2026-11-24/backup-restore.md:304`;
  `docs/architecture/operations.md:125`).
- Observed: `restore` only sets the label `mode=restore`
  (`tools/object-archive.sh:163-164`) and skips the archive-enabled and
  versioning checks (`:196-199,291-299`). `source_bucket` still defaults to
  `quantrule`, `target_bucket` falls back to the descriptor's archive target
  (`:58-63,203-206`), and the mirror still copies
  `$source_alias/$source_bucket` to `$target_alias/$target_bucket`
  (`:304-308`). The DR scripts make it work only by overriding every source and
  target env variable (`deploy/v3/dr/scratch.sh:198-210`,
  `deploy/v3/dr/inplace.sh`).
- Root cause: The restore flag changes only validation gates/evidence label; the
  direction defaults and endpoint/credential selection were never reversed.
- Impact: A standalone `--restore` invocation without explicit overrides runs
  the archive direction again and records `mode=restore`, so it neither
  restores the archive nor rejects the wrong direction; a caller trusting the
  usage contract may overwrite the archive target with the live source.
- Affected contracts/docs: `tools/object-archive.sh`,
  `tools/README.md:31`, `docs/config/2026-11-24/backup-restore.md:304`,
  `deploy/v3/README.md:194`.
- Dependencies: object archive tool and DR callers.
- Effort: small to medium.

#### Options
A. In restore mode derive defaults from the archive target and require a fresh
distinct target bucket/endpoint/credentials; keep explicit env overrides.
B. Keep the explicit-input model and remove the reverse-direction wording,
requiring all source/target options in restore mode.
C. Add a dedicated restore subcommand with explicit archive source and fresh
destination.

#### Recommendation
A: restore mode should be safe by default and refuse a same-bucket or
non-restore endpoint.

#### Verification
Add a preview/argument test showing restore defaults: source is the archive
target bucket and target is the fresh scratch bucket; same-bucket restore is
refused; evidence says `mode=restore`. Exercise `deploy/v3/dr/scratch.sh`
object restore in the lab harness.

#### Links
—

### AUD-2027-01-01-26 — Scratch DR waits only for local `/health`

- Expected invariant: The scratch DR assigns `startup=Measured` only after the
  restored application services are ready to serve; in-place DR waits for
  `/ready` (`deploy/v3/dr/inplace.sh:303-321`).
- Observed: `dr_scratch_start_app` polls
  `http://127.0.0.1:$DR_SCRATCH_PORT/health` (`deploy/v3/dr/scratch.sh:292-310`).
  Gateway `/health` is local liveness only
  (`crates/quantrule-gateway/src/server/probe.rs:22-25`), not aggregate
  readiness. Immediately after that loop `dr_scratch_queue_counts` reads
  evidence logs (`scratch.sh:323-336`), and `dr_scratch_run` returns into the
  RPO/object/digest phases without waiting for `/ready`
  (`scratch.sh:345-359`, `deploy/v3/dr.sh:362-370`). Unlike in-place, there is
  no `/ready` wait before measuring startup or verification.
- Root cause: The scratch path reused the lightweight liveness probe and did not
  copy the in-place readiness gate.
- Impact: A correct restore can be marked `startup=Measured` while upstream
  workers are still starting, then fail digest verification or show no queue
  re-arm lines and be marked `Unverified`; the reported startup time is not
  actually ready time.
- Affected contracts/docs: `deploy/v3/dr/scratch.sh`,
  `docs/config/2026-11-24/backup-restore.md` scratch DR contract,
  `deploy/v3/README.md`.
- Dependencies: gateway `/ready`, backtest readiness (AUD-2027-01-01-23),
  scratch Compose stack.
- Effort: small.

#### Options
A. After local `/health`, poll `/ready` until HTTP 200 in
`dr_scratch_start_app` before recording startup time and entering queue/digest
phases.
B. Move readiness polling into `tools/verify.sh` and delay queue-log inspection
until evidence reports ready.
C. Keep local health wait, add bounded readiness retries to queue and digest
phases.

#### Recommendation
A: one readiness gate in the scratch startup phase, mirroring in-place behavior.

#### Verification
Add a start-up test with a fake gateway whose `/health` is healthy before
upstream readiness; assert the scratch phase does not record startup/read queue
logs until `/ready` returns 200. Run `bash -n` on DR scripts and exercise the
scratch drill in the lab.

#### Links
—

## 4. Limitations and unexamined areas

- The full gate was green, so this audit did not attempt an exhaustive
  re-derivation of every golden model fixture or every numerical formula; the
  high-complexity sessions concentrated on contract boundaries, capacity limits,
  model output null/event semantics, retries, serialization/headers, deployment
  tooling, and client/server parity.
- Composed, multi-host, HA, and release-workflow tiers were not run because
  they require a live Docker/Compose or Swarm lab; they remain unverified in this
  audit. The DR scratch findings are from reproducible script/code inspection,
  not from a live scratch drill.
- The timing projections in AUD-2027-01-01-01 and -03 use the documented
  353 s/527,040-bar reference measurements and a generated fixture row sample,
  not a live full-year run. They are marked as capacity risks on supported
  inputs; the direct code-path evidence is confirmed.
- No historical audit document was read; old finding IDs or reports referenced
  incidentally by other current-tree documents were not used as evidence.
