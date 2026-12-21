# Whole-Project Audit — 2026-12-21

- Date: 2026-12-21 (UTC)
- Status: Published
- Baseline: `main` at `fe6b6678`
- Remediation plan: [`docs/execution-plans/2026-12-21/whole-project-audit-remediation.md`](../../execution-plans/2026-12-21/whole-project-audit-remediation.md)
- Scope: whole repository (engine crates, application/service crates, clients, deployment, tooling, governance, and living documentation)
- Method: read-only code and contract inspection, targeted read-only reproductions compiled under `/tmp/opencode`, and the verification commands listed below. No code, test, issue, or pull request was modified.
- Prior audit documents: not consulted as input; all findings were derived from the current tree.

## Verification commands observed

| Command | Observed |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `CARGO_TARGET_DIR=$PWD/target/gate cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `CARGO_TARGET_DIR=$PWD/target/gate cargo test --workspace --no-fail-fast` | all runnable tests passed; Postgres-only concurrency tests remain ignored without `QR_TEST_DATABASE_URL` |
| `CARGO_TARGET_DIR=$PWD/target/gate RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps` | exit 0 |
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| `cd apps/web && bun test` | 336 passed, 0 failed |
| `cd apps/web && bun run check` | 0 errors, 0 warnings |
| `skopeo inspect --config docker://batonogov/patroni-docker@sha256:0de7dc8bc5919c76721bee1475ed30155b1848c0a6bac7298605bf39eef1a7eb` | `User=postgres`, `Entrypoint=["/usr/bin/patroni"]`, `Cmd=["/etc/patroni/config.yml"]` |
| `wc -l deploy/v3/test.sh apps/web/src/lib/SimulationChart.svelte` | `1088`, `1186` |
| `bash -c 'set -e; chmod 600 /tmp/opencode/missing-compose.env; echo continued'` | exit 1 (`chmod` ENOENT) |
| Remote `copy_one` snippet against a non-empty target directory | exited 0 after `rmdir`/`cat` errors because `chmod` succeeded on the directory |

Not run: `tools/gate.sh` end-to-end (including `bun run build` and Playwright), composed, multi-host, and HA tiers. Those remain unverified in this audit.

