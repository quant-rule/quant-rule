# Whole-Project Independent Audit

- Date: 2026-12-12 (UTC)
- Status: Published
- Baseline: `02cdfed05992783187005d346e1d3ce6f86d57d1` on `main`; working tree clean
- Scope: the whole repository — data, model, backtest, application service, seven
  services, shell, browser client, contracts, governance, documentation, and
  deployment assets
- Method: read-only inspection, the full workspace gate, targeted source
  reading, and standalone reproductions outside the repository. Prior audit
  documents were deliberately not read; this run is independent.
- Finding IDs start at `AUD-2026-12-12-101` to keep them distinct from any
  earlier same-day record.

## Baseline checks

| Check | Observed result |
|---|---|
| `tools/gate.sh` | exit `0`; `gate passed: full with CARGO_TARGET_DIR=.../target/gate` |
| `cargo fmt --all -- --check` | passed (inside the full gate) |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed (inside the full gate) |
| `cargo test --workspace --no-fail-fast` | passed (inside the full gate) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | passed (inside the full gate) |
| `qr-governance check --all` | passed (inside the full gate) |
| `bun run check`, `bun test`, `bun run build` | 0 Svelte errors; 330 tests pass; build pass |
| Working tree | clean at the baseline; no tracked `.py`, `.pyc`, or `__pycache__` files |

