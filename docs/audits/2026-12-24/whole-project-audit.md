# Whole-Project Audit — 2026-12-24

- Date: 2026-12-24 (UTC)
- Status: Published (all 35 findings Verified by a sequential AI Improvement Verifier pass; Git/PR/merge cleanup pending)
- Baseline: `5c082a7bb838676515d8593281e435704426d530` (`main`, clean worktree before this record)
- Scope: whole project — 20 Rust crates, seven services plus gateway, browser client, command shell, deployment descriptors/tooling, documentation, governance checks, and live single-host end-to-end run
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md)
- Evidence record: [e2e-verification-2026-12-24.md](../../reports/2026-12-24/e2e-verification-2026-12-24.md)
- Proposed plan: [whole-project-audit-2026-12-24.md](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md)

## Method and constraints

The audit was performed from the baseline above with fresh static review passes
over security/auth, engines/determinism, services/infrastructure, clients/parity,
and documentation/governance. Earlier audit, refactor, plan, and assessment
records were excluded as evidence inputs. Runtime evidence was collected against
a clean isolated Compose project (`quantrule-audit-2026-12-24`) built from this
baseline; `qr-governance check --all` passed before review (`governance check
ok`), and `CARGO_BUILD_JOBS=2 ./tools/gate.sh` in the task worktree returned
`gate passed: full` (5,061 Rust tests passed, 63 ignored, 0 failed; 369 Bun
tests passed; Svelte check 0 errors/0 warnings; rustdoc clean).

