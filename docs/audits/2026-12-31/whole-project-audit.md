# Whole-Project Audit — 2026-12-31

- Date: 2026-12-31 (UTC)
- Status: Published
- Baseline: `25ecfe7a` (`main`, after the v2.6.0 release record merge)
- Planner review: 2027-01-01 (UTC); all 31 findings reproduced/verified against `25ecfe7a`, none stale or duplicate; all moved to `Triaged`. Improvement review: 2027-01-01 (UTC); all 31 findings implemented and moved to `Fixed`, pending verifier closure to `Verified`. Remediation plan: `docs/execution-plans/2027-01-01/whole-project-audit-remediation.md`.
- Scope: whole project — code, tests, README, docs, configuration, contracts, tooling, deployment, CI
- Method: fresh read-only audit; prior records under `docs/audits/`, `docs/assessments/`, `docs/refactors/`, `docs/reports/`, `docs/execution-plans/`, and `docs/ai-transparency-log/` were intentionally not consulted.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-31-01 | Major | model | Breakout-retest invalidation is skipped when ATR is missing or non-positive | `crates/quantrule-model/src/events/retest.rs:86-97`; `docs/registry/contracts.json:5559`; `docs/registry/indicators.json` event `signal.breakout_retest_hold` | A close through the breakout boundary on a bar with no positive ATR does not invalidate the break; a later valid bar can emit a false `signal.breakout_retest_hold` | A / B | A | Add regression test with missing/zero-ATR invalidation bar; `cargo test -p quantrule-model retest` | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-02 | Major | docs / release | v2.6.0 release note and README misstate shipped migrations, deployment changes, and model scope | `docs/releases/2026-12-31/v2.6.0.md:27,44-46`; `README.md:45-48`; `git diff --name-status v2.5.2 v2.6.0 -- crates/quantrule-evidence-service/migrations crates/quantrule-simulation-service/migrations deploy tools .github/workflows` | Release and rollback record is false for the v2.5.2-to-v2.6.0 delta; operators could assume no schema migration or ignore the previous-image migration-job rule | A / B / C | A | Inspect corrected addendum and README; `git diff` migration and deploy paths; release-audit checker | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-03 | Major | docs / changelog | Released v2.6.0 changes remain under `## [Unreleased]` | `CHANGELOG.md:19,63`; 30 entries between lines 19–63 vs 4 in `[2.6.0]`; `docs/releases/README.md:193-194`; `git show v2.6.0:CHANGELOG.md` | Release history misattributes v2.6.0 model, audit, client, and tooling changes to an unreleased block; future releases will duplicate or misclassify them | A / B | A | Count entries in each section; compare `git show v2.6.0:CHANGELOG.md`; `check --checker changelog` | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-04 | Major | shell | Shell long-running POSTs and artifact downloads use deadlines shorter than the gateway contract | `crates/quantrule-shell/src/client.rs:71,81,156,206-210,325,377,508-543`; `crates/quantrule-gateway/src/server/proxy/mod.rs:86,93-112`; `docs/architecture/http-api.md:97` | `dataset upload`/`signal create` fail client-side at 120 s although the gateway allows 900 s; artifact download times out at 300 s per attempt vs 900 s, losing results and inviting retries | A / B | A | Fixture server delays POST `/signals` and artifact bytes beyond 120 s/300 s and below 900 s; shell succeeds under contract | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-05 | Major | gateway | Gateway transfer deadline misses config/pack uploads and does not bound streamed response bodies | `crates/quantrule-gateway/src/server/proxy/mod.rs:93-135`; `crates/quantrule-runtime/src/client/http.rs:223-242`; `crates/quantrule-data-service/src/routes/mod.rs:65-71`; `crates/quantrule-data-service/src/packs/routes.rs:37-52`; `docs/architecture/http-api.md:97` | Config and pack uploads get 30 s instead of documented 15 min; an upstream that sends headers then stalls holds gateway resources past the deadline | A / B | A | Unit-test `proxy_deadline` for `/catalog/configs` and `/catalog/packs`; stalled-body integration test must time out | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-06 | Major | security / shell | Artifact download uses a fixed `.part` name and follows an unchecked/symlinked temp path | `crates/quantrule-shell/src/client.rs:418-425`; compare safe `write_verified_stream` at `:581-628` | Concurrent downloads to the same target corrupt/remove each other's partial files; ignored `remove_file` error plus `File::create` permits symlink/TOCTOU truncation of another writable file | A / B | A | Pre-create `.results.json.part` symlink; race two downloads; verify unique `create_new` temp and victim untouched | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-07 | Major | evidence / performance | Run charts/analysis buffer whole artifacts into heap without a size bound | `crates/quantrule-evidence-service/src/routes/runs/charts.rs:70,105,133,201-238`; `crates/quantrule-evidence-service/src/routes/runs/analysis.rs:99-119`; `crates/quantrule-evidence-service/src/routes/runs/artifact.rs:20-40`; `crates/quantrule-evidence-service/src/evidence/artifacts.rs:82-99` | An authenticated profile can trigger large synchronous allocations per chart/analysis request; concurrent requests on a multi-year run can exhaust evidence-service memory | A / B | A | Concurrent chart/analysis requests against a large run artifact; monitor RSS; oversized artifact test returns bounded error | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-08 | Major | docs / HA | Chaos-matrix markdown contradicts its JSON and status summaries on `Simulated HA` rows | `docs/config/2026-11-24/chaos-matrix.md:3-6,33-34,38,40,48,54`; `docs/config/2026-11-24/chaos-matrix.json` rows HA-01/03/11/17 `live_evidence = Simulated HA`; `docs/architecture/ha.md:3,169` | Human matrix claims 9 `Simulated HA` rows and marks four as `Unverified` while JSON and architecture say 13; evidence claims are materially inconsistent | A / B | A | `jq -r '.rows[] \| select(.live_evidence=="Simulated HA") \| .id'`; compare markdown; add checker comparing both | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-09 | Major | tests / governance | Verification evidence cites tests that do not exercise panel/session/ELPM events or the ELPM indicator | `docs/registry/verification.json` property entries for `signal.leadership_rotation`, `signal.opening_range_extension`, `signal.liquidation_pressure_imbalance`, `anchored_price_activity`; `crates/quantrule-model/tests/domain_properties.rs:461-519`; `crates/quantrule-model/tests/event_edge_cases.rs:84-128`; no ELPM reference in either test | Property evidence for panel/session/ELPM events and ELPM indicator property/edge evidence cites tests that never construct those families; coverage claims overstate what is exercised | A / B | A | Extend/re-cite tests that construct panel, session, and ELPM series/events; add checker that cited tests reach the target family; `check --all` | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-10 | Major | deploy / HA | Chaos leader-kill case invokes `curl` inside the runtime image, which has no `curl` | `deploy/v3/chaos/cases.sh:89`; `Dockerfile:70-110` (no curl; comment at `:91`); `Dockerfile.release:17-58` | `chaos_leader_kill` cannot scrape the leader metric; HA-19/HA-20/HA-21 chaos rows cannot pass on the lab image | A / B | A | Run leader-kill harness against runtime image; replace with `qr-gateway --healthcheck`/existing binary probe | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-11 | Major | deploy / DR | Scratch DR queue bootstrap double-hashes the RabbitMQ password | `deploy/v3/dr/scratch.sh:281-283`; compare correct `tools/stateful.sh:642-644` | Scratch DR creates the queue user with the hash as the plaintext password; services cannot authenticate and the scratch restore cannot verify | A / B | A | Compare script to stateful bootstrap; scratch DR queue login check | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-12 | Major | tooling / observability | Observability verification fails open on invalid rules/config and weak readiness evidence | `tools/observability.sh:282-315,348-372` | `promtool`/`amtool` validation failures are printed as “unavailable ... fallback” and still exit 0; target check accepts one up target/no down and ignores unknown/missing targets; rule check only counts 17 distinct failure-row values, not 38 rules | A / B | A | Fixture with failing promtool/amtool and missing targets/rules must make `verify` exit non-zero | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-13 | Minor | evidence / privacy | Stage detail exposes first submitter and advertises non-owner `cancel` | `crates/quantrule-evidence-service/src/routes/stages/mod.rs:173-186,196-228`; `crates/quantrule-evidence-service/src/actions.rs:68-79`; `crates/quantrule-service-api/src/stage.rs:196-212`; owner check at `crates/quantrule-evidence-service/src/stage/postgres/finalize.rs:118-122`; compare run redaction `routes/runs/lifecycle.rs:335-340` | A co-submitter sees another profile's owner id and gets an action that returns `409` | A / B | A | Two-profile stage GET; assert owner redacted and `cancel` absent for non-owner | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-14 | Minor | model / ELPM | `LiquidationPressureReadings::from_output` uses the long-side total as the denominator for `short_share` | `crates/quantrule-model/src/elpm_pressure.rs:59-73`; contract `docs/model/2026-12-31/liquidity-elpm.md:34-39` | Public API produces contract-wrong `short_share`/`imbalance` when long and short totals differ; zero short total does not return unavailable; main pipeline conservation currently hides it | A / B | A | Unit test with unequal side totals; assert per-side denominators and null on either zero total | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-15 | Minor | model / events | Extended-event deduplication key drops distinct primary values and availability | `crates/quantrule-model/src/events/extended.rs:352-370` | Docstring promises distinct measured values survive, but records sharing the key with different `primary_value` or `available_bar_index` collapse; latent event loss | A / B | A | Unit test two records with same key but different primary/availability; both survive | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-16 | Minor | backtest / strategy | Public strategy-input helpers ignore close timestamp convention | `crates/quantrule-backtest/src/strategy/event_input.rs:132-135`; `crates/quantrule-backtest/src/strategy/input.rs:86-90`; normalized feed `crates/quantrule-app/src/stages/backtest/feed.rs:105-117` | Public constructors publish an off-by-one-timeframe `open_time` for close-convention bars, disagreeing with the pipeline | A / B | A | Close-convention unit test; expected `open_time == timestamp - timeframe` | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-17 | Minor | docs / support | Current v2.6.0 documents still declare v2.5.2 as supported/current | `docs/config/2026-11-25/support-and-licence.md:4,18,65`; `docs/manual/15-ha-deployment.md:2`; `docs/manual/agent-runbook.md:19`; `docs/architecture/user-journey.md:15`; `docs/workflows/templates/expert-assessment-manifest.json:12` | Operators are told the previous release is the supported/current one; templates carry stale release metadata | A / B | A | Update markers to v2.6.0 and extend current-release checker coverage; re-run `check --all` | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-18 | Minor | docs / config | Strategy config contract says source-code ceiling is 94; registry has source 95 | `docs/config/2026-11-06/strategy-config.md:114,130`; `docs/registry/indicators.json` source 95 and `signal.liquidation_pressure_imbalance` | Current strategy configuration contract misstates the registered source range | A / B | B | Read `codes.sources` max / event source; update text or generate count | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-19 | Minor | docs / tooling | Make-target tables advertise flags Make does not forward and an outdated Compose-file count | `README.md:143-144`; `docs/architecture/deployment.md:89-90`; `Makefile:181-185`; `tools/backup.sh:20-24`; `tools/restore.sh:26-30`; `tools/tooling-checks.sh:45-49` | `make token --out …` and `make backup --check` are not forwarded by Make; `--check` belongs to `restore.sh`; `compose-check` validates three files (base + remote + accounts), not two | A / B | A | `make -n token --out /tmp/x`; inspect tool usage; correct tables or forward arguments | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-20 | Minor | docs / supply chain | Config index still claims “offline cosign” despite unsigned-image boundary | `docs/config/README.md:18`; `docs/config/2026-11-24/registry.md:4,80,121,133`; `docs/releases/2026-12-31/v2.6.0.md:42` | Misleads readers about the release trust model and signature evidence | A / B | A | `rg -n "cosign\|unsigned"`; update index to unsigned boundary | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-21 | Minor | docs / status | Programme status still says 16 executable artifacts and retired `liquidation-pressure` line | `docs/improvement/programmes.md:106-108`; current 15-line status `docs/architecture/README.md:50`, `docs/model/README.md:16` | Status authority linked from `docs/README.md` describes the retired 16-line inventory | A / B | A | Update to 15 executable lines and unified `liquidity`; link check | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-22 | Minor | registry | `claim-relationships.json` version is stale at `2027-01-04.1` | `docs/registry/claim-relationships.json:3`; `docs/registry/indicators.json:3` (`2027-01-05.1`); `docs/registry/contracts.json:3`; commit `f7086b98` added CLM-0465/0466 without bumping version; `model_dates.rs` checks dates only | Registry metadata contradicts the current registry version; governance checker does not compare versions across files | A / B | A | Set version to `2027-01-05.1`; add consistency check; `check --all` | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-23 | Minor | data / artifacts | Artifact reference add trims `reference_id`; release does not | `crates/quantrule-data-service/src/artifacts/routes.rs:530-531,573`; exact-equality delete in `artifacts/postgres.rs:248-257` | Adding `" ref "` stores `"ref"`; releasing the padded value deletes zero rows, leaking the reference | A / B | A | Padded add/release round-trip test; remaining count returns 0 | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-24 | Minor | gateway / security | Data/model/simulation allowlists accept empty path segments | `crates/quantrule-gateway/src/server/proxy/data.rs:33-45`; `model.rs:32-44`; `simulation.rs:33-45`; evidence rejects empties at `evidence.rs:55-68` | Relaxed boundary vs evidence; duplicate-slash paths forwarded upstream may cause route/cache confusion | A / B | A | Unit-test `/catalog//configs`; reject; share evidence segment validator | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-25 | Minor | tooling | `make scale N=0` is accepted | `Makefile:119-125`; compare `tools/soak.sh:126-129` | Operator can scale workers to zero or trigger a Compose error | A / B | A | Reject `N < 1`; test Make validation | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-26 | Minor | deploy / lab | Remote TLS negative control uses `/dev/null` as CA file | `deploy/v3/lab/remote.sh:78-81` | curl rejects the CA file before certificate verification; refusal is recorded without proving the ingress certificate is untrusted | A / B | A | Use valid unrelated CA/trust store and assert certificate-verification failure text | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-27 | Minor | web | `formatEpochSeconds`/`formatEpochMillis` throw on out-of-range values | `apps/web/src/lib/format.ts:111-123`; compare safe `apps/web/src/lib/chart/time.ts:36-45` | Malformed/out-of-range epoch in a server response throws during render instead of rendering unavailable text | A / B | A | Unit test out-of-range value; returns fallback without throwing | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-28 | Minor | tests / web | Browser parity test “invokes every declared command operation” is tautological | `apps/web/src/lib/clientParity.test.ts:541-623` | Test constructs requests itself and calls `call()`; it would pass even if no screen control invoked a command, so it does not prove browser reachability | A / B | A | Drive generated command handlers/components; test fails when one binding is removed | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-29 | Minor | research / naming | Function named `sha256_hex` computes FNV-1a-64 | `crates/quantrule-research/src/probe.rs:184,237-245` | Misleading name invites callers to treat the value as SHA-256 or break compatibility if renamed later | A / B | A | Rename to `fnv1a64_hex` (or implement actual SHA-256 deliberately) and update tests | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-30 | Minor | model / docs | `bar_overlap_ratio` rustdoc says path window; implementation is previous-vs-current bar | `crates/quantrule-model/src/readings/extended/readings.rs:368-369`; `crates/quantrule-model/src/readings/extended/domain_extra.rs:486-493`; registry formula matches implementation | Public rustdoc misstates the measurement | A / B | A | Correct field doc; row fixture unchanged; `cargo doc` | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |
| AUD-2026-12-31-31 | Info | docs / config | Config tree description names nonexistent directories | `docs/config/README.md:38`; actual dirs `config/defaults`, `config/examples`, `config/qualification`, `config/research` | Readers look for nonexistent directories | A / B | A | Update index text; `find config -maxdepth 2 -type d` | Fixed | [plan](../../execution-plans/2027-01-01/whole-project-audit-remediation.md) |