The local gate does not start the Compose stack, the multi-host profile, or the
HA lab; those tiers remain unverified by this audit.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-12-101 | Critical | analytics | Analysis metrics diverge from the published metric dictionary; the trade-statistics basis is inconsistent and some annualization, outlier, and regime formulas are wrong | `crates/quantrule-research/src/analysis/metrics_cost_statistics.rs:272-320,720-790`; `crates/quantrule-research/src/analysis/metrics_helpers.rs:190-207,290-305`; `docs/manual/21-metric-dictionary.md:70,79,120-134,152-192`; reproduction below | `run analysis`, `run charts` Monte Carlo, and the analysis JSON report can publish numbers that are not the documented metrics; a compounding account's trade statistics are biased | A: implement the dictionary formulas and add exact metric tests; B: change the dictionary to the implemented account-level definitions; C: publish both definitions as separate metric groups | A | Unit/golden tests with entry equity differing from starting cash; one-trade CI/p-value test; exact alpha, return-to-volatility, outlier, and regime expectations; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-102 | Major | identity | Current run configs may omit `model_id`, so run, stage, report, and model-bundle records carry the sentinels `none`/`unknown` instead of a model identity | `crates/quantrule-app/src/config/run.rs:319-353,628-630,681-692`; `crates/quantrule-evidence-service/src/routes/runs/model.rs:3-13`; `crates/quantrule-model-service/src/bundle.rs:166-169`; `crates/quantrule-app/src/artifact/render_report/provenance.rs:52`; `crates/quantrule-app/src/artifact/render_report/json.rs:31,66`; `docs/architecture/identity-and-naming.md:65,95` | A run can be recorded and reported without a model edition; `model_version` is not an identity; the run ID embeds a sentinel; an omitted `model_id` also skips the model-artifact identity comparison | A: require `model_id` for current v3/v4/v5 configs; B: derive it from the model artifact and require one; C: allow absence only for legacy v3 and record an explicit unavailable reason | A, with C for legacy | A config without `model_id` is rejected at upload and submit; every current run/stage/report/bundle carries a `model:` identity; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-103 | Major | identity | A v5 strategy pack has no strategy identity, so a v5 run record cannot name the strategy edition required by the identity contract | `crates/quantrule-app/src/pack/strategy.rs:59-63,186-190`; `crates/quantrule-app/src/stages/strategy/artifacts.rs:30,122-123,188`; `docs/architecture/identity-and-naming.md:95`; `docs/config/2026-11-22/research-artifact-packs.md:30` | Strategy traceability relies on a content hash and a human label; the run record cannot state `strategy:<line>@<date>`; the identity contract and the pack design disagree | A: add a validated strategy `id` to the pack payload and record it; B: amend the ADR to define the pack content id as the v5 strategy identity; C: require the pack `name` to be a valid identity and validate it | A (or a human-recorded B if pack identity is the intended v5 design) | A pack with an invalid/missing strategy identity is rejected; strategy summary/provenance carries the identity; exact test; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-104 | Minor | docs / governance | The doc-length checker does not enforce the current caps on `docs/config`, `docs/design.md`, or current documents in pre-cutoff folders, and several current documents exceed the reference cap | `crates/quantrule-governance/src/checks/doc_length.rs:28-64`; `wc -l`: `docs/config/2026-11-22/deploy-v3.md` 332, `research-artifact-packs.md` 333, `docs/config/2026-11-24/backup-restore.md` 342, `docs/design.md` 331, `docs/config/2026-11-06/engine-artifacts.md` 518 (current, updated 2026-11-16) | The gate can pass while current documents exceed the written cap; the AGENTS claim that the checker enforces the caps is false for these kinds | A: extend the checker to the missing kinds and status/update dates, then trim the over-cap documents; B: narrow the written cap scope; C: accept the violations as a recorded exception | A | A seeded over-cap file under `docs/config` fails the checker; current over-cap files are trimmed or recorded; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-105 | Minor | docs | Current release/status claims contradict the release index, and the current-release checker does not scan the changelog or the release descriptions | `CHANGELOG.md:16` (“current tag is `v2.0.4`”); `docs/architecture/README.md:55` (calls `v2.0.7` the release CVE closure), `:56` (“`2.0.6` is the current released section”); `README.md:8-10` (calls `v2.0.7` the workstation verification patch); `docs/releases/README.md:104` (`v2.0.7` CLI/checklist, `v2.0.6` workstation verification); `crates/quantrule-governance/src/checks/current_release.rs:43-57` omits `CHANGELOG.md` and only compares version digits | Readers cannot trust the current tag or the description of the latest release from the primary status surfaces | A: update the three stale statements to `v2.0.7` CLI/checklist and `2.0.7` changelog; B: add the changelog and the release description to the current-release check; C: remove duplicated release status from the indexes | A + B | `grep` status claims match `docs/releases/README.md`; the checker fails on a stale changelog/description; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-106 | Minor | docs / contracts | The HTTP API reference omits implemented analysis/chart routes, two public rustdoc comments misstate `model_version`, and the prohibition on clock-dependent payloads contradicts the run summary/detail contract | `docs/architecture/http-api.md:42` omits `/runs/{id}/analysis`, `/runs/{id}/charts/{chart}`, `/runs/{id}/charts.zip`; implemented at `crates/quantrule-gateway/src/server/routes.rs:50-53` and documented in `docs/architecture/command-surface.md:87-88`; `crates/quantrule-api/src/run.rs:209` and `crates/quantrule-service-api/src/stage.rs:352` call `model_version` a registry version; `crates/quantrule-service-api/src/storage.rs:138-142` and `docs/architecture/identity-and-naming.md:65` say model identity; `docs/architecture/http-api.md:198` forbids a clock-dependent payload while `RunSummary`/`RunDetail` publish `submitted_at` and `elapsed_ms` (`crates/quantrule-api/src/run.rs:224-260`) | A client implementer misses supported reads, gets the wrong identity semantics, and cannot tell whether control-plane timestamps are permitted | A: add the routes, correct the comments, and state the control-plane time exception; B: mark the HTTP table non-exhaustive and add rustdoc identity examples; C: generate all three from the contract | A | Route/doc checker; `cargo doc -D warnings`; exact route-table comparison; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-107 | Minor | config / validation | A config can be catalogued valid and accepted for submission when a strategy context or condition timeframe is outside the run's `model_timeframes`; the failure happens later in the worker | `crates/quantrule-app/src/config/run.rs:423-454` checks strategy context only against the data ladder; `crates/quantrule-app/src/stages/strategy/context.rs:68-104` performs the model-ladder check at run time; called at `crates/quantrule-app/src/stages/backtest.rs:221-224`; `docs/config/2026-11-06/strategy-config.md:72` requires the timeframe to be published by the model bundle | The config catalog reports `valid: true`, `run submit` returns `202`, and the worker later fails with `StrategyContextError`; the run slot is consumed and the user gets a late, avoidable failure | A: validate the strategy context/condition timeframes against `model_timeframes` during config load/upload; B: repeat the check at submit and return `400 run.invalid`; C: document the late failure | A | A config fixture with `model_timeframes: ["5m"]` and strategy context `["15m"]` is rejected at upload; valid fixtures still pass; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-108 | Major | model / events | Several registered events encode the same underlying occurrence and are all appended to the model batch; the cross-code occurrence check does not detect them | `crates/quantrule-model/src/events/extended/levels.rs:52-78,114-140,149-226`; `crates/quantrule-model/src/events/extended/signals.rs:148-174,217-243`; `crates/quantrule-model/src/events/session.rs:295-374`; fixtures `extended_events_golden.csv:211,215,1306-1310,522-523`, `session_events_golden.csv:13-14`; check `tests/event_validation.rs:248-283` includes `event_code` in its key | A strategy snapshot can contain two records for one band/structure/session occurrence; a strategy or condition that names both counts it twice, contrary to “one underlying occurrence is never emitted twice” and “a correlated event is not a second vote”; counts and event CSVs are inflated | A: remove one side of each exact duplicate pair or give each a distinct condition; B: add a cross-code uniqueness check keyed by `(source, occurred, available, direction, reference)`; C: declare the pairs aliases in the registry and forbid a strategy from naming both | A, with B as the guard | A duplicate-free golden fixture; a seeded duplicate fails the cross-code check; strategy input boundary test; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-109 | Major | model / events | ATR presence gates events whose registry definitions and availability do not require ATR | `crates/quantrule-model/src/events/extended/vwap.rs:17-22`; `crates/quantrule-model/src/events/extended/profile.rs:16-21`; `crates/quantrule-model/src/events/extended/signals.rs:367-429`; `crates/quantrule-model/src/events/extended/levels.rs:81-140`; `crates/quantrule-model/src/events/session.rs:249-255`; registry formulas/availability in `docs/registry/indicators.json` for VWAP, profile, candle-anatomy, Donchian, and opening-range events | VWAP crosses, profile value-area breaks, doji/marubozu, Donchian level breaks, and opening-range breaks silently disappear on early bars or when ATR is disabled; `level.donchian_break` disappears while `signal.donchian_breakout` remains | A: split each detector into ATR-dependent and ATR-free sections; B: add ATR-absent tests for every listed event; C: if ATR is intentionally required, update registry formulas/availability | A + B | ATR-absent fixture publishes the listed ATR-free events; or the registry is corrected; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-110 | Major | model / events / strategy | Session and panel events are computed only in `SpecRun`, not in the base `TimeframeModel`, so a coupled strategy cannot read 24 registered signal/context events | `crates/quantrule-model/src/timeframe.rs:120-137,275-310,498-507`; `crates/quantrule-backtest/src/strategy/event_input.rs:187-200`; `crates/quantrule-model-service/src/routes.rs:482-496`; `crates/quantrule-model/src/spec/v2.rs:487-520`; registry roles for session/panel codes 86-91, 126-138, 141-145 | A coupled run using a registered session/panel event sees an empty event set, while a spec bundle can contain it; the same strategy can behave differently between coupled and staged/spec execution, and the price-core claim that a strategy may read any published signal/context event is false for these families | A: add session/panel inputs to the base model when configured; B: merge a spec run’s session/panel batches into the strategy input and add a coupled-vs-staged parity test; C: mark the families spec-only and change their registry roles/availability | A or B, with C if spec-only is intended | A coupled run with a configured session/panel event receives it; parity test; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-111 | Minor | model / readings | Several smaller model reading/event contracts diverge from the registry or module docs | MACD slope zero guard `crates/quantrule-model/src/events/signal.rs:394-399` vs registry formula; null readings have no unavailable reason (`docs/model/2026-12-12/price-core.md:137`, `readings/series.rs`, `timeframe.rs:31-52`); panel leader has no `lead_lag` (`panel.rs:210-217`); `co_movement` publishes partial windows (`panel.rs:183-199`); absorption event names VWAP even when POC is nearer (`events/extended/participation.rs:145-158`); inert config fields and hardcoded thresholds (`readings/extended.rs:76-82,121-126`; `events/extended/signals.rs:367-429,488-531`; `events/extended/flow.rs:93-118`); `level_strength` formula 0.2 vs parameter/code 0.25 (`docs/registry/indicators.json:944-950,5925-5929`; `readings/extended.rs:118`); `direction_changes` skips zero deltas (`readings/extended/anatomy.rs:140-155`); drawdown `else if` drops the `-2` crossing (`events/extended/signals.rs:641-666`); `ModelSpecV2::validate` skips condition validation (`spec/v2.rs:388-390,645-705`); unregistered kernel constants and ADX min mismatch (`kernel.rs:14-26`; `progression/mod.rs:518`; `readings/mod.rs:182`; registry `5403-5408`) | Each is an edge-case contract drift; together they make the model registry an incomplete description of the engine and can change an event set on flat, ATR-absent, partial-window, or leader-instrument cases | A: fix the formulas/guards and add boundary tests; B: narrow the registry/docs where the implementation is intentional; C: split into separate remediation issues and verify each | A + C | One exact test per sub-item; registry rejects an unreferenced behavior-affecting constant; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-112 | Minor | model / tests | The model verification evidence is weaker than the manifest claims: duplicate-occurrence key includes `event_code`, and extended/session/panel goldens are implementation-generated | `crates/quantrule-model/tests/event_validation.rs:248-283`; generated fixtures `extended_events_golden.csv`, `session_events_golden.csv`, `panel_readings_golden.csv`, `extended_readings_golden.csv`; row-level `no_double_count`/`golden` claims in `docs/registry/verification.json` | Exact duplicate pairs, panel leader omissions, and formula errors are baked into “golden” fixtures and pass the suite; the verification matrix overstates independent proof | A: add an independent cross-code occurrence test and at least one formula-derived value per family; B: mark generated fixtures as regression locks and stop claiming independent golden evidence; C: add a mutation test that changes a formula and fails the golden | A | A seeded duplicate/formula mutation fails the suite; verification rows name the right evidence class; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-113 | Major | shell / profile | The shell help advertises `QUANTRULE_PROFILE`, but session resolution ignores it and silently falls back to the stored/default profile | `crates/quantrule-shell/src/command/help.rs:194-198`; `crates/quantrule-shell/src/session.rs:44-80,85-110`; `crates/quantrule-shell/src/profile.rs:35-70`; observed `QUANTRULE_PROFILE=alpha ... profile list` printed the stored profile | An agent that selects a profile through the advertised environment variable can operate on a different profile without noticing; every command's profile scope is wrong | A: implement `QUANTRULE_PROFILE` with documented precedence (flag, environment, stored, default) and test it; B: remove it from help and document the flag/stored-only rule; C: reject the variable to avoid a silent fallback | A | A shell test proves the precedence for flag/env/stored/default; help and docs agree; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-114 | Major | shell / platform | Profile and session storage fail on a standard Windows shell because `HOME` is not set and no `USERPROFILE` fallback exists | `crates/quantrule-shell/src/profile.rs:18-33`; `crates/quantrule-shell/src/session.rs:139,154,173`; `docs/architecture/client.md:128-137` claims Windows support; observed `env -u HOME -u QUANTRULE_HOME USERPROFILE=... profile use default` fails with “set QUANTRULE_HOME or HOME” | A supported Windows CLI cannot store a default profile or session in PowerShell; accounts/profile workflows fail unless the operator sets a non-standard variable | A: resolve `QUANTRULE_HOME`, then `USERPROFILE`, then `HOMEDRIVE`+`HOMEPATH`; B: make `QUANTRULE_HOME` mandatory and update the platform claim; C: add a Windows-host test | A | A Windows host/test proves profile and session storage without `HOME`; docs match; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-115 | Major | contracts / browser | The client contract declares only `GET /runs/{id}/charts.zip`, while the browser fetches the chart manifest and individual SVG routes that exist only in the gateway route table | `contracts/client-surface.json` `run.charts` ops (only `/charts.zip`); `apps/web/src/lib/RunChartsPanel.svelte:27,54`; `apps/web/src/lib/DashboardCharts.svelte:30,35`; `crates/quantrule-gateway/src/server/routes.rs:51-53`; conformance/checkers do not scan browser route literals | The contract is not the route source; an uncontracted browser dependency can break without a governance failure, and the browser/CLI contract surfaces disagree | A: add manifest and per-chart ops to the contract and regenerate; B: make the browser use only the ZIP; C: add a checker that scans browser route literals against the contract | A | The contract names every browser route; a seeded uncontracted fetch fails; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-116 | Minor | shell / browser / docs | Several client-parity and output edge cases remain: incomplete completion scripts, a 10-of-12 analysis headline, broken next-action hints, differing numeric bounds, invalid profile IDs stored before confirmation, a partial chart folder, narrower download retries, an unchecked generated label file, extra browser glossary terms, locale-dependent sorting, stale manual navigation, a contradictory chart-rendering statement, `--stdout --json`, and a stuck browser chart error state | `crates/quantrule-shell/src/command/completion.rs:130-145,208-210` omits `--color`/`--plain`; `output/run.rs:221-232` vs `generated.rs:7042`; `output/run.rs:325-333,421-422`; `parse/simulation.rs:249-253` vs `commandFilters.ts:30-45`; `profiles.svelte.ts:8-12,95-99` vs `quantrule-api/src/profile.rs:59-66`; `dispatch/zip.rs:43,122`; `client.rs:186-187` vs `client.md:70-75`; `checks/labels.rs:14-15` vs `client.md:95-96`; `HelpPanel.svelte:25-74`; `tableState.ts:102`; `manual/10-gui-reference.md:13-21`; `client.md:100,118` vs `evidence-service/routes/runs/charts.rs:55-82`; `dispatch/simulation.rs:180-183`; `RunChartsPanel.svelte:51-59,136-140` | CLI and browser disagree on headline metrics, validation, profile confirmation, completion coverage, and error states; agents see hints that fail; generated labels and docs can drift | A: fix each against one contract-derived source and add exact parity tests; B: record documented shell-only/browser-only exceptions where parity is impossible; C: generate the completion, labels, headline, and manual navigation from the contract | A + C | Each item has a conformance test; the contract and manual checkers cover the generated surfaces; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-117 | Critical | services / availability | The evidence stage gate holds a pooled Postgres connection while blocking on `pg_advisory_lock`; eight concurrent stage-gated requests can deadlock the pool because the lock holder needs a second connection for its own DB work | `crates/quantrule-evidence-service/src/stage/gate.rs:129-143`; `crates/quantrule-runtime/src/adapters/postgres.rs:63-67` (pool max 8); gated work uses the same pool: `crates/quantrule-evidence-service/src/routes/stages.rs:724-732`, `routes/stage_internal.rs:152-165`, `routes/runs/submit.rs:241-265` | One holder plus seven waiters pin all eight connections; the holder waits for a connection, the waiters wait for the lock. Stage delete/record/submit stops making progress until timeouts/recovery, and an authenticated client can trigger it with concurrent requests | A: run the advisory lock on a dedicated connection outside the shared pool; B: use `pg_try_advisory_lock` with release/backoff so waiters do not pin connections; C: reserve a pool connection for gated work and bound the gate wait | A + B | A concurrency test with 8 stage deletes/records proves progress; no pool exhaustion; full Composed tier | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-118 | Major | services / security | Login CSRF: `POST /auth/verify` is an unauthenticated state-changing endpoint that sets the browser session cookie, and it is exempt from the Origin check that protects authenticated cookie mutations | `crates/quantrule-gateway/src/auth/middleware.rs:21-31,69-72,98-104`; `crates/quantrule-gateway/src/auth/routes.rs:180-311`; `verify_login` sets `Set-Cookie` at `:307-311` | An attacker can make a victim submit the attacker's valid link/code and sign the victim into the attacker's account; subsequent victim uploads/configs land in the attacker's profile | A: require `Origin == QR_PUBLIC_URL` (or a sign-in CSRF nonce) for browser verify; B: bind the login token to a server-issued state value; C: reject absent/different Origin on every state-changing auth route | A + B | A cross-origin browser verify is rejected; a same-origin verify succeeds; accounts test; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-119 | Major | services / research data | A concurrent duplicate research create can leave an orphan dataset reference that blocks dataset erase; the reconciler only registers references and never releases orphans | `crates/quantrule-evidence-service/src/routes/research/create.rs:90-128` (register at 92-99, `Existing` return at 104-111, release only in the error arm at 112-127); `research/ledger/postgres.rs:91-104`; `crates/quantrule-evidence-service/src/reconcile.rs:34-117` | A dataset referenced only by `research:<unused-id>` cannot be erased; an operator sees a live reference with no record | A: register the reference only after create commits, or release it on `Existing` with a different id; B: add an orphan-reference sweep; C: make the reference id match the existing record and return it | A + B | A concurrent duplicate-create test leaves no orphan; erase succeeds; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-120 | Major | services / research integrity | The baseline head can race: there is no unique “one unsuperseded baseline per tier” constraint, and a missing baseline row provides no lock, so two concurrent accepts can both insert `supersedes = NULL`; the migration already seeds three unsuperseded model heads | `crates/quantrule-evidence-service/src/research/ledger/postgres.rs:374-436`; `migrations/0016_research_ledger.sql:85-98`; seeded rows `:137-151`; `routes/research/mod.rs:233-242` | The current baseline is ambiguous; research acceptance provenance is weakened, and a tier can have multiple “current” heads | A: add a partial unique index on `(profile_id, tier) WHERE supersedes IS NULL` and serialize decisions on a per-tier advisory lock; B: lock the tier’s improvement/baseline rows; C: repair/supersede the seeded multiple heads deliberately | A + C | A concurrent accept test leaves exactly one head; current-baseline read is deterministic; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-121 | Major | services / queue | Dead-lettered outbox intents are not re-armed by the periodic pass: a queued `run.requested` or a running `run.computed` with a digest stays absent after the broker dead-letters it until restart/leader takeover/resubmission | `crates/quantrule-evidence-service/src/postgres_outbox.rs:30-56` (wanted includes queued and computed), `:99-121` (periodic re-arm only `status='running' AND digest IS NULL`); `crates/quantrule-evidence-service/src/outbox.rs:201-262`; same shape in `stage/postgres_outbox.rs:79-101` | A transient outage that exhausts retries can strand a queued or computed run forever; the “no lost work” guarantee does not hold for DLQ’d messages | A: re-arm queued/computed intents after an age window; B: consume/replay the DLQ automatically; C: record dead-lettered intents and re-arm them periodically | A or B | A dead-lettered queued run recovers without restart; full Composed tier | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-122 | Major | services / scale | Reconciliation performs a full-table sweep every 30 seconds, iterating every run submission, research record, stage, and citation and making a synchronous data-service call for each row | `crates/quantrule-evidence-service/src/main.rs:249-256`; `crates/quantrule-evidence-service/src/reconcile.rs:34-117`; `postgres_runs.rs:405-488` returns all rows | O(N) HTTP calls per replica every 30 seconds; a large history saturates the data service and the evidence DB, contrary to the module’s “registered once” intent | A: add a durable registered/watermark marker and reconcile only new rows; B: bounded/manual backfill; C: cache and batch registrations | A | A scale test proves bounded per-pass work; full Composed tier | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-123 | Major | services / simulation | `entry_offset_max` is client-controlled with no upper bound; the oracle loops `0..=entry_offset_max`, so a tiny request can pin a worker in a huge loop | `crates/quantrule-simulation-service/src/criteria.rs:261-322`; `crates/quantrule-simulation/src/oracle.rs:46-69,288-293` | Authenticated CPU denial of service on `POST /simulation/runs/{id}/oracle`; no request cancellation around the pure computation | A: bound `entry_offset_max` and the other criteria lengths to a small documented maximum; B: add cancellation/timeout; C: both | A + C | A huge `entry_offset_max` is rejected at create/submit; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-124 | Minor | services / hardening | A cluster of service security/availability edge cases remains: unbounded simulation window arithmetic, inline analysis CPU, report-email work before idempotency, no `/auth/verify` rate limit, timing enumeration, open registration by default, predictable model-config temp dirs, missing temp sweeps, model compute without cancellation, unbounded evidence reads, no email-log retention, a process-local history gate, and `FileMailer` overwrite after restart | `crates/quantrule-simulation/src/window.rs:92-105,333-346`; `oracle.rs:313`; `check.rs:309`; `evidence-service/routes/runs/analysis.rs:187`; `gateway/report_email.rs:58-119`; `auth/routes.rs:180-242`; `auth/config.rs:131-141,167`; `model-service/model/config.rs:59-88`; `backtest-service/backtest/workspace.rs:52`; `stage/strategy.rs:351`; `evidence-service/evidence/staged.rs:126`; `runtime/temp.rs:20-35`; `model-service/routes.rs:274-320`; `evidence-service/routes/runs/equity.rs:48-75`; `auth/retention.rs:61-70`; `evidence-service/state.rs:102-108`; `gateway/auth/mailer.rs:184-193`; Info: `research/ledger/postgres/access.rs:19-26`, `auth/middleware.rs:54-62`, `server/http.rs:25-35` | Each is an edge case, but together they form a credible authenticated resource-exhaustion, timing, local-temp, and metadata-growth surface; several are only code-read, not live-reproduced | A: fix each and add targeted tests; B: document accepted residual risk; C: split into separate remediation issues and verify each | A + C | One test per sub-item; full Composed/HA tiers where applicable | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-125 | Major | data / ingestion / coverage | The data boundary accepts memory-amplifying or unprocessable inputs, and coverage accounting can overstate completeness; session-bound H4 bars are systematically dropped | Unbounded skipped-row list `crates/quantrule-data-service/src/tolerant.rs:188-198`; whole-line split `ingest.rs:176-191`, `tolerant.rs:49-63` with a 512 MiB upload cap (`runtime/config.rs:43-44`); no row-count cap in `ingest.rs:168-249` while `MAX_SERIES/EXTENDED_SERIES` are `100_000/600_000` (`data/window.rs:13-31`) and the model config caps 600,000 (`app/config/data.rs:129-141`); coverage counts only whole missing buckets (`data/ladder.rs:247-270,321-337`; `data-service/routes/inspect.rs:184-191`); H4 requires 240 M1 candles (`data/bucket.rs:74-82`) and session boundaries drop incomplete buckets (`data/timeframe_set.rs:352-394`; `docs/config/2026-10-30/data-v3.md:76-105`) | A malformed 512 MiB file can OOM the service or bloat the catalog report; a dataset can be catalogued `201` with ~10M rows and then fail every pipeline run; `inspect coverage` can report 1.0 while a mid-series bucket is missing; weekly-session H4 instruments silently lose boundary bars | A: cap line length, field count, accepted rows, and detailed skipped rows; B: share one coverage definition between data service and model; C: make H4 session-aware or forbid H4 for session configs | A + B + C | Large-file, 600,001-row, mid-series-partial, and weekly-session H4 tests; full gate | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-12-126 | Minor | data / service / catalog | A cluster of data-service edge cases remains: extra config files outside the hash, dataset erase advertised while references exist, existing object bytes trusted, predictable upload staging names, v5 fallback marked valid without cross-check, temporal-only partition coverage, coarse tolerant reasons, artifact retention not retried, and memory `created_at` drift | `configs/upload.rs:52-56` vs `configs/store.rs:37-48,129-137` and `service-api/storage.rs:33-38`; `data-service/actions.rs:33-39` vs `routes/datasets.rs:194-208`; `runtime/adapters/mod.rs:279-304`; `data-service/upload.rs:72-86`; `configs/scan.rs:128-166` vs `app/config/run.rs:181-293`; `routes/inspect.rs:203-250` vs `data/partitions.json:109-123`; `tolerant.rs:98-119`; `artifacts/retention.rs:55-71` and `artifacts/postgres.rs:394-406`; `configs/store.rs:138-143` vs `configs/postgres.rs:739-751`; Info: 48-bit config id `configs/scan.rs:253-255`, retention starvation `object_deletions.rs:49-55,100-114,131-133` | Catalog validity/actions can disagree with server behavior; an extra file can make an otherwise identical config unstoreable in another profile; a corrupt existing object is not healed; v5 cross-invalid configs look valid; partition coverage and quality reasons are misleading; a transient artifact-delete failure leaks bytes | A: fix each and add targeted tests; B: document accepted behavior; C: split into remediation issues and verify each | A + C | One test per sub-item; full Composed tier for the Postgres/object paths | Fixed | [Plan](../../execution-plans/2026-12-12/whole-project-independent-audit-remediation.md) |