## Findings table

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-21-01 | Critical | data | Close timestamp convention is ignored when deriving higher timeframes and availability | `crates/quantrule-data/src/timeframe_set.rs:138-146,401-433`; `crates/quantrule-data/src/ladder.rs:75-90`; `crates/quantrule-data/src/bucket.rs:49-55`; repro `/tmp/opencode/repro_close2` | Derived bars are misaligned and can be marked available before their last M1 input | A: bucket by close interval and timestamp derived bars by close; B: reject close convention for derived ladders; C: normalize close rows to open timestamps at ingestion | A | Close-convention M1 fixture asserting M5/H1 timestamps, close, availability, and prefix causality; `cargo test -p quantrule-data` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-02 | Critical | shell | `run charts <run_id> .` deletes the target directory contents before failing | `crates/quantrule-shell/src/command/dispatch/run.rs:108-144`; `crates/quantrule-shell/src/command/parse/run.rs:151-157`; repro `/tmp/opencode/rmdot_bin` | A read command can wipe the operator's working directory or an existing folder | A: refuse `.`, `..`, root, and absolute paths and never delete the target; B: refuse a non-empty target; C: require explicit `--force` for replacement | A | Regression tests for `.`, `..`, `/`, and a pre-existing non-empty directory; `cargo test -p quantrule-shell` | In progress | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-03 | Major | model/backtest | Strategy context alignment uses open-convention close arithmetic under close timestamp convention | `crates/quantrule-app/src/stages/backtest.rs:321-325`; `crates/quantrule-app/src/stages/strategy/bundle.rs:370-388`; `docs/config/2026-12-17/canonical-ohlcv.md:86-89` | Under close convention, context bars can be stale or future relative to the execution bar close | A: pass `timestamp_convention` into both feeds and compute bar close per convention; B: normalize to open timestamps before strategy projection; C: reject close convention for strategy runs | A | Close-convention 5m/1h fixture asserting the exact context bar and no future context; `cargo test -p quantrule-app -p quantrule-backtest` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-04 | Major | model/report | Report, provenance, and session coverage treat close timestamps as open times under close convention | `crates/quantrule-model/src/report/flat.rs:424-454`; `crates/quantrule-app/src/artifact/model_bundle/elpm_bundle.rs:79-90`; `crates/quantrule-app/src/artifact/model_bundle/bundle.rs:220-229`; `crates/quantrule-model/src/calendar.rs:187-245` | `first_open_time`, `last_open_time`, `latest.open_time`, provenance times, and session coverage are wrong by one bar interval | A: pass convention/metadata into `FlatReport` and provenance and compute `bar_start`; B: rename fields to canonical timestamp and document; C: normalize canonical timestamps to open convention | A | Close-convention report/provenance fixture asserting open time equals `timestamp - timeframe_secs` and session coverage; `cargo test -p quantrule-model -p quantrule-app` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-05 | Major | model/performance | ELPM grid generation can hang for a small span far from the anchor | `crates/quantrule-model/src/grid.rs:95-129`; `crates/quantrule-app/src/config/model_v5.rs:26-120`; repro `timeout 3s /tmp/opencode/repro_grid` exited 124 | A config such as `k_min=2_000_000_000`, `k_max=2_000_000_010` passes the span bound and loops billions of quantization steps | A: bound `max(abs(k_min), abs(k_max))` (generation steps), not only boundary count; B: require `k_min <= 0 <= k_max` and cap anchor distance; C: reject spans whose generation distance exceeds the cap | A | Test that a small span far from anchor is rejected promptly; `cargo test -p quantrule-model grid` and `cargo test -p quantrule-app model_v5` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-06 | Major | model | ELPM grid uses recursive quantization instead of contracted `B(k) = Q(A * r^k)` | `crates/quantrule-model/src/grid.rs:114-129`; `docs/model/2026-12-20/elpm.md:48-55`; repro `/tmp/opencode/repro_grid_boundary` shows `k=5`: grid `1.0125`, direct `1.0126` | Grid boundaries, representatives, bins, and ELPM pressure readings diverge from the published model contract | A: compute `B(k)` from the anchor and power of the registered multiplier deterministically; B: amend the contract to the recursive rule with a frozen golden fixture; C: freeze a golden boundary table and test every line | A | Boundary golden test at `k=5` and beyond, plus ELPM golden fixture; `cargo test -p quantrule-model` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-07 | Major | model-service/store | Model bundle cache key ignores image digest while domain/ELPM provenance includes it | `crates/quantrule-model-service/src/bundle.rs:163-176,246-269,308-358`; `crates/quantrule-model-service/src/routes.rs:830-850`; `crates/quantrule-app/src/artifact/model_bundle/bundle.rs:517-527` | A rebuilt image with the same dependency token reuses old bundles with stale provenance, or fails publish on provenance hash mismatch | A: include image/code identity in the bundle prefix and cache key; B: remove image-specific fields from cached artifact provenance; C: verify cached artifact hashes and rebuild on mismatch | A | Two-image-digest test asserting distinct keys and no cross-image reuse; `cargo test -p quantrule-model-service` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-08 | Major | model/api/clients | ELPM code spaces are unregistered, collide with `unavailable_reasons`, and clients hand-code labels | `crates/quantrule-model/src/elpm.rs:352-365`; `docs/registry/indicators.json:9073-9080`; `apps/web/src/lib/labels.generated.ts:180-187`; `crates/quantrule-shell/src/output/models.rs:93-108`; `apps/web/src/lib/ElpmReportPanel.svelte:49-59,86` | ELPM reason codes 1..7 overlap generated reason codes 1..6 with different meanings; shell and browser diverge on labels | A: register distinct ELPM code maps, generate both clients from them, and check them; B: keep raw numeric codes in both clients and document; C: use distinct field names and a generated table | A | Registry/labels check and shell/browser parity tests for ELPM reason, coverage, and side codes; `qr-governance check --all`; `bun test` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-09 | Major | shell/security | Malformed stored `session.json` blocks explicit tokens and `auth login` | `crates/quantrule-shell/src/session.rs:69-87`; `crates/quantrule-shell/src/auth_store.rs:103-124`; reproduced with `--token abc health` and `auth login` | A corrupt/legacy session file locks the CLI out of every command, including the recovery path | A: defer stored-session parsing until no explicit/environment token exists and allow auth login/logout/status to recover; B: treat a malformed stored session as absent; C: skip the stored session only for auth commands | A | Tests with corrupt `session.json` plus `--token`, `QUANTRULE_TOKEN`, and `auth login`; `cargo test -p quantrule-shell` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-10 | Major | shell/browser | Markdown report export formats numbers differently in the shell and browser | `crates/quantrule-shell/src/output/export.rs:61-75,128-160`; `apps/web/src/lib/reportExport.ts:38-71`; tests `crates/quantrule-shell/tests/cases/run.rs:498-507` vs `apps/web/src/lib/reportExport.test.ts:48-55` | The same run exports fractions in the shell and percentages/currency in the browser, misleading units | A: apply the generated view formats in the shell Markdown export; B: make the browser emit raw fractions and update contract/tests; C: define raw-only export for both | A | Shared golden Markdown parity fixture and both client tests | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-11 | Major | browser/contract | Browser does not block on a client contract hash mismatch | `apps/web/src/lib/connection.ts:53-65`; `apps/web/src/lib/connection.svelte.ts:109-120`; `apps/web/src/App.svelte:181-198,212-215`; `docs/architecture/client-conformance.md:24` | A stale browser bundle keeps issuing requests and rendering data against an incompatible contract | A: gate the app and API calls on `mismatch`/`contract_mismatch`; B: render only the Connection screen on mismatch; C: update docs/tests to accept a warning (not recommended) | A | Fixture/e2e stale-contract test asserting no data calls and only the Connection surface; `bun test` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-12 | Major | analytics | First monthly/yearly return uses peak equity instead of initial cash | `crates/quantrule-research/src/analysis/metrics_helpers.rs:48-51,90-93`; `crates/quantrule-research/src/analysis/mod.rs:365-366`; portfolio ledger uses initial cash at `crates/quantrule-backtest/src/portfolio/ledger.rs:565,579-582`; repro `/tmp/opencode/repro_monthly` printed `-0.0833` instead of `+0.10` | First-period return and all derived monthly/yearly metrics are wrong whenever the peak exceeded initial cash | A: pass `costs.initial_cash` into `monthly_returns`/`yearly_returns` as the first prior equity; B: derive from the first equity point and initial cash; C: return null when initial cash is unavailable | A | Fixture with `initial_cash=10000`, first-month equity `11000`, peak `12000` expects `+10%`; `cargo test -p quantrule-research` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-13 | Major | analytics | Trade-to-regime attribution reads future benchmark regimes and is offset | `crates/quantrule-research/src/analysis/metrics_cost_statistics.rs:709-718,748-776` | Trade regime counts/win rates and regime returns use future benchmark data (e.g. equity index 20 reads `series[39]`, benchmark index 59) | A: map trade day `i` to `series` offset `i - REGIME_WINDOW` only when `i >= REGIME_WINDOW`; B: align trades to the prior completed regime bar and skip warmup; C: reject trades before the regime window | A | Fixture with trades before/after the 20-day warmup and a regime change asserting the expected regime; `cargo test -p quantrule-research` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-14 | Major | model/determinism | `SpecRun::compute` ignores declared panel order and accepts extra panel instruments | `crates/quantrule-model/src/spec/v2.rs:501-514,536-554`; `crates/quantrule-model/src/panel.rs:90-103`; `docs/model/2026-12-17/multi-model-contracts.md` | The same v2 spec can produce different cross-asset readings/events when callers reorder or add panel instruments | A: build the panel in `spec.panel_instruments` order and reject missing/extra instruments; B: validate exact set and order and error on mismatch; C: normalize by name while preserving declared leader | A | Tests with reversed panel order and an extra instrument; `cargo test -p quantrule-model` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-15 | Minor | simulation/data | `parse_utc` accepts invalid dates/negative clock fields and rejects documented offset-less forms | `crates/quantrule-simulation/src/bundle.rs:336-402,404-435`; repro `/tmp/opencode/repro_parse_utc`: `2018-02-31` ok, `2018-01-01T-1:00:00` ok, `2018-01-01T01:00` error | Malformed marks/window bounds silently normalize to another timestamp; documented input is refused | A: validate calendar day against month/leap year, reject negative fields, and accept missing offset as UTC or correct rustdoc; B: reuse `quantrule_data` timestamp validation | A | Invalid-date, negative-time, offset-less, and offset round-trip tests; `cargo test -p quantrule-simulation` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-16 | Minor | simulation | Public simulation configs bypass validation and can overflow on extreme horizons | `crates/quantrule-simulation/src/exit.rs:38-69,313`; `crates/quantrule-simulation/src/meta.rs:180-220,312`; `crates/quantrule-simulation/src/check.rs:132-147,666-676,736-748`; repro `/tmp/opencode/repro_exit` panicked at `exit.rs:313` | Invalid public API input can panic in debug or wrap in release; documented check limits are bypassed | A: use `checked_add`/`saturating_add` and call `validate()` in every build entry point; B: validate exit/meta/side-filter configs at construction; C: reject extreme horizons at deserialization | A | `usize::MAX` horizon regression tests and validation tests; `cargo test -p quantrule-simulation` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-17 | Minor | model | Measured-move ambiguity does not trigger when the bar merely equals the invalidation origin | `crates/quantrule-model/src/readings/extended/domain_extra.rs:577-593`; `crates/quantrule-model/src/events/extended/domain_events.rs:235-249`; `docs/model/2026-12-17/model-constructs.md:80-85` | A bar touching target and origin exactly emits a hit event instead of ambiguous state `2` | A: use inclusive touch (`<= origin` / `>= origin`) for invalidation; B: define strict origin penetration in contract and test; C: treat equality as ambiguous explicitly | A | Equality edge tests for both directions and event non-emission; `cargo test -p quantrule-model` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-18 | Minor | model/report | Promoted session events are omitted from the flat report and v1 spec evaluator | `crates/quantrule-model/src/report/flat.rs:519-525`; `crates/quantrule-model/src/spec.rs:616-626`; `crates/quantrule-model/src/timeframe.rs:516-524`; `crates/quantrule-app/src/artifact/model_bundle/event_csv.rs:19,55` | `report.json` counts and v1 conditions disagree with `events.csv` and the strategy snapshot for opening-range events | A: feed `all_events()` (or explicitly session events) into both projections; B: keep v1 spec core-only and document the exclusion; C: add session events to extended counts and v1 predicate index | A | Report and v1-spec tests using a promoted opening-range event; `cargo test -p quantrule-model` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-19 | Minor | model/events | POC-cross event fires on equality and can report the wrong direction | `crates/quantrule-model/src/events/extended/profile.rs:151-171`; `docs/registry/indicators.json:3996-4004` | A move ending exactly at POC emits a spurious cross, often with direction `-1` | A: use strict cross-up/cross-down predicates and derive direction from the crossing side; B: use shared `cross_up_value`/`cross_down_value` semantics; C: suppress equality and add explicit tests | A | Equality and crossing tests for both directions; `cargo test -p quantrule-model` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-20 | Minor | browser/determinism | Session expiry renders relative status from the client wall clock | `apps/web/src/lib/AccountPanel.svelte:46,63,221-244`; `docs/architecture/client.md:144` | The same server fixture produces different DOM and can misstate expiry under clock skew | A: render only the server `expires_at` text; B: use a server-supplied reference instant; C: document the exception and mock the clock in tests | A | Fixed-clock fixture test asserting deterministic expiry text; `bun test` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-21 | Minor | browser/usability | Help screen command “docs” links target unserved repository paths | `apps/web/src/lib/HelpPanel.svelte:276-279`; `apps/web/src/lib/generated/contract.ts:305`; `crates/quantrule-gateway/src/static_files.rs:28-37`; `Dockerfile:102` | Every command docs link opens the SPA fallback instead of the manual | A: remove the link or point to a served route/repository URL; B: serve the manual from the gateway; C: generate an in-app docs route | A | E2E/link test resolving the href to document content | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-22 | Minor | docs | Stale client counts/gap text and missing `/models` HTTP API routes | `apps/web/README.md:51`; `docs/architecture/client.md:25`; `docs/manual/10-gui-reference.md:77`; `docs/architecture/http-api.md:25-50`; `crates/quantrule-gateway/src/server/routes.rs:64-65` | Operators/agents read a stale 98-command count, a nonexistent v2 create gap, and an incomplete HTTP route reference | A: update the literals and add `/models`, `/models/selection/{config_id}` to the route table; B: extend doc checks to these files; C: generate the route table from the route registry | A | Governance doc/route check and diff review | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-23 | Minor | shell/input | `QUANTRULE_API_URL` is not validated despite the documented failure | `crates/quantrule-shell/src/session.rs:48-53`; `crates/quantrule-shell/src/client.rs:100-122,430-432`; `docs/manual/13-client-access.md:110`; `docs/manual/agent-runbook.md:100`; repro `QUANTRULE_API_URL='not a url' quantrule health` retried three times and reported unreachable | Misconfiguration is reported as a transport outage and retried; docs promise a specific validation error | A: validate an absolute `http`/`https` URL before any request; B: update the manual to match retry behavior; C: reject unsupported schemes in `Client::new` | A | Invalid/unsupported URL tests returning a usage error before transport; `cargo test -p quantrule-shell` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-24 | Minor | browser/contract | Browser invents `token.invalid`, which is not in the shared error catalog | `apps/web/src/lib/AccountPanel.svelte:142`; `crates/quantrule-api/src/error.rs:12-160`; `docs/manual/12-troubleshooting.md:8` | Clients/agents receive a stable-looking code absent from `ERRORS` and the manual | A: use inline validation text or a contracted code (`auth.invalid`/`account.invalid`); B: add `token.invalid` to the contract and all docs (not recommended); C: add a conformance test rejecting unknown codes | A | Conformance test rejects hard-coded unknown codes; `bun test` and contract check | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-25 | Minor | shell/output | `run charts` human output omits the documented `run_id` | `crates/quantrule-shell/src/output/run.rs:383-404`; `crates/quantrule-shell/src/command/dispatch/run.rs:145-164`; `docs/architecture/command-surface.md:92`; test `crates/quantrule-shell/tests/cases/run.rs:113-145` | Text output and `--json` differ on run identity; documented output is incomplete | A: print `run_id:` in `output::run_charts`; B: update the command contract to omit it; C: add the run id to the footer | A | Printed-output assertion for `run_id` in the charts case; `cargo test -p quantrule-shell` | In progress | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-26 | Major | security/deploy | Derived Patroni image runs as root and its inherited entrypoint ignores the rendered command | `deploy/v3/images/patroni/Dockerfile:9-27`; `skopeo inspect --config docker://batonogov/patroni-docker@sha256:0de7dc8bc5919c76721bee1475ed30155b1848c0a6bac7298605bf39eef1a7eb` reports `User=postgres`, `Entrypoint=["/usr/bin/patroni"]`; `crates/quantrule-deploy/src/render/infra.rs:290-294,614-618`; `docs/config/2026-11-23/internal-tls.md:94` | The derived image runs PostgreSQL/Patroni as root, violating the non-root contract, and its `command:` wrapper is passed as arguments to Patroni instead of being executed, so the stateful unit cannot start as rendered | A: reset `USER postgres` after package install and override `entrypoint` to `/bin/sh` or bake the wrapper; B: run `/usr/bin/patroni` directly with env from an image entrypoint script; C: set `entrypoint: ["/bin/sh", "-c"]` in the rendered unit | A | Inspect built image `User`/`Entrypoint` and a rendered-unit startup test; `cargo test -p quantrule-deploy` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-27 | Major | deploy/observability | Manager-quorum metric counts every Ready Swarm node instead of Ready managers | `tools/observability.sh:334-345`; `crates/quantrule-deploy/src/render/observability/rules.rs:245-254`; `deploy/v3/deploy.example.json` (11 hosts, 3 managers); `deploy/v3/test.sh:404-409` | On any topology with workers, one lost manager still reports 10 Ready nodes and `SwarmManagerQuorumAtRisk` (`< 3`) and `SwarmManagerQuorumLost` (`< 2`) never fire; the all-manager lab masks the defect | A: filter managers (`docker node ls --filter role=manager --format '{{.Status}}'`) before counting; B: count `ManagerStatus` `Leader`/`Reachable`; C: scrape manager count from Swarm API | A | Fixture with managers and workers asserting the metric and alert threshold; `cargo test -p quantrule-deploy`; shell test for `manager_quorum` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-28 | Major | deploy/DR | Scratch DR prepare aborts before creating its env file because `chmod` runs first | `deploy/v3/dr/scratch.sh:107-124,334-336`; `deploy/v3/dr.sh:65,363`; `bash -c 'set -e; chmod 600 /tmp/opencode/missing-compose.env; echo continued'` exited 1 | `dr_scratch_prepare` chmods `$DR_SCRATCH_ROOT/env/compose.env` before the redirection creates it; under `set -e` every scratch DR drill fails before restore and writes only Unverified evidence | A: remove the premature `chmod` and keep the post-write `chmod` under `umask 077`; B: create the file with `install -m 600 /dev/null` first; C: guard with `[ -e ]` before `chmod` | A | Shell test executing `dr_scratch_prepare` in a temp root; `bash -n deploy/v3/dr.sh deploy/v3/dr/scratch.sh` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-29 | Major | docs/operations | Restore-after-reset runbook fails because the target has no `qr_*` databases or roles | `docs/architecture/operations.md:119-123`; `Makefile:107-110,46-55`; `tools/restore.sh:19-24,251-269`; `compose.yaml:363-385`; `tools/test_backup.sh:424-433` | After `make reset`, `restore.sh` starts only Postgres/MinIO and queries `qr_gateway`/`qr_catalog`/`qr_evidence`/`qr_simulation`; those databases and owner roles are created only by `db-bootstrap`, which runs during `make up`, so the documented restore-before-`make up` procedure aborts at the first `psql` | A: make `restore.sh`/`make restore` run `db-bootstrap` on a fresh target before restoring, and update the runbook; B: document and test an explicit bootstrap-then-restore sequence; C: have `restore.sh` create the fixed databases and roles itself | A | Test restoring into a reset stack without manual bootstrap; `bash -n tools/restore.sh`; backup/restore integration test | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-30 | Major | security/build | `.dockerignore` and the build-context checker miss multi-host rendered secrets and `secrets.env` | `.dockerignore:13-16`; `deploy/multi-host/README.md:73-77`; `crates/quantrule-deploy/src/render/v2.rs:262-282`; `deploy/multi-host/secrets.example.env:1-7`; `crates/quantrule-governance/src/checks/build_context.rs:14-15,34-40` | `deploy/multi-host/secrets.env` and `deploy/multi-host/env/` (including `infra.env` with Postgres, MinIO, and RabbitMQ passwords) are sent in the Docker build context and missed by the checker, which only requires the four legacy secret/PKI paths | A: add `deploy/multi-host/env`, `deploy/multi-host/secrets.env`, or `deploy/` to `.dockerignore` and extend `PRIVATE_CONTEXT_PATHS` with a regression test; B: render operator secrets outside the repository by default; C: build with a minimal context and explicit allowlist | A | Regression test asserting `.dockerignore` excludes rendered multi-host paths; `qr-governance check --all` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-31 | Major | workflow/release | `tools/soak.sh` still defaults to a 72-hour "release gate" contradicting the accepted 48-hour boundary | `tools/soak.sh:6-7,30,102`; `docs/adr/2026-11-29/1230-programme-boundary.md:39-40,54-55`; `crates/quantrule-governance/tests/soak_tool.rs:30-37` | Operators and the governance test treat a 72-hour soak as the gate even though a 72-hour soak is a permanent non-goal and the 48-hour Compose soak is the final evidence | A: change the default to `48h`, update header/usage/preview and tests, and label longer runs as non-goal samples; B: keep the duration configurable but make preview/tests state 48h is the gate; C: reject durations above 48h unless an explicit non-goal flag is passed | A | `tools/soak.sh --preview` and governance test assert 48h; `cargo test -p quantrule-governance soak_tool` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-32 | Minor | deploy/tooling | Remote `copy_one` scripts lack `set -e` and can report success after a failed write | `tools/stateful.sh:226-230`; `tools/observability.sh:151-155`; repro of the remote script against a non-empty target directory exited 0 after `rmdir`/`cat` failures because `chmod` succeeded on the directory | A failed config/secret copy can print `copied ...` while leaving stale or missing files, so services may start with wrong configuration | A: prefix the remote script with `set -eu`, quote paths, and verify a regular file and mode before printing success; B: write to a temp file and atomically `mv` into place; C: fail if the target exists as a directory | A | Shell test with a fake remote target directory asserting non-zero exit; `bash -n tools/stateful.sh tools/observability.sh` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-33 | Minor | docs/deploy | Multi-host README §11 backup/queue runbook and firewall port disagree with implemented tools | `deploy/multi-host/README.md:285-291,297-310,226,237`; `tools/backup_lib.sh:16`; `tools/backup.sh:4-11`; `tools/queue-definitions.sh:10-14,135-142`; `deploy/multi-host/compose.infra.yaml:151` | Operators may believe four-database backup is unsupported, store a credential-bearing raw definitions file, and open `5672` instead of the TLS-only `5671` | A: update §11 to reference the wrapper/`tools/backup.sh` four-database flow and `tools/queue-definitions.sh`/`queue-rebuild.sh`, and replace `5672` with `5671`; B: generate these runbook snippets from the tool contracts; C: add a doc check for the port and tool names | A | Doc check/diff review; `qr-governance check --all` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-34 | Minor | governance | `py-guard` interpreter-reference scope is narrower than its documented claim | `crates/quantrule-governance/src/checks/py_guard.rs:8,42-49`; `tools/README.md:21`; `.github/workflows/release.yml:314`; `cargo run --quiet -p quantrule-governance -- check --all` passes | `.py` files are scanned tree-wide, but interpreter references are scanned only in `crates`, `apps`, `docker`, and `Dockerfile`; a real `python3` reference in `.github/workflows/release.yml` is not flagged, and references under `tools/`, `deploy/`, or `Makefile` would also be missed | A: broaden interpreter-reference scanning to tracked code/tooling/CI files with explicit guard allowlists, or narrow the documented claim to the product tree; B: scan code/config extensions across the repository; C: add regression fixtures for `tools/` and `.github/` | A | Fixture with `tools/check.sh` containing `python3` fails; `qr-governance check --all` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-35 | Minor | governance | `file-size` scans only `crates/**/*.rs`; non-Rust sources over 1,000 lines pass the gate | `crates/quantrule-governance/src/checks/file_size.rs:11-15,40-50`; `AGENTS.md:131`; `docs/workflows/refactor-workflow.md:117`; `wc -l deploy/v3/test.sh` = 1088; `wc -l apps/web/src/lib/SimulationChart.svelte` = 1186; `docs/execution-plans/2026-11-24/1111-backup-dr.md:206` | The hard 1,000-line source limit is unenforced for shell, Svelte, TypeScript, and deploy sources; `deploy/v3/test.sh` and `SimulationChart.svelte` exceed it with no recorded justification while governance passes, and the plan's `test.sh` line-count evidence is stale | A: extend the checker to hand-maintained source files under `apps/web`, `deploy`, `tools`, and `crates` with generated/test-table exemptions, then split over-cap files; B: narrow the rule to Rust and update AGENTS/workflow docs; C: split the files and add an advisory report without a hard gate | A | `wc -l` at or below 1,000 for both files; fixture over-cap `.svelte`/`.sh` fails; `qr-governance check --all` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-36 | Minor | deploy | v2 queue URL substitutes the queue password without percent-encoding | `crates/quantrule-deploy/src/validate/v2.rs:161-190,574-593`; `crates/quantrule-deploy/src/render/v2.rs:42,108,402-443`; `deploy/multi-host/deploy.example.json:36` | A valid 16+ character password containing `@`, `/`, `%`, `#`, or `:` produces an invalid or misparsed `amqps://` URL, so evidence/backtest services cannot connect; database passwords are encoded, queue passwords are not | A: percent-encode queue username/password when rendering `queue_url` (or use structured endpoint fields); B: reject queue passwords containing URL-reserved characters in validation; C: require an operator-supplied encoded queue URL | A | Render test with a URL-reserved queue password asserting the parsed URL decodes to the original; `cargo test -p quantrule-deploy` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-37 | Major | simulation/API | Simulation meta and check views return rendered labels and prose for numeric codes | `crates/quantrule-simulation/src/meta.rs:258-259,267,339-345,563-578`; `crates/quantrule-simulation-service/src/research.rs:212-246,665-741`; `crates/quantrule-api/src/simulation.rs:444-446,462,471-473`; `docs/architecture/http-api.md:172,191` | The service maps numeric EMA-stack/RSI-zone/ATR-bucket codes to words and builds prose failure strings, so clients cannot use one generated label table and server/client wording can drift | A: return numeric codes/nulls and map them in both clients; B: register code maps, generate client labels, and keep prose only in clients; C: amend the contract to permit server labels (not recommended) | A | Meta/check fixtures assert numeric fields and client mapping; contract/conformance test; `cargo test -p quantrule-simulation-service` and `bun test` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-38 | Major | evidence/data | Reconciliation marks are not profile-scoped and skipped stage citations can starve later batches | `crates/quantrule-evidence-service/src/reconcile.rs:52-110`; `migrations/0034_reconcile_marks_and_baseline_heads.sql:14-19`; `postgres_runs.rs:412-420,462-471`; `research/ledger/postgres.rs:631-640`; `stage/postgres.rs:919-929`; `runs/memory.rs:565-572,604-609`; `stage/postgres_artifact_refs.rs:31-49` | Shared runs/stages and duplicate improvement IDs across profiles share one mark key, so later profiles lose dataset references and a dataset erase can proceed; unmarked stale citation rows stay at the front of the bounded query and can starve all later references | A: include `profile_id` in the mark key (new migration or encoded key), and mark skipped citation rows terminal or exclude them from the pending query; B: make marks per-profile and add a separate terminal skip mark; C: drop the global marks table and reconcile by per-profile cursor | A | Shared-profile registration and >200 stale-citation starvation tests; `cargo test -p quantrule-evidence-service` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-39 | Major | evidence/stage | Stage completion maps transient store/object failures to HTTP 400, causing the worker to delete the manifest and stop retrying | `crates/quantrule-evidence-service/src/routes/stage_internal.rs:156-165`; `stage/verify.rs:21-32,55-90,166-173`; `crates/quantrule-backtest-service/src/stage/worker.rs:214-230,543-553`; `crates/quantrule-api/src/error.rs:228-243` | Every `record_computed` failure becomes `stage.invalid` 400; the worker treats 4xx except 408/429 as terminal, removes the manifest, and returns Skipped, so a transient Postgres/object-store failure aborts a valid stage until lease expiry | A: map `StageVerifyError::Store` and transient object-store errors to 500/503, distinguish definitive mismatch/missing from transient failure, and keep the manifest for retry; B: classify errors before mapping and retry all non-definitive failures; C: have the worker retry all 5xx and only remove the manifest after a definitive verification rejection | A | Failing-store regression test asserts retry and manifest retained; `cargo test -p quantrule-evidence-service -p quantrule-backtest-service` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-40 | Minor | evidence/API | Raw Axum extractors bypass the `quantrule.api/v1` error envelope | `crates/quantrule-evidence-service/src/routes/runs/compare.rs:26-31`; `routes/runs/trades.rs:27-32`; `routes/governance.rs:158-162`; correct pattern `routes/governance.rs:194-201` | Malformed query values or a non-`u32` programme version return Axum's plain-text rejection instead of JSON `error.code`/`error.message` | A: use `Result<Query<...>, QueryRejection>`/`Result<Path<...>, PathRejection>` and map to `failure(...)`; B: add middleware mapping extractor rejections to the envelope; C: keep plain text and document the exception | A | Malformed query/path tests assert the JSON envelope; `cargo test -p quantrule-evidence-service` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-41 | Major | evidence/actions | Stage `allowed_actions` always advertises `delete` even when deletion is protected | `crates/quantrule-evidence-service/src/actions.rs:62-77`; `routes/stages.rs:648,678,846-850`; `stage/postgres.rs:792-808`; `stage/memory.rs:522-526`; `crates/quantrule-api/src/action.rs:1-6` | Both clients enable a destructive delete control for a stage cited by a run or signal, then the server rejects it with `409 history.protected`; the published action list cannot be trusted | A: include citation state in the stage summary/detail and omit `delete` when the artifact is cited; B: publish a separate protected flag and have clients hide delete; C: leave the action and accept the 409 (not recommended) | A | Cited-stage `allowed_actions` test and delete-409 test; `cargo test -p quantrule-evidence-service` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-42 | Major | simulation/actions | Draft simulation advertises mark/oracle before window selection, and missing selection returns 404 `simulation.not_found` | `crates/quantrule-simulation-service/src/actions.rs:16-27`; `postgres.rs:306-313,650-654`; `research.rs:269-271,485,579`; `routes/mod.rs:163-167`; `routes/marks.rs:77-98,180-186` | A newly created Draft run has no selection, but `allowed_actions` advertises `mark`, `unmark`, and `oracle`; those routes fail with `NoSelection`, mapped to 404 `simulation.not_found` even though the run exists | A: derive actions from selection/mark state (or publish a select action) and map `NoSelection` to `simulation.mark_invalid`/`simulation.locked`; B: hide mark/oracle until selection and use a state error for missing selection; C: auto-select windows during create | A | Draft-state route/action tests and error-code assertions; `cargo test -p quantrule-simulation-service` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-43 | Major | evidence/lineage | Run lineage immutability is not enforced by `PgRunStore::submit`, and memory submit mutates state before lineage validation | `crates/quantrule-evidence-service/src/lineage.rs:6-10,46-54`; `postgres_runs.rs:24-78`; `runs/memory.rs:305-349` | `PgRunStore::submit` only writes lineage when it creates the run, so an existing run with empty or different lineage silently accepts another submission; `MemoryRuns::submit` inserts the run, submission, and notification before `lineage_store.record`, so a lineage conflict returns an error after visible state is mutated | A: compare/insert lineage atomically inside the submission transaction (or route through the lineage store) and validate lineage before memory mutation or roll back on conflict; B: move lineage validation before state mutation and enforce conflict in Postgres; C: make lineage immutable at insert only and document that later submissions cannot change it | A | Store-conformance tests for existing-run conflict and memory rollback; `cargo test -p quantrule-evidence-service` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |
| AUD-2026-12-21-44 | Minor | docs/contract | Simulation docs state the wrong registry version | `docs/architecture/http-api.md:169`; `docs/workflows/simulation-research.md:63`; conflicting current references `docs/architecture/http-api.md:104`, `docs/architecture/identity-and-naming.md:67`; code `crates/quantrule-simulation-service/src/criteria.rs:52-54,424-434` | The docs require registry `2026-12-17.2`, while the service constant and other living docs use `2026-12-20.1` and `ensure_entry_identity` rejects the older value | A: update both living docs to `2026-12-20.1`; B: generate the documented identity from the criteria constants; C: keep historical release notes unchanged and add a doc check for living docs | A | Doc check/diff; `qr-governance check --all` | Planned | [Plan](../../execution-plans/2026-12-21/whole-project-audit-remediation.md) |