### AUD-2026-12-31-01 — Breakout-retest invalidation is skipped when ATR is missing or non-positive

- Expected invariant: A close through the breakout boundary against the breakout invalidates it before any retest can hold; ATR is needed only to assess the retest touch tolerance.
- Observed: `BreakoutRetestHoldSeries::from_breakouts` continues at `retest.rs:86-88` whenever ATR is absent or non-positive, before the close-through invalidation checks at `:92-97`.
- Root cause: The ATR availability guard precedes the state invalidation transition.
- Impact: A bar with missing/zero ATR that closes through the boundary is ignored; a later positive-ATR bar that touches and closes in the breakout direction emits a false `signal.breakout_retest_hold`. Flat/zero-range candles are required edge cases in `AGENTS.md` section 4, and the contract at `docs/registry/contracts.json:5559` explicitly requires invalidation.
- Affected contracts/docs: `docs/registry/contracts.json:5559`, `docs/registry/indicators.json` event `signal.breakout_retest_hold`, registry implementation revision, golden fixtures if changed.
- Dependencies: None.
- Effort: S.
- Options:
  A. Evaluate the close-through invalidation before requiring ATR; only skip/continue on missing ATR when testing touch tolerance, and add a row-level regression test.
  B. Treat missing/non-positive ATR as an automatic invalidation (conservative), and add the same regression test; this changes semantics for unrelated missing-ATR bars.