## Detail blocks

### AUD-2026-12-12-101 — Analysis metrics diverge from the published dictionary

- **Expected invariant:** The `run analysis` and chart metrics are the formulas in
  [`docs/manual/21-metric-dictionary.md`](../../manual/21-metric-dictionary.md) and
  `contracts/client-surface.json`. A metric that cannot be supported with enough
  observations is `null` with a stable reason; a one-observation confidence
  interval or p-value is not published as if it were evidence.
- **Observed:**
  - `add_statistics` builds its sample as `net_pnl / initial_cash`
    (`crates/quantrule-research/src/analysis/metrics_cost_statistics.rs:272-277`)
    and never reads the published `Trade::return_fraction`
    (`crates/quantrule-research/src/analysis/mod.rs:44-53`), although the
    dictionary defines `standard_error_trade_return`, both confidence bounds,
    `t_statistic`, `skewness`, `excess_kurtosis`, `trade_return_p05/p50/p95`,
    and the Monte Carlo rows from `return_fraction`
    (`docs/manual/21-metric-dictionary.md:152-167,190-192`).
  - `alpha_annualized` receives the raw daily OLS intercept
    (`crates/quantrule-research/src/analysis/metrics_risk.rs:428-447`), while
    the dictionary defines it as `ols_intercept * periods_per_year`
    (`docs/manual/21-metric-dictionary.md:129`).
  - `return_to_volatility` divides `cagr` by annualized volatility
    (`crates/quantrule-research/src/analysis/metrics_risk.rs:304-306`), while
    the dictionary defines `annualized_return / volatility_annualized`
    (`docs/manual/21-metric-dictionary.md:124`).
  - `outlier_sensitivity` sorts by `net_pnl` and removes both extremes
    (`crates/quantrule-research/src/analysis/metrics_helpers.rs:290-305`);
    the dictionary says remove the trade with the largest absolute
    `return_fraction` (`docs/manual/21-metric-dictionary.md:161-162`).
    `outlier_expectancy_delta` then subtracts that currency mean from a
    fraction mean (`metrics_cost_statistics.rs:311-316`), so the result mixes
    units. A four-trade reproduction outside the tree produced
    `outlier_expectancy_delta = -24.99625` where the dictionary formula gives
    `-45.8333`, and `outlier_profit_factor_delta = 0` where the dictionary
    gives `-4`.
  - `add_regime_metrics` accumulates daily strategy returns into `return_sum`
    and publishes the sum as `RegimeRow.return_fraction`
    (`crates/quantrule-research/src/analysis/metrics_cost_statistics.rs:720-790`);
    the dictionary defines each `regime_*_return` as the **mean** strategy
    daily return (`docs/manual/21-metric-dictionary.md:174-178`). The chart
    path independently sums them
    (`crates/quantrule-evidence-service/src/routes/runs/chart_series.rs:108-134`).
  - `bootstrap` returns a confidence interval and a p-value for any non-empty
    sample (`crates/quantrule-research/src/analysis/metrics_helpers.rs:240-258`).
    With one trade the reproduction published
    `confidence_interval_low = confidence_interval_high = 0.0025` and
    `bootstrap_p_value = 0.00019996`, while `standard_error_trade_return` and
    `t_statistic` were correctly unavailable. The manual defines the CI as a
    bootstrap of the mean; a one-sample bootstrap has no uncertainty to report.
  - Standalone reproduction used four trades with
    `net_pnl = [100, -50, 200, -100]`,
    `return_fraction = [0.02, -0.005, 0.03, -0.02]`, and
    `initial_cash = 10_000`. The implementation published
    `expectancy_return = 0.00625`, `trade_return_p05 = -0.00925`,
    `outlier_expectancy_delta = -24.99625`, and
    `outlier_profit_factor_delta = 0`. The dictionary formulas give
    `trade_return_p05 = -0.01775`,
    `outlier_expectancy_delta = -45.8333`, and
    `outlier_profit_factor_delta = -4`.