Limitations: no external penetration test or HA/multi-host lab execution; no
accounts-stack browser E2E run; the model's 87 indicators and 174 events were not
re-derived formula-by-formula beyond existing golden tests and targeted review;
historical evidence and released release notes were not rewritten. The audit
is read-only with respect to code, tests, issues, and PRs; only this record and
the companion plan/log/report were written.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-24-01 | Critical | model / governance | Model behavior changed under the frozen edition and registry version; accepted baseline not revalidated | `git diff v2.5.2 HEAD -- crates/quantrule-model/src` (22 files); golden digest `954f7c11…`→`fa8002dc…`; `docs/registry/indicators.json:3` still `2026-12-20.1`, revisions `"1"`; `docs/architecture/README.md:47`, `README.md:37`, `docs/improvement/baselines.md` | Same identity `model:price-core@2026-12-13` emits different readings/events and canonical digests; provenance, cache invalidation, and baseline validity are misleading | A new edition + revalidate; B recorded restoration exception + bump revision/registry + revalidate; C revert behavior | A with B only if human records a restoration exception | New edition or exception record; registry/revision bump; baseline reproduction; goldens deliberate | Verified | Plan P1 |
| AUD-2026-12-24-02 | Critical | backtest / app | Close timestamp convention is ignored for funding, equity date buckets, and decision `open_time` | `crates/quantrule-app/src/stages/backtest.rs:176-188,271,303,315`; `stages/portfolio/run.rs:254-264`; `stages/execution/run.rs:318,336`; `quantrule-backtest/src/portfolio/ledger.rs:521-537`; `quantrule-data/src/metadata.rs:42-56`; `docs/config/2026-11-06/engine-artifacts.md:198` | Supported `close` convention charges funding with wrong bar price/time, books equity dates to close day, and writes bar-end `open_time` — silent wrong PnL metrics/docs | A thread convention and pass `bar_start`; B normalize timestamps at load boundary; C reject `close` until fixed | A | Open/close equivalence test for funding, equity dates, decisions; golden case | Verified | Plan P2 |
| AUD-2026-12-24-03 | Critical | app / backtest | Signal reference and execution disagree on an intrabar bracket trigger followed by a same-bar stop/target | `crates/quantrule-app/src/signal/reference.rs:246-301,330-347,437-519`; `quantrule-backtest/src/execution/engine/exit.rs:21-27`; `bracket_entry.rs:104`; `engine/mod.rs:82-84`; `docs/config/2026-11-22/signal-artifact.md:160-164` | Published signal artifact can suppress a valid bracket fill and hold a different position than the execution fold | A skip entry-bar bracket on intrabar fills; B change execution convention (contract/ADR); C reject ambiguous bar | A | Synthetic OHLC bar parity test reference vs engine; update contract | Verified | Plan P2 |
| AUD-2026-12-24-04 | Major | app / strategy | Coupled `RunFeed` treats an unavailable typed reading as an unknown column and aborts the run | `crates/quantrule-app/src/stages/backtest/feed.rs:123-141`; `quantrule-model/src/timeframe.rs:437-449`; `readings/extended/shared.rs:4-15`; `docs/registry/validation.json` `CLM-0038` | Any typed strategy using a warm-up-null measurement (for example `rvol_fast` at bar 0) fails the coupled backtest while the staged bundle succeeds with `None` | A distinguish known-column/unavailable; B add column existence check and project `None`; C restrict strategies | A or B | Bar-0 parity test coupled vs staged with `CLM-0038`; long series equality | Verified | Plan P2 |
| AUD-2026-12-24-05 | Major | shell / web / runtime | Client health surfaces call `/health` and report healthy while required upstream services are down; `/ready` is unreachable from either client | `crates/quantrule-shell/src/command/dispatch/health.rs:15`; `apps/web/src/lib/connection.svelte.ts:104-108`; `apps/web/src/lib/connection.ts:70-73`; `docs/manual/01-first-run.md:30`; live stop-data test returned `/health` 200 healthy and `/ready` 503 down | Operators and the browser badge report connected/healthy during an upstream outage; troubleshooting and first-run criteria are misleading | A point clients at `/ready` and render service rows; B add separate ready command/section and fix docs; C aggregate `/health` (breaks liveness) | A (optionally B for probes) | Stop a required service and assert both clients show degraded naming it; restore | Verified | Plan P3 |
| AUD-2026-12-24-06 | Major | docs / verification | End-to-end tutorial documents an obsolete canonical digest and byte count; its `EXPECTED` command fails | `docs/tutorials/2026-11-17/end-to-end-verification.md:66-75,94-101`; `docs/workflows/full-run.md:141-142`; live `tools/verify.sh --expected sha256:b2a8…` returned observed `sha256:91a7…`, 3,857,897 bytes vs documented 3,875,377 | An operator following the current reference rejects a correct deterministic deployment as a digest mismatch | A update tutorial reference to current v4/v5 digest/size and note update; B add checker that tutorial and full-run references agree; C remove duplicate reference | A+B | `tools/verify.sh --expected <updated>` prints verified; governance check passes | Verified | Plan P4 |
| AUD-2026-12-24-07 | Major | deploy | Multi-host Compose healthchecks invoke `curl`, which the runtime image deliberately does not contain | `deploy/multi-host/compose.core.yaml:85-86,113-114,140-141`; `compose.gateway.yaml:48-54`; `compose.compute.yaml:29-30`; `Dockerfile:89-91`; `Dockerfile.release:40-41`; `deploy/multi-host/README.md:161-173` | Documented `up -d --wait` multi-host deployment cannot become healthy; healthchecks fail with curl not found | A use `qr-gateway --healthcheck`; B add tiny Rust probe binary; C add curl back to image (revise security contract) | A | Static test forbidding curl in runtime-image healthchecks; multi-host compose render/start check | Verified | Plan P5 |
| AUD-2026-12-24-08 | Major | deploy / security | v3 URL-encoded database/queue passwords are accepted and encoded but bootstrap jobs use the literal encoded string | `crates/quantrule-deploy/src/render/jobs.rs:102-109`; `tools/stateful.sh:610-631`; `deploy/v3/dr/scratch.sh:252-274`; `validate/secrets.rs:301-365,735-783`; sqlx percent-decodes passwords | Reserved-character passwords pass validation then fail service authentication; encoded length can bypass password strength/duplicate checks | A percent-decode userinfo before validate/use and add decoder tests; B restrict v3 passwords to URL-safe set; C fix only bootstrap (insufficient) | A or B | Reserved-character password test validates and connects; duplicate encoded vs literal rejected | Verified | Plan P5 |
| AUD-2026-12-24-09 | Major | deploy | v3 Swarm `data` service sets `QR_CONFIG_ROOT=/srv/config` but mounts no repository config | `crates/quantrule-deploy/src/render/swarm.rs:247-265,98-113,445-491`; `tests/fixtures/render-v3/expected/stack.yaml:223-249`; `Dockerfile:97,100-103`; `routes/configs.rs:88-116` | v3 deployment starts with no repository configs; first-run/config catalog workflow fails in a running task | A publish/mount repo config tree read-only; B remove env and document upload-only workflow | A | Render fixture asserts config mount when `QR_CONFIG_ROOT` set; lab `config list` includes repo configs | Verified | Plan P5 |
| AUD-2026-12-24-10 | Major | runtime / queue | RabbitMQ health/depth probing uses the shared publisher channel; a passive-declare error can break publishing until restart | `crates/quantrule-runtime/src/adapters/rabbitmq.rs:560-575,298-318,260-274,332-349,356-385`; `backends.rs:264-296` | A channel-level declare error leaves connection connected but publisher closed; readiness stays healthy and outbox retries cannot publish | A dedicated short-lived channel for depth; B track/recreate publisher channel on error; C add health check of channel | A+B | Disposable RabbitMQ test: failing depth then publish/check; integration recovery assertion | Verified | Plan P5 |
| AUD-2026-12-24-11 | Major | web / simulation | Simulation review panel derives human/oracle counts from origin-filtered marks, corrupting review state | `apps/web/src/lib/SimulationRunDetail.svelte:114-116,311-315,352-379`; `SimulationReviewPanel.svelte:38-39,153-162`; shell `simulation review` reads server review (`command/dispatch/simulation.rs:307-318`) | Selecting origin=human hides the server matrix and shows "Run the oracle" even when oracle marks exist; browser differs from shell | A pass unfiltered marks/server totals to review; B add counts to server review view and render them | A or B | E2E human+oracle marks with filter; parity with shell review output | Verified | Plan P6 |
| AUD-2026-12-24-12 | Major | contract / simulation | `simulation review` returns string `chart` values while contract `Mark.chart` is integer | `crates/quantrule-api/src/simulation.rs:92-111`; `quantrule-simulation-service/src/review.rs:223-233`; `contracts/client-surface.json` `Mark.chart` integer; `apps/web/src/lib/simulation.ts:471-483` | Strict contract clients and shell JSON receive a type mismatch; browser hides it with permissive coercion | A make API/review emit integer `u64`; B change contract to string with separate view | A | Contract schema response test; shell `review --json` chart is number | Verified | Plan P6 |
| AUD-2026-12-24-13 | Major | web / simulation | Chart Undo/Z unmarks immediately without required confirmation/preview; simulation decision confirmation has no command preview | `contracts/client-surface.json:7411-7466`; `SimulationChart.svelte:336-338,408-414`; `chart/marksSession.svelte.ts:176-202`; `SimulationRunDetail.svelte:395-412`; `SimulationDecisionPanel.svelte:149-159` | Destructive unmark bypasses confirmation and preview; decision confirmation omits the equivalent command | A route Undo/Z through ConfirmDialog with spec/preview; B pass decide spec/preview to decision dialog | A+B | Playwright cancel/confirm and preview assertions for unmark and decide | Verified | Plan P6 |
| AUD-2026-12-24-14 | Major | governance / tests | `design-conformance` uses `.any` and accepts a missing preview or confirmation surface | `crates/quantrule-governance/src/checks/design_conformance.rs:169-174,200-212`; `SimulationChart.svelte` / `SimulationDecisionPanel.svelte` pass despite missing pair | Gate cannot detect missing preview/confirmation surfaces; real contract violations pass | A require all needles and inspect component props; B runtime/contract tests per declared preview | A | Negative governance fixtures; current violations fail until fixed | Verified | Plan P6 |
| AUD-2026-12-24-15 | Major | web | Multiple export paths violate the documented safe download pattern | `artifacts.ts:80-96` safe pattern vs `SimulationChart.svelte:206-211`, `RunChartsPanel.svelte:91-115`, `reportExport.ts:102-107`, `chart.ts:301-309`, `RunTrades.svelte:248-256`, `SimulationCandleTable.svelte:32-37`, `chart/export.ts:273-278` | Report/trades/candle/SVG/ZIP downloads can be cancelled or fail in headless/Firefox contexts | A shared safe download helper; B fetch bytes and anchor append/timeout revoke | A | Shared helper test forbids sync revoke/detached anchor; browser download tests | Verified | Plan P6 |
| AUD-2026-12-24-16 | Major | web / accessibility | `GuideDrawer` is modal but has no focus trap, initial focus, Escape, or focus return | `apps/web/src/lib/GuideDrawer.svelte:14-43`; correct patterns `Dialog.svelte:35-48`, `ColorLegend.svelte:16-47` | Keyboard/screen-reader users can tab behind the modal, cannot Escape-close, lose focus context | A rebuild on native Dialog pattern; B implement explicit trap/Escape/return and close before navigate | A | Playwright keyboard focus/Escape/return test | Verified | Plan P6 |
| AUD-2026-12-24-17 | Major | security / gateway | Open-mode gateway has no Host or Origin validation; DNS rebinding reaches the unauthenticated local API | `crates/quantrule-gateway/src/auth/middleware.rs:39-43`; `server/routes.rs:117-138`; `config.rs:204-223`; `contract_gate.rs:25-61` | A malicious page resolving to 127.0.0.1 becomes same-origin and can read/mutate local datasets, runs, configs, simulations | A allowlist Host and same-origin Origin/Fetch-Metadata; B require local token in open mode | A+B option assessment | Gateway test rejects forged Host and cross-site Origin; live probe | Verified | Plan P3 |
| AUD-2026-12-24-18 | Major | security / config | Open-mode loopback guard trusts `QR_AUTH_PUBLIC_BIND` instead of actual `QR_BIND` | `crates/quantrule-gateway/src/bin/qr_gateway.rs:74-80`; `config.rs:204-223`; `quantrule-runtime/src/config.rs:515-524` | `QR_AUTH_MODE=open QR_AUTH_PUBLIC_BIND=127.0.0.1 QR_BIND=0.0.0.0:8080` passes validation and exposes API publicly; weakens accounts HTTPS check | A refuse non-loopback actual bind in open mode; B require verified container marker / fail closed on disagreement | A | Unit/startup test with public actual bind and loopback override rejected | Verified | Plan P3 |
| AUD-2026-12-24-19 | Major | security / auth | Global unauthenticated sign-in and verification limits allow all-user login denial of service | `crates/quantrule-gateway/src/auth/routes.rs:67-88,252-274`; `config.rs:157`; `auth/limiter.rs:39-58` | 60 valid-but-unknown requests/min or 60/600 verify attempts/min exhaust shared buckets and lock out legitimate sign-ins | A source/identifier-scoped limits + separate/higher global backstop; B check identifier first and move limiter to shared store | A+B | Fixture burst across distinct addresses then fresh legitimate request must succeed/not 429 | Verified | Plan P3 |
| AUD-2026-12-24-20 | Minor | gateway / email | Document-email send routes build PDF plans before the atomic idempotency/rate-limit claim | `document_email.rs:388-399,431-433,436-462`; contrast `report_email.rs:136-155` | Concurrent duplicate or rate-limited requests still fetch/render attachments before `AlreadyClaimed`/`RateLimited`; authenticated CPU/bandwidth amplification | A fetch metadata, claim, then build plan; B pre-check rate before build (race remains); C accept risk | A | Concurrent counter-upstream test asserts one build/fetch; failed build marks failed and allows retry | Verified | Plan P6 |
| AUD-2026-12-24-21 | Minor | security / gateway | Client/identifier strings are interpolated into internal HTTP paths; raw upstream/DB errors reach clients | `quantrule-runtime/src/client.rs:366-376`; callers `model-service/src/routes/inputs.rs:142-145`, `evidence-service/routes/runs/submit.rs:58-60`; `gateway/report_email.rs`/`notify.rs:303` raw `run_id`; `gateway/server/http.rs:25-35`; `runtime/client/http.rs:245-251`; `gateway/server/probe.rs:139-147` | Malformed IDs modify internal targets/echo internal URLs and implementation details in 4xx/5xx or `/ready` | A validate ID grammar + percent-encode path segments + sanitize errors; B encode only | A | Malformed `config_id`/`run_id` tests assert stable error without internal URL; `/ready` detail sanitized | Verified | Plan P3 |
| AUD-2026-12-24-22 | Minor | runtime / docs | `HealthReport` hardcodes `queue_depth`/`workers` to zero | `crates/quantrule-runtime/src/health.rs:102-103,172-173`; live `/ready` returned workers 0 with worker container running; `docs/manual/09-command-reference.md:22` promises counts | Operators cannot see queue backlog or worker count through clients/readiness despite docs; metrics are separate | A wire real metrics into readiness/health; B document fields as reserved and stop claiming counts | A | Live ready shows workers >= configured and queue depth; unit fixture | Verified | Plan P3 |
| AUD-2026-12-24-23 | Minor | model | Event parameter edge cases: `level.wick_test` lower wick hardcodes 0.6; zero opening-range threshold emits bearish signal | `quantrule-model/src/events/extended/levels.rs:139-165`; `events/session.rs:137-143`; `sessions.rs:126-130` | Non-default `model.candle.wick` breaks upper/lower symmetry; `opening_range_extension_atr=0` emits bearish event on flat inside-range close | A use config value and zero-guard sign; B reject zero threshold (contract change) | A | Row tests with wick override 0.8 and threshold 0.0 flat/positive/negative | Verified | Plan P2 |
| AUD-2026-12-24-24 | Minor | research / metrics | `max_drawdown_duration_days` undercounts an open-ended underwater run by one day | `quantrule-research/src/analysis/statistics.rs:199-215`; `docs/manual/21-metric-dictionary.md:138` | Metric reports 2 for three underwater dates when no recovery point exists | A count inclusive underwater dates; B adjust open-run formula | A | Unit test 3 underwater dates → 3.0; recovered run → 2.0; golden fixture | Verified | Plan P2 |
| AUD-2026-12-24-25 | Minor | tests / model | 93 of 174 events have only family-level causality/determinism evidence | `docs/model/2026-11-06/event-verification.md` (93 rows with `◐` in both columns); `AGENTS.md` §4 | Regressions or look-ahead in those detectors would not fail a per-event guard | A add per-event prefix/repeat tests and goldens; B narrow contract (human) | A | Matrix every active event shows per-event evidence; gate/test assertion | Verified | Plan P2 |
| AUD-2026-12-24-26 | Minor | conventions | Non-test library code uses `expect`/`panic!` despite the library error rule | `crates/quantrule-document/src/pdf.rs:161`; `quantrule-deploy/src/render/yaml.rs:64-70`; `AGENTS.md` §3 | Violates error-handling convention; panic path in library API; structure checker only reports count | A infallible constant/constructor and Result API where panic on invalid state; B add failing checker with narrow allowlist | A+B | Structure/grep guard; clippy/test pass | Verified | Plan P4 |
| AUD-2026-12-24-27 | Minor | storage / concurrency | Immediate erase cleanup can delete derived objects belonging to a concurrently re-created run/dataset | `simulation-service/src/routes/runs.rs:131-164,466-478` vs guarded sweep `retention.rs:26-73`; `data-service/src/routes/datasets.rs:480-519` vs `object_deletions.rs:55-85` | Race window removes live mark mirrors/ladder cache; DB stays authoritative and cache heals on next access | A repeat owner check under guard or defer to sweep; B remove immediate deletion | A | Concurrent recreate-after-erase test asserts derived objects survive; sweep test | Verified | Plan P5 |
| AUD-2026-12-24-28 | Minor | runtime / concurrency | `AdvisoryGateGuard::release` is not cancellation-safe and Drop fallback does not close session on unlock failure | `crates/quantrule-runtime/src/adapters/postgres.rs:317-349`; contrast migration release close at `:142-155` | Cancelled release or failed unlock can leave session advisory lock on pooled connection; currently latent | A borrow/close_on_drop before await and close on Drop failure; B make release non-cancel path | A | Cancelled-release/unlock-failure Postgres test shows second acquire succeeds | Verified | Plan P5 |
| AUD-2026-12-24-29 | Minor | web / state | Client URL state, limit validation, programme fields, and unknown-code labels drift from the shared contract | `HelpPanel.svelte:107-108,174-180`; `WorkbenchPanel.svelte:14-15,41-51`; `RunsPanel.svelte:82-95,175-186`; `ResearchRunList.svelte:51-66,110-128`; `HistoryPanel.svelte:312-325`; `history.ts:93-169`; `SimulationRunsPanel.svelte:126-128,256-269`; `ProgrammePanel.svelte:21-77,123-140`; `ElpmReportPanel.svelte:54-66`; `SimulationMetaPanel.svelte:57-65`; shell `labels_generated.rs:5-35`; `docs/architecture/client.md:93-97` | Back/Forward or palette query navigation shows stale tabs/filters; invalid limits differ from shell and negative dataset limit slices off rows; programme UI invents capped `iterations_used` and reads undeclared fields; unknown labels differ across clients | A reactive route-derived state and shared limit validation; B contract-backed programme fields or unavailable state; C single generated `unknown(code)` fallback | A+B+C | Playwright Back/Forward/palette, limit boundary matrix, programme cap/missing field, label parity tests | Verified | Plan P6 |
| AUD-2026-12-24-30 | Minor | web / performance | Simulation list N+1 detail calls; meta panel stale/racy; portfolio equity e2e fixture invalid; duplicate research detail GET | `simulation.svelte.ts:8-11,74-117,147-163`; `SimulationMetaPanel.svelte:28-49`; `SimulationRunDetail.svelte:311-320,387`; `apps/web/e2e/portfolio-stage.e2e.ts:33` vs `PortfolioEquityChart.svelte:139-146`; `ResearchPanel.svelte:138-151` + `recordRoute.svelte.ts:37-50` | Extra per-row/detail requests and stale meta display; chart error branch only tested, not rendering; cold research link double-GET | A extend summary/revision/generation; B valid fixture + chart assertion; C remove duplicate mount fetch | A+B+C | Network request-count tests; mark-change meta refresh; chart SVG assertion; cold link one GET | Verified | Plan P6 |
| AUD-2026-12-24-31 | Minor | security / hygiene | Minor auth/secret hardening: file-mailer creation mode, unauthenticated `/ready` fan-out, secret-file permission checks | `gateway/auth/mailer.rs:212-247`; `gateway/server/probe.rs:27-52`; `runtime/config/secret.rs:75-79,130-149` | Mail file briefly created with default mode and chmod errors ignored; `/ready` can amplify probes; world-readable secret files accepted | A create mail with mode 0600/0700 and propagate errors; B cache/coalesce or gate readiness probes; C validate secret file mode/ownership on Unix | A+B+C | Umask/chmod-failure mail test; burst `/ready` probe-count test; mode-0644 secret startup refusal | Verified | Plan P3 |
| AUD-2026-12-24-32 | Minor | docs / records | Release/status records stale: README migration 0045 attribution, v3 usage/`#857` status, roles v2 outputs, baseline seed count, missing passwordless changelog entry | `README.md:36-39` vs release note; `docs/workflows/improvement-workflow.md:5-7`; `docs/workflows/README.md:57`; `docs/workflows/run-contract.md:5-7,47`; `docs/roles/2026-10-30/improvement-workflow-roles.md:4-5,51-55`; `docs/improvement/programmes.md:55-61`; `docs/workflows/full-run.md:163,203`; `docs/workflows/run-contract.md:273-278`; migration `0044`; live `baseline list` shows 4; `5015bff4` touched no changelog | Operators expect wrong migration/release scope, false "never used v3" status, wrong role outputs, wrong baseline count; feature missing from release history | A reconcile docs/status/changelog and add Unreleased entry; B add status/index consistency checks | A+B | Greps for stale statements; full-run fresh-ledger count; changelog entry exists | Verified | Plan P4 |
| AUD-2026-12-24-33 | Minor | docs / contract | Command/API/architecture references drift: history flags/kind, simulation review endpoint/count, port-parity ADR, ADR index | `docs/architecture/history-retention.md:125-128` vs shell help/contract; `docs/architecture/http-api-extensions.md:11-30`; `docs/architecture/module-map.md:48` vs `simulation-service/src/routes/mod.rs:42-86`; `docs/port-parity/README.md:7,21-34` vs superseded ADR-13/five-tier ADR; `docs/adr/README.md` (32 rows) vs 67 ADR files | Operators/agents copy unsupported commands or miss routes/decisions; authoritative index is incomplete | A correct docs/endpoints/counts and complete ADR index; B generate/check from source | A+B | Command example checker; route-count test; ADR index completeness check | Verified | Plan P4 |
| AUD-2026-12-24-34 | Minor | docs / workflow | Current workflow docs retain retired source-fetch/output-root surfaces and contradict the gate script | `docs/workflows/release-operations.md:5,17,27,92,97`; `docs/workflows/data-lifecycle.md:99-101`; `docs/workflows/deprecation-retirement.md:157`; `docs/workflows/change-scope.md:135-138` vs `tools/gate.sh:62-79`; `AGENTS.md:113` | Operators act on retired failure modes; reviewers may skip or wrongly expect browser checks in local full gate | A update workflows to data-service ingest/object-store and correct gate section; B expand legacy tokens/checker line allowlists and add consistency test | A+B | Greps show no retired terms in current workflows; checker negative fixtures; gate docs match script | Verified | Plan P4 |
| AUD-2026-12-24-35 | Info | governance / tooling | Governance checkers do not cover several drift classes found above | `command_surface.rs:481-502`; `legacy.rs:25-35,72-85`; `doc_length.rs:32-64`; `execution_plans.rs:87-98`; `structure.rs:126-137`; `py_guard.rs` scan roots | Future drift in architecture/manual command examples, retired terms, ADR index, AI-log fields, model/registry version bumps, and library panics can pass the gate | A add targeted checkers/fixtures for each class; B rely on review (not durable) | A | Negative fixture per gap; `qr-governance check --all` passes | Verified | Plan P4 |