- Recommendation: A.
- Verification: New unit test with breakout at `b0`, close-through bar with `atr14 = None` and `atr14 = Some(0.0)`, then a touching/holding bar with positive ATR; assert no event. Run `cargo test -p quantrule-model retest` and the retest golden tests; update registry revision/fixture if required.
- Links: —

### AUD-2026-12-31-02 — v2.6.0 release note and README misstate shipped migrations, deployment changes, and model scope

- Expected invariant: A release note and rollback section accurately describe the delta from the previous release, including schema migrations, deployment changes, and model editions; released evidence is corrected by dated addendum, not silent rewriting.
- Observed: `docs/releases/2026-12-31/v2.6.0.md:27` excludes “schema migrations, or deployment changes”; `:46` says “no new migration is introduced and existing forward-only migrations `0043`–`0044` remain unchanged”. `git diff --name-status v2.5.2 v2.6.0` shows added `0045_stage_lease_epochs.sql`, `0046_seed_revalidated_model_baseline.sql`, `0047_seed_model_baseline_2026_12_25.sql`, `0018_simulation_retention_objects.sql`, migration-ledger changes, and changes across `Dockerfile`, `compose.yaml`, `deploy/`, `tools/`, and `.github/workflows/`. `README.md:45-48` still calls `0045`–`0047` “the unreleased tree” although HEAD is the v2.6.0 release tree. `docs/architecture/migrations.md` section 5 says a previous image must not run its migration job after a newer ledger is applied.
- Root cause: The release note was written for the ELPM unification slice only, while the v2.6.0 tag also included the intervening main-branch releases/audit remediations and migrations `0045`–`0047` and simulation `0018`.
- Impact: Release and rollback record is materially false for the v2.5.2→v2.6.0 delta; operators may assume no schema migration or attempt an invalid rollback job sequence.
- Affected contracts/docs: `docs/releases/2026-12-31/v2.6.0.md`, `README.md`, `docs/architecture/migrations.md`, `deploy/postgres/migration-ledger.json`.
- Dependencies: None.
- Effort: S.
- Options:
  A. Add a dated addendum to the v2.6.0 release note (leaving historical text immutable) that enumerates the shipped migrations/deployment/model changes and the correct rollback procedure, and update README to say v2.6.0 carries `0043`–`0047` and simulation `0018`.
  B. Cut a superseding patch release (v2.6.1) with a corrected release note and changelog and mark the v2.6.0 note with a dated supersession note.
  C. Fix only README; leave the release note inaccurate (not recommended).
- Recommendation: A.
- Verification: `git diff --name-status v2.5.2 v2.6.0 -- crates/quantrule-evidence-service/migrations crates/quantrule-simulation-service/migrations deploy/postgres/migration-ledger.json`; inspect the note, README, and rollback text; `qr-governance check --checker release-audit` and `check --checker current-release`.
- Links: —

### AUD-2026-12-31-03 — Released v2.6.0 changes remain under `## [Unreleased]`

- Expected invariant: `docs/releases/README.md:193-194` says `## [Unreleased]` accumulates entries until release and at release time becomes `## [<version>] - YYYY-MM-DD`; `CHANGELOG.md` release rules repeat that released sections are immutable.
- Observed: `CHANGELOG.md:19` starts `## [Unreleased]` with 30 bullets; `:63` starts `## [2.6.0]` with 4 bullets. `git show v2.6.0:CHANGELOG.md` already had the 30-bullet Unreleased block, while the v2.6.0 tag contains the model editions and audit remediations described there (`git tag --contains d41c67ac`, `git tag --contains 6c1627ad` both return `v2.6.0`).
- Root cause: Release preparation appended a short v2.6.0 section instead of promoting the accumulated Unreleased entries.
- Impact: Most shipped v2.6.0 changes are recorded as unreleased; the v2.6.0 section understates the release; the next release risks duplicating/misclassifying them.
- Affected contracts/docs: `CHANGELOG.md`, `docs/releases/README.md`, `docs/releases/2026-12-31/v2.6.0.md`.
- Dependencies: AUD-2026-12-31-02 (same release-record root cause).
- Effort: S.
- Options:
  A. Leave the published v2.6.0 section immutable; add a dated correction/addendum in the next release (or a dated correction block in `[Unreleased]` that explicitly classifies the 30 entries as shipped in v2.6.0) and clear the surviving `[Unreleased]` entries that shipped in past releases.
  B. Cut v2.6.1 with a complete grouped changelog that supersedes the v2.6.0 record.
  C. Move the entries directly into `[2.6.0]` without a dated correction (violates released-section immutability).
- Recommendation: A.
- Verification: Count bullets between `## [Unreleased]` and `## [2.6.0]`; compare `git show v2.6.0:CHANGELOG.md`; `qr-governance check --checker changelog` and `current-release`.
- Links: —

### AUD-2026-12-31-04 — Shell long-running POSTs and artifact downloads use deadlines shorter than the gateway contract

- Expected invariant: `docs/architecture/http-api.md:97` says upload, artifact download, model compute, signal create, and signal bytes get 15 minutes on both `/api/v1` and root bases; other calls get 30 seconds. The shell should respect the documented route deadlines.
- Observed: `crates/quantrule-shell/src/client.rs:71` defines `REQUEST_TIMEOUT = 120s` on the agent (`:156`). GET overrides it with `retry::REQUEST_DEADLINE = 900s` (`:206-210`), but `post_bytes` (`:508-527`), `post_csv` (`:529-531`), and `post_empty` (`:538-543`) use the 120 s agent default. `signal create` calls `post_json("/signals")` (`crates/quantrule-shell/src/command/artifact_commands.rs:175`) and `dataset upload` calls `post_csv` (`crates/quantrule-shell/src/command/dispatch/dataset.rs:69`); the gateway grants both 900 s (`crates/quantrule-gateway/src/server/proxy/mod.rs:86,93-112`). Artifact download sets `DOWNLOAD_TIMEOUT = 300s` (`client.rs:81,325,377`), below the gateway's 900 s long-route deadline.
- Root cause: The shell has a retry module for GET deadlines but no shared long-route deadline classifier for mutations/downloads.
- Impact: Large or slow `dataset upload`/`signal create`/artifact downloads fail client-side before the server's documented deadline, report transport failure, and encourage retries; uploads can succeed server-side after the client gave up.
- Affected contracts/docs: `docs/architecture/http-api.md:97`, shell client timeout contract, command reference.
- Dependencies: AUD-2026-12-31-05 (gateway route deadlines also need correction).
- Effort: S.
- Options:
  A. Introduce one shared long-route classifier in the shell (matching the gateway routes, both base forms) and apply 900 s to long POSTs and artifact downloads; keep 120 s or 30 s for ordinary calls; test the classifier and a delayed fixture.
  B. Pass explicit deadline arguments at each long-running call site (dataset upload, signal create, artifact download); more call-site drift risk.