- **Root cause:** The analysis layer has no contract-driven golden test that
  compares each metric to the dictionary. Its fixtures make
  `return_fraction == net_pnl / initial_cash` (see
  `crates/quantrule-research/src/analysis/tests.rs:5-33` and
  `crates/quantrule-evidence-service/tests/analysis_routes.rs:55`), so the
  wrong basis is invisible, and the alpha, volatility, outlier, regime, and
  one-sample paths have no exact assertions.
- **Impact:** `run analysis`, the browser analysis screen, the analysis JSON
  report, and the Monte Carlo chart can publish numbers that do not mean what
  the metric dictionary says. This is a silent wrong-result class, not a
  cosmetic documentation issue. It is confined to analytics; it does not alter
  model, strategy, execution, portfolio, or canonical-digest values.
- **Affected contracts/docs:** `docs/manual/21-metric-dictionary.md`,
  `contracts/client-surface.json` metric definitions, `run analysis`,
  `run charts`, and the analysis endpoint.
- **Dependencies:** none; the analysis layer is pure.
- **Effort:** moderate — fix the formulas and add exact tests.
- **Options:**
  A. Align the implementation to the dictionary: use `Trade::return_fraction`
    for every `return_fraction`-defined statistic, annualize alpha, use
    `annualized_return` for `return_to_volatility`, remove the largest absolute
    return for both outlier deltas, divide regime sums by their day counts, and
    require at least two observations for the CI and p-value.
  B. Declare the account-level basis canonical, update every formula in the
    dictionary and contract, and add exact tests. This is a human-owned
    contract change.
  C. Publish both the per-trade `return_fraction` and the account-level
    fraction as separate metric groups, with the existing ids mapped to one.
- **Recommendation:** A. It restores the published contract without a metric
  rename, and the exact tests close the blind spot.
- **Verification:** Add a fixture whose trade entry equity differs from the
  starting cash; assert exact values for the CI, t-statistic, percentiles,
  alpha, return-to-volatility, both outlier deltas, and all five regime rows.
  Add a one-trade fixture asserting the CI and p-value are unavailable with
  `insufficient_observations`. Run `cargo test -p quantrule-research`,
  `cargo test -p quantrule-evidence-service`, and the full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-102 — A current run can omit its model identity

- **Expected invariant:** `model_version` in a run, stage, report, model result,
  model object, and model bundle manifest is a model identity
  (`docs/architecture/identity-and-naming.md:65`), and a run record names the
  model and strategy identities explicitly (`:95`). A missing identity is
  unavailable with a reason, never a sentinel that looks like an identity.
- **Observed:** `RunFile.model_id` is parsed with `optional_identity`
  (`crates/quantrule-app/src/config/run.rs:628-630,681-692`);
  `validate_identities` only validates a value when it is `Some`
  (`:319-353`). The evidence service converts an absent field to `"none"`
  (`crates/quantrule-evidence-service/src/routes/runs/model.rs:3-13`), the
  model service writes `"unknown"` into the manifest
  (`crates/quantrule-model-service/src/bundle.rs:166-169`), and the report
  renderer writes `"unknown"` (`crates/quantrule-app/src/artifact/render_report/provenance.rs:52`;
  `json.rs:31,66`). A promoted model artifact is compared to the run's
  `model_version` only when the config supplies one
  (`crates/quantrule-evidence-service/src/routes/runs/submit.rs:180-205`).
- **Root cause:** The field was left optional for older configs, but the loader
  does not distinguish a current schema from a legacy one, and the sentinels
  were introduced at the edges instead of one typed unavailable value.
- **Impact:** A current v3/v4/v5 run can complete with `model_version: "none"`
  or `"unknown"`, cannot be attributed to a model edition, and embeds the
  sentinel in the run ID. The traceability contract is not met. The numerical
  pipeline is not otherwise affected.
- **Affected contracts/docs:** `docs/architecture/identity-and-naming.md`,
  run/v3/v4/v5 configs, evidence run records, model bundle manifests, and the
  report provenance.
- **Dependencies:** none; the change is validation and provenance.
- **Effort:** small to moderate.
- **Options:**
  A. Require `model_id` for current v3/v4/v5 configs and reject it when absent;
    keep the legacy v2 path read-only with an explicit `model_version_unavailable`
    reason.
  B. Derive the model identity from the frozen model artifact when the run
    provides one, and require one of `model_id` or `model_artifact`.
  C. Add a single typed unavailable value (`null` plus a reason) and update
    every consumer to stop producing `none`/`unknown`.
- **Recommendation:** A, with C as the follow-up for legacy rows.
- **Verification:** A config without `model_id` fails upload and submission; a
  current run/stage/report/model-bundle fixture carries a `model:` identity; a
  promoted run with a mismatched artifact identity is rejected; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-103 — A v5 strategy pack has no strategy identity

- **Expected invariant:** A run record names the model and strategy identities
  explicitly (`docs/architecture/identity-and-naming.md:95`); a strategy
  identity is `strategy:<line>@<YYYY-MM-DD>` (`:25-40`).