## Detail blocks

### AUD-2026-12-21-01 — Close timestamp convention is ignored when deriving higher timeframes and availability

- Expected invariant: Under `timestamp_convention = "close"`, a bar timestamp is its close time; `bar_start = timestamp - timeframe_secs` and `available_at = timestamp` (`docs/config/2026-12-17/canonical-ohlcv.md:86-89`). A derived bar must contain exactly the M1 bars belonging to its interval and must not be available before its last constituent close.
- Observed: `TimeframeSet::aggregate` and `LadderWriter::push_validated` call `timeframe.bucket_start(values.timestamp)` directly (`timeframe_set.rs:412`, `ladder.rs:76`), and `Bucket::new` stores that bucket start (`bucket.rs:54`). A read-only repro with close-timestamped M1 rows `00:01..00:10` printed `5m bar=0 timestamp=1735689900 close=9 available_at=Some(1735689900)`: the M5 bar closes on the `00:09` M1 row but claims availability at `00:05`. `candle_available_at` returns the bucket-start timestamp unchanged for `Close` (`timeframe_set.rs:138-146`).
- Root cause: The data engine has no timestamp-convention input; it always treats a source timestamp as an open time when bucketing and as a close time when computing availability.
- Impact: Supported close-timestamped datasets silently produce shifted derived bars, lose H1/H4 bars at bucket boundaries, and publish derived availability times before the last M1 close (a causality violation).
- Affected contracts/docs: `docs/config/2026-12-17/canonical-ohlcv.md`, `docs/config/2026-10-30/data-v3.md`, `crates/quantrule-data/src/metadata.rs`.
- Dependencies: `TimeframeSet`, `LadderWriter`, `Bucket`, `CanonicalMetadata`.
- Effort: Medium.
- Options:
  - A. Carry `TimestampConvention` into `TimeframeSet`/`LadderWriter`, group M1 rows by close interval, and set derived timestamps and availability from the interval/convention.
  - B. Reject `close` convention for derived ladders until supported.
  - C. Normalize close-timestamp rows to open timestamps at ingestion while retaining the declared convention in metadata.
- Recommendation: A, with regression tests for M5/H1 completeness, timestamp, close, and `candle_available_at`.
- Verification: Add close-convention fixture tests; `cargo test -p quantrule-data`.
- Links: —

### AUD-2026-12-21-02 — `run charts` deletes the target directory contents before failing

- Expected invariant: A read-only chart download must never destroy an existing directory; a refused or unsafe target must leave the filesystem unchanged.
- Observed: `run_charts` extracts to a staging directory and then executes `if directory.is_dir() { fs::remove_dir_all(directory) }` (`run.rs:135-140`). The parser accepts any path, including `.` and `..` (`parse/run.rs:151-157`). A standalone Rust check confirmed `std::fs::remove_dir_all(".")` removes all contents of the current directory and then returns `InvalidInput (os error 22)`; the staging cleanup is also skipped on the error path.
- Root cause: The target path is treated as a replaceable output folder without validating it or requiring an empty/new target.
- Impact: A natural command (`quantrule run charts <run_id> .`) can delete the operator's working directory or an unrelated populated directory.
- Affected contracts/docs: `docs/architecture/command-surface.md` (`run charts`), shell filesystem safety rules in `AGENTS.md` section 3.
- Dependencies: `run_charts`, command parser, staging extraction.
- Effort: Small.
- Options:
  - A. Refuse `.`, `..`, root, and absolute paths; extract to staging and rename only when the target is absent or empty.
  - B. Refuse any non-empty target and write files into a new/empty directory without deleting existing content.
  - C. Require an explicit `--force` flag for replacement and preserve the target otherwise.
- Recommendation: A.
- Verification: Regression tests for `.`, `..`, `/`, and a pre-existing non-empty target; `cargo test -p quantrule-shell`.
- Links: —

### AUD-2026-12-21-03 — Strategy context alignment uses open-convention close arithmetic under close convention

- Expected invariant: At an execution bar, the strategy may read only context bars whose close is at or before the execution bar's close; the timestamp convention determines both close values.
- Observed: `RunFeed::input` computes `execution_close = candle.timestamp() + self.execution as i64` and selects context bars with `*open + *timeframe_secs <= execution_close` (`stages/backtest.rs:321-325`). `ModelBundle::input_with_claims` does the same at `stages/strategy/bundle.rs:370-388`. Under `close`, `candle.timestamp()` is already the close, so the computed close is one execution interval in the future and context timestamps are treated as opens.
- Root cause: Strategy projection does not receive `config.data.timestamp_convention` or canonical metadata.
- Impact: Under close convention, strategy decisions can read a future higher-timeframe bar or miss the context bar that closed at the execution bar, violating causality.
- Affected contracts/docs: `docs/config/2026-12-17/canonical-ohlcv.md`, `docs/architecture/decision-layers.md`, `crates/quantrule-backtest/src/strategy/input.rs`.
- Dependencies: `RunFeed`, `BundleFeed`, `ModelBundle`, `EventStrategyInput`.
- Effort: Medium.
- Options:
  - A. Pass the timestamp convention into both feeds and compute bar close (`timestamp` for close, `timestamp + timeframe` for open) for execution and context selection.
  - B. Normalize canonical timestamps to open convention before strategy projection while retaining metadata.
  - C. Reject close convention for strategy runs.