## Detail blocks

### AUD-2026-12-24-01 — Model edition, registry version, and baseline do not move with behavior

- Expected invariant: a changed rule or implementation of a model under the same
  premise requires a new edition date or a recorded exception, a registry version
  and `implementation_revision` update, and revalidated accepted claims/baseline
  (`docs/architecture/identity-and-naming.md:48`, `docs/registry/README.md`).
- Observed: between `v2.5.2` and baseline `5c082a7b`, 22 files under
  `crates/quantrule-model/src` changed, including `readings/adx.rs`,
  `events/signal.rs`, `events/session.rs`, `events/extended.rs`, and the coupled
  v5 golden digest changed from `sha256:954f7c11…` to `sha256:fa8002dc…`.
  `docs/registry/indicators.json` still declares version `2026-12-20.1` and every
  indicator `implementation_revision: "1"`; `crates/quantrule-model/src/lib.rs:51`
  keeps the old registry version; `model:price-core@2026-12-13` and
  `MODEL-2026-12-15-01` are still documented as frozen/current
  (`README.md:37`, `docs/architecture/README.md:47`,
  `docs/model/2026-12-17/multi-model-contracts.md:130-131`).
- Root cause: model-contract corrections were merged as changes to the existing
  implementation without updating edition, registry/revision metadata, or the
  accepted baseline's evidence.
- Impact: identical model identity and provenance names two different
  computations; baseline claims validated on the prior implementation and
  dependency fingerprints remain presented as current.
- Affected contracts/docs: `docs/architecture/identity-and-naming.md`,
  `docs/workflows/model-change.md`, `docs/registry/*`, `docs/improvement/baselines.md`,
  `docs/model/2026-12-13/price-core.md`, `README.md`, release/changelog notes.
- Dependencies: Quant Researcher, Quant Developer, Quant Validator, human
  approval (new edition or recorded restoration exception).
- Effort: medium (decision + mechanical identity/registry updates + goldens + revalidation).
- Options: A freeze a new model edition (for example `model:price-core@2026-12-24`),
  bump registry version and changed indicator revisions, update configs/goldens,
  and revalidate/supersede the baseline; B record an approved restoration
  exception for the existing edition, bump revision/registry for provenance and
  revalidate the baseline on the corrected code; C revert behavior to v2.5.2.
- Recommendation: A for any behavioral change; B is acceptable only with an
  explicit dated human exception and Quant Validator revalidation.
- Verification: compare v2.5.2 and baseline fixture outputs; assert golden changes
  are accompanied by identity/registry/revision updates; reproduce baseline claim
  evaluation; grep docs for false "frozen/unchanged bytes" claims.