- Recommendation: A.
- Verification: Unit test the route classifier for `/signals`, `/catalog/datasets`, `/catalog/datasets/tolerant`, `/model/compute`, artifact paths, and ordinary routes; integration fixture delays POST `/signals` and artifact bytes past 120 s/300 s and below 900 s; shell succeeds.
- Links: —

### AUD-2026-12-31-05 — Gateway transfer deadline misses config/pack uploads and does not bound streamed response bodies

- Expected invariant: Documented uploads get 15 minutes (`docs/architecture/http-api.md:97`), and the transfer deadline bounds the whole forwarded exchange.
- Observed: `crates/quantrule-gateway/src/server/proxy/mod.rs:93-112` grants `LONG_REQUEST_TIMEOUT` only for POST `/catalog/datasets`, `/catalog/datasets/tolerant`, `/model/compute`, and `/signals`, plus selected GET paths. Config upload `POST /catalog/configs` (`crates/quantrule-data-service/src/routes/mod.rs:65-71`, 4 MiB cap) and pack create `POST /catalog/packs` (`crates/quantrule-data-service/src/packs/routes.rs:37-52`, 1 MiB cap) get the 30 s default (`REQUEST_TIMEOUT`, `crates/quantrule-runtime/src/client/http.rs:25`). In `forward_with_deadline` (`http.rs:223-242`), `tokio::time::timeout` wraps only `self.transport.send(request)` (headers); the returned streamed body is forwarded by `proxy_response` without a deadline.
- Root cause: Route list is incomplete and the timeout is applied to header receipt rather than the full body stream.
- Impact: Slow config/pack uploads fail at 30 s despite the upload contract; an upstream that sends headers then stalls holds a gateway task/socket indefinitely, bypassing the documented transfer bound.
- Affected contracts/docs: `docs/architecture/http-api.md:97`, gateway proxy deadline tests, `quantrule-runtime` HTTP client contract.
- Dependencies: Shared route classifier with AUD-2026-12-31-04 if remediated together.
- Effort: M.
- Options:
  A. Extend the long-route matcher for config/pack uploads and wrap the forwarded response body stream in the same deadline (or cancel it on expiry), with stalled-body integration tests.
  B. Keep the 30 s default for small config/pack uploads and narrow the documented contract, while still adding a streamed-body bound.
- Recommendation: A.
- Verification: `proxy_deadline` tests for `POST /catalog/configs` and `POST /catalog/packs` return 900 s; an upstream test that sends headers then stalls returns `503`/timeout instead of hanging past the deadline.
- Links: —

### AUD-2026-12-31-06 — Shell artifact download uses a fixed `.part` name and follows an unchecked/symlinked temp path

- Expected invariant: Local writes are atomic, do not follow attacker-controlled symlinks, and concurrent downloads do not interfere; the signal-download path already implements unique `create_new(true)` temp files (`client.rs:581-628`).
- Observed: `download` builds `.{file_name}.part` (`crates/quantrule-shell/src/client.rs:418`), ignores `fs::remove_file` errors (`:419`), and calls `File::create(&part)` (`:425`), which follows an existing symlink and truncates/redirects the target; the fixed name also collides for concurrent downloads into one directory.
- Root cause: Older artifact-download code was not migrated to the unique-temp helper used by signal downloads.
- Impact: Concurrent downloads corrupt/remove each other's partials; a symlink or TOCTOU at the fixed `.part` path can truncate another writable file in a user-controlled directory. This is a local file-write security and data-integrity defect.
- Affected contracts/docs: shell local-write contract, docs/manual command reference if it mentions atomic downloads.
- Dependencies: None.
- Effort: S.
- Options:
  A. Refactor artifact download to reuse the unique `create_new` temp-file pattern from `write_verified_stream`, including cleanup and atomic rename; add symlink/concurrency tests.
  B. Keep the fixed name but reject symlinks and use `create_new`; concurrency collision remains unless a unique suffix is added.
- Recommendation: A.
- Verification: Pre-create `.results.json.part` as a symlink to a victim file and run download; victim untouched. Run two concurrent downloads to the same target; both succeed or one gets a clean conflict without corrupting the other. Run existing shell client tests.
- Links: —

### AUD-2026-12-31-07 — Run charts/analysis buffer whole artifacts into heap without a size bound

- Expected invariant: Service memory must be bounded for authenticated requests; artifact downloads already stream to verified staged files (`crates/quantrule-evidence-service/src/evidence/staged.rs`).
- Observed: `routes/runs/charts.rs:70,105,133` calls `load_data`, which reads full `portfolio/trades.csv`, `equity.csv`, `provenance.json`, `model/readings.csv`, and metrics via `artifact::read` (`:201-238`); `analysis.rs:99-119` reads ten artifacts in full; `routes/runs/artifact.rs:20-40` returns whole `Vec<u8>`; `evidence/artifacts.rs:82-99` returns `Vec<u8>` with no size cap.
- Root cause: Read endpoints collect whole objects into memory and run parsing/rendering synchronously per request.
- Impact: A large run's `readings.csv` or concurrent chart/analysis requests can exhaust evidence-service memory and take down the service (availability/DoS by an authenticated profile).
- Affected contracts/docs: evidence service resource limits, observability/readiness behavior.
- Dependencies: None.
- Effort: M.
- Options:
  A. Stream and parse incrementally or add a hard per-artifact/request byte cap with a clear error and bounded concurrency; add tests for oversized artifacts.
  B. Keep buffering but add a semaphore and lower per-request cap; requires a documented limit and client error handling.
- Recommendation: A.
- Verification: Test with a large synthetic artifact returning the documented bounded error or streaming response; concurrent chart/analysis requests keep RSS bounded; `cargo test -p quantrule-evidence-service`.
- Links: —

### AUD-2026-12-31-08 — Chaos-matrix markdown contradicts its JSON and status summaries on `Simulated HA` rows

- Expected invariant: The human-readable chaos matrix table and summary must match the machine-readable JSON record and the architecture status.
- Observed: `docs/config/2026-11-24/chaos-matrix.md:3-6,33-34` says only HA-08, HA-10, HA-12, HA-14, HA-15, and HA-18..HA-21 carry `Simulated HA`; its table marks HA-01, HA-03, HA-11, HA-17 as `Unverified` (`:38,40,48,54`). `chaos-matrix.json` has 13 rows with `live_evidence: "Simulated HA"` (HA-01, HA-03, HA-08, HA-10, HA-11, HA-12, HA-14, HA-15, HA-17, HA-18..HA-21). `docs/architecture/ha.md:3,169` also says 13 `Simulated HA` rows.
- Root cause: Markdown table was not regenerated or checked against the JSON after the lab record changed.
- Impact: Evidence record understates/contradicts lab results; readers and release audits get conflicting HA proof claims.
- Affected contracts/docs: `docs/config/2026-11-24/chaos-matrix.md`, `docs/architecture/ha.md`, `ha-matrix` governance evidence.
- Dependencies: None.
- Effort: S.
- Options:
  A. Regenerate the markdown table from the JSON and add a governance check that compares the two.
  B. Correct the markdown manually and add the same consistency check.
- Recommendation: A.
- Verification: `jq -r '.rows[] | select(.live_evidence=="Simulated HA") | .id' docs/config/2026-11-24/chaos-matrix.json`; compare markdown status column and summary; `qr-governance check --checker ha-matrix` plus new comparison.
- Links: —

### AUD-2026-12-31-09 — Verification evidence cites tests that do not exercise panel/session/ELPM events or the ELPM indicator