- Recommendation: A.
- Verification: Close-convention 5m execution with 1h and 15m context; assert the selected context bar and prefix causality; `cargo test -p quantrule-app -p quantrule-backtest`.
- Links: —

### AUD-2026-12-21-04 — Report, provenance, and session coverage treat close timestamps as open times

- Expected invariant: Report/provenance fields named `open_time` are the bar's open time; session coverage evaluates bars by their open time.
- Observed: `FlatTimeframe::compute` sets `first_open_time`, `last_open_time`, and `FlatLatest.open_time` from `candle.timestamp()` (`report/flat.rs:424-454`) with no convention input; `elpm_bundle` and domain bundle provenance do the same (`elpm_bundle.rs:79-90`, `bundle.rs:220-229`). `TradingCalendar::expected_bars` evaluates `timestamp` as the open minute (`calendar.rs:187-245`).
- Root cause: Report/provenance projections do not receive canonical metadata or timestamp convention.
- Impact: Under close convention, reported open times and provenance periods are wrong by one bar interval and session-aware coverage counts the wrong boundary bars.
- Affected contracts/docs: `docs/config/2026-12-17/canonical-ohlcv.md`, `docs/architecture/data-plane.md`, report JSON contract.
- Dependencies: `FlatReport`, `TradingCalendar`, model bundle provenance.
- Effort: Medium.
- Options:
  - A. Pass convention/metadata into `FlatReport` and provenance and compute `bar_start` per convention.
  - B. Rename fields to canonical timestamp and document the convention.
  - C. Normalize canonical timestamps to open convention at ingestion.
- Recommendation: A.
- Verification: Close-convention report/provenance fixture asserting `first_open_time == timestamp - timeframe_secs` and expected session bars; `cargo test -p quantrule-model -p quantrule-app`.
- Links: —

### AUD-2026-12-21-05 — ELPM grid generation can hang for a small span far from the anchor

- Expected invariant: Configuration validation is bounded in time; the grid span bound rejects a range before allocation or iteration (`docs/model/2026-12-20/elpm.md:54-55`, `grid.rs:95-99`).
- Observed: `build_anchored` checks only `boundary_count = k_max - k_min + 1`, then loops `for index in 1..=k_max.max(0)` and `(k_min.min(0)..0).rev()` (`grid.rs:114-129`). With `k_min=2_000_000_000`, `k_max=2_000_000_010`, `anchor=100`, `multiplier=1.0000000000000002`, the span is 11 but the positive loop walks ~2 billion steps; `timeout 3s /tmp/opencode/repro_grid` exited 124, and the same config hangs `elpm_development`.
- Root cause: The bound measures the number of stored boundaries rather than the number of generation steps from anchor index zero.
- Impact: A client-supplied v5 config can make config validation/model computation consume unbounded CPU; the release note's “bounded grid spans” claim is incomplete.
- Affected contracts/docs: `docs/model/2026-12-20/elpm.md`, `crates/quantrule-app/src/config/model_v5.rs`, `crates/quantrule-model/src/grid.rs`.
- Dependencies: `ElpmSettings::new`, `PriceGrid::build_anchored`.
- Effort: Small.
- Options:
  - A. Bound generation distance `max(|k_min|, |k_max|)` against `MAX_GRID_BOUNDARIES` (and/or a lower generation cap) before looping.
  - B. Require `k_min <= 0 <= k_max` and reject ranges whose anchor distance exceeds the cap.
  - C. Generate boundaries with a direct formula while preserving deterministic quantization.
- Recommendation: A (with B as an additional validation rule).
- Verification: Test small span far from anchor returns `TooManyBoundaries`/invalid range promptly; config parse test; `cargo test -p quantrule-model grid` and `cargo test -p quantrule-app model_v5`.
- Links: —

### AUD-2026-12-21-06 — ELPM grid uses recursive quantization instead of contracted `B(k) = Q(A * r^k)`

- Expected invariant: Registered boundaries are `B(k) = Q(A * r^k)` for `k_min..=k_max` (`docs/model/2026-12-20/elpm.md:48-55`, registry formula).
- Observed: `build_anchored` computes `quantize(previous * multiplier)` and `quantize(next / multiplier)` recursively (`grid.rs:114-129`). A read-only repro at `anchor=1.0`, `multiplier=1.0025`, `price_scale=10_000` printed `k=5 grid=1.0125 direct=1.0126`; `k=6 grid=1.015 direct=1.0151`.
- Root cause: Recursive per-step quantization accumulates rounding drift instead of quantizing the power from the anchor.
- Impact: ELPM grid boundaries, representatives, source/destination bins, and pressure readings can differ from the published contract and from any direct implementation of the formula.
- Affected contracts/docs: `docs/model/2026-12-20/elpm.md`, `docs/model/2026-12-20/anchor-activity-and-mass.md`, `docs/registry/indicators.json`.
- Dependencies: `PriceGrid::build_anchored`, `ElpmConfig::build`, `ElpmSettings`.
- Effort: Medium.
- Options:
  - A. Compute `B(k)` from the anchor and the power of the registered multiplier with deterministic exact/fixed-point arithmetic.
  - B. Amend the contract to recursive quantization and freeze a golden boundary fixture.
  - C. Freeze a golden boundary table for the current behavior and test every line.
- Recommendation: A; if the recursive rule is intentional, B with an ADR.
- Verification: Boundary golden test at `k=5` and beyond plus ELPM golden fixture; `cargo test -p quantrule-model`.
- Links: —

### AUD-2026-12-21-07 — Model bundle cache key ignores image digest while provenance includes it

- Expected invariant: A cached model bundle is keyed by every input that changes its bytes; a rebuilt image must not reuse stale provenance or collide with different bytes.
- Observed: `bundle::build` embeds the image digest in `code_identity` and `runtime_version` (`bundle.rs:163-176`), and domain/ELPM bundle provenance records those in `model_portfolio.computation_identity` (`app/artifact/model_bundle/bundle.rs:517-527`). `prefix` takes `_image_digest` but ignores it (`bundle.rs:246-269`); the doc comment still says the image identity is part of the key. `cached_manifest` checks only metadata and artifact existence, not hashes (`bundle.rs:308-358`), and `publish` rejects a hash mismatch for an existing key. A unit test asserts equal keys for different images (`bundle.rs:566-577`).
- Root cause: Selective reuse intentionally dropped the image digest while provenance retained it.
- Impact: After redeploying a rebuilt image with the same dependency token, the service silently reuses a bundle whose provenance names the old image; if the manifest is absent but artifacts remain, publish fails with a hash mismatch.
- Affected contracts/docs: `docs/architecture/data-plane.md` determinism inputs, `docs/architecture/services.md`, model bundle provenance contract.
- Dependencies: model-service bundle cache, `model_bundle_from_with_identity`, object store.
- Effort: Small.
- Options:
  - A. Include the image/code identity in the bundle prefix and cache key.
  - B. Remove image-specific fields from cached artifact provenance if reuse across images is intended.
  - C. Verify cached artifact hashes and rebuild/version the key on mismatch.
- Recommendation: A.
- Verification: Two-image-digest test asserts distinct manifest keys and no cross-image cache reuse; `cargo test -p quantrule-model-service`.
- Links: —

### AUD-2026-12-21-08 — ELPM code spaces are unregistered, collide with generated labels, and clients hand-code labels

- Expected invariant: Model layers publish numbers; each client maps codes to words through one generated table (`AGENTS.md` section 3; `docs/design.md`); code maps are unique and registry-owned.
- Observed: `ElpmUnavailableReason::code` assigns 1..7 to ELPM-specific reasons (`elpm.rs:352-365`). The registry's `unavailable_reasons` assigns 1..6 to different reasons (`docs/registry/indicators.json:9073-9080`) and the generated browser table mirrors that (`labels.generated.ts:180-187`). The shell prints the ELPM reason code raw and maps coverage inline (`output/models.rs:93-108`), and prints `side_code=1` while the browser maps side code to `long` (`ElpmReportPanel.svelte:49-59,86`). No ELPM coverage/side/reason code maps exist in the generated table.
- Root cause: ELPM production integration introduced new numeric code spaces without registering them or adding generated client labels.
- Impact: A client using the generated `UNAVAILABLE_REASONS` table would mislabel ELPM reasons; shell and browser already diverge on side/unknown labels.
- Affected contracts/docs: `docs/model/2026-12-20/elpm.md` section 8, `docs/registry/indicators.json`, `docs/design.md`, client conformance.
- Dependencies: `quantrule-api` ELPM view, registry code maps, labels generator, shell/browser renderers.
- Effort: Medium.
- Options:
  - A. Register distinct ELPM code maps, generate both clients from them, and check them in governance.
  - B. Keep raw numeric codes in both clients and document the deviation.
  - C. Rename fields to distinct code names and add a generated table.
- Recommendation: A.
- Verification: Registry/labels check; shell/browser parity tests for ELPM reason, coverage, and side codes; `qr-governance check --all`; `bun test`.
- Links: —

### AUD-2026-12-21-09 — Malformed stored `session.json` blocks explicit tokens and `auth login`

- Expected invariant: An explicit `--token` or environment token takes precedence over stored state; `auth login` is the recovery path for a broken session.
- Observed: `Session::new` calls `auth_store::load(home)?` before evaluating explicit/environment tokens (`session.rs:69-87`), and `auth_store::load` returns `RunError::Session` for malformed JSON or invalid fields (`auth_store.rs:103-124`). Reproduction with a corrupt `session.json` made `quantrule --token abc health` and `quantrule auth login ...` both exit 1 with the stored-session error.
- Root cause: Stored-session parsing is unconditional and runs before credential precedence.
- Impact: A corrupt/legacy session file locks the CLI out of every command, and the printed remedy (“sign in again or remove the file”) is impossible through the CLI.
- Affected contracts/docs: `docs/architecture/command-surface.md` section 4, `docs/architecture/security.md`, manual client access.
- Dependencies: `Session::new`, `auth_store::load`, command dispatcher.
- Effort: Small.
- Options:
  - A. Defer stored-session parsing until no explicit/environment token is present and allow auth login/logout/status to proceed and overwrite/clear a malformed file.
  - B. Treat a malformed stored session as absent with a warning.
  - C. Skip the stored session only for auth commands and explicit-token calls.
- Recommendation: A.
- Verification: Corrupt-session tests with `--token`, `QUANTRULE_TOKEN`, and `auth login`; `cargo test -p quantrule-shell`.
- Links: —

### AUD-2026-12-21-10 — Markdown report export formats numbers differently in shell and browser

- Expected invariant: Both clients present the same published report with consistent units and precision (`docs/design.md`; shared contract formats).
- Observed: Shell Markdown uses raw `f64::to_string()` for every metric and monthly return (`output/export.rs:61-75,128-160`); browser Markdown uses `VIEWS`/`formatNumber` percent and currency formats (`reportExport.ts:38-71`). The tests pin the divergence: shell expects `| total_return | 0.02 |` (`shell/tests/cases/run.rs:498-507`), browser expects `| total_return | 2.00% |` (`reportExport.test.ts:48-55`).
- Root cause: Two independent report renderers with no shared formatter or parity fixture.
- Impact: The same run exports different documents and apparent units from the two clients.
- Affected contracts/docs: `docs/design.md` (formatting consistency), `contracts/client-surface.json` `RunMetrics` formats, `docs/architecture/command-surface.md` `run export`.
- Dependencies: shell export renderer, browser report export, generated contract formats.
- Effort: Small.
- Options:
  - A. Apply the generated view formats in the shell Markdown export via one shared formatter/table.
  - B. Make the browser emit raw fractions and update the contract/tests.
  - C. Define raw-only Markdown export for both clients.
- Recommendation: A.
- Verification: Shared golden Markdown parity fixture and both client tests.
- Links: —

### AUD-2026-12-21-11 — Browser does not block on a client contract hash mismatch

- Expected invariant: A stale generated contract blocks the browser and stops data requests (`docs/architecture/client-conformance.md:24`).
- Observed: `classify` returns `contract_mismatch` (`connection.ts:53-65`), but `refresh` only clears the profile scope (`connection.svelte.ts:109-120`). `App.svelte` still calls `loadProfiles()` after `initialise()` and renders the full app (`App.svelte:181-198,212-215`); panels gate only `unreachable` (e.g. `RunsPanel.svelte:584-599`). The shell blocks on `version` (`dispatch/version.rs:39-55`).
- Root cause: The contract-mismatch state is treated as a badge rather than a hard gate.
- Impact: A stale browser bundle continues issuing requests and rendering data against an incompatible contract.
- Affected contracts/docs: `docs/architecture/client-conformance.md`, `docs/architecture/client.md`, `apps/web/src/lib/connection.ts`.
- Dependencies: browser connection state, app shell, API client.
- Effort: Small.
- Options:
  - A. Gate the app content and API calls on `mismatch`/`contract_mismatch`/`unauthorized`/`unreachable`.
  - B. Render only the Connection screen and help surface on contract mismatch.
  - C. Update the conformance document to accept a warning (not recommended).
- Recommendation: A/B.
- Verification: Stale-contract fixture/e2e asserting no data requests and only the Connection surface; `bun test`.
- Links: —

### AUD-2026-12-21-12 — First monthly/yearly return uses peak equity instead of initial cash