- **Observed:** The strategy pack payload is `mode`, `universe`, and
  `StrategyConfig` (`crates/quantrule-app/src/pack/strategy.rs:59-63`); the
  parser deliberately leaves `StrategyConfig.id` unset because the envelope
  name is a human label (`:186-190`). The strategy artifact summary prints
  `strategy_id: (unnamed)` (`crates/quantrule-app/src/stages/strategy/artifacts.rs:122-123`)
  and writes `"id": null` (`:188`). The pack envelope has `name` and `version`
  as labels, not identities (`docs/config/2026-11-22/research-artifact-packs.md:30`).
- **Root cause:** The v5 pack design predates or diverges from the 2026-12-12
  identity contract; the pack content hash replaced the strategy identity
  without an ADR amendment.
- **Impact:** A v5 run cannot be attributed to a strategy edition; two strategy
  packs with the same content hash are the same object, and the human label is
  not a stable identity. The model identity is unaffected.
- **Affected contracts/docs:** `docs/architecture/identity-and-naming.md`,
  `docs/config/2026-11-22/research-artifact-packs.md`, pack schema,
  strategy summary/provenance, and run-lineage references.
- **Dependencies:** strategy pack schema and its content-addressed identity.
- **Effort:** moderate — schema and validation change.
- **Options:**
  A. Add a validated `id` field to the strategy pack payload, record it in the
    summary/provenance, and require it for a frozen pack.
  B. Amend the identity ADR to define the pack content id as the v5 strategy
    identity; keep `name` as the human label.
  C. Require the pack `name` to parse as a strategy identity and validate it;
    reject a non-conforming name.
- **Recommendation:** A if the identity contract is to remain universal;
  B is the lower-cost alternative if v5 pack identity is the intended design.
  The human owns this decision.
- **Verification:** A strategy pack without a valid identity is rejected or the
  ADR is amended and a run-lineage/strategy-summary test asserts the chosen
  identity; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-104 — The doc-length checker does not cover every current document

- **Expected invariant:** The caps in `AGENTS.md` section 5 are enforced by
  `qr-governance check --checker doc-length` for current documents from
  2026-11-12: architecture under 170 lines, a reference document up to 330,
  an ADR under 110, and a tutorial under 200.
- **Observed:** `doc_length.rs` targets `docs/README.md`, `docs/releases/README.md`,
  `docs/workflows/run-contract.md`, every `docs/architecture/*.md`, current
  ADRs/tutorials, and every manual chapter (`crates/quantrule-governance/src/checks/doc_length.rs:16-64`).
  It does not scan `docs/config`, `docs/model`, `docs/workflows` (beyond the run
  contract), or `docs/design.md`. Current examples over the 330-line reference
  cap are `docs/config/2026-11-22/deploy-v3.md` (332),
  `docs/config/2026-11-22/research-artifact-packs.md` (333),
  `docs/config/2026-11-24/backup-restore.md` (342), and `docs/design.md` (331);
  the still-current `docs/config/2026-11-06/engine-artifacts.md` is 518 lines and
  updated 2026-11-16 but escapes the date filter because its folder date is
  before the cutoff.
- **Root cause:** The checker's target list and its date filter were not
  extended when the document kinds and the current-update rule were added.
- **Impact:** The gate can pass while the written documentation caps are
  violated; the AGENTS statement that the caps are enforced is inaccurate for
  these kinds.
- **Affected contracts/docs:** `AGENTS.md` section 5,
  `crates/quantrule-governance/src/checks/doc_length.rs`, and the over-cap
  current documents.
- **Dependencies:** none.
- **Effort:** small for the checker, moderate for trimming the documents.
- **Options:**
  A. Add the missing kinds to the checker, use the status/update date rather
    than only the folder date for the cutoff, and trim the over-cap current
    documents.
  B. Narrow the written rule to the checked kinds and record the exception.
  C. Keep the documents and accept the over-cap state as a recorded exception.
- **Recommendation:** A.
- **Verification:** A seeded over-cap file under `docs/config` fails the
  checker; the current over-cap files are trimmed or an explicit exception is
  recorded; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-105 — Release status statements contradict the release index

- **Expected invariant:** The changelog, README, architecture status index, and
  release index agree on the current tag and its description; the release index
  is the tag authority (`docs/releases/README.md`).
- **Observed:** `CHANGELOG.md:16` says “The current tag is `v2.0.4`.”
  `docs/architecture/README.md:55` says `v2.0.7` is “the release CVE closure”
  and `:56` says `2.0.6` is the current released section. `README.md:8-10`
  calls `v2.0.7` the workstation verification patch. `docs/releases/README.md:104`
  says `v2.0.7` is the CLI and checklist patch and `v2.0.6` is the workstation
  verification patch.
- **Root cause:** Release status is duplicated across four surfaces and was not
  updated in one change. `current-release.rs` scans `AGENTS.md`, `README.md`,
  `docs/config`, `docs/architecture`, `docs/manual`, `docs/tutorials`, and
  `docs/workflows` (`:43-57`) but not `CHANGELOG.md`; its markers only compare
  the version digits, so a wrong release description passes even when the
  number matches.
- **Impact:** A reader cannot trust the current tag or the latest release
  description from the primary status surfaces. No runtime behavior changes.
- **Affected contracts/docs:** `CHANGELOG.md`, `README.md`,
  `docs/architecture/README.md`, `docs/releases/README.md`, and the
  `current-release` checker.
- **Dependencies:** none.
- **Effort:** small.
- **Options:**
  A. Update the three stale statements to `v2.0.7` CLI/checklist and `2.0.7`
    changelog.
  B. Add the changelog and the release description to the `current-release`
    check.
  C. Remove duplicated release status from the README and architecture index.
- **Recommendation:** A + B.
- **Verification:** The status claims match `docs/releases/README.md`; the
  checker fails on a stale changelog or a wrong release description; full
  gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-106 — HTTP API and rustdoc drift

- **Expected invariant:** `docs/architecture/http-api.md` lists every
  implemented `quantrule.api/v1` route, and public rustdoc uses the identity
  contract's meaning for `model_version`.
- **Observed:** The gateway routes `/runs/{id}/analysis`, `/runs/{id}/charts`,
  `/runs/{id}/charts/{chart}`, and `/runs/{id}/charts.zip`
  (`crates/quantrule-gateway/src/server/routes.rs:50-53`) and the command
  surface documents `run analysis` and `run charts`
  (`docs/architecture/command-surface.md:87-88`), but the HTTP API table at
  `docs/architecture/http-api.md:42` includes only report, trades, and equity.
  Separately, `crates/quantrule-api/src/run.rs:209` says the model bundle
  manifest records the registry version instead, and
  `crates/quantrule-service-api/src/stage.rs:352` calls `model_version` the
  model registry version; the identity contract and
  `crates/quantrule-service-api/src/storage.rs:138-142` say it is the model
  identity. `docs/architecture/http-api.md:198` also states “No endpoint returns
  a value that depends on the wall clock inside a payload,” while `RunSummary`
  and `RunDetail` publish `submitted_at` and `elapsed_ms`
  (`crates/quantrule-api/src/run.rs:224-260`) and the stage surface describes
  elapsed as control-plane metadata. The valid rule is the narrower one: no
  clock value in a result artifact or reading; control-plane metadata is
  allowed but should be named as an exception.
- **Root cause:** The reference table and two comments were not updated when
  the analysis/chart routes and the identity contract landed.
- **Impact:** A client implementer using the HTTP reference misses two
  supported reads; a maintainer reading the public API docs gets the wrong
  identity semantics.
- **Affected contracts/docs:** `docs/architecture/http-api.md`,
  `crates/quantrule-api/src/run.rs`,
  `crates/quantrule-service-api/src/stage.rs`, and the command surface.
- **Dependencies:** none.
- **Effort:** small.
- **Options:**
  A. Add the routes and correct the comments.
  B. Mark the HTTP table as non-exhaustive and add rustdoc identity examples.
  C. Generate both from the contract.
- **Recommendation:** A.
- **Verification:** The HTTP table names every gateway route; `cargo doc`
  with warnings denied; an exact route-table comparison; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-107 — A config can be accepted before its model-ladder context is checked

- **Expected invariant:** A strategy context timeframe is “published by the
  model bundle” (`docs/config/2026-11-06/strategy-config.md:72`); the config
  loader validates every cross-config rule before a record is marked valid.
- **Observed:** `RunConfig::validate_cross` checks the strategy context
  timeframes against `data.available_timeframes` only
  (`crates/quantrule-app/src/config/run.rs:423-432`). The model-ladder check is
  in `validate_context`, called by the backtest worker
  (`crates/quantrule-app/src/stages/strategy/context.rs:68-104`;
  `crates/quantrule-app/src/stages/backtest.rs:221-224`). The config catalog
  uses `RunConfig::load` (`crates/quantrule-data-service/src/configs/scan.rs`),
  so a config with `model_timeframes: ["5m"]` and strategy context `["15m"]`
  is catalogued `valid: true`; `run submit` accepts it and the worker later
  returns `StrategyContextError::MissingTimeframe`.
- **Root cause:** The model-ladder requirement was implemented in the run-time
  strategy context validator but not in the config-level cross-check.
- **Impact:** The user gets a late, avoidable run failure after the run slot is
  consumed; the config catalog's validity flag is not a guarantee that the run
  can execute.
- **Affected contracts/docs:** `docs/config/2026-11-06/strategy-config.md`,
  `docs/config/2026-11-11/run-v3-and-portfolio-constraints.md`, the config
  catalog, and the backtest worker.