- Expected invariant: `AGENTS.md` section 4: coverage claims must reflect what a test actually exercises; every active indicator/event declares evidence classes.
- Observed: `docs/registry/verification.json` assigns `property` evidence for `signal.leadership_rotation`, `signal.opening_range_extension`, and `signal.liquidation_pressure_imbalance` to `domain_properties::domain_events_are_causal_ordered_and_deterministic` and `domain_events_handle_edge_cases`. Those tests only call `ExtendedEventSeries::compute` (`crates/quantrule-model/tests/domain_properties.rs:461-519`); they never construct panel, session, or ELPM event series. `event_edge_cases` constructs panel/session but no ELPM (`crates/quantrule-model/tests/event_edge_cases.rs:107-128`). The `anchored_price_activity` indicator's property evidence also points only to `domain_properties`, which never computes ELPM/activity; `grep` for ELPM/activity in those two tests returns no references. Other existing tests (`elpm_pressure`, `elpm_activity_golden`, `per_row_*`) cover some of these behaviors but are not the cited property/edge evidence.
- Root cause: A generic family-scope evidence assignment and a checker that verifies test names exist/construct events but does not verify the cited test reaches the target indicator/event.
- Impact: Registry evidence overstates coverage for panel/session/ELPM events and the ELPM indicator; a regression in those families could evade the claimed property/edge guard.
- Affected contracts/docs: `docs/registry/verification.json`, `crates/quantrule-governance/src/checks/verification.rs`, model test contracts.
- Dependencies: None.
- Effort: M.
- Options:
  A. Extend the cited family tests (or re-cite the existing row/family tests) so property/edge evidence actually constructs panel, session, and ELPM readings/events; add a governance check that a family-scope citation reaches the target family or event code.
  B. Keep family citations but require row-level evidence for every active event and indicator and add targeted tests; larger registry update.
- Recommendation: A.
- Verification: `jq` the cited entries; `rg` shows target family construction in each cited test; `qr-governance check --all`; run added tests.
- Links: —

### AUD-2026-12-31-10 — Chaos leader-kill case invokes `curl` inside the runtime image, which has no `curl`

- Expected invariant: The HA chaos harness must run against the shipped runtime image; the image explicitly carries neither curl nor a system CA bundle (`Dockerfile:91`).
- Observed: `deploy/v3/chaos/cases.sh:89` runs `docker exec $container sh -c 'curl -fsS http://$(hostname -i):9100/metrics'` inside the service task container. `Dockerfile:70-110` and `Dockerfile.release:17-58` install no curl; existing probes use `qr-gateway --healthcheck`.
- Root cause: Chaos script assumes curl exists in the runtime image.
- Impact: `chaos_leader_kill` never matches the leader metric (`found` stays 0) and exits with `no evidence leader task was found`; HA-19/HA-20/HA-21 cannot pass in the lab image.
- Affected contracts/docs: `deploy/v3/chaos/cases.sh`, HA chaos evidence and lab documentation.
- Dependencies: HA lab image/harness.
- Effort: S.
- Options:
  A. Replace the curl probe with an existing image binary such as `qr-gateway --healthcheck <url> <expected-substring>` (or a lab-only probe binary) that can scrape/match the metrics line without adding curl to the runtime image.
  B. Add curl to a lab-only image variant and keep the runtime image clean; requires lab image build and documentation changes.
- Recommendation: A.
- Verification: Run `deploy/v3/chaos.sh --preview`/leader-kill case against the runtime image or a container without curl; script finds the leader and proceeds; image contract remains no-curl/no-Python.
- Links: —

### AUD-2026-12-31-11 — Scratch DR queue bootstrap double-hashes the RabbitMQ password

- Expected invariant: The scratch DR target must reproduce the same RabbitMQ user credentials as the real stack so services reading `queue_url` can authenticate.
- Observed: `deploy/v3/dr/scratch.sh:281` obtains `hash=$(printf "%s" "$password" | rabbitmqctl -q hash_password ...)`; `:283` passes `<<hash>>` to `rabbit_auth_backend_internal:add_user(...)` / `change_password(...)`, which treat the second argument as plaintext and hash it internally. The correct pattern is in `tools/stateful.sh:642-644`: `add_user_with_pre_hashed_password_sans_validation` / `change_password_hash` with `base64:decode` of the hash.
- Root cause: Wrong RabbitMQ API used in scratch DR script.
- Impact: Scratch target user's password is the hash string, not the URL password; services cannot authenticate, so scratch DR cannot converge or verify.
- Affected contracts/docs: `deploy/v3/dr/scratch.sh`, DR drill contract and lab runbook.
- Dependencies: RabbitMQ container tooling.
- Effort: S.
- Options:
  A. Copy the verified pre-hashed-user logic from `tools/stateful.sh` into `scratch.sh` (base64 decode + `add_user_with_pre_hashed_password_sans_validation`/`change_password_hash`).
  B. Pass the plaintext password to `add_user`/`change_password` directly and remove the `hash_password` step.
- Recommendation: A.
- Verification: Compare script output/eval with `tools/stateful.sh`; run scratch DR bootstrap and authenticate using the URL password; assert `rabbitmqctl authenticate_user` succeeds.
- Links: —

### AUD-2026-12-31-12 — Observability verification fails open on invalid rules/config and weak readiness evidence

- Expected invariant: `tools/observability.sh verify` and `wait_ready` should prove the rendered observability configuration is valid and every expected target/rule is present.
- Observed: `tools/observability.sh:354-364` treats any non-zero exit from `promtool check rules` / `amtool check-config` as “tool unavailable ... fallback” and continues to print `observability: verified` and exit 0; a syntax/semantic validation failure is indistinguishable from a missing binary. `wait_ready` (`:289-295`) checks only that at least one target has `"health":"up"` and no target has `"health":"down"`; missing/unknown targets pass. It checks only distinct `failure_row` values count 17, not the claimed 38 rules or rule names.
- Root cause: Error handling collapses all failures to fallback, and readiness checks count presence loosely rather than expected sets.
- Impact: Invalid alert rules or Alertmanager config, missing scrape targets, or missing rules are reported as a successful verification; lab/operator evidence is unreliable.
- Affected contracts/docs: `tools/observability.sh`, `docs/config/2026-11-23/observability.md`, manual 16.
- Dependencies: Observability lab/rendered files.
- Effort: S.
- Options:
  A. Distinguish missing binary (explicit opt-out) from validation failure (exit non-zero); compare targets against the expected scrape set and verify all expected rule/failure-row identities/count; fail on any unexpected/missing/unhealthy target.
  B. Remove the fallback: require promtool/amtool in the observability image and fail verification if either is unavailable or rejects config.
- Recommendation: A.
- Verification: Fixture runs with invalid rules/config and missing/unknown targets must exit non-zero; valid fixture passes; negative tests in `tools/observability.sh` or lab harness.
- Links: —

### AUD-2026-12-31-13 — Stage detail exposes first submitter and advertises non-owner `cancel`

- Expected invariant: Shared records are visible to co-submitters without exposing the first submitter's profile id, and only the owner receives `cancel`; the run path implements this at `routes/runs/lifecycle.rs:335-340` and `actions.rs:39-58`.
- Observed: `routes/stages/mod.rs:206,228` passes `record.detail()` (including `owner`) directly to the view and calls `stage_actions(state, has_artifact, cited)` with no owner flag; `actions.rs:68-79` always publishes `cancel` for cancellable states, while `stage/postgres/finalize.rs:118-122` and `stage/memory/store.rs:341-345` reject non-owner cancellation with `Conflict`.
- Root cause: Owner redaction and owner-aware action predicate were implemented for runs but not for stages.
- Impact: Co-submitters learn the first submitter's profile id and receive a `cancel` action that returns `409`; privacy/UX inconsistency with the documented shared-run rule.
- Affected contracts/docs: stage API detail contract, `actions.rs`, manual stage screen documentation.
- Dependencies: None.
- Effort: S.
- Options:
  A. Pass `is_owner` into `stage_actions` and redact `owner` in stage detail/summary views like runs; add two-profile test.
  B. Keep owner visible but hide `cancel` for non-owners; still leaks the profile id and differs from runs.
- Recommendation: A.
- Verification: Submit one stage from two profiles, GET as second profile; assert owner is the caller or redacted and `cancel` absent; owner still sees `cancel`.
- Links: —

### AUD-2026-12-31-14 — `LiquidationPressureReadings::from_output` uses the long-side total as the denominator for `short_share`