- Expected invariant: The first period return compares period-end equity with initial cash, matching the portfolio ledger (`crates/quantrule-backtest/src/portfolio/ledger.rs:565,579-582`).
- Observed: When `previous` is `None`, `monthly_returns` and `yearly_returns` compute `point.equity / point.peak_equity.max(point.equity) - 1.0` (`metrics_helpers.rs:48-51,90-93`). A read-only repro with initial cash 10,000, end equity 11,000, and peak 12,000 printed `-0.08333` instead of `+0.10`.
- Root cause: The analysis helper does not receive `Costs::initial_cash`.
- Impact: First-month/first-year returns and every metric derived from them (mean, best/worst, positive share) are wrong whenever the peak exceeded initial cash.
- Affected contracts/docs: analysis report contract, `docs/manual/21-metric-dictionary.md`.
- Dependencies: `metrics_helpers`, `AnalysisInput::costs`.
- Effort: Small.
- Options:
  - A. Pass `costs.initial_cash` into both helpers as the first prior equity.
  - B. Use the first equity point and initial cash when available.
  - C. Return null when initial cash is unavailable.
- Recommendation: A.
- Verification: Fixture with `initial_cash=10000`, first-month equity `11000`, peak `12000` expects `+10%`; `cargo test -p quantrule-research`.
- Links: —

### AUD-2026-12-21-13 — Trade-to-regime attribution reads future benchmark regimes and is offset

- Expected invariant: A trade's regime attribution uses the regime known at the trade's entry date, from trailing benchmark returns only.
- Observed: `series[offset]` corresponds to benchmark index `REGIME_WINDOW + offset` (`metrics_cost_statistics.rs:709-718`). For a trade at equity index `i`, the code sets `strategy_index = i.saturating_sub(1)` and `benchmark_index = REGIME_WINDOW + strategy_index` (`:748-776`), so an entry at index 20 reads `series[39]` (benchmark index 59, future returns) instead of `series[0]`; entries before the warmup still map to a series entry.
- Root cause: The regime series is indexed by offset from `REGIME_WINDOW` and the trade loop adds `REGIME_WINDOW` again.
- Impact: Trade regime counts/win rates and `regime_*_return` attribution use future benchmark information and are shifted by 39 bars; this is an evaluation lookahead defect.
- Affected contracts/docs: `docs/architecture/decision-layers.md` analytics boundary; `docs/manual/21-metric-dictionary.md`.
- Dependencies: `add_regime_metrics`, aligned benchmark/strategy series.
- Effort: Small.
- Options:
  - A. Map trade day `i` to `series` offset `i - REGIME_WINDOW` only when `i >= REGIME_WINDOW`.
  - B. Align trades to the prior completed regime bar and skip warmup.
  - C. Reject trades before the regime window.
- Recommendation: A.
- Verification: Fixture with trades before/after the 20-day warmup and a regime change asserting the expected regime; `cargo test -p quantrule-research`.
- Links: —

### AUD-2026-12-21-14 — `SpecRun::compute` ignores declared panel order and accepts extra panel instruments

- Expected invariant: A v2 spec's declared `panel_instruments` are the leader-first panel universe; the same spec produces one deterministic result.
- Observed: `SpecRun::compute` checks only that each declared name appears somewhere in `panel` (`spec/v2.rs:501-514`), then passes the raw slice to `PanelReadings::compute` and `PanelEventSeries::compute` (`:536-554`). `PanelReadings::compute` treats the first supplied instrument as the leader (`panel.rs:90-103`), and breadth/dispersion/relative strength use every supplied instrument.
- Root cause: Validation checks membership, not exact set or order, and computation does not rebuild the panel from the spec declaration.
- Impact: The same spec can produce different cross-asset readings/events when a caller reorders or adds panel instruments; the declared leader can be replaced.
- Affected contracts/docs: `docs/model/2026-12-17/multi-model-contracts.md`, `crates/quantrule-model/src/spec/v2.rs` docs.
- Dependencies: `SpecRun::compute`, `PanelReadings`, `PanelEventSeries`.
- Effort: Small.
- Options:
  - A. Rebuild the panel in `spec.panel_instruments` order and reject missing/extra instruments.
  - B. Validate exact set and order and return an error on mismatch.
  - C. Normalize by name while preserving the declared leader.
- Recommendation: A.
- Verification: Reversed-order and extra-instrument tests; `cargo test -p quantrule-model`.
- Links: —

### AUD-2026-12-21-15 — `parse_utc` accepts invalid dates/negative clock fields and rejects documented offset-less forms

- Expected invariant: `parse_utc` accepts valid ISO UTC dates/times and rejects impossible dates and negative clock fields; documented accepted forms match behavior.
- Observed: `parse_utc` checks only `month 1..=12` and `day 1..=31`, then normalizes via `days_from_civil`; hour/minute/second are parsed as signed `i64` and only upper-bounded (`bundle.rs:336-402`). `split_offset` requires `Z` or `±HH:MM` (`:404-435`) despite rustdoc listing offset-less forms. Repro printed `2018-02-31` -> `Ok`, `2018-01-01T-1:00:00` -> `Ok`, `2018-01-01T01:00` -> `Err`.
- Root cause: Hand-written parser lacks calendar validation, signed-field lower bounds, and optional-offset handling.
- Impact: Malformed marks/window bounds silently map to a different timestamp; documented timestamps are rejected.
- Affected contracts/docs: `crates/quantrule-simulation/src/bundle.rs` rustdoc, simulation research contract.
- Dependencies: `parse_utc`, `split_offset`.
- Effort: Small.
- Options:
  - A. Validate day against month/leap year, reject negative fields, and accept missing offset as UTC (or correct the rustdoc).
  - B. Reuse `quantrule_data` timestamp validation.
- Recommendation: A/B.
- Verification: Invalid-date, negative-time, offset-less, and offset round-trip tests; `cargo test -p quantrule-simulation`.
- Links: —

### AUD-2026-12-21-16 — Public simulation configs bypass validation and can overflow on extreme horizons

- Expected invariant: Public library functions fail closed on invalid input and never panic; documented horizon limits are enforced at every entry point.
- Observed: `exit::simulate` and `meta::forward_path` compute `index + horizon` with plain `usize` addition (`exit.rs:313`, `meta.rs:312`); `ExitConfig` and `meta::Config` have no validation. `CheckConfig::validate` enforces `MAX_CHECK_HORIZON_BARS`/`MAX_CONFIRMATION_BARS` (`check.rs:132-147`), but `build`/`build_from_rows` only check `sides.is_empty()` (`:666-676,736-748`). A repro with `horizon_bars=usize::MAX` panicked at `exit.rs:313` in debug.
- Root cause: Validation is optional and overflow-safe arithmetic is not used in public entry points.
- Impact: Invalid public API input can panic or wrap; `check` can run with an unbounded horizon/confirmation delay.
- Affected contracts/docs: `AGENTS.md` section 3 error/panic rules; simulation research contract.
- Dependencies: `ExitConfig`, `meta::Config`, `CheckConfig`.
- Effort: Small.
- Options:
  - A. Use `checked_add`/`saturating_add` and call `validate()` in every build entry point.
  - B. Validate exit/meta/side-filter configs at construction.
  - C. Reject extreme horizons at deserialization.
- Recommendation: A.
- Verification: `usize::MAX` horizon regression tests and validation tests; `cargo test -p quantrule-simulation`.
- Links: —

### AUD-2026-12-21-17 — Measured-move ambiguity does not trigger when the bar merely equals the invalidation origin

- Expected invariant: A bar that touches both target and invalidation origin is ambiguous (state `2`) and emits no hit event (`docs/model/2026-12-17/model-constructs.md:80-85`, registry formula).
- Observed: `measured_move_state` uses strict `candle.low() < origin` / `candle.high() > origin` (`domain_extra.rs:577-593`), so `low == origin` with `high >= target` returns `1.0` (target hit). The event detector emits `signal.measured_move_target_hit` for state `1.0` (`domain_events.rs:235-249`). Existing tests use `low=99` vs origin 100, not equality.
- Root cause: Invalidation touch is strict rather than inclusive.
- Impact: Violates the explicit ambiguity contract; emits a target-hit event on a bar whose intrabar ordering is unknowable.
- Affected contracts/docs: `docs/model/2026-12-17/model-constructs.md`, `docs/registry/indicators.json` `measured_move_targets`.
- Dependencies: `measured_move_state`, `domain_events`.
- Effort: Small.
- Options:
  - A. Use inclusive touch (`<= origin` / `>= origin`) for invalidation.
  - B. Define strict origin penetration in the contract and test.
  - C. Treat equality as ambiguous explicitly.
- Recommendation: A.
- Verification: Equality edge tests for both directions and event non-emission; `cargo test -p quantrule-model`.
- Links: —

### AUD-2026-12-21-18 — Promoted session events are omitted from the flat report and v1 spec evaluator

- Expected invariant: Reporting and spec projections read the same published event set as `events.csv` and the strategy snapshot.
- Observed: `FlatTimeframe::compute` builds counts from `timeframe.events()` plus `extended_events()` (`report/flat.rs:519-525`), and `Spec::EventPredicates::build` chains the same two (`spec.rs:616-626`). `TimeframeModel::all_events()` merges core, extended, and promoted session events (`timeframe.rs:516-524`), and `events.csv` uses `all_events()` (`event_csv.rs:19,55`).
- Root cause: The newer `session_events`/`all_events` batch was not added to the older flat-report and v1-spec projections.
- Impact: `report.json` event counts and v1 conditions disagree with `events.csv` and the strategy snapshot; conditions on promoted opening-range events never match.
- Affected contracts/docs: flat report contract, `docs/model/2026-12-17/model-constructs.md`.
- Dependencies: `FlatTimeframe`, `Spec::EventPredicates`, `TimeframeModel`.
- Effort: Small.
- Options:
  - A. Feed `all_events()` (or explicitly session events) into both projections.
  - B. Keep v1 spec core-only and document the exclusion.
  - C. Add session events to extended counts and the v1 predicate index.
- Recommendation: A.
- Verification: Report and v1-spec tests using a promoted opening-range event; `cargo test -p quantrule-model`.
- Links: —

### AUD-2026-12-21-19 — POC-cross event fires on equality and can report the wrong direction

- Expected invariant: `signal.profile_poc_cross` follows strict `cross_up(C,POC)`/`cross_down(C,POC)` and reports the crossing direction (`docs/registry/indicators.json:3996-4004`).
- Observed: The predicate `(previous_close - previous_poc) * (close - poc) <= 0.0 && (previous_close - previous_poc) != (close - poc)` treats a close exactly at POC as a cross (`events/extended/profile.rs:151-171`); direction is `if close > poc { 1 } else { -1 }`, so equality emits `-1` from either side.
- Root cause: Hand-written cross predicate does not use the shared strict crossing helpers.
- Impact: Spurious POC-cross events and incorrect direction codes on exact POC touches.
- Affected contracts/docs: `docs/registry/indicators.json` `signal.profile_poc_cross`.
- Dependencies: `events/extended/profile.rs`, shared crossing helpers.
- Effort: Small.
- Options:
  - A. Use strict cross-up/cross-down predicates and derive direction from the crossing side.
  - B. Use shared `cross_up_value`/`cross_down_value` semantics.
  - C. Suppress equality and add explicit tests.
- Recommendation: A/B.
- Verification: Equality and crossing tests for both directions; `cargo test -p quantrule-model`.
- Links: —

### AUD-2026-12-21-20 — Session expiry renders relative status from the client wall clock

- Expected invariant: Browser output is deterministic for a fixed server fixture; no timestamp is rendered from the client clock (`docs/architecture/client.md:144`).
- Observed: `AccountPanel` captures `Date.now()` (`AccountPanel.svelte:46,63`) and `expiryText` renders `expired`, `in N days`, or `in N min` from it (`:221-244`).
- Root cause: Relative expiry presentation reads the browser clock instead of server data.
- Impact: The same fixture produces different DOM; clock skew can mark valid sessions expired or vice versa.
- Affected contracts/docs: `docs/architecture/client.md` section 9, design contract.
- Dependencies: `AccountPanel.svelte`.
- Effort: Small.
- Options:
  - A. Render only the server `expires_at` UTC text.
  - B. Use a server-supplied reference instant.
  - C. Document the exception and mock the clock in tests.
- Recommendation: A.
- Verification: Fixed-clock fixture test asserting deterministic expiry text; `bun test`.
- Links: —

### AUD-2026-12-21-21 — Help screen command “docs” links target unserved repository paths

- Expected invariant: A rendered link resolves to the referenced content.
- Observed: `HelpPanel.svelte:276-279` renders `<a href={item.docs}>docs</a>`; generated commands carry `docs: "docs/manual/09-command-reference.md"` (`generated/contract.ts:305`). The gateway serves only `QR_STATIC_DIR` and falls back to `index.html` for unknown paths (`static_files.rs:28-37`); the image copies only `dist/` (`Dockerfile:102`).
- Root cause: The generated contract exposes repository paths that the browser bundle cannot serve.
- Impact: Every command's docs link opens the SPA fallback instead of the manual.
- Affected contracts/docs: `contracts/client-surface.json` docs fields, `docs/architecture/client.md`.
- Dependencies: `HelpPanel`, generated contract, static file server.
- Effort: Small.
- Options:
  - A. Remove the link or point to a served route/repository URL.
  - B. Serve the manual from the gateway.
  - C. Generate an in-app docs route.
- Recommendation: A.
- Verification: E2E/link test resolving the href to document content.
- Links: —

### AUD-2026-12-21-22 — Stale client counts/gap text and missing `/models` HTTP API routes