- Links: [Plan P1](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-02 — Close timestamp convention ignored below the model

- Expected invariant: under the declared `close` convention, `bar_start =
  timestamp - timeframe_secs` (`crates/quantrule-data/src/metadata.rs:42-56`,
  `docs/config/2026-12-17/canonical-ohlcv.md:85-103`); funding/equity date buckets,
  and strategy decision `open_time` use the bar's UTC open time
  (`docs/config/2026-11-06/engine-artifacts.md:198`).
- Observed: `run_stages` passes raw `candle.timestamp()` to `apply_funding`,
  `ledger.mark`, and `OrderIntent.open_time`/decision records
  (`crates/quantrule-app/src/stages/backtest.rs:176-188,271,303,315`); the
  portfolio and execution stage loops do the same (`portfolio/run.rs:254-264`,
  `execution/run.rs:318,336`); the ledger books funding on `time.rem_euclid(interval)`
  and equity points on `time.div_euclid(86_400)` (`ledger.rs:186-249,521-537`).
  Only report `first_open_time`/`last_open_time` and context alignment use the
  convention.
- Root cause: timestamp conversion was applied to model/context/report boundaries
  but not threaded through the execution/portfolio/decision loop.
- Impact: with `timestamp_convention: "close"`, funding prices/order timing,
  equity CSV dates, monthly/daily analytics, and decision `open_time` are
  silently wrong while the run appears successful.
- Affected contracts/docs: canonical OHLCV contract, engine artifacts, execution
  and portfolio contracts, strategy input snapshot.
- Dependencies: Quant Developer, Test Engineer, Quant Validator.
- Effort: medium.
- Options: A thread the convention and pass `bar_start` everywhere; B normalize
  loaded candles to open-time at ingestion while preserving availability metadata;
  C reject close convention until fixed (workaround only).
- Recommendation: A.
- Verification: run identical logical bars encoded under open and close
  conventions with nonzero funding and a trade; assert identical funding, equity
  dates, decision times, trades, and metrics; regress existing goldens.
- Links: [Plan P2](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-03 — Signal reference intrabar bracket parity

- Expected invariant: the signal reference and the execution fold must agree on
  bracket entry and protection rules; execution explicitly states an intrabar
  stop entry starts its bracket and excursions on the next bar because OHLC cannot
  order trigger vs high/low (`quantrule-backtest/src/execution/engine/mod.rs:82-84`,
  `exit.rs:21-27`).
- Observed: `signal/reference.rs` sets `entry_position = position` for both
  gap-at-open and intrabar fills in `bracket_trigger` (`:437-457`), then immediately
  calls `bracket_hit(open, position, candle)` (`:246-301`) which checks the whole
  entry bar's low/high (`:464-519`); `hold_row` gives `reference_exit` precedence
  over `bracket_fill` (`:330-347`). The signal contract says "from the entry bar
  onward" (`docs/config/2026-11-22/signal-artifact.md:160-164`).
- Root cause: missing intrabar-entry distinction in the reference machine; the
  contract wording and execution semantics also disagree.
- Impact: an intrabar trigger bar whose range crosses the stop emits
  `exit/stop_loss` in the signal artifact and suppresses the fill, while execution
  enters and remains open; published signal parity breaks.
- Affected contracts/docs: signal artifact contract, execution engine contract.
- Dependencies: Quant Developer, Test Engineer, Quant Validator.
- Effort: small-medium.
- Options: A track gap-vs-intrabar trigger and skip same-bar bracket for intrabar
  fills (matching execution); B change execution to the signal convention with an
  ADR and contract update; C reject ambiguous bars (not contract-consistent).
- Recommendation: A; update contract wording if needed.
- Verification: synthetic fixture `upper=105, lower=95, open=100, high=106,
  low=99, ATR=1, stop=2 ATR` produces `enter/bracket_fill` and open reference
  position matching execution; add reference-vs-engine parity property test.
- Links: [Plan P2](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-04 — Coupled RunFeed rejects null typed measurements

- Expected invariant: both coupled (`RunFeed`) and staged (`BundleFeed`) feeds
  expose the same snapshot contract (`feed.rs:1-5`) and null means unavailable,
  never a wrong value (`docs/architecture/decision-layers.md` and model contracts).
- Observed: `RunFeed::input` treats `timeframe.reading_column(column, bar) ->
  None` as "column does not publish" and returns `Err` (`feed.rs:123-128`);
  `reading_column` collapses unknown-column and known-column-with-null-value into
  `Option<f64>` (`timeframe.rs:437-449`). `rvol_fast` is null for bars 0..3
  (`readings/extended/shared.rs:4-15`), and `CLM-0038` uses it
  (`docs/registry/validation.json`). `BundleFeed::input_with_claims` projects
  `None` and succeeds (`stages/strategy/bundle.rs:432-457`).
- Root cause: one `Option` used for two different questions.
- Impact: any coupled backtest using a typed measurement condition fails at the
  first unavailable bar (typically bar 0), while the staged/signal path works;
  the two feeds drift.
- Affected contracts/docs: strategy typed-measurement contract, run/stage parity.
- Dependencies: Quant Developer, Test Engineer.
- Effort: small.
- Options: A return typed unknown-column vs value; B add a known-column check and
  carry `None`; C reject typed strategies with warm-up claims (not acceptable).
- Recommendation: A (B equivalent smaller change).
- Verification: bar-0 coupled/staged parity test using `CLM-0038`; equality after
  warm-up; existing typed strategy tests.
- Links: [Plan P2](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-05 — Client health surfaces ignore `/ready` and report healthy during upstream outage

- Expected invariant: `/health` is local liveness; `/ready` is the dependency
  authority and returns `503` when an upstream is down
  (`docs/architecture/http-api.md:73`, `operations.md:17-22`); the manual says
  `quantrule health` / Connection screen show every required service up and
  `connected` (`docs/manual/01-first-run.md:30`,
  `docs/manual/09-command-reference.md:22`).
- Observed: shell `health` calls `/health` (`crates/quantrule-shell/src/command/dispatch/health.rs:15`);
  browser `connection.svelte.ts:104-108` calls `/health` and
  `connection.ts:70-73` classifies healthy as connected. With the `data`
  container stopped, `/health` returned HTTP 200 `state:"healthy"` listing only
  postgres, while `/ready` returned HTTP 503 `state:"down"` naming data, model,
  evidence, strategy down; shell `health` printed healthy.
- Root cause: clients bind to the liveness probe rather than the readiness
  authority; no parity surface exposes `/ready`.
- Impact: operators, first-run, end-to-end verification, and troubleshooting can
  see a green connection while required services are down or draining; upstream
  outages are hidden from both clients.
- Affected contracts/docs: HTTP API, operations, manual first-run/command
  reference, shell and browser connection/operations surfaces.
- Dependencies: Implementation, Test Engineer, design/manual update.
- Effort: small-medium.
- Options: A switch client health calls to `/ready` (parse 503 JSON report as
  data, render all service rows/degraded); B add a separate `ready` command/screen
  and keep health local, correcting docs; C aggregate upstream probes into
  `/health` (changes liveness semantics; not recommended).
- Recommendation: A; keep `/health` for container liveness probes.
- Verification: stop `data`; assert shell/browser health show degraded naming
  `data`; restore; add mocked readiness unit tests and shell/web parity fixture.
- Links: [Plan P3](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-06 — Stale documented end-to-end reference digest

- Expected invariant: end-to-end verification compares two equivalent runs to
  one documented reference (`docs/workflows/end-to-end-verification.md` §5/§8).
- Observed: tutorial `docs/tutorials/2026-11-17/end-to-end-verification.md:66-75`
  records canonical digest `sha256:b2a814…` and 13 artifacts / 3,875,377 bytes;
  `docs/workflows/full-run.md:141-142` records current v4 `sha256:91a7aee3…` and
  v5 `sha256:adfe547a…`. On the baseline, `tools/verify.sh --expected b2a814…`
  returned nonzero observing `sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6`
  with 13 artifacts / 3,857,897 bytes; both replica runs matched each other.
- Root cause: reference digest/size was updated in the full-run workflow but not
  in the tutorial (and its example command).
- Impact: a reviewer following the current tutorial rejects a correct
  reproducible deployment and treats it as non-reproducibility.
- Affected contracts/docs: e2e tutorial, full-run reference table; optionally
  governance checker tying the references together.
- Dependencies: Release/Operations Verifier, human acceptance of updated
  reference.
- Effort: small.
- Options: A update tutorial to current digest/size and note historical blocks;
  B add a static check that tutorial and full-run references agree; C eliminate
  duplicate hardcoded reference and point to one source.
- Recommendation: A+B.
- Verification: `tools/verify.sh --expected <updated>` prints `verified ...`;
  `qr-governance check --all` passes; grep finds no stale `b2a814` current claim.
- Links: [Plan P4](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md),
  [verification report](../../reports/2026-12-24/e2e-verification-2026-12-24.md).

### AUD-2026-12-24-07 — Multi-host healthchecks call absent curl

- Expected invariant: runtime image has no curl and probes with
  `qr-gateway --healthcheck` (`Dockerfile:89-91`, `Dockerfile.release:40-41`);
  multi-host start commands use `up -d --wait` (`deploy/multi-host/README.md:161-173`).
- Observed: `deploy/multi-host/compose.core.yaml:85-86,113-114,140-141`,
  `compose.gateway.yaml:48-54`, and `compose.compute.yaml:29-30` run
  `curl -fsS .../health` or `/ready`; `deploy/multi-host/test.sh:215-225` uses
  `docker exec ... qr-gateway --healthcheck` and bypasses these checks.
- Root cause: multi-host Compose files were not migrated with the runtime probe.
- Impact: `docker compose ... up -d --wait` on a documented multi-host start
  never reaches healthy; services marked unhealthy despite running process.
- Affected contracts/docs: deployment profile, multi-host README, compose files.
- Dependencies: Release/Operations, Test Engineer.
- Effort: small.
- Options: A replace tests with `qr-gateway --healthcheck` (use `/ready` for
  gateway); B add a small probe binary; C add curl back to image (revise security
  contract, not recommended).
- Recommendation: A.
- Verification: static test over compose files rejects curl on runtime-image
  services; render/inspect healthcheck; multi-host smoke start.
- Links: [Plan P5](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-08 — v3 URL-encoded DB/queue passwords are mismatched at bootstrap

- Expected invariant: validated database/queue URLs must authenticate with the
  decoded credential the drivers use; password strength/duplicates apply to the
  real password (`docs/architecture/security.md`).
- Observed: `quantrule-deploy/src/render/jobs.rs:102-109` extracts password with
  shell `sed` and passes it literally to `ALTER ROLE`; `tools/stateful.sh:610-631`
  and `deploy/v3/dr/scratch.sh:252-274` hash the URL-encoded password without
  decoding; `validate/secrets.rs:301-365,643-667,735-783` validates the encoded
  text without percent-decoding. sqlx percent-decodes userinfo passwords.
- Root cause: URL parser/bootstrap treat URL syntax as credential bytes.
- Impact: reserved-character or properly encoded passwords pass validation then
  fail service authentication; encoded length can bypass minimum-length and
  duplicate checks.
- Affected contracts/docs: v3 secret contract, stateful bootstrap/DR scripts.
- Dependencies: Security/Release/Operations, Implementation, Test Engineer.
- Effort: medium.
- Options: A percent-decode userinfo for validation and bootstrap (or use
  PgConnectOptions/Rust helper); B restrict v3 database/queue passwords to a
  documented URL-safe charset; C reject any encoded password (narrow).
- Recommendation: A (B if a simpler contract is preferred).
- Verification: validator/job test with `p%40ss%2Fword%25` and RabbitMQ reserved
  chars; created role/user connects with decoded password; encoded vs literal
  duplicate detection.
- Links: [Plan P5](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-09 — v3 data service config root has no mounted config tree

- Expected invariant: repository configs under `config/` are reachable by
  `qr-data` so `config list` serves repository configs
  (`docs/architecture/services.md:19`, `deployment.md:114-120`).
- Observed: v3 Swarm renderer sets `QR_CONFIG_ROOT=/srv/config` on `data`
  (`render/swarm.rs:247-265`) but only attaches CA configs (`:98-113,445-491`);
  the image creates an empty `/srv/config` (`Dockerfile:97,100-103`); rendered
  fixture `tests/fixtures/render-v3/expected/stack.yaml:223-249` confirms no
  config mount; data service scans that root (`routes/configs.rs:88-116`).
- Root cause: env copied from v2 without the config mount/bundle.
- Impact: v3 deployment exposes no repository defaults/examples; first-run
  catalog/config commands fail unless configs are manually uploaded.
- Affected contracts/docs: v3 deployment contract, render fixture, manual.
- Dependencies: Release/Operations, Implementation.
- Effort: medium.
- Options: A publish/mount the read-only config tree as Swarm configs or a
  documented bundle; B remove `QR_CONFIG_ROOT` and make v3 explicitly
  upload-only with a bootstrap step.
- Recommendation: A (B requires explicit product decision).
- Verification: render test asserts config mount when env is set; live lab
  `quantrule config list` includes repository configs.
- Links: [Plan P5](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-10 — RabbitMQ depth probe can poison shared publisher channel

- Expected invariant: a health/depth read failure must not permanently break
  publishing or readiness; the queue adapter must recover channel errors.
- Observed: `RabbitQueue::depth` reuses `state.channel` (the confirmed publisher
  channel) for passive `queue_declare` (`runtime/src/adapters/rabbitmq.rs:298-318`,
  state `:560-575`); `check()` only checks connection status (`:260-274`);
  `reopen()` returns early if connection connected (`:332-349`); `publish()` uses
  stored channel with no recovery (`:356-385`); callers poll depth every 10s
  (`evidence-service/src/main.rs:564-584`, `backtest-service/src/main.rs:317-341`).
- Root cause: health/depth probe and publisher share one channel; liveness tracks
  only connection, not channel.
- Impact: a channel-level AMQP error (e.g., missing/renamed queue or broker
  topology change) closes publisher while connection stays connected; readiness
  remains healthy and outbox retries fail until process restart.
- Affected contracts/docs: control-plane queue contract, readiness.
- Dependencies: Services/Infrastructure, Implementation, Test Engineer.
- Effort: medium.
- Options: A dedicated short-lived channel for depth; B track/recreate publisher
  channel on error; C reopen when channel not open.
- Recommendation: A+B.
- Verification: disposable RabbitMQ test deletes/renames queue, calls depth, then
  asserts publish succeeds/health truthful; recovery test after channel error.
- Links: [Plan P5](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-11 — Simulation review panel uses origin-filtered marks

- Expected invariant: mark-origin filter changes display rows only; server review
  matrix and shell `simulation review` are authoritative and controlled by
  `review` resource.
- Observed: `SimulationRunDetail.svelte:114-116` reloads marks with origin;
  passes filtered `marks` to `SimulationReviewPanel` (`:311-315,352-379`);
  panel computes human/oracle totals from marks and hides matrix when
  `oracle.total === 0` (`SimulationReviewPanel.svelte:38-39,153-162`), while
  shell reads server review (`shell/command/dispatch/simulation.rs:307-318`).
- Root cause: review presentation derives counts from filtered display data.
- Impact: choosing origin=human makes oracle total zero, shows "Run the oracle"
  despite oracle marks, and diverges from shell/server.
- Dependencies: Implementation, Test Engineer.
- Effort: small.
- Options: A pass separate unfiltered marks/server totals; B add counts to server
  review view and render them.
- Recommendation: A or B (never recompute from filtered rows).
- Verification: E2E human+oracle marks with filter; matrix/counts equal shell.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-12 — `simulation review` Mark.chart type mismatch

- Expected invariant: every response matches `contracts/client-surface.json`;
  `Mark.chart` is declared integer.
- Observed: `quantrule-api/src/simulation.rs:92-111` defines `Mark.chart: String`;
  `simulation-service/src/review.rs:223-233` serializes `mark.chart.to_string()`;
  contract declares integer; browser permissively coerces `number | string`
  (`apps/web/src/lib/simulation.ts:471,478-483`); shell emits raw JSON.
- Root cause: review type diverged from contract/MarkView.
- Impact: strict consumers compare/validate wrong type; shell JSON differs from
  marks endpoint.
- Dependencies: Implementation, Test Engineer.
- Effort: small.
- Options: A emit integer `u64` in API/review and tighten browser; B change
  contract to string and split views (compatibility change).
- Recommendation: A.
- Verification: schema/response test for `simulation review`; shell `--json`
  chart is JSON number.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-13 — Destructive simulation actions bypass confirmation/preview contract

- Expected invariant: commands with `preview: "confirmation"` show equivalent
  command preview and require confirmation in the browser
  (`contracts/client-surface.json:7411-7466`, design contract).
- Observed: chart `Z`/Undo call `markSession.undo()` directly
  (`SimulationChart.svelte:336-338,408-414`; `marksSession.svelte.ts:176-202`)
  without ConfirmDialog/CommandPreview; decision ConfirmDialog lacks command
  preview (`SimulationDecisionPanel.svelte:149-159`; OptionForm only renders
  preview for `form` at `OptionForm.svelte:191-193`).
- Root cause: quick-undo bypasses shared confirm flow; decision dialog omits
  command props.
- Impact: pressing Z/Undo permanently deletes a mark without required
  confirmation/preview; decision confirmation hides equivalent command.
- Dependencies: Implementation, Test Engineer.
- Effort: small.
- Options: A route undo through ConfirmDialog with unmark spec/preview; B pass
  decision spec/values to confirmation preview.
- Recommendation: A+B.
- Verification: Playwright cancel/confirm/preview tests for `mark-undo` and
  `sim-decision-confirm`.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-14 — `design-conformance` boolean bug lets missing preview surfaces pass

- Expected invariant: every declared confirmation/form preview must exist with
  both command preview and confirmation/option surface.
- Observed: `checks/design_conformance.rs:169-174` sets needles to
  `["CommandPreview", "<ConfirmDialog"]` for confirmation; `:200-212`
  `has_preview_surface` returns true if `needles.iter().any(...)`; transitive
  search lets `SimulationChart` pass via `SimulationMarkForm`'s CommandPreview
  and `SimulationDecisionPanel` pass via its ConfirmDialog without preview.
- Root cause: wrong boolean plus structural presence-only check.
- Impact: gate cannot detect missing preview/confirmation surfaces; known
  violations pass.
- Dependencies: Implementation, Test Engineer.
- Effort: small.
- Options: A require all needles and inspect actual component props; B replace
  text search with runtime/contract tests.
- Recommendation: A+B targeted.
- Verification: negative fixtures for only-preview and only-dialog components;
  current violations fail until fixed.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-15 — Unsafe browser download pattern across export paths

- Expected invariant: documented safe download pattern appends anchor, clicks,
  then removes/revokes in `setTimeout` (`apps/web/src/lib/artifacts.ts:80-96`,
  `documentExport.ts:242-252`).
- Observed: eight paths use detached anchor and/or immediate
  `URL.revokeObjectURL`: `SimulationChart.svelte:206-211`,
  `RunChartsPanel.svelte:91-115`, `reportExport.ts:102-107`, `chart.ts:301-309`,
  `RunTrades.svelte:248-256`, `SimulationCandleTable.svelte:32-37`,
  `chart/export.ts:273-278`.
- Root cause: hand-rolled anchor logic duplicated across components.
- Impact: report Markdown/CSV, trades CSV, simulation candle JSON/SVG, chart
  SVG/ZIP downloads can be cancelled or fail in headless/Firefox/browser timing.
- Dependencies: Implementation, Test Engineer.
- Effort: small.
- Options: A shared safe `saveBytes` helper; B fetch bytes/SVG through helper;
  C keep per-component with timeout revoke (inferior).
- Recommendation: A+B.
- Verification: static unit forbids sync revoke/detached anchor; Playwright
  Chromium+Firefox download tests.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-16 — GuideDrawer modal accessibility gaps

- Expected invariant: modal dialog traps focus, focuses initially, closes on
  Escape, returns focus; use shared Dialog pattern (`Dialog.svelte:35-48`,
  `ColorLegend.svelte:16-47`).
- Observed: `GuideDrawer.svelte:14-43` custom `role="dialog" aria-modal="true"`
  with no focus call, Tab trap, Escape handler, or focus restore; "Open the full
  guide" navigates without closing drawer.
- Root cause: custom modal implementation instead of shared dialog.
- Impact: keyboard/screen-reader users interact with obscured page, cannot
  Escape-close, lose focus context; guide remains over new screen.
- Dependencies: Implementation, Accessibility/Test Engineer.
- Effort: small.
- Options: A rebuild on shared Dialog/native `<dialog>`; B implement explicit
  focus trap/Escape/return and close before navigate.
- Recommendation: A.
- Verification: Playwright keyboard open/Tab/Escape/focus-return and full-guide
  navigation test.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-17 — Open-mode gateway DNS rebinding / missing Host and Origin validation

- Expected invariant: the default unauthenticated local gateway must not be
  reachable as a same-origin API by an arbitrary browser page; trust boundary is
  host/container network (`docs/architecture/security.md` §1-2).
- Observed: open-mode auth returns next immediately
  (`gateway/src/auth/middleware.rs:39-43`); router has no Host allowlist or
  Origin/Fetch-Metadata check (`server/routes.rs:117-138`); only loopback bind
  check exists (`config.rs:204-223`); contract header is public from `/version`
  (`contract_gate.rs:25-61`).
- Root cause: loopback binding used as sole gate without HTTP origin enforcement.
- Impact: a malicious page using DNS rebinding to 127.0.0.1 becomes same-origin,
  supplies contract/profile headers, and can read/mutate local data/runs/configs/
  simulations. (Requires browser DNS rebinding path; adds defense-in-depth.)
- Affected contracts/docs: security trust boundary, HTTP API.
- Dependencies: Security Reviewer, Implementation, Test Engineer.
- Effort: medium.
- Options: A allowlist Host (`localhost`, `127.0.0.1`, `[::1]`, configured public
  host) and reject cross-site Origin/Sec-Fetch-Site on mutations; B require local
  bearer token even in default open profile.
- Recommendation: A immediately; consider B if product accepts token requirement.
- Verification: gateway tests reject `Host: attacker.example:8080` and cross-site
  Origin on mutation; live curl with forged Host rejected.
- Links: [Plan P3](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-18 — Open-mode loopback guard trusts override variable

- Expected invariant: open mode must bind loopback; check must cover actual bind.
- Observed: `qr_gateway.rs:74-80` computes `public_bind` from
  `QR_AUTH_PUBLIC_BIND` falling back to `config.bind`, then validates only that
  string; `config.bind` from `QR_BIND` can be `0.0.0.0:8080`
  (`runtime/src/config.rs:515-524`). Same override weakens accounts HTTPS check
  (`gateway/src/config.rs:356-378`).
- Root cause: container host-port declaration trusted as actual bind.
- Impact: direct binary with override starts unauthenticated public listener and
  bypasses loopback/HTTPS validation.
- Dependencies: Security Reviewer, Implementation, Test Engineer.
- Effort: small.
- Options: A refuse non-loopback actual bind in open mode; B require verified
  container marker and fail closed when values disagree.
- Recommendation: A (container startup should use explicit safe bind).
- Verification: startup config test with actual `0.0.0.0:8080` + loopback
  override is rejected.
- Links: [Plan P3](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-19 — Global auth limits allow login/verification DoS

- Expected invariant: rate limits protect accounts without one unauthenticated
  actor denying all users; limits should not record/lock before identifier policy.
- Observed: request_login calls `record_request_if_allowed` before deciding
  allowed (`auth/routes.rs:67-88`); global limit default 60/min
  (`config.rs:157`); verify_login uses shared keys `verify:code:global` (60/min)
  and `verify:link:global` (600/min) before consuming login
  (`auth/routes.rs:252-274`); limiter is per-process fixed-window
  (`auth/limiter.rs:39-58`).
- Root cause: global buckets count attacker requests for unknown addresses and
  are shared across all users.
- Impact: unauthenticated client can exhaust global buckets with distinct
  addresses/tokens and make legitimate sign-in/verify return 429; multi-replica
  multiplies buckets/fragments limits.
- Dependencies: Security Reviewer, Implementation, Test Engineer.
- Effort: medium.
- Options: A source/identifier-scoped limits with separate high global backstop
  and check identifier before shared bucket; B move limiter to shared store;
  C per-address only (allows distributed abuse).
- Recommendation: A+B.
- Verification: fixture burst across 60 distinct unknown emails/invalid codes
  then fresh legitimate request succeeds; multi-replica consistency test.
- Links: [Plan P3](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-20 — Document-email claim ordering

- Expected invariant: idempotency and hourly cap bound duplicate work; report
  email claims before building attachments (`report_email.rs:136-155`).
- Observed: research/simulation send routes fetch and build PDF plan
  (`document_email.rs:388-399,431-433`) before `send_plan` calls
  `claim_email_limited` (`:436-462`).
- Root cause: claim placed in helper after plan construction.
- Impact: concurrent duplicate/rate-limited authenticated requests still fetch
  upstream comparison/review and render PDFs before returning `already_sent` or
  rate-limited; CPU/bandwidth amplification.
- Dependencies: Implementation, Test Engineer.
- Effort: small.
- Options: A fetch metadata, claim, then build plan (mark failed on build error);
  B pre-check rate before build (race remains); C document risk.
- Recommendation: A.
- Verification: concurrent counter-upstream test asserts one build; failed build
  records failure and retry works.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-21 — Identifier interpolation and raw error exposure

- Expected invariant: identifiers validated and never interpolated unencoded
  into paths; client errors stable without internal details
  (`docs/architecture/security.md:112-120`).
- Observed: `runtime/src/client.rs:366-376` builds
  `/internal/v1/configs/{config_id}` raw; model compute and run submit pass
  unrestricted `String` IDs (`model-service/src/routes/inputs.rs:142-145`,
  `evidence-service/src/routes/runs/submit.rs:58-60`); gateway report/notify
  handlers also interpolate raw `run_id` into evidence paths
  (`gateway/report_email.rs`, `gateway/notify.rs:303,343`). Raw store/service
  errors are returned via `failure(...error.to_string())` and `service_failure`
  (`gateway/server/http.rs:25-35`, `runtime/client/http.rs:245-251`,
  `gateway/server/probe.rs:139-147`).
- Root cause: unrestricted API strings used in URI formatting; internal errors
  forwarded directly.
- Impact: malformed IDs produce malformed/confused internal requests or 500s and
  leak internal hosts/URLs/DB details in responses or `/ready`.
- Dependencies: Security Reviewer, Implementation, Test Engineer.
- Effort: small.
- Options: A validate grammar and percent-encode every segment plus redact
  errors/internal URLs; B encode only (retains error leak).
- Recommendation: A.
- Verification: malformed config/run ID tests return stable code without internal
  URL; `/ready` sanitized; unit URI encoding tests.
- Links: [Plan P3](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-22 — Health report counters hardcoded zero

- Expected invariant: `HealthReport` exposes queue depth and worker count
  (`docs/manual/09-command-reference.md:22`); metrics collect real values
  (`runtime/src/metrics.rs`).
- Observed: `health.rs:102-103,172-173` always set `queue_depth: 0, workers: 0`;
  live `/ready` reported workers 0 while backtest concurrency=1 container healthy.
- Root cause: values never wired from metrics/worker state.
- Impact: clients show 0 jobs/0 workers during active load; operators cannot use
  health for backlog/worker observability.
- Dependencies: Implementation, Test Engineer, docs.
- Effort: small-medium.
- Options: A wire real aggregate metrics into services' readiness; B document as
  reserved and stop advertising counts.
- Recommendation: A.
- Verification: live `/ready` reports configured worker count and queue depth;
  unit tests for report fields.
- Links: [Plan P3](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-23 — Model event parameter edge cases

- Expected invariant: event detectors mirror upper/lower conditions and use
  configured thresholds; zero threshold must not invent direction.
- Observed: `events/extended/levels.rs:139-165` uses `config.candle_wick()` for
  upper wick but literal `0.6` for lower wick; `events/session.rs:137-143`
  computes sign as `if extension > 0.0 {1} else {-1}` when
  `abs(extension) >= threshold`; `sessions.rs:126-130` accepts threshold `0.0`.
  For flat extension 0.0 the sign is -1 and a bearish
  `signal.opening_range_extension` event is emitted.
- Root cause: hardcoded mirror constant and missing zero/negative branch.
- Impact: non-default `model.candle.wick` configurations produce asymmetric
  events; zero-threshold configuration emits false bearish signals inside range.
- Dependencies: Quant Developer, Quant Validator.
- Effort: small.
- Options: A use config value and explicit positive/negative/zero sign; B reject
  zero threshold (contract change).
- Recommendation: A.
- Verification: table tests for wick 0.8 lower ratio 0.7/0.85; threshold 0.0
  flat/positive/negative closes; goldens updated deliberately.
- Links: [Plan P2](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-24 — `max_drawdown_duration_days` off-by-one for open drawdown

- Expected invariant: metric dictionary defines "longest run of dates with
  drawdown > 0" (`docs/manual/21-metric-dictionary.md:138`).
- Observed: `research/src/analysis/statistics.rs:199-215` returns
  `last.date - start.date` when equity ends underwater, counting intervals not
  inclusive dates (three underwater dates → 2.0).
- Root cause: open run uses interval arithmetic while closed run uses recovery
  boundary.
- Impact: downside metric under-reports duration whenever a run ends underwater;
  analytics/golden comparisons disagree with dictionary.
- Dependencies: Quant Developer, Test Engineer.
- Effort: small.
- Options: A count distinct consecutive underwater dates inclusively; B adjust
  only open-run formula.
- Recommendation: A.
- Verification: unit/golden tests: 3 underwater dates no recovery → 3.0; 2
  underwater + recovery → 2.0; existing metric fixtures updated deliberately.
- Links: [Plan P2](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-25 — Per-event causality/determinism evidence incomplete

- Expected invariant: every active indicator and event has causality,
  determinism, golden, edge tests (`AGENTS.md` §4; model-layer test requirement).
- Observed: generated `docs/model/2026-11-06/event-verification.md` has 93 of
  174 event rows with `◐` family-level marks for both Causality and Determinism
  (e.g., `level.vwap_*`, `signal.strength_change`, `signal.pattern_*`).
- Root cause: verification matrix populated from family-level tests.
- Impact: per-event look-ahead or nondeterminism can regress without a failing
  event-specific guard.
- Dependencies: Quant Developer, Test Engineer, Quant Validator.
- Effort: medium-large.
- Options: A add parameterized per-event prefix/repeated/reordered tests and
  golden fixtures for 93 events; B explicitly narrow the contract (human
  decision, not recommended).
- Recommendation: A; schedule as bounded test engineering work, prioritising
  strategy-readable signal/context events.
- Verification: verification matrix shows per-event evidence for every active
  event; governance/test assertion rejects family-only rows.
- Links: [Plan P2](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-26 — Library `expect`/`panic!` violations

- Expected invariant: library code returns `Result`; no `unwrap`/`expect`/
  panic on invalid input (`AGENTS.md` §3).
- Observed: `quantrule-document/src/pdf.rs:161` uses
  `NonZeroU16::new(1).expect("heading level")`; `quantrule-deploy/src/render/yaml.rs:64-70`
  panics in public `Yaml::with` on non-mapping; `governance/checks/structure.rs:126-137`
  only reports a count.
- Root cause: no failing convention checker; constant unwrap/panic API.
- Impact: convention violation and panic path; regression not blocked.
- Dependencies: Implementation, Test Engineer.
- Effort: small.
- Options: A replace expect with infallible construction and make YAML builder
  return Result or private invariant; B add failing non-test source checker with
  narrow allowlist.
- Recommendation: A+B.
- Verification: grep/AST checker clean; clippy/test pass.
- Links: [Plan P4](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-27 — Immediate erase cleanup race with re-created content

- Expected invariant: cleanup must not delete derived objects owned by a live
  re-created record; background sweeps check ownership under guards
  (`simulation-service/src/retention.rs:26-73`,
  `data-service/src/object_deletions.rs:55-85`).
- Observed: simulation erase route deletes `receipt.object_keys` then marks
  complete without rechecking `simulation.runs` existence
  (`routes/runs.rs:131-164`); deterministic `simulation_id` can be re-created
  (`:466-478`). Data erase route removes ladder cache after source erase without
  rechecking dataset existence under source+ladder guards
  (`data-service/src/routes/datasets.rs:480-519`).
- Root cause: request-path cleanup omits sweep's ownership checks.
- Impact: narrow race deletes live run mark mirrors/ladder cache; DB remains
  authoritative and caches heal, so impact is temporary inconsistency/extra work.
- Dependencies: Services/Infrastructure, Implementation, Test Engineer.
- Effort: small-medium.
- Options: A repeat ownership check under guards or defer deletion to sweep;
  B remove immediate deletion entirely.
- Recommendation: A (defer to sweep where acceptable).
- Verification: concurrent erase/re-create test asserts derived objects survive;
  existing retention tests pass.
- Links: [Plan P5](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-28 — Advisory gate release cancellation/lock leak

- Expected invariant: session advisory lock is released or connection closed on
  every error/cancellation path (`runtime/src/adapters/postgres.rs:142-155`).
- Observed: `AdvisoryGateGuard::release` takes `PoolConnection` out before
  awaiting unlock (`:317-333`); cancellation/error drops it back to pool without
  `close_on_drop`. `Drop` spawns unlock and ignores result without closing on
  failure (`:336-349`). Currently production routes mostly rely on Drop; explicit
  release exercised by memory test.
- Root cause: non-cancel-safe ownership transfer and missing close fallback.
- Impact: latent leaked advisory lock on pooled session can block other replicas/
  checkouts; severity limited because explicit path not broadly used.
- Dependencies: Services/Infrastructure, Implementation, Test Engineer.
- Effort: small.
- Options: A borrow/close_on_drop before await and close session on Drop unlock
  failure; B remove explicit release API.
- Recommendation: A.
- Verification: Postgres test cancels release mid-await/injects unlock failure;
  second acquisition succeeds.
- Links: [Plan P5](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-29 — Client state/validation/contract drift bundle

- Expected invariant: URL-backed UI state reacts to route changes; limit
  validation matches shell/contract bounds; client reads only contract fields and
  renders unknown codes as `unknown(<code>)` (`docs/architecture/client.md:93-97`).
- Observed:
  - `HelpPanel.svelte:107-108`, `WorkbenchPanel.svelte:14-15`,
    `RunsPanel.svelte:82-95`, `ResearchRunList.svelte:51-66` read query once at
    mount and do not react to `route()` changes (palette/Back/Forward stale).
  - `HistoryPanel.svelte:312-325`, `history.ts:93-169`,
    `SimulationRunsPanel.svelte:126-128,256-269` send raw limits; negative
    dataset limit reaches `slice(0, -N)` dropping rows; shell rejects limits
    outside 1..200 (`shell/command/parse/mod.rs:703-715`).
  - `ProgrammePanel.svelte:123-140` falls back to capped `links.runs.length` for
    `iterations_used` despite API comment forbidding inference
    (`quantrule-api/src/programme.rs:51-60`); also reads undeclared aliases
    `costs`, `correction`, cell state (`ProgrammePanel.svelte:21-77`).
  - Unknown label fallback is bare `"unknown"` in shell generated table
    (`shell/src/output/labels_generated.rs`), `coverage N`/`side N`/`reason N`
    in ELPM panel (`ElpmReportPanel.svelte:54-66`), `unknown(${value})` in
    simulation meta (`SimulationMetaPanel.svelte:57-65`), contrary to docs.
- Root cause: per-component local state/validators/fallbacks instead of shared
  contract-derived helpers.
- Impact: stale navigation/filter state, browser/shell limit divergence and
  wrong dataset rows for invalid input, misleading programme budget counts,
  inconsistent unknown labels.
- Dependencies: Implementation, Test Engineer, Clients parity.
- Effort: medium.
- Options: A derive/effect-sync route state and reuse shared limit helper; B
  remove/contract-back programme aliases and require field; C one generated
  unknown-code formatter; D all of A-C.
- Recommendation: A+B+C.
- Verification: Playwright Back/Forward/palette, limit boundary matrix, programme
  cap/missing-field, and label parity tests.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-30 — Client performance/cache and test-fixture gaps

- Expected invariant: browser summary list uses server summary fields; panels
  refresh deterministically; e2e fixtures exercise rendered charts; cold deep
  links do not duplicate requests.
- Observed:
  - `simulation.svelte.ts:8-11,74-117,147-163` issues one detail GET per
    simulation row to synthesize `decision`/`created_at` columns absent from
    `SimulationSummary` (contract/server list).
  - `SimulationMetaPanel.svelte:28-49` reloads only on `simId`/`origin`, not mark
    mutations, and has no request-generation guard; parent refreshes only
    run/marks/review (`SimulationRunDetail.svelte:311-320,387`).
  - `apps/web/e2e/portfolio-stage.e2e.ts:33` uses `date,equity` fixture while
    `PortfolioEquityChart.svelte:139-146` requires six columns; chart error path
    only is tested.
  - `ResearchPanel.svelte:138-151` plus `recordRoute.svelte.ts:37-50` both open
    record on cold link, causing duplicate detail GET.
- Root cause: missing server fields, missing invalidation token, stale fixture,
  duplicate mount path.
- Impact: extra requests/latency, stale meta after marks, chart rendering not
  covered, duplicate GET.
- Dependencies: Implementation, Test Engineer.
- Effort: small-medium.
- Options: A add summary fields or remove extra columns; B pass marks revision
  and generation guard; C fix fixture/assert chart; D remove duplicate mount
  select.
- Recommendation: A+B+C+D.
- Verification: request-count tests (one list GET, one research GET), meta
  refresh/race test, portfolio SVG assertion.
- Links: [Plan P6](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-31 — Minor auth/secret hardening bundle

- Expected invariant: file-bearing secrets and mail spools are owner-only from
  creation; public probes are bounded; configured secret files meet documented
  mode constraints (`docs/architecture/security.md:126-129`).
- Observed:
  - `gateway/src/auth/mailer.rs:212-247` creates mail dir/`.eml` with default
    modes, ignores chmod errors, and chmods 0600 only after writing link token/code.
  - `/ready` unauthenticated (`gateway/server/routes.rs:33-35`,
    `auth/middleware.rs:21-31`) sequentially fans out to upstream `/ready` and
    registered DB/object/queue checks per request (`probe.rs:27-52`,
    `runtime/health.rs:113-122,140-176`) with no cache/rate limit.
  - `runtime/src/config/secret.rs:75-79,130-149` reads arbitrary permissions;
    no mode/owner validation.
- Root cause: post-write chmod/ignored errors; expensive readiness public without
  coalescing; content-only secret reader.
- Impact: brief token exposure or failed partial file; unauthenticated probe
  amplification; misconfigured secret file silently accepted.
- Dependencies: Security Reviewer, Implementation, Test Engineer.
- Effort: small-medium.
- Options: A create mail dir/file with explicit 0700/0600 at open and propagate
  errors; B cache/coalesce or authenticate detailed `/ready`; C validate secret
  file mode/ownership on Unix.
- Recommendation: A+B+C.
- Verification: umask/chmod-failure mail test; `/ready` burst probe-count test;
  mode-0644 secret startup refusal.
- Links: [Plan P3](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-32 — Release/status record drift bundle

- Observed instances:
  - `README.md:36-39` says migrations `0043`–`0045` belong to the release;
    `docs/releases/2026-12-23/v2.5.2.md:43` says no new migration and `0043`–`0044`
    are current; `0045` was added after the `v2.5.2` tag.
  - `docs/workflows/improvement-workflow.md:5-7`, `docs/workflows/README.md:57`,
    `docs/roles/2026-10-30/improvement-workflow-roles.md:5`,
    `docs/config/2026-11-25/research-readiness.md:22` say no tiered run used v3;
    `docs/improvement/programmes.md:55-61` records 15 v3 strategy records
    submitted. `docs/workflows/run-contract.md:5-7,47` still calls landed
    research commands a `#857` deliverable.
  - `docs/roles/2026-10-30/improvement-workflow-roles.md:51-55` defines current
    outputs as retired `data/improvement/<date>/<run-id>/` folders and regenerated
    indexes, contradicting AGENTS/recordkeeping v3 ledger.
  - `docs/workflows/full-run.md:163,203` and `run-contract.md:273-278` say three
    seeded model baselines; migration `0044` seeds `MODEL-2026-12-15-01` and
    live `quantrule baseline list` returns `baselines: 4`.
  - Commit `5015bff4` (passwordless sign-in/Account hub UX) has no `CHANGELOG.md`
    entry; Unreleased client bullet does not mention it.
- Root cause: status/release docs not reconciled after v3 usage, migration 0044/45,
  role reset, and UX merge.
- Impact: wrong release migration attribution, false workflow history, agents
  pointed at retired v2 outputs, wrong verification baseline count, incomplete
  release history.
- Dependencies: Documentation/Release/Operations.
- Effort: small.
- Options: A reconcile all current statements and add Unreleased changelog entry;
  B add governance consistency checks for seed/release/status references.
- Recommendation: A+B.
- Verification: greps for stale statements empty; fresh-ledger baseline count
  test; changelog entry present; checkers pass.
- Links: [Plan P4](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-33 — Command/API/architecture reference drift bundle

- Observed instances:
  - `docs/architecture/history-retention.md:125-128` lists
    `history list --kind ...|config]` and `--older-than`; actual contract/help
    supports five kinds and no `--older-than` (`contracts/client-surface.json`,
    shell `help`, command reference).
  - `docs/architecture/http-api-extensions.md:11-30` omits
    `GET /simulation/runs/{id}/review` registered in
    `simulation-service/src/routes/mod.rs:42-86`; `docs/architecture/module-map.md:48`
    says thirteen routes while 15 paths are registered.
  - `docs/port-parity/README.md:7,21-34` cites superseded ADR-13 and lists three
    tiers, while ADR `five-test-tiers` defines five and AGENTS §4 requires five.
  - `docs/adr/README.md` has 32 rows while `docs/adr/*/*.md` has 67 ADR files;
    current decisions including ADR-2026-11-12-01 are unindexed.
- Root cause: references not generated/checked; index maintained manually.
- Impact: unsupported commands/routes and missing decisions; docs are not a
  reliable contract lookup.
- Dependencies: Documentation, Governance tooling.
- Effort: small-medium.
- Options: A correct docs and complete ADR index; B derive/check endpoints,
  command examples, ADR index against source.
- Recommendation: A+B.
- Verification: command example checker over architecture/manual; route count
  test; ADR completeness check.
- Links: [Plan P4](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-34 — Operational workflow docs drift and gate contradiction

- Observed instances:
  - `docs/workflows/release-operations.md:5,17,27,92,97` lists retired
    source-fetch failures and output root; `docs/workflows/data-lifecycle.md:99-101`
    says "The shell performs source access", contradicting AGENTS §2
    ("Source access belongs to the data service") and deprecation record
    (`docs/workflows/deprecation-retirement.md:157`).
  - `docs/workflows/change-scope.md:135-138` says Bun checks are not part of
    `tools/gate.sh`; `tools/gate.sh:62-79` runs `bun install`, `bun run check`,
    `bun test`, and `bun run build` in full mode.
- Root cause: workflow contracts not updated after source-fetch retirement and
  full-gate web-check addition; legacy checker whole-file allowlist hides terms.
- Impact: agents follow retired workflows or skip/expect wrong gate checks.
- Dependencies: Documentation/Governance.
- Effort: small.
- Options: A update workflows and gate section; B replace whole-file legacy
  allowlist with line-scoped exceptions and add negative fixtures.
- Recommendation: A+B.
- Verification: `rg` shows no retired terms in current workflow docs; docs
  match `tools/gate.sh`; governance checks pass.
- Links: [Plan P4](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

### AUD-2026-12-24-35 — Governance checker coverage gaps (observation)

- Observed: command example checking covers only some current docs and
  `quantrule `-prefixed lines (`checks/command_surface.rs:481-502`,
  `usage.rs`), missing architecture/manual examples; legacy tokens/allowlist omit
  source fetch/output root (`legacy.rs:25-35,72-85`); doc-length skips
  `docs/registry/indicators.md` and other living docs; execution-plan check only
  requires AI log file existence; structure reports but does not fail non-test
  library panic/expect; py-guard scan roots omit root tests/config. No active
  check ensures model identity/registry revision moves when model goldens change
  or that tutorial/full-run digest references agree.
- Impact: several confirmed drifts above pass `qr-governance check --all`.
- Options: A add targeted checkers/fixtures for each class; B rely on manual
  review (not durable).
- Recommendation: A, prioritized by the finding classes above.
- Verification: negative fixture per gap; `qr-governance check --all` passes on
  corrected tree.
- Links: [Plan P4](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md).

## Unconfirmed hypotheses and unexamined areas

- Engine review left six hypotheses unconfirmed (divergence RSI window
  truncation above default lookback; measured-move target hit on revised target;
  weekly return epoch anchor; periods-per-year off-by-one; `date_to_epoch` silent
  fallback; outlier sensitivity naming); they are not findings until reproduced.
- Client review left a profile-switch dataset race and palette focus-target
  behavior as hypotheses; no browser runtime was executed in that pass.
- No external penetration test, HA/multi-host lab run, accounts-stack browser
  E2E, or exhaustive formula review of all 87 indicators/174 events.
- The first fresh-project `make up` attempt failed once at `db-bootstrap`
  (stale password volume in the host default project) and once after that at a
  transient RabbitMQ `.erlang.cookie: eacces` startup before a retry succeeded on
  the isolated project; this is recorded as an environment observation in the
  [verification report](../../reports/2026-12-24/e2e-verification-2026-12-24.md),
  not as a confirmed product defect (disposable RabbitMQ image startup succeeded
  independently).

## Audit status update

All 35 findings were code-read/reproduced by the Planner pass and are `Triaged`.
The companion proposed execution plan groups them into ordered remediation
phases; no finding is `Planned` and no fix issue or PR exists until the human
approves the plan.



## Remediation status update — 2026-12-24

Implementation of the approved remediation plan is committed on branch
`fix/whole-project-audit-remediation` as `6a041185` (worktree
`/home/zantgo/Proyectos/quant-rule--audit-2026-12-24`, based on `5c082a7b`).
The audit records are committed on `docs/audit-whole-project-2026-12-24` as
`cd4288a1` and `98e5fd76`. No push, PR, merge, issue creation, or release action
has been performed.

- **AUD-2026-12-24-02 through -35:** fix and regression tests are present in the
  working tree; table status is `Verified` by the sequential Improvement Verifier
  record `docs/reports/2026-12-24/whole-project-audit-improvement-verifier.md`.
- **AUD-2026-12-24-01:** `Verified` under the approved D1 recommendation: the
  corrected implementation is frozen as `model:price-core@2026-12-24`, registry
  `2026-12-24.1` bumps the changed indicator/event implementation revisions,
  configs and goldens were updated, and `MODEL-2026-12-24-01` supersedes
  `MODEL-2026-12-15-01` for the revalidated magnitude claim set. The decision
  records the human instruction `aproved proceed with your recomendation`,
  the revalidation is in `docs/reports/2026-12-24/model-baseline-revalidation.md`,
  and the sequential Quant Validator record is
  `docs/reports/2026-12-24/whole-project-audit-quant-validator.md`.
- **AUD-2026-12-24-09:** `Verified` with Option A: the v3 renderer bundles the
  read-only repository `config/` tree as `quantrule_config_bundle`; the data
  entrypoint unpacks it to `/srv/config`, and the render/bootstrap tests assert
  the mount and create path.
- **AUD-2026-12-24-06 / D2:** tutorial and full-run reference digest/size remain
  the reproduced 2026-12-24 values (canonical digest unchanged by the model
  edition and config-bundle changes); the tutorial run ids/image digest are
  updated to the rebuilt verification stack. Human acceptance of that reference
  is recorded by the same instruction.
- **AUD-2026-12-24-08 / D4:** percent-decode validation and bootstrap path
  implemented per recommendation, approved by the human instruction.
- **AUD-2026-12-24-17 / D3:** Host/same-origin allowlist implemented without a
  token requirement, approved by the human instruction.

Verification evidence observed on the working tree after the D1/AUD-09
follow-up: `tools/gate.sh` exited 0 with `gate passed: full` (5,113 Rust tests
passed, 67 ignored, 0 failed; 376 Bun tests passed; Svelte check 0 errors/0
warnings; rustdoc clean; governance checkers 47/47 with `governance check ok`);
Chromium Playwright 243 passed and 2 opt-in accounts tests skipped in the main
run, then 2/2 accounts live tests passed against the rebuilt accounts stack;
accounts smoke 17/17; composed tier passed queue isolation, quorum/DLQ, 20
Postgres targets (including migration 0046), and v4/v5 parity
(`sha256:91a7aee3…` and `sha256:adfe547a…`). The v3 config bundle is covered by
render bootstrap/stack fixtures and entrypoint extraction tests; the live
v3/multi-host lab was not run and remains unverified. The sequential AI Quant Validator
record is `docs/reports/2026-12-24/whole-project-audit-quant-validator.md`.
These are sequential AI role passes, not independent human review or sign-off; closure is recorded in `docs/reports/2026-12-24/whole-project-audit-improvement-verifier.md`.