- Expected invariant: `docs/model/2026-12-31/liquidity-elpm.md:34-39` defines `long_share = long_near / M(long)` and `short_share = short_near / M(short)`, with all outputs null when either source mass is zero or the bar is unavailable.
- Observed: `crates/quantrule-model/src/elpm_pressure.rs:59-73` computes `total = side_total(pressure, Side::Long)` once and uses that same `denominator` for both `long_share` and `short_share`. `ElpmBar` fields are public, so an available `ElpmBarOutput` with unequal side totals (or zero short total) is constructible; `short_share` can exceed 1 and `imbalance` leave `[-1,1]`, and zero short total yields `Some(0.0)` instead of unavailable.
- Root cause: Reliance on the internal ELPM conservation invariant rather than implementing the documented per-side formula.
- Impact: Latent wrong `short_share`/`imbalance`/`abs_imbalance` and event crossings for crafted/legacy/future outputs; current normal `ElpmConfig` output conserves equal totals so the main pipeline masks it. Tests only use equal totals.
- Affected contracts/docs: `docs/model/2026-12-31/liquidity-elpm.md`, ELPM indicator/event contracts, `elpm_pressure.rs` tests.
- Dependencies: None.
- Effort: S.
- Options:
  A. Compute each side total separately, return `unavailable()` if either total is zero/overflow, and use each side's own denominator; add unequal-total tests.
  B. Make `ElpmBar`/`ElpmBarResult` constructors private and document/enforce equal totals; still align the formula with the doc.
- Recommendation: A.
- Verification: New unit test with `M(long)=100`, `M(short)=200`, `short_near` expected share `0.10`; current code returns `0.20`; zero-short-total and overflow tests return unavailable; `cargo test -p quantrule-model elpm`.
- Links: —

### AUD-2026-12-31-15 — Extended-event deduplication key drops distinct primary values and availability

- Expected invariant: `deduplicate_occurrences` docstring at `crates/quantrule-model/src/events/extended.rs:352-357` says it removes duplicate occurrences while preserving distinct measured values (and the event record includes availability).
- Observed: The key at `:362-369` is `(timeframe_secs, event_code, occurred_bar_index, direction_code, reference_code, reference_value bits)`; it omits `primary_value`, `available_bar_index`, `source_code`, `event_type`, and `event_subtype_code`. Two records differing only in primary value or availability collapse; sorting by `available_bar_index` first means the earlier-available record wins.
- Root cause: Key intended to distinguish reference thresholds but incomplete for other published event fields.
- Impact: Latent loss of legitimate event occurrences if a producer emits same-bar/direction/reference records with different primary values or availability; violates the stated dedup invariant.
- Affected contracts/docs: event record contract, extended-event dedup behavior.
- Dependencies: None.
- Effort: S.
- Options:
  A. Include `primary_value` bits and `available_bar_index` (and source/type/subtype defensively) in the key or deduplicate only exact duplicate records; add unit test with same key/different primary/availability.
  B. If the current key is intentional, narrow the docstring and add a test documenting which distinct records may collapse.
- Recommendation: A.
- Verification: Module-level test with two `EventRecord`s sharing existing key fields but differing in `primary_value`/`available_bar_index`; both survive; existing event golden tests unchanged.
- Links: —

### AUD-2026-12-31-16 — Public strategy-input helpers ignore close timestamp convention

- Expected invariant: `EventStrategyInput::execution_open_time` and `StrategyInput::open_time` are documented as UTC open time; `RunFeed` normalizes via `bar_start` for close-convention data (`crates/quantrule-app/src/stages/backtest/feed.rs:105-117`).
- Observed: `crates/quantrule-backtest/src/strategy/event_input.rs:132-135` sets `execution_open_time` to raw `candle.timestamp()`; `crates/quantrule-backtest/src/strategy/input.rs:86-90` sets `open_time` to `bar.candle.timestamp()`. For `TimestampConvention::Close`, raw timestamps are bar end times, so public constructors publish an off-by-one-timeframe open time; internal `RunFeed`/`BundleFeed` paths correct it afterward.
- Root cause: Helpers predate/omit timestamp-convention normalization.
- Impact: External/public callers using close-convention runs get inconsistent `open_time` and potentially shifted as-of context; internal pipeline unaffected.
- Affected contracts/docs: strategy input contract, timestamp convention contract.
- Dependencies: None.
- Effort: S.
- Options:
  A. Pass/derive the run's timestamp convention into the helpers and normalize with `bar_start`; add close-convention tests.
  B. Deprecate or hide the raw helpers and require callers to use the feed normalization path.
- Recommendation: A.
- Verification: Unit test `from_model_run` and `from_model_bar` with `Close` convention and 300 s timeframe; `open_time == timestamp - 300`; `cargo test -p quantrule-backtest strategy`.
- Links: —

### AUD-2026-12-31-17 — Current v2.6.0 documents still declare v2.5.2 as supported/current

- Expected invariant: Current status/support documents name the current release (v2.6.0) consistently with `Cargo.toml`, `README.md`, and the release index.
- Observed: `docs/config/2026-11-25/support-and-licence.md:4` says “Current for v2.6.0” but `:18` says “in v2.5.2” and `:65` says “v2.5.2 is supported”; `docs/manual/15-ha-deployment.md:2` says `Current; v2.5.2`; `docs/manual/agent-runbook.md:19` says “macOS support in v2.5.2”; `docs/architecture/user-journey.md:15` shows `connected · v2.5.2`; `docs/workflows/templates/expert-assessment-manifest.json:12` has `"release": "v2.5.2"` beside current model/registry values.
- Root cause: Release marker updates missed these documents/template; the current-release checker does not cover all these markers.
- Impact: Operators and assessment authors are told the previous release is the supported/current one; template snapshots mislabel release identity.
- Affected contracts/docs: the five paths above plus current-release governance check.
- Dependencies: None.
- Effort: S.
- Options:
  A. Update all current markers to v2.6.0 (or release-agnostic “current release”) and extend `current-release` checker coverage for these files; keep historical records unchanged.
  B. Update the docs but omit checker coverage; drift can recur.
- Recommendation: A.
- Verification: `rg -n "v2\\.5\\.2"` over current docs returns only historical release records; `check --checker current-release` passes; template JSON matches Cargo version.
- Links: —

### AUD-2026-12-31-18 — Strategy config contract says source-code ceiling is 94; registry has source 95

- Expected invariant: Current strategy configuration contract and registry guide state the registered source range accurately (`docs/registry/indicators.json`).
- Observed: `docs/config/2026-11-06/strategy-config.md:114,130` says source is “currently up to `94`”; current registry has source 95 (`Estimated liquidation pressure`) and event `signal.liquidation_pressure_imbalance` uses source 95; `jq '.codes.sources | keys | map(tonumber) | max'` returns 95. (`docs/registry/README.md:128` “2026-12-17 wave extends source codes to 94” is historical and can remain as a wave note.)
- Root cause: The 2026-12-20 ELPM source 95 was added without updating the strategy contract ceiling.
- Impact: Contract doc understates the valid source identity range; implementers may reject source 95 or miss it in validation.
- Affected contracts/docs: `docs/config/2026-11-06/strategy-config.md`.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Replace the literal 94 with “see `codes.sources`” or the current max; add a doc check comparing to registry.
  B. Update literal to 95 and add a registry-derived check.
- Recommendation: B (use registry-derived check to prevent recurrence).
- Verification: `jq '.codes.sources | keys | map(tonumber) | max' docs/registry/indicators.json`; docs match; checker.
- Links: —

### AUD-2026-12-31-19 — Make-target tables advertise flags Make does not forward and an outdated Compose-file count

- Expected invariant: Documented `make` targets and flags must work as written.
- Observed: `README.md:143` and `docs/architecture/deployment.md:89` list `make token ... --out`; `Makefile:181-182` invokes `./tools/token.sh` with no argument forwarding (and `make -n token --out /tmp/x` fails on the extra goal). `docs/architecture/deployment.md:91` says `make backup ... --check`; `Makefile:184-185` invokes `./tools/backup.sh` with no arguments and `tools/backup.sh` accepts only `--out`, while `--check` belongs to `tools/restore.sh:26-30`. `README.md:144`, deployment.md:90, and `docs/config/2026-11-23/internal-tls.md:319` say `compose-check` validates “both Compose files”, while `tools/tooling-checks.sh:45-49` validates base+remote and base+accounts (three files).
- Root cause: Target table prose describes tool options/older file count, not the Make recipes.
- Impact: Documented invocations cannot exercise the options; readers undercount validated Compose overlays.
- Affected contracts/docs: README, deployment.md, internal-tls.md, Makefile.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Either document the targets exactly (`./tools/token.sh --out …`, `tools/restore.sh --check`) or forward optional arguments; correct `compose-check` wording to all three files.
  B. Add a `make` target for token/restore options and test `make -n` in tooling checks.