- **Dependencies:** none.
- **Effort:** small.
- **Options:**
  A. Validate the strategy context and condition timeframes against
    `model_timeframes` (or the full data ladder when absent) during
    `RunConfig::load`/upload.
  B. Repeat the check at submission and return `400 run.invalid`.
  C. Document the late failure.
- **Recommendation:** A, with B as the submission-time guard.
- **Verification:** A config fixture with the incompatible ladder is rejected
  at upload; the existing valid fixtures still pass; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-108 — Duplicate event definitions for one occurrence

- **Expected invariant:** One underlying occurrence is emitted once, and a
  correlated event is not a second vote (`AGENTS.md` sections 4 and 2). Each
  registered event states its own definition.
- **Observed:** `level.keltner_break` (76) and `signal.keltner_breakout` (98)
  use the same close/previous-close condition and the same bar; so do
  `level.donchian_break` (78) and `signal.donchian_breakout` (100)
  (`crates/quantrule-model/src/events/extended/levels.rs:52-78,114-140`;
  `signals.rs:148-174,217-243`). `level.opening_range_break` (143),
  `signal.opening_range_breakout` (133), and `signal.opening_range_fade` (134)
  share the opening-range condition per side
  (`crates/quantrule-model/src/events/session.rs:295-374`).
  `level.structure_break` (79) and `level.bos`/`level.choch` (139/140) both
  fire on the same close-through-pivot occurrence
  (`events/extended/levels.rs:149-226`). The checked-in fixtures contain the
  duplicate rows (for example `tests/fixtures/extended_events_golden.csv:211,215,1306-1310,522-523`
  and `tests/fixtures/session_events_golden.csv:13-14`). The
  `one_occurrence_is_recorded_once` test keys by `event_code`, so two codes for
  one occurrence pass (`tests/event_validation.rs:248-283`).
- **Root cause:** The detectors were added independently and no cross-code
  occurrence invariant was enforced. The duplicate pair may be intentional
  aliases, but the registry does not say so.
- **Impact:** A strategy, report, or exported event table can count one
  occurrence twice. Event counts and verification evidence are inflated.
- **Affected contracts/docs:** `AGENTS.md` no-double-counting rule,
  `docs/registry/indicators.json`, `docs/model/2026-11-06/event-verification.md`,
  the strategy event snapshot, and the extended/session fixtures.
- **Dependencies:** none; model event publication.
- **Effort:** small for removal, moderate for a cross-code guard.
- **Options:**
  A. Remove one side of each exact duplicate pair or give each pair a genuinely
    distinct condition.
  B. Add a cross-code occurrence check keyed by
    `(source, occurred_bar, available_bar, direction, reference)` and fail a
    test/build when two event codes share it.
  C. Declare the pairs aliases in the registry and reject a strategy that names
    both aliases.
- **Recommendation:** A, with B as the permanent guard.
- **Verification:** A duplicate-free golden fixture; a seeded duplicate fails
  the cross-code check; a strategy-boundary test rejects or deduplicates the
  pair; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-109 — ATR gates events whose definitions do not use ATR

- **Expected invariant:** An event is emitted when its registry formula and
  availability are satisfied; a reading that is not in the formula does not
  suppress it.
- **Observed:** `vwap_events` returns early without ATR
  (`crates/quantrule-model/src/events/extended/vwap.rs:17-22`), suppressing
  VWAP cross/reclaim/rejection/slope events whose registry formulas use
  VWAP/closes. `profile_events` does the same for value-area and POC events
  (`events/extended/profile.rs:16-21`). Doji/marubozu are nested in an
  ATR-gated block (`events/extended/signals.rs:367-429`) although their formulas
  are body-ratio conditions. Donchian level breaks are inside an
  `if let ... Some(atr)` block (`events/extended/levels.rs:81-140`), while the
  signal Donchian breakout is not. Opening-range breaks require ATR in
  `opening_range_levels` (`events/session.rs:249-255`) although the break formula
  is close/previous-close only.
- **Root cause:** The event detectors were grouped by family and inherited an
  ATR guard that belongs only to the tolerance-based tests.
- **Impact:** VWAP, profile, candle, Donchian-level, and opening-range events
  silently disappear on early bars, when ATR is disabled, or for a custom
  `Readings` without ATR; the duplicate Donchian pair behaves inconsistently.
- **Affected contracts/docs:** `docs/registry/indicators.json` event formulas
  and availability, `docs/model/2026-11-06/event-verification.md`, and the model
  event batch.
- **Dependencies:** none.
- **Effort:** moderate.
- **Options:**
  A. Split each detector into ATR-dependent and ATR-free sections.
  B. Add ATR-absent tests for every listed event and fail when an ATR-free
    event does not publish.
  C. If ATR is intentionally required for a family, update the registry
    availability/formulas.
- **Recommendation:** A + B.
- **Verification:** An ATR-absent fixture publishes the listed ATR-free events,
  or the registry is corrected; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-110 — Session and panel events are absent from the coupled model batch

- **Expected invariant:** A registered `signal` or `context` event is readable
  by a strategy in a coupled run; the same inputs do not produce different
  event sets between coupled and spec execution.
- **Observed:** `TimeframeModel` stores only core and extended events
  (`crates/quantrule-model/src/timeframe.rs:120-137,275-310`); `all_events()`
  returns that merged batch (`:498-507`). The strategy snapshot reads
  `timeframe.all_events()` (`crates/quantrule-backtest/src/strategy/event_input.rs:187-200`),
  and the model service event batch uses the same method
  (`crates/quantrule-model-service/src/routes.rs:482-496`). Session and panel
  events are computed only inside `SpecRun` (`crates/quantrule-model/src/spec/v2.rs:487-520`).
  The registry nevertheless marks 24 session/panel events as active
  `signal`/`context` (codes 86-91, 126-138, 141-145).
- **Root cause:** Session and panel families were added to the spec path and
  never joined to the base `TimeframeModel` batch; the registry roles were not
  narrowed.
- **Impact:** A coupled strategy can name a registered session/panel event and
  receive an empty set; a spec run can contain it. The same strategy/input can
  therefore behave differently, and `price-core.md:17-19` overstates the
  strategy-readable set.
- **Affected contracts/docs:** `docs/model/2026-12-12/price-core.md`,
  `docs/registry/indicators.json`, the strategy snapshot contract, and the
  model-service event route.
- **Dependencies:** session/panel inputs must be available to the base run.
- **Effort:** moderate to large.
- **Options:**
  A. Add session/panel inputs to the base model when the run config declares
    them.
  B. Merge a spec run’s session/panel batches into the strategy input and add a
    coupled-vs-staged parity test.
  C. Mark the families spec-only and change their registry roles/availability.
- **Recommendation:** A or B; C if the human decides these are research-plane
  diagnostics only.
- **Verification:** A coupled run with a configured session/panel event receives
  it; a parity test compares coupled and staged/spec events; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-111 — Smaller model reading and event contract drifts

- **Expected invariant:** Every published reading/event follows its registry
  formula and availability; every behavior-affecting constant is registered; a
  public config field changes the output it claims to control.
- **Observed:**
  - `signal.macd_histogram_slope_flip` suppresses a zero-slope transition
    (`crates/quantrule-model/src/events/signal.rs:394-399`), while the registry
    formula emits on any sign change
    (`docs/registry/indicators.json`, event code 13).
  - Non-progression null readings carry no unavailable reason
    (`docs/model/2026-12-12/price-core.md:137`; `readings/series.rs`;
    `timeframe.rs:31-52`), although the model contract requires a reason.
  - The panel leader receives `leader_return` but never `lead_lag`
    (`crates/quantrule-model/src/panel.rs:210-217`), while the registry formula
    has no leader exception.
  - `co_movement` publishes from a partial window
    (`panel.rs:183-199`) although its module doc says a reading is `None` until
    the window is available.
  - `level.absorption_test` names VWAP whenever VWAP exists, even when POC is
    the nearer selected level
    (`events/extended/participation.rs:145-158`;
    `readings/extended/participation.rs:75-90`).
  - `candle_body`, `candle_wick`, `candle_close`, and `cmf_threshold` are
    declared/validated but never read; `gap_atr` changes `gap_filled` but the
    gap signals hardcode `0.5`
    (`readings/extended.rs:76-82,121-126`;
    `events/extended/signals.rs:367-429,488-531`;
    `events/extended/flow.rs:93-118`).
  - `level_strength` says “0.2ATR” in the registry
    (`docs/registry/indicators.json:944-950`) but the parameter and code use
    `0.25` (`:5925-5929`; `readings/extended.rs:118`).
  - `direction_changes` skips zero close-to-close deltas
    (`readings/extended/anatomy.rs:140-155`), while the registry formula counts
    the sign comparison literally.
  - `signal.drawdown_threshold` uses an `else if` for the `-2` crossing, so a
    bar crossing both `-1` and `-2` emits only `-1`
    (`events/extended/signals.rs:641-666`; registry formula code 123).
  - `ModelSpecV2::validate` checks only the condition count and does not call
    the expression validator (`spec/v2.rs:388-390,645-705`); the public model
    crate can accept an invalid/deep condition.
  - Kernel constants (`PERCENTILE_WINDOW`, `PERCENTILE_MIN_SAMPLES`,
    `STATE_CHANGE_WINDOW`, `COMPACT_STATE_THRESHOLD`, `MAX_RETAINED_LEGS`) are
    not in the registry (`kernel.rs:14-26`; `progression/mod.rs:518`), and the
    registry ADX minimum is `0.0` while the code requires `> 0`
    (`readings/mod.rs:182`; `docs/registry/indicators.json:5403-5408`).