- Expected invariant: Living documentation matches the implemented command, screen, and route surfaces.
- Observed: `apps/web/README.md:51` says “98-command contract” while the contract has 104 commands; `docs/architecture/client.md:25` and `docs/manual/10-gui-reference.md:77` describe a “v2 create gap” not present in `PacksPanel.svelte`; `docs/architecture/http-api.md:25-50` omits `GET /models` and `/models/selection/{config_id}` exposed by `gateway/src/server/routes.rs:64-65`.
- Root cause: Documentation literals are hand-maintained and the doc checks do not cover these files/routes.
- Impact: Operators and agents receive stale surface counts and an incomplete HTTP reference.
- Affected contracts/docs: `apps/web/README.md`, `docs/architecture/client.md`, `docs/architecture/http-api.md`, `docs/manual/10-gui-reference.md`.
- Dependencies: contract generator, governance doc checks.
- Effort: Small.
- Options:
  - A. Update the literals and add the missing routes to the HTTP API table; extend doc checks to these files.
  - B. Generate the route table from the route registry.
  - C. Add a governance check for these literals.
- Recommendation: A (and B for the route table).
- Verification: Governance doc/route check and diff review.
- Links: —

### AUD-2026-12-21-23 — `QUANTRULE_API_URL` is not validated despite the documented failure

- Expected invariant: Invalid configuration is rejected with the documented usage error before network attempts.
- Observed: `Session::new` accepts any string (`session.rs:48-53`) and `Client::new` stores it without validation (`client.rs:100-122,430-432`); `docs/manual/13-client-access.md:110` and `docs/manual/agent-runbook.md:100` promise “CLI says `QUANTRULE_API_URL` is invalid”. Repro with `QUANTRULE_API_URL='not a url'` and `'ftp://example.com'` retried three times and reported `cannot reach the gateway after 3 attempts`.
- Root cause: No URL parser/validator at the shell boundary.
- Impact: Misconfiguration is reported as a transport outage and retried; documentation is wrong.
- Affected contracts/docs: `docs/manual/13-client-access.md`, `docs/manual/agent-runbook.md`.
- Dependencies: `Session::new`, `Client::new`.
- Effort: Small.
- Options:
  - A. Validate an absolute `http`/`https` URL before any request and return a usage error.
  - B. Update the manual to match retry behavior.
  - C. Reject unsupported schemes in `Client::new`.
- Recommendation: A.
- Verification: Invalid/unsupported URL tests returning a usage error before transport; `cargo test -p quantrule-shell`.
- Links: —

### AUD-2026-12-21-24 — Browser invents `token.invalid`, absent from the shared error catalog

- Expected invariant: Every stable error code a client displays exists in `quantrule_api::ErrorCode` and the generated error catalog.
- Observed: `AccountPanel.svelte:142` sets `error = "token.invalid: expiry must be between 1 and 365 days"`. `token.invalid` is not in `crates/quantrule-api/src/error.rs`; `docs/manual/12-troubleshooting.md:8` explicitly states “there is no `token.invalid`”.
- Root cause: Local validation formats a fake stable code.
- Impact: Error-code consumers cannot map the failure through the shared catalog; UI and contract drift.
- Affected contracts/docs: `crates/quantrule-api/src/error.rs`, `docs/manual/12-troubleshooting.md`.
- Dependencies: `AccountPanel.svelte`, generated `ERRORS`.
- Effort: Small.
- Options:
  - A. Use inline validation text or a contracted code (`auth.invalid`/`account.invalid`).
  - B. Add `token.invalid` to the contract and docs (not recommended).
  - C. Add a conformance test rejecting hard-coded unknown codes.
- Recommendation: A (with C).
- Verification: Conformance test rejects unknown codes; `bun test` and contract check.
- Links: —

### AUD-2026-12-21-25 — `run charts` human output omits the documented `run_id`

- Expected invariant: The `run charts` output includes the run id, target directory, and file lines (`docs/architecture/command-surface.md:92`).
- Observed: `output::run_charts` takes `_run_id` but never prints it (`output/run.rs:383-404`); JSON includes `run_id` (`dispatch/run.rs:145-152`). The existing test checks only the header and files (`shell/tests/cases/run.rs:113-145`).
- Root cause: Renderer argument is unused and the contract test is incomplete.
- Impact: Text output and `--json` differ on run identity; scripts cannot read the documented identity from text output.
- Affected contracts/docs: `docs/architecture/command-surface.md`, `contracts/client-surface.json`.
- Dependencies: `output::run_charts`, shell tests.
- Effort: Small.
- Options:
  - A. Print `run_id:` in `output::run_charts`.
  - B. Update the command contract to omit it.
  - C. Add the run id to the footer.
- Recommendation: A.
- Verification: Printed-output assertion for `run_id` in the charts case; `cargo test -p quantrule-shell`.
- Links: —

### AUD-2026-12-21-26 — Derived Patroni image runs as root and its inherited entrypoint ignores the rendered command

- Expected invariant: PostgreSQL/Patroni starts as the stock non-root `postgres` user, and the rendered Compose unit executes the command that loads the mounted secrets and `exec`s Patroni (`docs/config/2026-11-23/internal-tls.md:94`, `docs/config/2026-11-23/patroni-cluster.md`).
- Observed: The derived Dockerfile switches to `USER root` at line 11 and never switches back; its comment at line 25 claims the upstream entrypoint and default user are preserved. `skopeo inspect --config docker://batonogov/patroni-docker@sha256:0de7dc8bc5919c76721bee1475ed30155b1848c0a6bac7298605bf39eef1a7eb` reports `User=postgres`, `Entrypoint=["/usr/bin/patroni"]`, and `Cmd=["/etc/patroni/config.yml"]`. The renderer emits only `command: ["/bin/sh", "-c", "..."]` for Patroni (`render/infra.rs:290-294,614-618`) and no `entrypoint:` or `user:`. Docker passes that `command` as arguments to the inherited Patroni entrypoint instead of running the shell wrapper.
- Root cause: The derived image changed the user without restoring it, and the renderer assumed `command` overrides an image entrypoint.
- Impact: The HA stateful unit runs PostgreSQL/Patroni as root, violating the TLS/security contract, and the rendered unit cannot execute its secret-export wrapper or start Patroni with the mounted configuration.
- Affected contracts/docs: `docs/config/2026-11-23/internal-tls.md`, `docs/config/2026-11-23/patroni-cluster.md`, `deploy/v3/images/patroni/Dockerfile`.
- Dependencies: Patroni derived image, `render/infra.rs` unit renderer, `tools/stateful.sh`.
- Effort: Small.
- Options:
  - A. Add `USER postgres` after the package install and override the rendered unit's `entrypoint` to `/bin/sh` (or bake the wrapper into the image).
  - B. Replace the Compose `command` wrapper with an image entrypoint script that exports the secret environment and `exec`s Patroni as `postgres`.
  - C. Set `entrypoint: ["/bin/sh", "-c"]` and keep the current `command` string in the rendered unit.
- Recommendation: A.
- Verification: Build or inspect the derived image config (`User=postgres`, expected `Entrypoint`) and add a rendered-unit/startup test; `cargo test -p quantrule-deploy`.
- Links: —

### AUD-2026-12-21-27 — Manager-quorum metric counts every Ready Swarm node instead of Ready managers

- Expected invariant: `quantrule_swarm_managers_ready` counts Ready Swarm managers so `SwarmManagerQuorumAtRisk` (`< 3`) and `SwarmManagerQuorumLost` (`< 2`) reflect manager quorum (`docs/config/2026-11-23/observability.md:114-118,154-156`).
- Observed: `manager_quorum` runs `docker node ls --format '{{.Status}}' | grep -c '^Ready'` (`tools/observability.sh:334-345`). `docker node ls` lists workers as well as managers, and both have `Status=Ready`. The reference descriptor `deploy/v3/deploy.example.json` has 11 hosts and 3 managers, so losing one manager still leaves 10 Ready nodes; the `< 3` and `< 2` rules never fire. The three-host lab has only managers, which is why its assertion passes.
- Root cause: The metric query filters on node status but not on manager role.
- Impact: Manager quorum alerts are false-negative on every topology with workers, and the dashboard overstates the number of managers.
- Affected contracts/docs: `docs/config/2026-11-23/observability.md`, `docs/manual/16-observability.md`.
- Dependencies: `tools/observability.sh`, alert rules in `render/observability/rules.rs`, v3 descriptor.
- Effort: Small.
- Options:
  - A. Filter managers before counting: `docker node ls --filter role=manager --format '{{.Status}}' | grep -c '^Ready'`.
  - B. Count `ManagerStatus` values `Leader`/`Reachable` as `deploy/v3/test.sh:404-409` does.
  - C. Query the Swarm manager count from the Docker API.
- Recommendation: A.
- Verification: Test fixture with managers and workers asserts the metric and alert threshold; `cargo test -p quantrule-deploy`; shell test for `manager_quorum`.
- Links: —

### AUD-2026-12-21-28 — Scratch DR prepare aborts before creating its env file because `chmod` runs first

- Expected invariant: `deploy/v3/dr.sh --target scratch --confirm` prepares a fresh scratch environment and proceeds to restore, or reports a specific precondition failure.
- Observed: `dr_scratch_prepare` assigns `DR_SCRATCH_ENV="$DR_SCRATCH_ROOT/env/compose.env"` and immediately runs `chmod 600 "$DR_SCRATCH_ENV"` (`deploy/v3/dr/scratch.sh:107-108`). The file is only created by the redirection at lines 109-123; a second `chmod` after the write at line 124 shows the intended sequence. `dr.sh` runs under `set -euo pipefail` (`dr.sh:65`), and `dr_scratch_run` calls `dr_scratch_prepare` directly (`scratch.sh:334-336`, called from `dr.sh:363`). A standalone `bash -c 'set -e; chmod 600 /tmp/opencode/missing-compose.env; echo continued'` exited 1.
- Root cause: A mode-setting command was placed before the file is created.
- Impact: Every live scratch DR drill aborts immediately at preparation and writes only `Unverified` evidence; the documented scratch recovery path is unusable.
- Affected contracts/docs: `deploy/v3/dr.sh` usage/runbook, `docs/config/2026-11-24/backup-restore.md`, `docs/architecture/operations.md`.
- Dependencies: `dr_scratch_prepare`, `dr_scratch_run`, shell `set -e`.
- Effort: Small.
- Options:
  - A. Remove the premature `chmod` at line 108 and rely on the post-write `chmod` under `umask 077`.
  - B. Create the file with `install -m 600 /dev/null "$DR_SCRATCH_ENV"` before writing.
  - C. Guard the first `chmod` with `[ -e "$DR_SCRATCH_ENV" ]`.
- Recommendation: A.
- Verification: Shell test executing `dr_scratch_prepare` in a temp root and asserting the env file is created with mode 600; `bash -n deploy/v3/dr.sh deploy/v3/dr/scratch.sh`.
- Links: —

### AUD-2026-12-21-29 — Restore-after-reset runbook fails because the target has no `qr_*` databases or roles

- Expected invariant: After `make reset`, the documented recovery path restores the backup and leaves a usable stack.
- Observed: `docs/architecture/operations.md:119-123` says that after `make reset`, restore before `make up`. `make reset` deletes all volumes (`Makefile:107-110`). `tools/restore.sh:19-24` states the target must carry the four-database roles created by `db-bootstrap`; its target check starts only Postgres and MinIO (`tools/restore.sh:251-253`) and then queries `qr_gateway`, `qr_catalog`, `qr_evidence`, and `qr_simulation` (`:259-269`). Those databases and owner/app roles are created by `db-bootstrap` (`compose.yaml:363-385`), which runs as part of `make up` (`Makefile:46-55`; `docs/architecture/operations.md:142`). The backup integration test explicitly runs `db-bootstrap` before restoring (`tools/test_backup.sh:424-433`). On a reset target the first `psql -d qr_gateway` fails and `set -e` aborts restore.
- Root cause: The runbook omits the bootstrap step that the restore script requires, and `restore.sh` does not bootstrap a fresh target.
- Impact: The documented clean-reset recovery procedure cannot restore a wiped stack; an operator following it hits a database error before any rows are restored.
- Affected contracts/docs: `docs/architecture/operations.md`, `docs/manual/08-operations.md`, `tools/restore.sh`, `Makefile`.
- Dependencies: `tools/restore.sh`, `compose.yaml` `db-bootstrap`, `Makefile` reset/up/restore targets.
- Effort: Medium.
- Options:
  - A. Make `restore.sh`/`make restore` run `db-bootstrap` on a fresh target before restoring, and update the runbook.
  - B. Document and test an explicit bootstrap-then-restore sequence (for example start Postgres and run `db-bootstrap`, then restore).
  - C. Have `restore.sh` create the fixed databases and roles itself.
- Recommendation: A.
- Verification: Integration test restoring into a reset stack without manual bootstrap; `bash -n tools/restore.sh`; backup/restore tier test.
- Links: —

### AUD-2026-12-21-30 — `.dockerignore` and the build-context checker miss multi-host rendered secrets and `secrets.env`