- Recommendation: A.
- Verification: `make -n token --out /tmp/x`, `make -n backup --check`, `./tools/backup.sh --help`, `./tools/restore.sh --help`; docs update.
- Links: —

### AUD-2026-12-31-20 — Config index still claims “offline cosign” despite unsigned-image boundary

- Expected invariant: Supply-chain documentation reflects the current unsigned-by-design boundary (ADR-PC-001): digest + SBOM + CVE evidence, no cosign signature/key/attestation.
- Observed: `docs/config/README.md:18` lists “offline cosign” under current image registry/supply chain; `docs/config/2026-11-24/registry.md:4,80,121,133` and release note `docs/releases/2026-12-31/v2.6.0.md:42` say unsigned/none and no cosign.
- Root cause: Index row not updated when signing boundary changed.
- Impact: Misleads readers about release trust model and signature evidence.
- Affected contracts/docs: `docs/config/README.md`, registry contract.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Replace “offline cosign” with unsigned boundary/digest+SBOM+CVE evidence and link the ADR.
  B. Restore signing implementation and ADR (outside the current boundary; not recommended).
- Recommendation: A.
- Verification: `rg -n "cosign|unsigned" docs/config/README.md docs/config/2026-11-24/registry.md`; link check.
- Links: —

### AUD-2026-12-31-21 — Programme status still says 16 executable artifacts and retired `liquidation-pressure` line

- Expected invariant: `docs/improvement/programmes.md` is linked as programme status from `docs/README.md`; current model portfolio has 15 executable lines (14 single-series including unified `liquidity` plus `cross-asset`).
- Observed: `docs/improvement/programmes.md:106-108` says “The 16 executable domain artifacts are 15 single-series lines plus the `cross-asset` panel path ... plus the later ELPM `liquidation-pressure` line”; `docs/architecture/README.md:50`, `docs/model/README.md:16`, and the v2.6.0 release note state 15 lines and retired `liquidation-pressure`.
- Root cause: Status narrative not updated after the ELPM unification.
- Impact: Status authority describes the retired 16-line inventory and retired identity.
- Affected contracts/docs: `docs/improvement/programmes.md`.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Update the paragraph to the 15-line inventory and unified `liquidity` ownership; keep historical programme details explicitly historical.
  B. Mark the programmes file historical and move current status elsewhere (larger doc change).
- Recommendation: A.
- Verification: `sed -n '100,114p' docs/improvement/programmes.md`; compare with `docs/architecture/model-portfolio.md:70-85`; link check.
- Links: —

### AUD-2026-12-31-22 — `claim-relationships.json` version is stale at `2027-01-04.1`

- Expected invariant: Registry metadata versions agree across `indicators.json`, `contracts.json`, `verification.json`, and `claim-relationships.json` for the current registry `2027-01-05.1`.
- Observed: `docs/registry/claim-relationships.json:3` has `"version": "2027-01-04.1"` while `docs/registry/indicators.json:3` and `docs/registry/contracts.json:3` say `2027-01-05.1`; commit `f7086b98` added CLM-0465/0466 and changed owner fields but did not bump line 3. `crates/quantrule-governance/src/checks/model_dates.rs` checks only version date validity/exceptions, not cross-file equality.
- Root cause: Manual registry update missed one metadata field; consensus check absent.
- Impact: Registry metadata contradicts the current registry; consumers/tests relying on version consistency see drift.
- Affected contracts/docs: `docs/registry/claim-relationships.json`, `model-contracts`/`model-dates` checkers, registry README sync statement.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Set version to `2027-01-05.1` and add a governance check requiring all registry files to share the current registry version.
  B. Make the field independent and document its separate meaning (requires contract clarification).
- Recommendation: A.
- Verification: `jq -r .version docs/registry/claim-relationships.json docs/registry/indicators.json`; `qr-governance check --checker model-contracts` and `model-dates`; negative test for mismatch.
- Links: —

### AUD-2026-12-31-23 — Artifact reference add trims `reference_id`; release does not

- Expected invariant: Adding and releasing the same reference id must address the same stored row.
- Observed: `crates/quantrule-data-service/src/artifacts/routes.rs:530-531` trims the id before storage; `:573` passes raw `request.reference_id` to release; deletion uses exact equality (`artifacts/postgres.rs:248-257`).
- Root cause: Inconsistent normalization between add and release handlers.
- Impact: Adding `" ref "` stores `"ref"`; releasing `" ref "` deletes zero rows and returns a misleading remaining count; references leak and can block artifact retention/deletion.
- Affected contracts/docs: artifact reference API contract.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Trim release input too (and validate length/chars consistently) or reject IDs with surrounding whitespace in both handlers; add round-trip test.
  B. Normalize in the catalog/store layer so all callers share one canonical ID.
- Recommendation: A.
- Verification: HTTP/unit test add with padded ID, release with same padded input; remaining count reaches 0; existing reference tests pass.
- Links: —

### AUD-2026-12-31-24 — Data/model/simulation allowlists accept empty path segments

- Expected invariant: Gateway path allowlists should reject empty path segments like the evidence allowlist (`evidence.rs:55-68`), avoiding duplicate-slash forwarding/routing ambiguity.
- Observed: `crates/quantrule-gateway/src/server/proxy/data.rs:33-45`, `model.rs:32-44`, and `simulation.rs:33-45` reject `.`/`..` and encoded separators but not empty segments, so `/catalog//configs` passes.
- Root cause: Evidence allowlist was hardened without sharing the segment validator.
- Impact: Relaxed/inconsistent boundary; duplicate-slash paths are forwarded to upstream services and may interact badly with route normalization/caches. No direct authorization bypass confirmed.
- Affected contracts/docs: gateway proxy allowlists.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Factor one shared path-segment validator (rejecting empty, `.`, `..`, escapes, encoded separators) and use it in all proxy families; unit-test duplicate slashes.
  B. Copy the evidence rule into each allowlist; same fix with duplication risk.
- Recommendation: A.
- Verification: Unit tests for `/catalog//configs`, `/model//compute`, `/simulation//runs`; all rejected; existing allowed paths pass.
- Links: —

### AUD-2026-12-31-25 — `make scale N=0` is accepted

- Expected invariant: Scaling model/backtest workers requires a positive count (e.g., `tools/soak.sh:126-129` requires at least 1).
- Observed: `Makefile:119-125` rejects only empty/non-digit N; `N=0` passes and runs `docker compose up ... --scale model=0 --scale backtest=0`.
- Root cause: Validation lacks lower bound.
- Impact: Operator can scale workers to zero or trigger a Compose error; inconsistent with soak guard.
- Affected contracts/docs: Makefile scale target, README/deployment target descriptions.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Reject `N=0` (and any value `<1`) in the Make recipe with a clear usage error.
  B. Allow zero only with explicit destructive flag; not useful for default target.
- Recommendation: A.
- Verification: `make -n scale N=0` exits 2 with usage message; `N=1` unchanged.
- Links: —

### AUD-2026-12-31-26 — Remote TLS negative control uses `/dev/null` as CA file

- Expected invariant: The remote-client lab must prove that an empty trust store rejects the ingress certificate (TLS verification failure), not merely that curl rejects an unreadable CA file.
- Observed: `deploy/v3/lab/remote.sh:78-81` runs `curl --cacert /dev/null ... https://quantrule.dev/health`; curl rejects `/dev/null` as an invalid CA certificate file before evaluating the server chain, so the `if` succeeds for the wrong reason.
- Root cause: Using `/dev/null` instead of a valid-but-untrusted CA bundle.
- Impact: Remote-client evidence records untrusted-CA refusal without exercising certificate verification against the ingress.
- Affected contracts/docs: `deploy/v3/lab/remote.sh`, remote lab evidence contract.
- Dependencies: None.
- Effort: S.
- Options:
  A. Use a valid unrelated CA bundle (or `openssl s_client -CAfile` with a different CA) and assert the failure output is certificate verification failure.
  B. Record the negative control as unverified until a proper unrelated CA fixture exists.