- **Root cause:** These are independent edge conditions and one configuration
  seam; no exact test per formula/constant exists.
- **Impact:** Each is an edge-case contract drift. Together they make the
  registry an incomplete description of the engine and can change an event set
  on flat, ATR-absent, partial-window, leader-instrument, or deep-drawdown cases.
- **Affected contracts/docs:** `docs/registry/indicators.json`,
  `docs/model/2026-11-06/*-verification.md`, `docs/model/2026-12-12/price-core.md`,
  and the affected reading/event modules.
- **Dependencies:** some sub-items are independent; the planner should split
  them.
- **Effort:** small per item, moderate in aggregate.
- **Options:**
  A. Fix the formulas/guards/constants and add exact boundary tests.
  B. Narrow the registry/docs where the current behavior is intentional.
  C. Split into separate remediation issues and verify each.
- **Recommendation:** A + C.
- **Verification:** One exact test per sub-item; a registry check rejects an
  unreferenced behavior-affecting constant; full gate.
- **Links:** — (planner to open the remediation issues).

### AUD-2026-12-12-112 — Model verification evidence is weaker than the manifest claims

- **Expected invariant:** Row-level `golden` and `no_double_count` evidence is
  independent of the implementation and proves the claimed property.
- **Observed:** `one_occurrence_is_recorded_once` keys the occurrence by
  `event_code` (`crates/quantrule-model/tests/event_validation.rs:248-283`), so
  two codes for one occurrence pass. Extended, session, panel, and per-row
  fixtures are explicitly generated from the implementation
  (`tests/event_validation.rs:1-8,601-648`;
  `tests/extended_readings_golden.rs:1-6`;
  `tests/session_readings_golden.rs:1-6`;
  `tests/panel_readings_golden.rs:1-6`;
  `tests/per_row_extended_indicators.rs:1-6`). `docs/registry/verification.json`
  records row-level `golden`/`no_double_count` evidence for these rows.
- **Root cause:** The verification manifest treats implementation-generated
  regression locks as independent golden evidence and the duplicate test’s key
  includes the event code.
- **Impact:** The exact duplicate pairs, panel leader omission, and formula
  errors are baked into the fixtures; the verification matrix overstates what
  the suite proves.
- **Affected contracts/docs:** `docs/registry/verification.json`,
  `docs/model/2026-11-06/*-verification.md`, and the model test suite.
- **Dependencies:** the fixes in `AUD-...-108` through `AUD-...-111`.
- **Effort:** moderate.
- **Options:**
  A. Add an independent cross-code occurrence test and at least one
    formula-derived value per extended/session/panel family.
  B. Mark generated fixtures as regression locks and stop claiming independent
    golden evidence.
  C. Add a mutation test that changes a formula and must fail the fixture.
- **Recommendation:** A, with B to correct the evidence label where independence
  is not available.
- **Verification:** A seeded duplicate or formula mutation fails the suite; the
  verification matrix names the evidence class accurately; full gate.
- **Links:** — (planner to open the remediation issue).

### AUD-2026-12-12-113 — `QUANTRULE_PROFILE` is advertised but ignored

- **Expected invariant:** The shell help lists the environment variables the
  shell honors; a profile selected through an advertised variable is the
  profile every command uses.
- **Observed:** `help.rs:194-198` lists `QUANTRULE_PROFILE`; `session.rs:44-80`
  reads only `--profile`, the stored profile, and `default`; `profile()` at
  `:85-110` has no environment branch. The subagent observed
  `QUANTRULE_PROFILE=alpha ... profile list` printing the stored profile.
- **Impact:** Agents can silently operate on the wrong profile and write/read
  data in the wrong scope.
- **Options:** A: implement env precedence and test it; B: remove the variable
  from help and document flag/stored-only; C: reject it to avoid a silent
  fallback.
- **Recommendation:** A.
- **Verification:** A shell test proves flag/env/stored/default precedence; help
  and docs agree; full gate.

### AUD-2026-12-12-114 — Windows profile/session storage needs a home fallback

- **Expected invariant:** The claimed Windows CLI platform can resolve its state
  directory without a POSIX `HOME`.
- **Observed:** `profile.rs:18-33` uses `QUANTRULE_HOME` or `HOME` only;
  `session.rs:139,154,173` errors without one. `client.md:128-137` claims
  Windows support. A simulated Windows environment without `HOME` fails.
- **Impact:** Standard PowerShell cannot store a default profile or session;
  accounts/profile workflows fail on a supported platform.
- **Options:** A: fall back to `USERPROFILE`/`HOMEDRIVE`+`HOMEPATH`; B: require
  `QUANTRULE_HOME` and correct the platform claim; C: add a Windows-host test.
- **Recommendation:** A.
- **Verification:** A Windows host/test stores a profile and session without
  `HOME`; docs match; full gate.

### AUD-2026-12-12-115 — Browser chart reads are not in the client contract

- **Expected invariant:** The generated client contract names every route a
  client calls, and the checker catches an uncontracted client dependency.
- **Observed:** `contracts/client-surface.json` declares only
  `GET /runs/{id}/charts.zip` for `run.charts`; the browser fetches
  `/charts` and `/charts/{id}.svg`
  (`RunChartsPanel.svelte:27,54`; `DashboardCharts.svelte:30,35`), which the
  gateway routes (`routes.rs:51-53`).
- **Impact:** The contract is not the route source; a service change can break
  the browser without a governance failure.
- **Options:** A: add manifest/per-chart ops and regenerate; B: use ZIP only;
  C: scan browser route literals against the contract.
- **Recommendation:** A.
- **Verification:** The contract names every browser route; a seeded
  uncontracted fetch fails; full gate.

### AUD-2026-12-12-116 — Client parity and output edge cases

- **Expected invariant:** Both clients expose the same values and validation,
  and generated output never suggests a command that fails.
- **Observed:** The table row lists the confirmed sub-items: completion flags,
  the 10-of-12 headline, short-id/help hints, validation bounds, profile regex
  and confirmation order, partial chart extraction, download retry statuses,
  the unchecked label file, extra glossary terms, locale-dependent sorting,
  stale manual navigation, the chart-rendering statement, `--stdout --json`,
  and the stuck chart error state.
- **Impact:** CLI/browser disagreement and failing hints; generated surfaces
  can drift from the contract.
- **Options:** A: fix each against one contract-derived source and add exact
  parity tests; B: document genuine shell/browser exceptions; C: generate the
  completion, labels, headline, and manual navigation.
- **Recommendation:** A + C.
- **Verification:** One conformance test per sub-item; full gate.

### AUD-2026-12-12-117 — Evidence stage gate can deadlock its Postgres pool

- **Expected invariant:** A gate waiter never holds the resource the lock holder
  needs; stage retention is serialized without exhausting the connection pool.
- **Observed:** `PgStageGate::lock` acquires a pooled connection and holds it
  while waiting on `pg_advisory_lock` (`stage/gate.rs:129-143`); the lock holder
  then calls gated work that needs another connection from the same pool
  (`routes/stages.rs:724-732`; `stage_internal.rs:152-165`;
  `runs/submit.rs:241-265`). The pool is capped at 8
  (`runtime/adapters/postgres.rs:63-67`).
- **Impact:** Eight concurrent stage-gated requests pin all connections; the
  holder waits for a connection while waiters wait for the lock. The evidence
  service stops making progress until timeouts/recovery; an authenticated client
  can trigger it.
- **Options:** A: dedicated lock connection outside the pool; B:
  `pg_try_advisory_lock` with release/backoff; C: reserve a pool connection and
  bound the gate wait.
- **Recommendation:** A + B.
- **Verification:** A concurrency test with eight stage deletes/records proves
  progress; no pool exhaustion; full Composed tier.

### AUD-2026-12-12-118 — Login CSRF on `/auth/verify`

- **Expected invariant:** A state-changing unauthenticated auth route proves the
  request came from the configured browser origin, or carries a CSRF nonce.
- **Observed:** `/auth/verify` is in `OPEN_PATHS`
  (`middleware.rs:21-31`); the middleware returns before the Origin check
  (`:69-72,98-104`); `verify_login` sets the browser session cookie
  (`auth/routes.rs:307-311`).
- **Impact:** A victim can be logged into the attacker's account; subsequent
  victim data/configs land in the attacker's profile.
- **Options:** A: require Origin/Referer for browser verify or a sign-in nonce;
  B: bind the token to a server-issued state; C: reject absent/different Origin
  on every state-changing auth route.
- **Recommendation:** A + B.
- **Verification:** Cross-origin browser verify rejected; same-origin passes;
  accounts test; full gate.

### AUD-2026-12-12-119 — Orphan dataset reference on duplicate research create

- **Expected invariant:** A dataset reference is registered only for a record
  that exists; a failed/duplicate create leaves no reference.
- **Observed:** `research/create.rs:90-128` registers `research:<new_id>` before
  `store.create`; an `Existing` outcome returns at `:104-111` without releasing
  it; the reconciler only registers (`reconcile.rs:34-117`).
- **Impact:** An unreferenced dataset cannot be erased; the tombstone is
  invisible to the record.
- **Options:** A: register after create commits or release on `Existing`; B: add
  an orphan sweep; C: reuse the existing reference id.
- **Recommendation:** A + B.
- **Verification:** Concurrent duplicate create leaves no orphan; erase
  succeeds; full gate.

### AUD-2026-12-12-120 — Concurrent accepts can create multiple current baselines