- Expected invariant: Operator secrets and rendered credential files never enter the Docker build context, and the governance checker proves the ignore rules cover them.
- Observed: `.dockerignore:13-16` excludes only `secrets`, `pki`, `deploy/v3/secrets`, and `deploy/v3/pki`. `deploy/multi-host/README.md:73-77` instructs operators to create `deploy/multi-host/secrets.env` and render to `deploy/multi-host/env`; `render/v2.rs:262-282` writes `infra.env` with `QR_POSTGRES_PASSWORD`, `QR_OBJECT_STORE_PASSWORD`, and `QR_QUEUE_PASSWORD` and also writes one secret file per service under `env/secrets/`. `deploy/multi-host/.gitignore` ignores these paths, but Docker does not read `.gitignore`. `crates/quantrule-governance/src/checks/build_context.rs:14-15,34-40` checks only the same four legacy paths, so `qr-governance check --all` passes.
- Root cause: The ignore list and the checker's private-path list were not extended for the v2 multi-host render layout.
- Impact: A normal multi-host deployment setup causes plaintext credentials and secrets to be sent to the Docker daemon, build cache, or remote builder, while governance reports the context safe.
- Affected contracts/docs: `.dockerignore`, `deploy/multi-host/README.md`, `crates/quantrule-governance/src/checks/build_context.rs`.
- Dependencies: Docker build context, v2 renderer output layout, governance checker.
- Effort: Small.
- Options:
  - A. Add `deploy/multi-host/env`, `deploy/multi-host/secrets.env`, or `deploy/` to `.dockerignore`, extend `PRIVATE_CONTEXT_PATHS`, and add a regression test.
  - B. Render operator secrets outside the repository by default and document the out-of-tree layout.
  - C. Build from a minimal context with an explicit allowlist.
- Recommendation: A.
- Verification: Regression test asserting `.dockerignore` covers the rendered multi-host paths; `qr-governance check --all`.
- Links: —

### AUD-2026-12-21-31 — `tools/soak.sh` still defaults to a 72-hour "release gate" contradicting the accepted 48-hour boundary

- Expected invariant: The soak tool's default and preview match the accepted boundary: the 48-hour single-host Compose soak is the final evidence and a 72-hour soak is a permanent non-goal (`docs/adr/2026-11-29/1230-programme-boundary.md:39-40,54-55`).
- Observed: `tools/soak.sh:6-7` says the default is the 72-hour release gate, line 30 sets `duration=72h`, and line 102 prints `72h is the release gate`. The governance test `crates/quantrule-governance/tests/soak_tool.rs:30-37` pins that text.
- Root cause: The tool and its test were not updated when the programme boundary ADR fixed the soak at 48 hours and declared 72 hours a non-goal.
- Impact: Operators or automation following the tool default run a non-goal-length soak and mislabel it as the release gate; evidence and governance labels disagree with the accepted boundary.
- Affected contracts/docs: `docs/adr/2026-11-29/1230-programme-boundary.md`, `docs/workflows/release-operations.md`, `tools/soak.sh`.
- Dependencies: `tools/soak.sh`, `soak_tool` governance test, release documentation.
- Effort: Small.
- Options:
  - A. Change the default to `48h`, update header/usage/preview and tests, and label longer runs as non-goal samples.
  - B. Keep the duration configurable but make preview and tests state 48 hours is the gate.
  - C. Reject durations above 48 hours unless an explicit non-goal flag is passed.
- Recommendation: A.
- Verification: `tools/soak.sh --preview` and the governance test assert 48 hours; `cargo test -p quantrule-governance soak_tool`.
- Links: `docs/adr/2026-11-29/1230-programme-boundary.md`

### AUD-2026-12-21-32 — Remote `copy_one` scripts lack `set -e` and can report success after a failed write

- Expected invariant: A failed copy of a stateful or observability config/secret fails the tool and never prints `copied ...`.
- Observed: Both `tools/stateful.sh:226-230` and `tools/observability.sh:151-155` build the remote command `umask 077; mkdir -p $directory; if [ -d $target ]; then rmdir $target; fi; cat > $target; chmod $mode $target` and run it through `sh -c` without `set -e`. If `$target` is a non-empty directory, `rmdir` fails, `cat > $target` fails, and `chmod $mode $target` succeeds on the directory, so the remote shell exits 0 and the caller prints `copied ...`. A local reproduction of the remote snippet against a non-empty target directory printed the `rmdir`/`cat` errors and exited 0.
- Root cause: The remote shell script has no `set -e` and its last command can succeed even when the intended file write failed.
- Impact: A failed config/secret copy is reported as successful, leaving stale or missing files and allowing services to start with the wrong configuration.
- Affected contracts/docs: `docs/config/2026-11-23/observability.md`, v3 stateful/observability runbooks.
- Dependencies: `tools/stateful.sh`, `tools/observability.sh`.
- Effort: Small.
- Options:
  - A. Prefix the remote script with `set -eu`, quote paths, and verify a regular file and mode before printing success.
  - B. Write to a temp file and atomically `mv` it into place, failing on any step.
  - C. Fail explicitly when the target exists as a directory instead of trying `rmdir`.
- Recommendation: A (or B for atomic replacement).
- Verification: Shell test with a fake remote target directory asserting non-zero exit and no success message; `bash -n tools/stateful.sh tools/observability.sh`.
- Links: —

### AUD-2026-12-21-33 — Multi-host README §11 backup/queue runbook and firewall port disagree with implemented tools

- Expected invariant: The multi-host runbook describes the implemented backup, queue-definition, and firewall surfaces.
- Observed: `deploy/multi-host/README.md:285-291` says the wrappers wrap the tested archive tools but then says "the current tools dump one database, so they do not yet archive all four"; `tools/backup_lib.sh:16` defines all four databases and `tools/backup.sh:4-11` documents one dump per logical database. `deploy/multi-host/README.md:297-310` instructs raw `rabbitmqctl export_definitions`, `cp`, and mode 600 because "it contains the broker users and password hashes", while `tools/queue-definitions.sh:10-14,135-142` strips `users`, `permissions`, and `topic_permissions` and stores sanitized definitions plus a value-free manifest. The firewall table and note at `deploy/multi-host/README.md:226,237` say `5672`, while `deploy/multi-host/compose.infra.yaml:151` publishes only `5671` (TLS) and the same README's lines 23 and 63 already say 5671.
- Root cause: §11 and the firewall note were not updated when the backup tools and TLS queue port changed.
- Impact: Operators may believe four-database backup is unsupported, may store or handle a credential-bearing raw definitions file, and may open the wrong firewall port.
- Affected contracts/docs: `deploy/multi-host/README.md`, `tools/backup.sh`, `tools/queue-definitions.sh`, `deploy/multi-host/compose.infra.yaml`.
- Dependencies: Multi-host wrappers and tools, documentation.
- Effort: Small.
- Options:
  - A. Update §11 to reference the wrapper/`tools/backup.sh` four-database flow and `tools/queue-definitions.sh`/`tools/queue-rebuild.sh`, and replace `5672` with `5671`.
  - B. Generate these runbook snippets from the tool contracts.
  - C. Add a documentation check for the port and tool names.
- Recommendation: A.
- Verification: Documentation diff review and `qr-governance check --all`.
- Links: —

### AUD-2026-12-21-34 — `py-guard` interpreter-reference scope is narrower than its documented claim

- Expected invariant: The Python guard enforces the documented policy: no `.py` file or interpreter reference in the repository tree (`tools/README.md:21`).
- Observed: `.py` files are collected from the whole root tree except `data` (`py_guard.rs:90-108`), but interpreter references are scanned only under `PRODUCT_ROOTS = ["crates", "apps", "docker"]` plus the root `Dockerfile` (`py_guard.rs:8,42-49`). `.github/workflows/release.yml:314` contains `python3`, and `cargo run --quiet -p quantrule-governance -- check --all` passes. References under `tools/`, `deploy/`, or `Makefile` would also be skipped.
- Root cause: The reference scan scope was narrowed to the product tree while the documentation still claims repository-wide coverage.
- Impact: Interpreter references can be introduced in tooling, deployment scripts, CI, or build files without the governance gate noticing; the documented guarantee is false.
- Affected contracts/docs: `tools/README.md`, `AGENTS.md` no-Python rule, `crates/quantrule-governance/src/checks/py_guard.rs`.
- Dependencies: `py_guard` checker, governance documentation.
- Effort: Small.
- Options:
  - A. Broaden interpreter-reference scanning to tracked code/tooling/CI files with explicit allowlists for intentional guard references, or narrow the documented claim to the product tree.
  - B. Scan code/config file extensions across the repository while excluding documentation and generated paths.
  - C. Add regression fixtures for `tools/` and `.github/` to lock the chosen scope.
- Recommendation: A/B with explicit documented scope.
- Verification: Fixture with `tools/check.sh` containing `python3` fails (or the docs claim is corrected); `qr-governance check --all`.
- Links: —

### AUD-2026-12-21-35 — `file-size` scans only `crates/**/*.rs`; non-Rust sources over 1,000 lines pass the gate

- Expected invariant: Hand-maintained source files stay under the 1,000-line rule (`AGENTS.md:131`), and `docs/workflows/refactor-workflow.md:117` records the file-size gate as hard at 1,000.
- Observed: `crates/quantrule-governance/src/checks/file_size.rs:11-15,40-50` scans only `*.rs` under `crates/`. `wc -l deploy/v3/test.sh` is 1088 and `wc -l apps/web/src/lib/SimulationChart.svelte` is 1186; neither file records a written justification in its header, and `qr-governance check --all` passes. The execution plan `docs/execution-plans/2026-11-24/1111-backup-dr.md:206` still claims `test.sh` stays under 1,000 lines.
- Root cause: The checker and the documented rule have different scopes, so shell, Svelte, TypeScript, and deploy sources are unenforced.
- Impact: The hard file-size rule is not enforced outside Rust; large non-Rust files and stale plan evidence pass governance.
- Affected contracts/docs: `AGENTS.md`, `docs/workflows/refactor-workflow.md`, `crates/quantrule-governance/src/checks/file_size.rs`, `deploy/v3/test.sh`, `apps/web/src/lib/SimulationChart.svelte`.
- Dependencies: `file-size` checker, refactor workflow, large source files.
- Effort: Medium.
- Options:
  - A. Extend the checker to hand-maintained source files under `apps/web`, `deploy`, `tools`, and `crates` with generated/test-table exemptions, then split the over-cap files.
  - B. Narrow the documented rule to Rust only and update AGENTS/workflow documentation.
  - C. Split the files and add an advisory report without a hard gate.
- Recommendation: A.
- Verification: `wc -l` at or below 1,000 for both files; a fixture over-cap `.svelte` and `.sh` fails; `qr-governance check --all`.
- Links: —

### AUD-2026-12-21-36 — v2 queue URL substitutes the queue password without percent-encoding

- Expected invariant: A rendered endpoint URL carries the configured username and password without changing the authority, so any accepted password yields a valid URL.
- Observed: `render::render` expands `descriptor.endpoints.queue` with `expand`, which pushes each secret value raw (`validate/v2.rs:161-190`, `render/v2.rs:42`). The database URL calls `encode_userinfo(password)` (`render/v2.rs:402-443`), but the queue URL does not. `check_secret_quality` only requires length 16 and no placeholder marker (`validate/v2.rs:574-593`); the example queue endpoint is `amqps://${QR_QUEUE_USER}:${QR_QUEUE_PASSWORD}@10.10.0.20:5671/%2f` (`deploy/multi-host/deploy.example.json:36`). A password such as `aaaaaaaaaaaaaaaaa@b` renders `amqps://quantrule:aaaaaaaaaaaaaaaaa@b@10.10.0.20:5671/%2f`.
- Root cause: Endpoint expansion is a raw string replacement, and only the database renderer applies userinfo encoding.
- Impact: A legitimate random password containing `@`, `/`, `%`, `#`, or `:` breaks the rendered queue URL; services fail to connect after deployment.
- Affected contracts/docs: `deploy/multi-host/README.md` secrets contract, `docs/config/` deployment endpoints, `crates/quantrule-deploy/src/render/v2.rs`.
- Dependencies: `validate::expand`, `render::render`, `encode_userinfo`.
- Effort: Small.
- Options:
  - A. Percent-encode the queue username and password when rendering `queue_url`, or replace the templated endpoint with structured fields.
  - B. Reject queue passwords containing URL-reserved characters during validation.
  - C. Require the operator to provide an already-encoded queue URL.
- Recommendation: A.
- Verification: Render with a password containing `@`, `/`, `%`, `#`, and `:`; parse the URL and assert the userinfo decodes to the original password; `cargo test -p quantrule-deploy`.
- Links: —

### AUD-2026-12-21-37 — Simulation meta and check views return rendered labels and prose for numeric codes

- Expected invariant: Services publish numeric codes and nulls; each client maps codes to words through the generated table, and no endpoint returns a human-readable label for a numeric code (`docs/architecture/http-api.md:172,191`, `AGENTS.md` section 3).
- Observed: `stack_label` and `zone_label` map numeric codes to `"bear"/"mixed"/"bull"` and `"oversold"/"middle"/"overbought"` (`crates/quantrule-simulation/src/meta.rs:563-578`), and `atr_bucket` maps a numeric ATR ratio to `"ge1"/"lt1"` (`:339-345`). `SimulationMetaRow`/`SimulationMetaCell` expose these as `String` fields (`crates/quantrule-api/src/simulation.rs:444-446,462,471-473`), and `check_view` builds `failures` as prose sentences (`crates/quantrule-simulation-service/src/research.rs:665-741`). The shell prints these strings directly (`crates/quantrule-shell/src/output/simulation.rs:393-450`), and the browser displays the same server strings (`apps/web/src/lib/SimulationMetaPanel.svelte:157-159`).
- Root cause: The simulation service performs the code-to-label projection instead of returning the underlying codes/structured failure reasons.
- Impact: Clients cannot share one generated label table; server-side words can drift from client mappings and break the numeric API contract.
- Affected contracts/docs: `docs/architecture/http-api.md`, `docs/design.md`, `AGENTS.md` section 3.
- Dependencies: `quantrule-simulation` meta/check projections, `quantrule-api` simulation types, shell/browser simulation renderers.
- Effort: Medium.
- Options:
  - A. Return numeric codes/nulls (for example `Option<i8>`/code enums) for EMA stack, RSI zone, and ATR bucket, plus structured failure codes, and map them in both clients.
  - B. Register explicit code maps and generate client labels while keeping failure prose in the clients.
  - C. Amend the API contract to permit server labels (not recommended; contradicts the numbers-not-words rule).