- Recommendation: A.
- Verification: Run the negative control and assert error text contains certificate verify failure; positive control with private CA still returns HTTP 200.
- Links: —

### AUD-2026-12-31-27 — `formatEpochSeconds`/`formatEpochMillis` throw on out-of-range values

- Expected invariant: Display formatters return fallback/unavailable text for malformed server values rather than throwing during render.
- Observed: `apps/web/src/lib/format.ts:111-123` calls `new Date(...).toISOString()` without catch after only `Number.isFinite`; out-of-range finite epochs throw `RangeError`. The chart time formatter already catches the same conversion (`apps/web/src/lib/chart/time.ts:36-45`).
- Root cause: Missing try/catch/range handling in shared format helpers.
- Impact: A malformed or out-of-range epoch in a server response throws during a component render and can break the screen.
- Affected contracts/docs: client formatting helpers.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Wrap conversion in `try/catch` and return the existing unavailable/original fallback; add unit tests for out-of-range values.
  B. Validate numeric seconds/millis bounds before conversion; still return fallback.
- Recommendation: A.
- Verification: Unit test `formatEpochSeconds(1e20)`/`formatEpochMillis(1e20)` returns fallback; `bun test`; no render throw.
- Links: —

### AUD-2026-12-31-28 — Browser parity test “invokes every declared command operation” is tautological

- Expected invariant: A test claiming browser reachability of every command operation must invoke the actual client/component path that a user uses.
- Observed: `apps/web/src/lib/clientParity.test.ts:541-623` loops `GENERATED_COMMANDS`, reconstructs `path`/`query`/`body` itself from the contract operation, calls `call(...)` directly, then asserts those same values appear in the mocked fetch log. It never invokes the screen/component binding for each command.
- Root cause: Test validates `call()` request forwarding, not screen reachability.
- Impact: The test would pass if a screen control stopped invoking an operation, so it does not provide the claimed parity evidence.
- Affected contracts/docs: client parity test contract/README claims.
- Dependencies: None.
- Effort: M.
- Options:
  A. Drive each generated command through its declared screen/component binding (or export a handler map used by both components and test) and assert the user path produces the declared operation.
  B. Rename/scope this test to “call forwards every declared operation” and add separate component-level parity tests for reachability.
- Recommendation: A (or B if scope is documented explicitly).
- Verification: Remove a handler/control binding in a fixture; the parity test fails; `bun test`; e2e smoke.
- Links: —

### AUD-2026-12-31-29 — Function named `sha256_hex` computes FNV-1a-64

- Expected invariant: Identifier names match the computation they perform; probe manifest fingerprint fields should not imply cryptographic SHA-256.
- Observed: `crates/quantrule-research/src/probe.rs:184` formats `fnv1a64:{}` but calls `sha256_hex`; `sha256_hex` at `:237-245` initializes the FNV-1a-64 offset basis and multiplies by the FNV prime, returning 16 hex chars. Comment says it is a non-cryptographic fingerprint.
- Root cause: Naming leftover from earlier intent or generic helper name.
- Impact: Not a security boundary and output prefix is honest, but misleading name invites future callers to treat it as SHA-256 or breaks compatibility if renamed without care.
- Affected contracts/docs: `probe.rs`, probe manifest fingerprint documentation/tests.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Rename to `fnv1a64_hex` and update tests/comments; keep output prefix stable.
  B. Implement actual SHA-256 if a cryptographic hash is intended, with contract/fixture update.
- Recommendation: A.
- Verification: `rg sha256_hex crates/quantrule-research`; probe fixtures unchanged; `cargo test -p quantrule-research`.
- Links: —

### AUD-2026-12-31-30 — `bar_overlap_ratio` rustdoc says path window; implementation is previous-vs-current bar

- Expected invariant: Public rustdoc matches the registry formula and implementation.
- Observed: `crates/quantrule-model/src/readings/extended/readings.rs:368-369` says “Bar-overlap ratio over the path window”; implementation at `crates/quantrule-model/src/readings/extended/domain_extra.rs:486-493` uses only `candles[bar - 1]` and current candle (intersection over union), matching the registry formula at `docs/registry/contracts.json:2083-2091`.
- Root cause: Stale field doc comment.
- Impact: Public rustdoc misstates the measurement; runtime output is correct.
- Affected contracts/docs: rustdoc for `ExtendedReadings::bar_overlap_ratio`.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Correct the field doc to previous/current bar overlap ratio; no fixture change.
  B. Change implementation to path window (not aligned with current registry formula; not recommended).
- Recommendation: A.
- Verification: `cargo doc --workspace --no-deps`; `rg -n "bar_overlap_ratio"` doc text; existing fixtures pass.
- Links: —

### AUD-2026-12-31-31 — Config tree description names nonexistent directories

- Expected invariant: `docs/config/README.md` tree description matches the actual `config/` layout.
- Observed: `docs/config/README.md:38` says “Config tree | Current; current, evidence, and historical directories”; actual top-level dirs are `config/defaults`, `config/examples`, `config/qualification`, `config/research`; `config/README.md:35-42` says historical trees were purged and remain in Git history.
- Root cause: Index wording not updated after config tree cleanup.
- Impact: Readers look for nonexistent directories; minor index inaccuracy.
- Affected contracts/docs: `docs/config/README.md`.
- Dependencies: None.
- Effort: XS.
- Options:
  A. Update the row to the actual directories and note history lives in Git.
  B. Remove the row and rely on `config/README.md`.
- Recommendation: A.
- Verification: `find config -maxdepth 2 -type d`; link check; read `config/README.md`.
- Links: —

## Verification executed

| Command | Observed result |
|---|---|
| `cargo fmt --all -- --check` | Exit 0 |
| `CARGO_BUILD_JOBS=4 tools/gate.sh` | Exit 0; `gate passed: full` with worktree-local `CARGO_TARGET_DIR`; includes `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `qr-governance check --all`, Bun check/test/build, and tooling checks |
| `cargo test --workspace --no-fail-fast` (inside gate) | 5,346 passed, 0 failed, 70 ignored |
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Web checks (inside gate) | `svelte-check` 0 errors/0 warnings; `bun test` 397 passed / 0 failed across 66 files; Vite build succeeded |
| Tooling checks (inside gate) | `project sync ok`; verify/secrets/release-tooling tests passed; Compose parse for base/remote/accounts passed; `tooling checks ok` |
| Chromium e2e (isolated copy, audit-agent run) | 263 passed, 2 skipped (lab/accounts-gated) |
| `git diff --name-status v2.5.2 v2.6.0 -- crates/*/migrations deploy/postgres/migration-ledger.json` | Added evidence `0045`–`0047`, simulation `0018`, ledger change (see AUD-02) |
| `jq -r '.rows[] \| select(.live_evidence=="Simulated HA") \| .id' docs/config/2026-11-24/chaos-matrix.json` | 13 IDs: HA-01, HA-03, HA-08, HA-10, HA-11, HA-12, HA-14, HA-15, HA-17, HA-18, HA-19, HA-20, HA-21 (see AUD-08) |

## Limitations and unexamined areas

- Prior audit, assessment, refactor, report, execution-plan, and AI transparency records were intentionally excluded from this fresh audit as requested.
- Live Docker Compose, multi-host, v3 Swarm/HA, Patroni/RabbitMQ/MinIO failover, composed-tier and database-backed tests were not executed. The 70 ignored tests require a disposable Postgres/RabbitMQ or are deliberate fixture/benchmark regeneration tests.
- External release evidence (GHCR image digest, SBOM/CVE files, CI run `53005350683`, GitHub release page) was not independently verified.
- The audit was performed as single-agent sequential passes plus parallel read-only specialist searches; findings are confirmed by code/command references, not independent human review. Some minor items are latent or public-API-only (noted in the detail blocks).
- Historical model/config/ADR/tutorial documents were not audited line-by-line beyond current contracts, indexed references, and representative formulas/counts.