- **Expected invariant:** One unsuperseded baseline per profile/tier, enforced by
  the database and serialized decisions.
- **Observed:** `research/ledger/postgres.rs:374-436` selects the current
  baseline `FOR UPDATE` but a missing row locks nothing; the schema has no
  partial unique head constraint (`0016_research_ledger.sql:85-98`) and the
  migration seeds three `supersedes = NULL` model rows (`:137-151`).
- **Impact:** “Current baseline” is ambiguous; research provenance is weakened.
- **Options:** A: partial unique index plus per-tier advisory lock; B: lock the
  tier rows; C: repair/supersede the seeded heads deliberately.
- **Recommendation:** A + C.
- **Verification:** Concurrent accept test leaves exactly one head; current
  baseline read is deterministic; full gate.

### AUD-2026-12-12-121 — Dead-lettered outbox intents are not re-armed

- **Expected invariant:** A queued/computed intent that the broker dead-letters
  is eventually republished without a restart.
- **Observed:** `postgres_outbox.rs:30-56` considers queued and computed runs
  wanted; the periodic re-arm at `:99-121` only matches `status='running' AND
  digest IS NULL`; `outbox.rs:201-262` runs the periodic pass. The stage outbox
  has the same shape.
- **Impact:** A transient outage can strand a queued or computed run forever.
- **Options:** A: re-arm by age/status; B: consume/replay the DLQ; C: record
  dead letters and re-arm.
- **Recommendation:** A or B.
- **Verification:** A dead-lettered queued run recovers without restart; full
  Composed tier.

### AUD-2026-12-12-122 — Reconciliation is an unbounded full sweep

- **Expected invariant:** Periodic reconciliation work is bounded by new rows,
  not total history.
- **Observed:** `main.rs:249-256` spawns `register_all` every 30 seconds;
  `reconcile.rs:34-117` iterates every run, research record, stage, and citation
  and performs one synchronous data-service call per row.
- **Impact:** O(N) HTTP calls per replica every 30 seconds; large histories
  saturate the data service and evidence DB.
- **Options:** A: durable registered/watermark marker; B: bounded/manual
  backfill; C: batch/cache registrations.
- **Recommendation:** A.
- **Verification:** A scale test proves bounded per-pass work; full Composed
  tier.

### AUD-2026-12-12-123 — Unbounded simulation `entry_offset_max` is a CPU DoS

- **Expected invariant:** Client criteria are bounded to a small documented
  range before a worker loops over them.
- **Observed:** `criteria.rs:261-322` accepts `entry_offset_max` without an upper
  bound; `oracle.rs:288-293` loops `0..=entry_offset_max`.
- **Impact:** A tiny authenticated request pins a worker in a huge loop.
- **Options:** A: bound the criteria; B: add cancellation/timeout; C: both.
- **Recommendation:** A + C.
- **Verification:** A huge value is rejected at create/submit; full gate.

### AUD-2026-12-12-124 — Service security and availability edge cluster

- **Expected invariant:** Authenticated endpoints have bounded work, bounded
  storage, bounded temp state, and explicit retention.
- **Observed:** The table row lists the confirmed sub-items: unchecked
  simulation window arithmetic, inline analysis CPU, email work before the
  idempotency check, no verify rate limit, timing enumeration, open registration
  by default, predictable model-config temp dirs, missing temp sweeps, model
  compute without cancellation, unbounded evidence reads, no email-log
  retention, a process-local history gate, and `FileMailer` overwrite.
- **Impact:** A credible authenticated resource-exhaustion, timing, local-temp,
  and metadata-growth surface; several sub-items are code-read only.
- **Options:** A: fix each and add targeted tests; B: record accepted residual
  risk; C: split into separate remediation issues.
- **Recommendation:** A + C.
- **Verification:** One test per sub-item; full Composed/HA tiers where
  applicable.

### AUD-2026-12-12-125 — Data ingestion and coverage boundary gaps

- **Expected invariant:** The data boundary rejects an input it cannot process,
  bounds memory and catalog size, and reports coverage that matches the
  timeframes the model can use. A first-class H4 series is not silently absent
  on session instruments.
- **Observed:** The tolerant path pushes one `SkippedRow` per failure without a
  cap (`tolerant.rs:188-198`); both paths split a whole line into a borrowed-field
  vector (`ingest.rs:176-191`; `tolerant.rs:49-63`) under a 512 MiB upload cap;
  no row-count cap is applied before the catalog row is written
  (`ingest.rs:168-249`), while the series caps are 100k/600k. Coverage counts a
  mid-series partial bucket as a gap and excludes gaps from the denominator
  (`ladder.rs:247-270,321-337`; `routes/inspect.rs:184-191`), so a missing bucket
  can yield `coverage_share = 1.0`. H4 requires 240 M1 candles
  (`bucket.rs:74-82`); a weekly session drops the Sunday/Friday boundary buckets
  (`timeframe_set.rs:352-394`; `data-v3.md:76-105`).
- **Impact:** A malformed upload can exhaust memory or the catalog; a dataset can
  be `201` and then unprocessable; coverage can overstate admissibility; a
  session H4 series loses boundary bars.
- **Options:** A: cap line length, field count, accepted rows, and detailed
  skipped rows; B: share one coverage definition; C: make H4 session-aware or
  forbid H4 for session configs.
- **Recommendation:** A + B + C.
- **Verification:** Large-line/512 MiB, 600,001-row, mid-series-partial, and
  weekly-session H4 tests; full gate.

### AUD-2026-12-12-126 — Data-service catalog and retention edge drift

- **Expected invariant:** The catalog’s validity, actions, content id, and
  retention describe what the server will actually accept, serve, and keep.
- **Observed:** The table row lists the confirmed sub-items: extra config files
  outside `config_hash`, `erase` advertised while references exist, existing
  object bytes trusted, predictable staging names, v5 fallback marked valid
  without cross-check, temporal-only partition coverage, coarse tolerant
  reasons, artifact retention without retry, and memory `created_at` drift.
- **Impact:** Catalog validity/actions can disagree with server behavior; an
  extra file can make an otherwise identical config unstoreable in another
  profile; a corrupt object is not healed; v5 cross-invalid configs look valid;
  partition/quality signals can mislead; a transient artifact-delete failure
  leaks bytes.
- **Options:** A: fix each and add targeted tests; B: document accepted behavior;
  C: split into remediation issues.
- **Recommendation:** A + C.
- **Verification:** One test per sub-item; full Composed tier for the
  Postgres/object paths.

## Corrections

- **2026-12-12 — AUD-2026-12-12-101 arithmetic:** The illustrative dictionary
  values in the original detail block were miscomputed. The largest absolute
  return fraction in the four-trade fixture is `0.03`, not `-0.02`; the
  dictionary values are therefore `outlier_expectancy_delta = 54.1667` and
  `outlier_profit_factor_delta = 1.3333`, not `-45.8333` and `-4`. The old
  implementation returned `-24.99625` and `0`, which still demonstrates the
  mixed-unit and wrong-selection defect. The fix now matches the corrected
  values. This correction is appended; the published evidence is not rewritten.

## Planner verification (sequential pass)

The human approved proceeding. The same session performed the Planner pass:

- Every Critical and Major finding was re-read at the cited path; the analytics,
  identity, model-event, shell-profile, contract-route, stage-gate, research,
  outbox, simulation, and data findings were checked against the current code.
  The analytics formulas and the shell environment/profile behavior were also
  reproduced in a standalone process where a command was available.
- The grouped Minor findings were code-read; the Planner should split each
  group into separate fix issues before execution.
- No code, test, issue, or pull request was changed by this pass. This is a
  sequential same-session role pass, not independent review.
- Findings were published as `Triaged`; the approved remediation plan executed
  all 26 and moved them to `Fixed`. Independent closure verification by the
  Improvement Verifier remains a separate pass.

## Unexamined areas and limitations

- The Compose, multi-host, and HA tiers were not started. The full local gate
  passed, but live Postgres, RabbitMQ, MinIO, Playwright e2e, migration
  concurrency, and HA failover are not verified by this audit.
- The historical Git history, released tags, and released images were not
  re-audited; the baseline is the current `main` commit.
- The generated indicator/event verification matrices were spot-checked for
  counts and shape, not re-derived row by row.
- The `docs/audits` and `docs/refactors` historical records were deliberately
  not read; this audit is independent.
- Ignored Python bytecode caches (`tools/*/__pycache__/*.pyc`) exist in the
  local worktree. They are untracked, excluded by `.gitignore` and
  `.dockerignore`, and are not part of the repository or the image; they are
  local residue from the retired Python tooling, not a tracked Python file.
- Performance and load behavior, and the full security threat model, were not
  benchmarked; the audit's security review is limited to the code paths
  inspected here.
- The model-engine, data engine/service, services/security, and client
  contract parity specialist passes are incorporated. The data and service
  findings that depend on Postgres, a broker, an object store, or a Windows host
  were verified by code reading; those tiers were not started. The client pass
  did not run Playwright or a Windows host. The grouped Minor findings were
  code-read and are intended to be split by the Planner.
- No live Compose, multi-host, HA, Windows, Playwright, or broker/object-store
  test was run.

## Related documents

- [Audit format](../README.md)
- [Audit Workflow](../../workflows/audit-workflow.md)
- [`AGENTS.md`](../../../AGENTS.md)
- [Metric dictionary](../../manual/21-metric-dictionary.md)
- [Identity and naming](../../architecture/identity-and-naming.md)
- [Release index](../../releases/README.md)