- Recommendation: A.
- Verification: Meta/check fixtures assert numeric fields and client mapping; add a contract/conformance test; `cargo test -p quantrule-simulation-service` and `bun test`.
- Links: —

### AUD-2026-12-21-38 — Reconciliation marks are not profile-scoped and skipped stage citations can starve later batches

- Expected invariant: Every profile's run, research, and stage records register their dataset references; the bounded reconciliation sweep drains all pending rows and never lets permanently skipped rows block later ones.
- Observed: `runs.runs` and `stage.runs` are shared content-addressed tables with `run_id`/`stage_run_id` primary keys, while `runs.submissions` and `stage.submissions` are keyed by `(profile_id, id)` (`migrations/0002_runs.sql:5-17`, `0009_run_submissions.sql:1-8`, `0014_stage.sql:11-40`); `research.improvement_runs` is keyed by `(profile_id, improvement_id)` (`0016_research_ledger.sql:3-15`). Reconciliation marks are keyed only by `(kind, record_key)` (`0034_reconcile_marks_and_baseline_heads.sql:14-19`), and the queries use bare `run_id`, `stage_run_id`, or `improvement_id` in the `NOT EXISTS` check (`postgres_runs.rs:412-420,462-471`; `research/ledger/postgres.rs:631-640`; `stage/postgres.rs:919-929`; memory equivalents `runs/memory.rs:565-572,604-609`). After the first profile marks a shared ID, later profiles are excluded. In the citation loop (`reconcile.rs:77-110`), a missing stage (`!exists`) or `add_artifact_reference == 0` (`stage/postgres_artifact_refs.rs:31-49`) executes `continue` without a mark; the query is ordered and limited to `RECONCILE_BATCH = 200`, so more than 200 such rows at the front can starve all later citations.
- Root cause: Global mark keys do not include the profile scope, and skipped citation rows are never marked terminal or excluded.
- Impact: Shared runs/stages and duplicate improvement IDs across profiles lose dataset references, which can allow a referenced dataset to be erased; later citation references may never reconcile.
- Affected contracts/docs: `AGENTS.md` profile boundary, `docs/architecture/data-plane.md`, evidence reconciliation contract.
- Dependencies: `reconcile.rs`, run/research/stage stores, `reconcile_registered` migration, data-service reference client.
- Effort: Medium.
- Options:
  - A. Include `profile_id` in the mark key (new migration or encoded key), and mark skipped citation rows terminal or exclude them from the pending query.
  - B. Make marks per-profile and add a separate terminal skip mark for unreconcilable citations.
  - C. Replace the global marks table with a per-profile cursor/processed table.
- Recommendation: A.
- Verification: Tests with a shared run/stage across two profiles and with more than 200 stale citation rows; `cargo test -p quantrule-evidence-service`.
- Links: —

### AUD-2026-12-21-39 — Stage completion maps transient store/object failures to HTTP 400, causing the worker to delete the manifest and stop retrying

- Expected invariant: A transient Postgres or object-store failure during stage completion is retryable, leaves the manifest in place, and lets the worker retry; only definitive stale/cancelled/mismatch errors are terminal.
- Observed: `computed_stage` maps every `record_computed` error to `ErrorCode::StageInvalid` (`routes/stage_internal.rs:156-165`), whose HTTP status is 400 (`quantrule-api/src/error.rs:228-243`). `record_computed` maps store failures to `StageVerifyError::Store` (`stage/verify.rs:62-65,87-90`), and object-store failures to `Manifest` or `Artifact` (`:70,77-79,93-110,170-173`). The backtest worker's `terminal` treats every 4xx except 408/429 as non-retryable (`crates/quantrule-backtest-service/src/stage/worker.rs:543-553`), removes the manifest, and returns `Skipped` (`:220-226`).
- Root cause: The evidence route does not distinguish transient infrastructure errors from definitive artifact/state rejection, and the worker classifies all 4xx as terminal.
- Impact: A transient database or object-store failure aborts a valid stage, removes its manifest, and leaves the stage running until lease expiry and recomputation.
- Affected contracts/docs: `docs/architecture/data-plane.md`, stage lifecycle contract, worker retry contract.
- Dependencies: `stage_internal.rs`, `stage/verify.rs`, backtest stage worker, `ErrorCode` status mapping.
- Effort: Medium.
- Options:
  - A. Map `StageVerifyError::Store` and transient object-store errors to 500/503, distinguish definitive mismatch/missing from transient failure, and keep the manifest for retry.
  - B. Classify errors before mapping and retry all non-definitive failures.
  - C. Have the worker retry all 5xx and only remove the manifest after a definitive verification rejection.
- Recommendation: A.
- Verification: Failing-store regression test asserts retry and manifest retained; `cargo test -p quantrule-evidence-service -p quantrule-backtest-service`.
- Links: —

### AUD-2026-12-21-40 — Raw Axum extractors bypass the `quantrule.api/v1` error envelope

- Expected invariant: Every API error response carries the JSON error envelope with a stable `error.code` and `error.message`.
- Observed: `get_run_compare` and `get_run_trades` take non-`Result` `Query<...>` extractors (`routes/runs/compare.rs:26-31`, `routes/runs/trades.rs:27-32`), and `get_programme_version` takes non-`Result` `Path<(String, u32)>` (`routes/governance.rs:158-162`). Malformed query values or a non-`u32` version are rejected by Axum before the handler with a plain-text response. The correct pattern is used by `list_experiments` (`routes/governance.rs:194-201`, `Result<Query<...>, QueryRejection>` mapped to `failure(...)`).
- Root cause: These handlers use raw extractors instead of the rejection-mapping pattern.
- Impact: Clients and agents receive a non-contract 400 body and cannot parse a stable error code or message.
- Affected contracts/docs: `docs/architecture/http-api.md` error envelope, `quantrule-api` error codes.
- Dependencies: Evidence HTTP routes and Axum extractors.
- Effort: Small.
- Options:
  - A. Use `Result<Query<...>, QueryRejection>` and `Result<Path<...>, PathRejection>` and map rejections to `failure(...)`.
  - B. Add middleware mapping extractor rejections to the error envelope.
  - C. Keep plain text and document the exception.
- Recommendation: A.
- Verification: Malformed query/path tests assert the JSON envelope; `cargo test -p quantrule-evidence-service`.
- Links: —

### AUD-2026-12-21-41 — Stage `allowed_actions` always advertises `delete` even when deletion is protected

- Expected invariant: `allowed_actions` publishes only actions the current record state allows; clients disable controls from that list (`crates/quantrule-api/src/action.rs:1-6`).
- Observed: `stage_actions` unconditionally pushes `ActionId::Delete` (`crates/quantrule-evidence-service/src/actions.rs:62-77`), and summary/detail views use it directly (`routes/stages.rs:648,678`). `delete_stage` returns `409 history.protected` when the stage artifact is cited by a run or signal (`routes/stages.rs:846-850`; `stage/postgres.rs:792-808`; memory equivalent `stage/memory.rs:522-526`).
- Root cause: The action predicate does not receive or evaluate citation state.
- Impact: Both clients enable a destructive delete control the server rejects; clients cannot rely on the published action list.
- Affected contracts/docs: `crates/quantrule-api/src/action.rs`, stage summary/detail contract, evidence action contract.
- Dependencies: `stage_actions`, stage views, stage store citation checks.
- Effort: Small.
- Options:
  - A. Include citation state in the stage summary/detail and omit `delete` when the artifact is cited.
  - B. Publish a separate protected flag and have clients hide delete.
  - C. Leave the action and accept the 409 (not recommended).
- Recommendation: A.
- Verification: Cited-stage `allowed_actions` test and delete-409 test; `cargo test -p quantrule-evidence-service`.
- Links: —

### AUD-2026-12-21-42 — Draft simulation advertises mark/oracle before window selection, and missing selection returns 404 `simulation.not_found`

- Expected invariant: Simulation actions match the state transitions the routes enforce, and an existing run with no selected windows returns a state/validation error rather than "not found".
- Observed: `simulation_actions` returns `mark`, `unmark`, and `oracle` for every status except `Decided` (`crates/quantrule-simulation-service/src/actions.rs:16-27`). `create` inserts a run with status `draft` and no selection (`postgres.rs:306-313`); selection is saved and transitions the run to `marking` only through `save_windows` (`:650-654`). `create_mark` and `run_oracle` call `recorded_selection`, which returns `ResearchError::NoSelection` (`research.rs:269-271,485,579`), and `research_failure` maps `NoSelection` to `SimulationNotFound` (404) (`routes/mod.rs:163-167`).
- Root cause: The action predicate depends only on the decision status, not on whether windows have been selected, and the error mapping conflates missing selection with a missing simulation run.
- Impact: A newly created simulation shows actions that fail, and the failure is reported with the wrong code/status (404 instead of a mark/state error).
- Affected contracts/docs: `docs/architecture/http-api.md` simulation rules, simulation action contract.
- Dependencies: `simulation_actions`, `routes/runs.rs` create/select, `routes/marks.rs`, `research_failure`.
- Effort: Small.
- Options:
  - A. Derive actions from selection/mark state (or publish a select action) and map `NoSelection` to `simulation.mark_invalid`/`simulation.locked`.
  - B. Hide mark/oracle until selection and use a state error for missing selection.
  - C. Auto-select windows during create.
- Recommendation: A.
- Verification: Draft-state route/action tests and error-code assertions; `cargo test -p quantrule-simulation-service`.
- Links: —

### AUD-2026-12-21-43 — Run lineage immutability is not enforced by `PgRunStore::submit`, and memory submit mutates state before lineage validation

- Expected invariant: A run's lineage set is immutable: the same set is idempotent and a different set is refused (`crates/quantrule-evidence-service/src/lineage.rs:6-10,46-54`); a failed submission leaves no visible state.
- Observed: `PgRunStore::submit` inserts the run with `ON CONFLICT (run_id) DO NOTHING`, computes `created`, and only writes lineage inside `if created && !lineage.is_empty()` (`postgres_runs.rs:24-78`). For an existing run it never reads or compares stored lineage, so an empty or different supplied set is silently ignored. `MemoryRuns::submit` inserts the submission, run, and notification under the lock (`runs/memory.rs:305-341`), then calls `lineage_store.record` after releasing it (`:342-347`); a lineage conflict returns an error after the visible state has already been mutated.
- Root cause: Postgres lineage insertion is gated on run creation rather than an immutable record/compare operation, and the memory store validates lineage after mutation.
- Impact: Existing or legacy runs can retain empty or different lineage without conflict, and a memory-store lineage error leaves a partial submission visible despite an error response.
- Affected contracts/docs: `docs/architecture/data-plane.md` lineage contract, `crates/quantrule-evidence-service/src/lineage.rs`.
- Dependencies: `PgRunStore::submit`, `MemoryRuns::submit`, `MemoryLineage`, `run_lineage` tables.
- Effort: Medium.
- Options:
  - A. Compare/insert lineage atomically inside the submission transaction (or route through the lineage store) and validate lineage before memory mutation or roll back on conflict.
  - B. Move lineage validation before state mutation and enforce conflict in Postgres.
  - C. Make lineage immutable at insert only and document that later submissions cannot change it.
- Recommendation: A.
- Verification: Store-conformance tests for an existing-run conflict and memory rollback; `cargo test -p quantrule-evidence-service`.
- Links: —

### AUD-2026-12-21-44 — Simulation docs state the wrong registry version

- Expected invariant: Living documentation names the registry version the simulation service accepts.
- Observed: `docs/architecture/http-api.md:169` and `docs/workflows/simulation-research.md:63` require registry `2026-12-17.2`; `crates/quantrule-simulation-service/src/criteria.rs:54` defines `ENTRY_REGISTRY_VERSION = "2026-12-20.1"` and `ensure_entry_identity` rejects any other value (`:424-434`). The same HTTP API doc at line 104 and `docs/architecture/identity-and-naming.md:67` already name `2026-12-20.1`.
- Root cause: Two living documents were not updated when the registry identity advanced.
- Impact: Operators following the simulation contract use a bundle identity the service refuses with `simulation.mark_invalid`.
- Affected contracts/docs: `docs/architecture/http-api.md`, `docs/workflows/simulation-research.md`.
- Dependencies: Simulation criteria constants, living documentation.
- Effort: Small.
- Options:
  - A. Update both living documents to `2026-12-20.1`.
  - B. Generate the documented identity from the criteria constants.
  - C. Add a documentation check that compares the stated identity with the constant.
- Recommendation: A.
- Verification: Documentation diff and `qr-governance check --all`.
- Links: —

## Limitations and unexamined areas

- This is a static and targeted-repro audit, not a proof of absence of defects. The composed, multi-host, and HA tiers were not run because they require external services and were not part of the local read-only baseline.
- Postgres-backed concurrency tests in the workspace are ignored without a disposable database; database transaction/locking behavior was reviewed by code inspection only.
- Browser end-to-end Playwright suites and the production image build/CVE gate were not run in this pass.
- Prior audit documents were not used as input; findings should be verified against the current tree by the Planner before remediation planning.
