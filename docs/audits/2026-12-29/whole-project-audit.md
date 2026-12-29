# Whole-Project Audit — 2026-12-29

- Status: Draft
- Date: 2026-12-29 (UTC)
- Baseline: commit `759156ef94aba2761606e4eb543ffd5110b984de` (`main`)
- Scope: whole repository — data/model/backtest engines, application service, API/service contracts, distributed services, shell, browser client, simulation/research/document/governance/deploy crates, registry/contracts/configs, tools, Compose/deploy/CI, and living documentation.
- Method: read-only code and document inspection, targeted command execution, and the workspace gate. No implementation changes, tests, issues, branches, commits, or PRs were created. Pre-existing files under `docs/audits/` were not consulted, per instruction.
- Result: 18 Major, 22 Minor, 0 Critical confirmed findings. Remediation status: all 40 findings `Fixed`.
- Remediation: [`docs/execution-plans/2026-12-29/whole-project-audit-remediation.md`](../../execution-plans/2026-12-29/whole-project-audit-remediation.md); identity-date plan [`audit-model-identity-date-decision.md`](../../execution-plans/2026-12-29/audit-model-identity-date-decision.md); validation record [`docs/reports/2026-12-29/whole-project-audit-remediation-validation.md`](../../reports/2026-12-29/whole-project-audit-remediation-validation.md).
- Limitations: the original audit used static review plus the workspace gate, without Docker/Compose/Postgres/RabbitMQ/MinIO/Swarm/Playwright runtime tiers, network/CVE/SBOM/GHCR checks, or `deploy/v3/evidence` (permission-denied); static review is not exhaustive.

## Baseline verification

| Check | Command | Observed |
|---|---|---|
| Fixed tree | `git rev-parse HEAD` | `759156ef94aba2761606e4eb543ffd5110b984de` |
| Clean tree | `git status --short --branch` | `## main...origin/main` (no changes) |
| Formatting | `cargo fmt --all -- --check` | exit 0 |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok`, exit 0 (rebuilt from source; a stale prebuilt `target/gate` binary was ignored) |
| Workspace gate | `tools/gate.sh` | `gate passed: full`; exit 0; includes fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance `check --all`, Svelte 0 errors/0 warnings, Bun 382 pass/0 fail, Vite build |
| Shell verify self-test | `bash tools/test_verify.sh` | `verify self-test ok` |
| Secret-file reproduction | `QR_POSTGRES_PASSWORD='abc def' QR_RABBITMQ_PASSWORD='correct horse' QR_OBJECT_STORE_PASSWORD='battery staple' bash tools/secrets.sh --out /tmp/opencode/audit-secrets` | Script exited 0 and wrote unquoted values; sourcing `compose.env` failed with shell errors (`def: orden no encontrada`, etc.) and empty variables (see AUD-2026-12-29-16) |

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-29-01 | Major | store | Evidence reference tombstone permanently suppresses a later release for a re-used run/stage reference | `postgres_erase.rs:72-75`; `postgres_outbox.rs:231-254`; `reconcile.rs:178-213`; `routes/runs/submit.rs:227-234,314-321`; `stage/postgres/delete.rs:121-125`; `stage/postgres_retention.rs:186-189` | Second erase leaves dataset reference leaked and erasure blocked | A / B | A | Erase → resubmit → erase integration test; failed-release retry test | Fixed | — |
| AUD-2026-12-29-02 | Major | store | Superseded/pre-reset model baselines are accepted by strategy selection and submission gates | `routes/strategy_selection.rs:126-153`; `routes/models.rs:133-178`; `routes/research/mod.rs:238-256`; `run-contract.md:265-279` | A strategy can pass the baseline gate with a historical baseline | A / B | A | Reject superseded/pre-reset baseline tests; accept current baseline test | Fixed | — |
| AUD-2026-12-29-03 | Major | model | Model editions, registry version, and claim dates are future-dated relative to UTC freeze date | `docs/model/2027-01-02/price-core.md:1-5`; `docs/registry/indicators.json:3`; `model/src/lib.rs:51`; `identity-and-naming.md:42-47`; commits `8853ccae`, `2d2be67f`, `5bc08e76`, `f330bfdf` | Invalid identity chronology and freeze provenance | A / B | A | Future-date checker over model/registry/claim dates; consistency review | Fixed | — |
| AUD-2026-12-29-04 | Major | model | `balance_price_poc_relation` uses an internal histogram POC instead of the published rolling POC | `readings/extended/profile.rs:246-265` vs `574-592`; `price-core.md:164`; `extended_readings_golden.csv` (39/260 mismatches) | Published reading contradicts its own published POC and contract | A / B | A | Invariant test `sign(poc - balance_price)`; regenerated golden fixture | Fixed | — |
| AUD-2026-12-29-05 | Major | model | Scoped `price-action` artifact cannot emit registered `level.wick_test` (81) | `events/extended/levels.rs:139-169`; `readings/extended/structure.rs:113,204-221`; `readings/extended/engine.rs:362-375`; `portfolio.rs:562`; registry event 81 | Registered context event silently absent from scoped artifact | A / B | A | Scoped price-action regression for event 81; full-vs-scoped parity test | Fixed | — |
| AUD-2026-12-29-06 | Major (latent) | model | Typed measurement projection supports only 8 advertised reading columns; others silently become `None` | `model/src/timeframe.rs:437-447`; `app/src/stages/backtest/feed.rs:136-144`; `backtest/src/strategy/registry.rs:160-169`; `validation.json` advertised columns | Future accepted claim can silently receive missing values | A / B | A | Table-driven test over all `MEASUREMENT_COLUMNS` | Fixed | — |
| AUD-2026-12-29-07 | Major | performance | Extended profile event pass is quadratic in accumulated events and rescans/sorts naked-POC history per bar | `events/extended/profile.rs:9-33,448-463`; `readings/extended/profile.rs:395-418`; `tests/extended_bench.rs` ignored | Long full-year M1 model runs can become impractically slow | A / B | A | Release benchmark before/after with identical output hashes | Fixed | — |
| AUD-2026-12-29-08 | Major | workflow | Signal artifact writer drops `limit` entry `price`/`valid_for_bars`; canonical bytes fail its own parser | `app/src/signal/artifact/value.rs:61-71`; `app/src/signal/artifact/parse.rs:44-95`; `docs/config/2026-11-22/signal-artifact.md:122-127` | Limit intent cannot round-trip; canonical identity broken | A / B | A | Canonical round-trip test for every `SignalIntent` variant | Fixed | — |
| AUD-2026-12-29-09 | Major | analytics | Simulation exit lab accepts unusable entry prices, has dead `ExitError::InvalidPrices`, and leaks non-finite aggregates | `simulation/src/exit.rs:218-225,307-385,602-635`; `simulation-service/src/bundle.rs` (no OHLC validation) | Malformed recorded bundle poisons exit-lab/meta aggregates with NaN/inf | A / B | A | Zero/negative/NaN close tests; finite aggregate assertions | Fixed | — |
| AUD-2026-12-29-10 | Major | security | Deploy v2 validator accepts duplicate/downgraded `sslmode` and substring-spoofed endpoint targets | `deploy/src/validate/v2.rs:503-512,622-647`; contrast `validate/secrets.rs:353-377` | A descriptor validates as TLS-verified while runtime uses weaker/disabled TLS | A / B | A | Reject `sslmode=verify-full&sslmode=disable` and spoofed host URL tests | Fixed | — |
| AUD-2026-12-29-11 | Major | workflow | Port-parity checker silently skips malformed registry entries (`id`/`targets` type blind spots) | `governance/src/checks/port_parity.rs:94-114,135-137,203-216` | Gate can report clean with no verified fixture/target evidence | A / B | B | Malformed `id:42` / `targets:[123]` temporary registry fails | Fixed | — |
| AUD-2026-12-29-12 | Major | workflow | Report email silently drops config attachments and metrics when upstream fetch fails; no omission audit/manifest | `gateway/src/report_attachments.rs:117-130,241-258`; `gateway/src/notify.rs:353-365`; `docs/manual/17-accounts.md:86-105` | Incomplete email copy with no indication that configured attachments/metrics were omitted | A / B | A | Upstream-failure test expects explicit unavailable candidate + manifest or refusal | Fixed | — |
| AUD-2026-12-29-13 | Major | workflow | Embedded `/programme` contract is the stale pre-reset `PROGRAM-2026-11-04-04` with a missing charter path | `contracts/programme.json:3-9,49-50`; missing `docs/governance/2026-11-04/v5-program-charter.md`; `routes/programme.rs:17,19`; `tests/programme.rs:33-35`; `docs/improvement/programmes.md:5-12` | Both clients show an obsolete programme with dead charter link and retired analytics input | A / B | A | GET `/programme` matches current programme registry; contract checker and tests | Fixed | — |
| AUD-2026-12-29-14 | Major | docs | Full-run/tutorial expected v4/v5 canonical digests are stale for current model; tutorial also contradicts canonical-digest formula | `docs/workflows/full-run.md:141-142,154-162`; `docs/tutorials/2026-11-17/end-to-end-verification.md:66-76,97,100-110,137`; `docs/reports/2026-12-28/all-runs-verification.md:8,90-91`; `artifacts.rs:21` | Full-run verification would fail or misdisposition current outputs; reviewers use wrong expected values | A / B | A | Current-tree `tools/verify.sh` and full-run report; freshness checker; corrected tutorial formula | Fixed | — |
| AUD-2026-12-29-15 | Major | docs | Current-status model/config docs still pin superseded `model:price-core@2026-12-25` / old registries | `docs/model/2026-12-14/typed-claims.md:1-8`; `docs/model/2026-12-17/multi-model-contracts.md:1-7`; `docs/model/2026-12-17/trend-volatility-indicators.md:1-5`; `docs/workflows/model-change.md:89-90`; `docs/config/2026-11-13/run-v4-strategy.md:19`; `docs/config/2026-11-22/research-artifact-packs.md:207` | Readers/agents are sent to superseded model and registry contracts | A / B | A | Active-doc edition consistency checker; grep for old identifiers | Fixed | — |
| AUD-2026-12-29-16 | Major | security | `tools/secrets.sh` writes unescaped operator passwords into sourceable `compose.env` | `tools/secrets.sh:49-56,92-106`; `docs/manual/08-operations.md:280-283`; reproduced temp run | Whitespace breaks startup/variable parsing; shell metacharacters can execute when sourced | A / B | B | Temp-directory test with spaces/quotes/`$`/backticks; compose `--env-file`; URL decode parity | Fixed | — |
| AUD-2026-12-29-17 | Major | shell | Dashboard and ELPM panels retain previous-profile data across profile switches and gateway loss | `apps/web/src/lib/DashboardPanel.svelte:29-65`; `ElpmReportPanel.svelte:18-53`; `docs/architecture/client.md:81-92`; `docs/manual/10-gui-reference.md:136-137` | Previous profile's runs/reports/ELPM diagnostics visible under new scope | A / B | A | Playwright profile-switch, gateway-loss, late-response tests | Fixed | — |
| AUD-2026-12-29-18 | Major | shell | History table retains previous-profile rows on gateway loss/token invalidation | `apps/web/src/lib/HistoryPanel.svelte:82,98-119,153-163`; `profileScope.svelte.ts:37-47`; `connection.svelte.ts:132,159,170`; `docs/architecture/client.md:81-92` | Prior profile rows and archive/erase controls remain visible after scope loss | A / B | A | Playwright unreachable/401 and late-response tests | Fixed | — |
| AUD-2026-12-29-19 | Minor | shell | Mutation controls remain enabled while `unreachable` or `unauthorized` | `apps/web/src/lib/connection.ts:21-24`; `App.svelte:63,298-304`; `DatasetsPanel.svelte:236-250`; `SimulationRunsPanel.svelte:359-366`; `ResearchRegistrationSummary.svelte:177-182`; `ConfigSubmitCard.svelte:316-326`; `docs/architecture/client.md:88` | Documented client safety state violated; avoidable failed requests | A / B | A | Playwright unreachable/401 controls disabled and no mutating request | Fixed | — |
| AUD-2026-12-29-20 | Minor | security | Account existence enumeration via `POST /auth/request` cooldown status | `gateway/src/auth/routes.rs:77-118`; `docs/architecture/http-api-extensions.md:94,97` | Unauthenticated caller distinguishes active verified accounts (429 vs 202) | A / B | A | Identical two-request status sequence for known/unknown email | Fixed | — |
| AUD-2026-12-29-21 | Minor | store | Decided simulation's `check_result` can be overwritten | `simulation-service/src/routes/check.rs:41-52`; `postgres.rs:872-899`; `tests/common/store.rs:451-470`; `migrations/0016_simulation_concurrency.sql:13-22` | Terminal simulation record is mutable after decision | A / B | A | Check-after-decision rejection test in both stores; optional trigger | Fixed | — |
| AUD-2026-12-29-22 | Minor | store | `consume_login` credential precedence differs between Postgres and memory stores | `gateway/src/auth/routes.rs:233-240,296-306`; `adapters/postgres/auth.rs:206-208`; `auth/store.rs:363-370` | Same request can succeed/fail differently across backends; attempt budget diverges | A / B | A | Shared dual-credential test matrix; mutual exclusion at route | Fixed | — |
| AUD-2026-12-29-23 | Minor | security | Postgres bootstrap exposes role passwords in `psql` process arguments | `deploy/postgres/bootstrap.sh:51-59` | Local users can observe role passwords in argv | A / B | A | Script test forbids password values in args; bootstrap check | Fixed | — |
| AUD-2026-12-29-24 | Minor | model | Simulation bundle accepts duplicate open timestamps with distinct bar ids; ordering check is dead | `simulation-service/src/bundle.rs:199-217` | Ambiguous timestamps for windows/checks/charts | A | A | Bundle fixture with equal timestamps must be rejected | Fixed | — |
| AUD-2026-12-29-25 | Minor | store | Research list filters tier/state after a fixed 1,000-row fetch and truncates older matching records | `evidence-service/src/routes/research/create.rs:180-194`; `research/ledger/store.rs:217-240` | Filtered list can return empty/incomplete results | A / B | A | >1,000-record filtered store test | Fixed | — |
| AUD-2026-12-29-26 | Minor | workflow | Python guard misses absolute-path interpreter calls and exempts whole CI lines by substring | `governance/src/checks/py_guard.rs:126-128,186-216` | Guard can pass repository/CI containing Python invocation | A / B | A | Regression tests for `/usr/bin/python3` and extra command on exempt line | Fixed | — |
| AUD-2026-12-29-27 | Minor | model | Panel-source provenance swallows file-read errors and records empty `content_hash` | `app/src/artifact/model_bundle/provenance.rs:246-256,299-315` | Provenance can claim consumed source with empty content identity | A / B | A | Missing/unreadable source fails closed; directory source test | Fixed | — |
| AUD-2026-12-29-28 | Minor | analytics | Malformed `timestamp_convention` provenance silently defaults to `open` | `evidence-service/src/routes/runs/artifact_read.rs:35-47`; `docs/config/2026-10-30/data-v3.md:53` | Analysis/chart times can shift one timeframe on invalid provenance | A / B | A | `"sideways"` provenance rejected; absent legacy still defaults | Fixed | — |
| AUD-2026-12-29-29 | Minor | docs | Simulation erase error and store doc call a checked/decided simulation “evidence” | `simulation-service/src/routes/runs.rs:190-195`; `simulation-service/src/store.rs:74-75`; `docs/architecture/history-retention.md:20,41`; `research-artifacts.md:115,145-148` | User-facing wording contradicts research-plane boundary | A | A | `rg` for simulation-as-evidence wording after fix | Fixed | — |
| AUD-2026-12-29-30 | Minor | backtest | `mfe_atr`/`mae_atr` publish `Some(0.0)` when entry ATR is unavailable | `backtest/src/execution/engine/mod.rs:697-719,752-755`; `docs/config/2026-11-10/strategy-position-excursions.md:23-25` | Strategy cannot distinguish unknown from measured zero excursion | A / B | A | No-ATR price-stop entry test; normal ATR unchanged | Fixed | — |
| AUD-2026-12-29-31 | Minor | docs | `price-core` contract says all session events except 133/134 are spec-only, but coupled scope publishes 178 | `docs/model/2027-01-02/price-core.md:24-30`; `model/src/timeframe/scoped.rs:71-75,177-197`; `docs/model/2026-12-17/model-constructs.md:55-58` | Contradictory statement about strategy-available event surface | A / B | A | Doc/allowlist consistency test | Fixed | — |
| AUD-2026-12-29-32 | Minor | shell | Token entry and connection recovery do not reload the profile list | `connection.svelte.ts:57-68,120-179`; `profiles.svelte.ts:94-98`; `ConnectionPanel.svelte:26-31`; `App.svelte:148-161,178,281` | Profile switcher/list can remain empty after valid token entry or recovery | A / B | B | Playwright 401→token and unreachable→recovery profile population tests | Fixed | — |
| AUD-2026-12-29-33 | Minor | shell | Strategy evidence renders raw numeric state codes instead of generated labels | `apps/web/src/lib/StrategyEvidence.svelte:3-7,83-90`; `labels.generated.ts:209`; `docs/architecture/client.md:93-97` | Explanation view shows `ema_stack = 1` instead of generated label | A / B | B | Unit/Playwright label and `unknown(<code>)` fallback tests | Fixed | — |
| AUD-2026-12-29-34 | Minor | shell | Global-flag pre-pass strips option values identical to global flags; no `--` terminator | `crates/quantrule-shell/src/command/parse/mod.rs:132-183,263-300` | Literal note/tag values like `--json` or `--profile` fail or alter global context | A / B | A | Parser/fixture tests for literal global-flag values and `--` | Fixed | — |
| AUD-2026-12-29-35 | Minor | shell | Single-user mode shows an active Sign out button that always fails | `AccountPanel.svelte:66-68,240-249,300-312`; `gateway/src/auth/routes.rs:427-435` | Dead action displays alarming failure message in open/token mode | A / B | A | Playwright single-user test: no logout control/request/failure | Fixed | — |
| AUD-2026-12-29-36 | Minor | docs | Release image-pin/blocker counts and fixture statement disagree across workflow, template, and docs | `.github/workflows/release.yml:621`; `docs/releases/README.md:221-222`; `docs/config/README.md:17-18`; `docs/config/2026-11-24/registry.md:41-44`; `reference-topologies.md:238-251` | Published release boundary is misstated; contributors may misreport pins | A / B | A | Workflow/doc test deriving pin counts from descriptor; prose corrected | Fixed | — |
| AUD-2026-12-29-37 | Minor | workflow | `change-scope.md` omits two compiled registry inputs and CI Compose parse; doc differs from classifier/CI | `docs/workflows/change-scope.md:46-50,108`; `governance/src/gate.rs:223-228,299-308`; `.github/workflows/ci.yml:93-101` | Readers rely on wrong gate scope documentation | A / B | A | Gate-plan check for validation/claim-relationships files; doc consistency check | Fixed | — |
| AUD-2026-12-29-38 | Minor | docs | `Makefile` comments/help contradict support matrix/Windows steps and carry obsolete backup messages | `Makefile:3-4,28,184-188`; `README.md:58-59,99-113,233`; `docs/config/2026-11-25/support-and-licence.md:18` | Windows operator following `make help` can start stack without digest requirement; stale messaging | A / B | A | `make help` review; `rg` stale strings | Fixed | — |
| AUD-2026-12-29-39 | Minor | workflow | `tools/test_verify.sh` is unwired and `compose.accounts.yaml` is never parsed by CI or `make compose-check` | `tools/test_verify.sh`; `.github/workflows/ci.yml:88-101`; `Makefile:97-102`; `tools/gate.sh:73-80` | Regressions can reach `main`; local gate and CI tooling checks diverge | A / B | B | Shared tooling-check entry point; broken contract header/overlay fails CI/gate | Fixed | — |
| AUD-2026-12-29-40 | Minor | docs | `run-contract.md` still describes `tools/improvement/` as Python tooling | `docs/workflows/run-contract.md:9-10`; `tools/improvement/README.md:3-10`; AGENTS.md section 3 | Current workflow doc contradicts retired-Python boundary and directory contents | A / B | B | `rg` stale Python claim; governance check | Fixed | — |

## Finding details

### AUD-2026-12-29-01 — Evidence reference tombstone suppresses a later release

- Severity: Major | Area: store | Status: Fixed
- Expected invariant: Every release intent recorded for a dataset or stage reference remains retryable until the data service confirms it, including when the same content-addressed reference is re-created after an earlier erase.
- Observed: Erase and stage delete/retention insert `runs.dataset_reference_releases` with `ON CONFLICT (...) DO NOTHING` (`postgres_erase.rs:72-75`, `stage/postgres/delete.rs:121-125`, `stage/postgres_retention.rs:186-189`), and `PgRunStore::record` does the same (`postgres_outbox.rs:231-234`). `pending_releases` selects only `released_at IS NULL` (`postgres_outbox.rs:250-254`), and `release_all` only processes those rows (`reconcile.rs:178-213`). Run submission derives the same content-addressed run id and re-registers `run:{run_id}` (`routes/runs/submit.rs:227-234,314-321`). After the first release marks the row released, a later erase hits `DO NOTHING`; the row is skipped forever. Memory `ensure_release` (`runs/memory.rs:202-224`) has the same behavior. The artifact release path already resets on conflict (`postgres_outbox.rs:317-322`).
- Root cause: The tombstone key `(profile_id, data_version, reference_id)` treats a release as permanent even though the reference identity is reusable for re-created content.
- Impact: A dataset reference leaks permanently, blocking archive/erase with `history.protected` after a legitimate erase → resubmit → erase sequence.
- Affected contracts/docs: `docs/architecture/history-retention.md`, `docs/architecture/cross-database-consistency.md`, `docs/architecture/data-active-active.md`.
- Dependencies: Data service reference registration/release; evidence run and stage stores. | Effort: M
#### Options
A. Use a shared reset-on-conflict upsert (`DO UPDATE SET released_at = NULL, attempts = 0, last_error = NULL`) for every dataset/stage release path, matching the artifact path.
B. Give each release lifecycle a new identity (generation/term/release-event id) or delete a released tombstone when the same reference is registered again.
#### Recommendation
Option A; add shared-store regression tests for erase → resubmit → erase and for a failed release after an earlier successful release.
#### Verification
Integration test with Postgres and memory stores: register reference, erase, release, re-submit same content, erase again, and assert `pending_releases` contains the reference and the data service receives the release.
#### Links
—

### AUD-2026-12-29-02 — Superseded/pre-reset baselines accepted by strategy selection gates

- Severity: Major | Area: store | Status: Fixed
- Expected invariant: The strategy gate and `/models/selection/{config_id}` require the current accepted baseline per tier; superseded and pre-reset historical rows are readable history only (`docs/workflows/run-contract.md:265-279`).
- Observed: `require_accepted_model_baselines` builds `accepted` from every `store.baselines(profile)` row and checks only existence plus `model_version` (`routes/strategy_selection.rs:126-153`). `/models/selection/{config_id}` does the same (`routes/models.rs:133-178`). Neither uses `current_baseline` (`routes/research/mod.rs:238-256`), which filters pre-reset dates and rows superseded by a newer baseline. Seeded rows include superseded `MODEL-2026-12-15-01`/`MODEL-2026-12-24-01` and pre-reset historical rows.
- Root cause: Selection checks ledger membership instead of current-baseline membership.
- Impact: A v12 strategy or stage can name a superseded/historical baseline and pass configuration/submission validation, bypassing the workflow's current-baseline gate.
- Affected contracts/docs: `docs/workflows/run-contract.md`, `docs/workflows/strategy-research.md`, `docs/architecture/model-portfolio.md:130-141`.
- Dependencies: Research ledger baseline rows; strategy v12 parser. | Effort: S-M
#### Options
A. Filter the accepted map through `current_baseline` (or equivalent per-tier latest non-superseded, post-reset row) before checking references in both routes and submission/stage gates.
B. Enforce current-baseline-only lookup in the ledger store API used by selection, retaining a separate history lookup for `baseline list`.
#### Recommendation
Option A, with one shared helper so `/models/selection`, run submission, and stage submission cannot diverge.
#### Verification
Add tests submitting v12 configs with `MODEL-2026-12-15-01`, `MODEL-2026-12-24-01`, a pre-reset baseline, and current accepted `MODEL-2026-12-25-01`; only the current baseline may pass.
#### Links
—

### AUD-2026-12-29-03 — Model editions and registry version are future-dated

- Severity: Major | Area: model | Status: Fixed
- Expected invariant: The date in `model:<line>@<YYYY-MM-DD>` and the registry date are the UTC freeze date assigned by a human; a second same-day freeze waits for the next UTC day (`docs/architecture/identity-and-naming.md:42-47`). Recorded exceptions must be explicit (the `2026-12-29` edition records a `2026-12-28` exception in `docs/model/2026-12-29/price-core.md:3-4`).
- Observed: Current audit date is 2026-12-29 UTC, while current model is `model:price-core@2027-01-02` with registry `2027-01-01.1` (`docs/model/2027-01-02/price-core.md:1-5`, `docs/registry/indicators.json:3`, `crates/quantrule-model/src/lib.rs:51`). Commit metadata shows the editions were created on 2026-12-28/29 (`8853ccae` 2026-12-28 12:10 +0100 → Dec 30 edition; `2d2be67f` 2026-12-28 18:06 +0100 → Dec 31; `5bc08e76` 2026-12-29 00:08 +0100 → Jan 1; `f330bfdf` 2026-12-29 02:01 +0100 → Jan 2). No exception is recorded for those later editions; the existing governance checks do not reject future dates.
- Root cause: Edition/registry dates were advanced ahead of the actual UTC freeze day rather than waiting for the next UTC day or recording human approval.
- Impact: Identity chronology and freeze provenance are false for current and recent editions; claims/history carry future dates; existing checks cannot catch it.
- Affected contracts/docs: `docs/architecture/identity-and-naming.md`; model contracts under `docs/model/2026-12-30`..`2027-01-02`; registry/validation/history.
- Dependencies: Human-owned identity decisions; release/baseline records. | Effort: M
#### Options
A. Before acceptance/publication, re-freeze on the actual/approved UTC day as new immutable editions, record a dated addendum without rewriting historical claims, and add a governance checker rejecting future-dated edition/registry/claim dates and same-day duplicate freezes.
B. Explicitly approve future-dated freezes as a human-owned policy change, record the dated approval, and amend `identity-and-naming.md` plus the checker for the declared exception.
#### Recommendation
Option A, with explicit human confirmation because identity changes are gated.
#### Verification
Confirm model path/ID, registry version, `REGISTRY_VERSION`, and claim dates agree and are not later than the recorded freeze/commit date; rerun identity/registry checks and the new future-date guard.
#### Remediation
Option B applied by human instruction `APROVE PROCEED` on 2026-12-29: existing future-dated editions and registry revisions are declared as dated exceptions in `docs/registry/model-freeze-exceptions.json`, the approval is recorded in `docs/governance/2026-12-29/future-dated-model-freeze-approval.md`, `identity-and-naming.md` and the registry README describe the policy, and the `model-dates` checker rejects undeclared future-dated editions, registry versions, claim dates, future approval dates, and duplicate same-line same-day freezes.
#### Links
[`audit-model-identity-date-decision.md`](../../execution-plans/2026-12-29/audit-model-identity-date-decision.md)

### AUD-2026-12-29-04 — `balance_price_poc_relation` uses an internal histogram POC

- Severity: Major | Area: model | Status: Fixed
- Expected invariant: `balance_price_poc_relation = sign(POC[t] - balance_price[t])`, `None` when either input is missing (`docs/model/2027-01-02/price-core.md:164`; registry `balance_price` formula).
- Observed: `compute_balance_price` builds its own typical-price histogram and local `poc` (`readings/extended/profile.rs:246-252`) and sets `balance_price_poc_relation = sign(poc - balance_price)` (`:263-265`). The published `poc` comes from a separate overlap-allocation `profile_stats` calculation (`:574-592`). An AWK check over `crates/quantrule-model/tests/fixtures/extended_readings_golden.csv` found 39 of 260 rows disagreeing; bar 100 has published `poc=99.080625`, `balance_price=98.94604166666667`, expected `+1`, fixture `0.0`; bar 104 expected `+1`, fixture `-1.0`.
- Root cause: Duplicate POC calculation instead of consuming the published `self.poc[bar]`; golden fixture locks the implementation rather than the formula.
- Impact: The model publishes a diagnostic relation inconsistent with its own published POC and contract.
- Affected contracts/docs: `docs/model/2027-01-02/price-core.md`, `docs/registry/indicators.json` (`balance_price`), golden fixture.
- Dependencies: Rolling profile allocation/availability; golden fixture regeneration. | Effort: S
#### Options
A. Compute the relation from published `self.poc[bar]` and `balance_price`, returning `None` when either is unavailable; deliberately regenerate the golden fixture and add an invariant test.
B. If the internal histogram POC is intended, publish/name it as a separate reading and update registry, contract, consumers, and fixture.
#### Recommendation
Option A, contract-first.
#### Verification
Add a fixture/live invariant test asserting `balance_price_poc_relation == sign(poc - balance_price)` whenever both are present and `None` otherwise; regenerate fixtures deliberately.
#### Links
—

### AUD-2026-12-29-05 — Scoped `price-action` artifact cannot emit `level.wick_test` (81)

- Severity: Major | Area: model | Status: Fixed
- Expected invariant: A scoped model artifact publishes every registered event owned by its indicators, matching the full model.
- Observed: Registry event 81 `level.wick_test` is owned by `candle_anatomy` (`docs/registry/indicators.json`), and its detector requires `extended.last_pivot_high` or `last_pivot_low` (`events/extended/levels.rs:139-169`). `structure_series` computes those only when `need_structure` (`swing_structure`/`bos_choch`) or `need_pivot_sequence` is true (`readings/extended/structure.rs:113,204-221`), and the engine invokes structure only for a fixed list that excludes `candle_anatomy` and `gap` (`readings/extended/engine.rs:362-375`). The executable `price-action` artifact (`portfolio.rs:66,562`) contains candle-anatomy columns but no pivot/structure dependency.
- Root cause: Event 81 has an undeclared dependency on confirmed pivots; scoped dependency closure omits it.
- Impact: Scoped `price-action` silently omits a registered context event even when wick anatomy and pivot levels qualify; full and scoped outputs disagree.
- Affected contracts/docs: registry event 81; `docs/model/2026-12-17/multi-model-contracts.md`; `docs/architecture/model-portfolio.md`.
- Dependencies: Compute-scope dependency list; extended structure gate; event ownership. | Effort: S-M
#### Options
A. Declare confirmed-pivot/structure as an explicit dependency of event 81 and include it in the model closure/structure gate/`need_structure`, so `last_pivot_high/low` are populated whenever event 81 is owned.
B. Reassign event 81 out of `price-action`, or remove it from coupled artifact event codes, updating registry/contract/tests.
#### Recommendation
Option A if event 81 remains a `candle_anatomy` context event under the price model.
#### Verification
Add a scoped `price-action` fixture with a confirmed pivot and qualifying wick asserting event 81 matches the full model; add an ownership/dependency test for all price-action events.
#### Links
—

### AUD-2026-12-29-06 — Typed measurement projection silently returns `None` for advertised columns

- Severity: Major (latent) | Area: model | Status: Fixed
- Expected invariant: Every registered/accepted measurement column recognized by validation and feed construction resolves to its published model reading, or is rejected explicitly; no recognized column silently becomes unavailable.
- Observed: `TimeframeModel::reading_column` matches only eight names (`atr`, `downside_risk`, `drawdown_atr`, `extended_atr_ratio`, `momentum_atr`, `range_expansion`, `rvol_fast`, `volatility_asymmetry`) and returns `None` for everything else (`model/src/timeframe.rs:437-447`). `feed.rs` accepts a column if `measurement_column_index(column)` recognizes it, then reads `timeframe.reading_column(column, bar)` without rejecting `None` (`app/src/stages/backtest/feed.rs:136-144`). `docs/registry/validation.json` advertises additional columns such as `stochastic_k`, `cci`, `anchored_vwap`, `session_opening_gap`, and `calendar_seasonality_baseline`.
- Root cause: Hard-coded projection table is out of sync with the generated measurement catalog; validation checks catalog membership rather than model capability.
- Impact: Latent today because current accepted claims use supported columns; any future accepted claim naming another recognized column receives `None` on every bar, indistinguishable from a genuine missing measurement.
- Affected contracts/docs: `docs/model/2026-12-17/typed-claims.md`, `docs/config/2026-12-17/model-portfolio.md`, `docs/registry/validation.json`.
- Dependencies: Generated registry/claim metadata; backtest feed. | Effort: M
#### Options
A. Implement `reading_column` for every `MEASUREMENT_COLUMNS` entry, mapping each to its published model reading, with an exhaustive table-driven test.
B. Fail closed: reject columns without an implemented projection at claim/config validation and feed construction, with an explicit capability table.
#### Recommendation
Option A, with Option B as the immediate safety boundary for any unsupported column.
#### Verification
Test iterating every generated measurement column: each must resolve a real reading mapping or return an explicit unsupported error; no recognized column may silently return `None`.
#### Links
—

### AUD-2026-12-29-07 — Extended profile event pass is quadratic in accumulated events

- Severity: Major | Area: performance | Status: Fixed
- Expected invariant: Extended event detection should scale acceptably for full-year/long histories; performance-sensitive model changes should be covered by a benchmark result.
- Observed: `push_unique` scans the entire accumulated event vector for every profile event candidate (`events/extended/profile.rs:9-33`; called at 163, 182, 199, 216, 237, 261, 286, 299, 313, 326, 344, 370, 396, 409, 434, 450, 473, 492, 519). `profile_events` scans all accumulated `naked_poc_tests` every bar (`:448-463`), and `compute_naked_pocs` sorts the growing test vector on every bar (`readings/extended/profile.rs:417-418`). The only long-history benchmark (`crates/quantrule-model/tests/extended_bench.rs`) is `#[ignore]` and not run by the gate.
- Root cause: Unindexed per-push dedup and per-bar full-history scans/sorts, combined with no executed benchmark guard.
- Impact: Long M1 histories with many profile events can suffer quadratic work and impractical model-run latency; no gate detects the regression.
- Affected contracts/docs: AGENTS.md section 4 performance-sensitive paths; `docs/model/2027-01-02/volume-profile-fibonacci.md`.
- Dependencies: Extended event batch ordering/dedup semantics; golden fixtures. | Effort: M
#### Options
A. Replace full-vector scans with a per-bar/source dedup index or a single post-batch dedup preserving output order; index naked-POC test events by bar and remove the per-bar full sort; record the ignored benchmark result in performance-changing PRs.
B. Keep the current output semantics but add a bounded working set (only current-bar/source events and pending naked POCs) with an explicit test comparing against the full scan.
#### Recommendation
Option A, then run the release benchmark before/after and assert byte-identical output hashes.
#### Verification
`cargo test -p quantrule-model --test extended_bench --release -- --ignored --nocapture` before/after; compare all model event fixtures and add a regression benchmark/timing expectation.
#### Links
—

### AUD-2026-12-29-08 — Signal artifact writer drops limit-entry fields

- Severity: Major | Area: workflow | Status: Fixed
- Expected invariant: A signal artifact round-trips through canonical serialization for every supported `SignalIntent`, including `EntryStyle::Limit { price, valid_for_bars }`.
- Observed: `trade_value` matches `EntryStyle::Limit { .. }` to kind `"limit"` but emits only `kind`, `stop`, `target`, `valid_until`, `max_slippage_bps`; `price` and `valid_for_bars` are discarded (`app/src/signal/artifact/value.rs:61-71`). The parser requires both fields for `"limit"` and builds `EntryStyle::Limit { price, valid_for_bars }` (`app/src/signal/artifact/parse.rs:44-95`). The artifact contract explicitly accepts a parsed limit entry (`docs/config/2026-11-22/signal-artifact.md:122-127`).
- Root cause: Serializer match ignores limit payload; no round-trip test covers limit rows.
- Impact: Canonical bytes for any limit-entry intent omit required fields, `parse_json`/`from_stored_bytes` rejects its own canonical output, and limit data is lost.
- Affected contracts/docs: `docs/config/2026-11-22/signal-artifact.md`, signal artifact schema/parser/writer, strategy service.
- Dependencies: `SignalIntent`/`EntryStyle` types; canonical writer tests. | Effort: S
#### Options
A. Emit `price` and `valid_for_bars` for `EntryStyle::Limit`; add golden and canonical round-trip tests for market, limit, bracket, and exit variants.
B. If limit rows are intentionally unsupported, remove `limit` from parser/contract; not recommended because the documented contract accepts it.
#### Recommendation
Option A.
#### Verification
Parse a limit-row JSON, serialize `canonical_bytes()`, re-parse via `parse_json`/`from_stored_bytes`, assert same intent and fields; extend to every `SignalIntent` variant.
#### Links
—

### AUD-2026-12-29-09 — Simulation exit lab does not reject unusable entry prices

- Severity: Major | Area: analytics | Status: Fixed
- Expected invariant: Unusable entry/stop prices return `ExitError::InvalidPrices`; aggregate return/hit-rate values are finite.
- Observed: `simulate` reads `entry = bar.close` but validates only `atr`, not that entry is finite and positive (`simulation/src/exit.rs:342-385`), then divides by entry in `mfe_return = mfe_atr * atr / entry` and `net_return` (`:307-337`), storing `inf`/`NaN` in `RuleResult`. `build_with_entries` silently skips `simulate -> None` and documents returning `ExitError` for unusable entry prices (`:602-635`); `ExitError::InvalidPrices` is never constructed. The simulation bundle loader does not validate finite/positive OHLC (`simulation-service/src/bundle.rs`).
- Root cause: Missing entry-price validation and `Option`-based skipping instead of documented error propagation.
- Impact: A malformed recorded bundle with zero/negative/non-finite close produces `NaN`/`inf` returns or JSON nulls and poisons entire exit-lab/meta aggregates.
- Affected contracts/docs: `docs/workflows/simulation-research.md`; simulation exit/meta/review contracts.
- Dependencies: Simulation bundle validation; exit-lab API. | Effort: S-M
#### Options
A. Validate `entry.is_finite() && entry > 0.0` in `simulate`, propagate `ExitError::InvalidPrices` from `build_with_entries`/entry builders, and assert finite aggregates.
B. Validate finite/positive OHLC at bundle load and reject unusable entries during mark/event entry conversion, retaining documented error semantics.
#### Recommendation
Option A plus finite aggregate assertions; align bundle validation if desired as defense-in-depth.
#### Verification
`build_with_entries` on a bundle with entry bar close `0.0`/negative/`NaN` returns `Err(ExitError::InvalidPrices)`; aggregate mean/hit-rate always finite on valid inputs.
#### Links
—

### AUD-2026-12-29-10 — Deploy v2 validator accepts duplicate/downgraded `sslmode`

- Severity: Major | Area: security | Status: Fixed
- Expected invariant: A validated v2 database endpoint carries exactly one `sslmode=verify-full`; hosts/ports must match the declared infrastructure host after URL parsing; weaker modes are refused.
- Observed: `validate/v2.rs` uses `descriptor.endpoints.database.contains("sslmode=verify-full")` (`:503-512`) and raw substring checks for `@infra:5432/` and queue/object-store targets (`:622-647`). Thus `postgres://user:pass@10.10.0.20:5432/qr_catalog?sslmode=verify-full&sslmode=disable` passes while the runtime/SQLx last-wins behavior uses `disable`; target text can also be satisfied in userinfo/path. The v3 secrets validator already parses the URL and rejects duplicate modes (`validate/secrets.rs:353-377`).
- Root cause: Substring validation instead of parsed URL semantics.
- Impact: A descriptor can be accepted as TLS-verified while the deployed connection uses weaker/disabled TLS or targets are spoofed.
- Affected contracts/docs: `docs/architecture/deployment.md`, `docs/architecture/security.md` section 5, `deploy/multi-host/README.md`.
- Dependencies: v2 descriptor validation and render path. | Effort: S-M
#### Options
A. Parse the v2 database URL with the same query/host parser as the v3 secrets validator: require exactly one `sslmode=verify-full`, reject duplicates/other modes, and compare parsed host/port to declared infra host.
B. Retire v2 for release validation and require migration to the v3 secrets-file validator; keep v2 only as historical/lab format.
#### Recommendation
Option A; add regression tests for duplicate `sslmode` and spoofed host/userinfo URLs.
#### Verification
Validate a descriptor containing `sslmode=verify-full&sslmode=disable` and a host-spoofing URL; both must fail at `endpoints.database`.
#### Links
—

### AUD-2026-12-29-11 — Port-parity checker silently skips malformed registry entries

- Severity: Major | Area: workflow | Status: Fixed
- Expected invariant: Every malformed port-parity registry entry or field produces a diagnostic; the gate fails closed.
- Observed: `check_entry` checks only field presence (`governance/src/checks/port_parity.rs:94-114`). A present non-string `id` returns silently (`:135-137`), bypassing fixture/target/test/duplicate/marker checks. `targets` must be a non-empty array, but non-string elements are dropped by `.filter_map(Value::as_str)` (`:203-216`); `[123]` satisfies non-empty and causes zero targets to be validated.
- Root cause: Dynamic `serde_json::Value` checks validate presence but not field/element types, with silent early returns.
- Impact: The port-parity gate can report clean while a malformed registry entry has no verified fixture/target/test evidence; duplicate detection can be bypassed.
- Affected contracts/docs: `docs/port-parity/README.md`, `docs/workflows/refactor-workflow.md` gate criteria, AGENTS.md port-parity rule.
- Dependencies: Registry JSON parsing; test harness. | Effort: S
#### Options
A. Add explicit type diagnostics for every required field and every `targets` element, continuing checks after malformed values.
B. Deserialize registry/fixture into typed structs with `#[serde(deny_unknown_fields)]` and newtypes, failing decoding before entry checks.
#### Recommendation
Option B with explicit diagnostics; add tests for non-string `id`, non-string target, empty targets, and mixed arrays.
#### Verification
Temporary registry with `"id": 42` or `"targets": [123]` must make `qr-governance check --checker port-parity --root <tmp>` fail with a diagnostic.
#### Links
—

### AUD-2026-12-29-12 — Report email silently omits configs and metrics on fetch failure

- Severity: Major | Area: workflow | Status: Fixed
- Expected invariant: The report-email candidate set is PDF → sorted configs → artifacts → mandatory manifest; any omitted candidate carries an explicit reason (`message_cap`, `unavailable`, `hash_mismatch`), and the body carries published metrics or an explicit unavailable note (`docs/manual/17-accounts.md:86-105`, `docs/architecture/http-api.md:45`).
- Observed: `plan_run_attachments` fetches the config with `data_json(...).await.ok()` (`gateway/src/report_attachments.rs:117-130`), converting any transport/404/JSON failure to `None`; config candidates are then never created. `build_run_message` fetches `/runs/{id}/report` with `.ok()` (`gateway/src/notify.rs:353-365`), silently dropping body metrics. The omission count/manifest considers only candidates already present (`report_attachments.rs:241-258`), so no unavailable config candidate or manifest is produced.
- Root cause: Fetch errors are swallowed before candidate planning instead of being represented as audited omissions or refused sends.
- Impact: A transient data-service failure sends an email missing config files (and potentially metrics) with no warning, no omission reason, and no manifest, violating the email evidence/audit contract.
- Affected contracts/docs: `docs/manual/17-accounts.md`, `docs/architecture/http-api.md`, `docs/architecture/http-api-extensions.md:95`.
- Dependencies: Gateway data/evidence clients; attachment planner; email claim/send flow. | Effort: S-M
#### Options
A. Fail closed on config/report fetch failure (return an error and record the failed claim), or create explicit `unavailable` candidate entries and include the manifest/body note for failed config/report fetches.
B. Distinguish 404 (no config/metrics exist) from transport/5xx failures: 404 may omit with an explained empty note; transport/5xx must fail closed or be audited as `unavailable`.
#### Recommendation
Option B as the precise contract; at minimum never silently drop a fetch failure.
#### Verification
Fake upstream tests: data config endpoint returns 503 and evidence report endpoint returns 503; response either fails non-2xx or receipt/message includes named `unavailable` candidates/manifest and explicit metric-unavailable note. Repeat send remains idempotent.
#### Links
—

### AUD-2026-12-29-13 — `/programme` serves stale pre-reset programme contract

- Severity: Major | Area: workflow | Status: Fixed
- Expected invariant: `/programme` reflects the current human-owned programme registry or an explicit no-active-programme/historical state; the charter path exists and matches `docs/improvement/programmes.md`.
- Observed: `contracts/programme.json:3-9,49-50` embeds `PROGRAM-2026-11-04-04` (“V5 Model Program”), includes retired `analytics` in `frozen`, and names `docs/governance/2026-11-04/v5-program-charter.md`, which does not exist. `routes/programme.rs:17,19` embeds it and documents it as “current programme”; `tests/programme.rs:33-35` asserts the obsolete ID. `docs/improvement/programmes.md:5-12` records no active programme after the 2026-12-12 reset and `PROGRAM-2026-12-28-01` as the latest closed programme; pre-reset charters were purged.
- Root cause: Embedded contract not updated after the reset; link/legacy checks do not inspect paths inside JSON.
- Impact: Both clients display an obsolete programme, dead charter link, and retired analytics input, contradicting the current registry.
- Affected contracts/docs: `contracts/programme.json`, `docs/adr/2026-12-02/1415-programme-view.md`, `docs/improvement/programmes.md`, shell/browser programme views.
- Dependencies: Evidence programme route, shell/browser fixtures, governance checks. | Effort: S-M
#### Options
A. Replace the embedded record with the current closed programme (`PROGRAM-2026-12-28-01`, whose charter exists) or an explicit no-active-programme/historical representation; update fixtures/tests and add a checker verifying the embedded charter path and agreement with `docs/improvement/programmes.md`.
B. Keep the old JSON only as explicitly historical and add a current-programme source/route while keeping `/programme` clearly historical; fix the missing path and add the checker.
#### Recommendation
Option A.
#### Verification
New contract validator; `cargo test -p quantrule-evidence-service --test programme`; shell and browser programme tests; GET `/programme` matches current registry/no-active record.
#### Links
—

### AUD-2026-12-29-14 — Full-run/tutorial expected digests stale; tutorial contradicts digest formula

- Severity: Major | Area: docs | Status: Fixed
- Expected invariant: Living verification reference documents give expected digests for the current model edition (or explicitly mark them pending/unverified) and state the canonical-digest formula correctly: `results.json`, `*.csv`, every `metrics.json`, `*.ndjson`.
- Observed: `docs/workflows/full-run.md:141-142` expects v4 `sha256:91a7aee3…`/v5 `sha256:adfe547a…`, and `:154-162` says these reflect `model:price-core@2026-12-25` and are re-recorded when evidence is regenerated. `docs/tutorials/2026-11-17/end-to-end-verification.md:66-76,100-110` repeats the same expected digest for the 2026-12-25 freeze. The report `docs/reports/2026-12-28/all-runs-verification.md:8,90-91` measured those digests on tree `af68a511` (2026-12-25 commit). Later model commits (`176c1ef8`, `8853ccae`, `2d2be67f`, `5bc08e76`, `f330bfdf`) changed readings/events and the current `READINGS_HEADER` contains new balance-price/profile/Fibonacci columns (`app/src/artifact/model_bundle/artifacts.rs:21`), so current `verify-mini`/v5 outputs cannot match the old digests; no newer full-run report exists. The tutorial also says at line 97 that the digest covers “only `results.json`, `*.csv`, and `*.ndjson`,” omitting every `metrics.json`, while its own table at line 137 includes `metrics.json` and the contracts include it.
- Root cause: Reference digest values/tutorial text were not regenerated after model changes; the reference-digest checker checks internal agreement but not freshness against the current model/report.
- Impact: Full-run/release verification compares current output to stale expectations and would fail or be improperly dispositioned; reviewers are told the wrong expected values and formula.
- Affected contracts/docs: `docs/workflows/full-run.md`, `docs/tutorials/2026-11-17/end-to-end-verification.md`, `docs/workflows/end-to-end-verification.md`, `docs/workflows/backtest.md`.
- Dependencies: Full-run execution on current image; report generation; governance reference-digest checker. | Effort: M (full-run evidence)
#### Options
A. Run current-tree full-run/verify-mini/v5 pairs, record a new report, update `full-run.md` and tutorial digests and the contradictory formula, and extend the checker to require a matching current-edition report.
B. Mark old digests historical and current-edition values `Unverified`/pending until a new full-run record exists, with the checker rejecting any “current” digest lacking a matching report; still fix the tutorial formula immediately.
#### Recommendation
Option A; fix the formula regardless of the digest regeneration.
#### Verification
`tools/verify.sh --expected …` on a current built stack; new `docs/reports/<date>/all-runs-verification.md`; `qr-governance check --checker reference-digests`; grep for old digests in living docs.
#### Links
—

### AUD-2026-12-29-15 — Current-status docs pin superseded model editions/registries

- Severity: Major | Area: docs | Status: Fixed
- Expected invariant: Documents marked `Status: Current` agree with the current model `model:price-core@2027-01-02` and registry `2027-01-01.1`.
- Observed: Current-status docs still name old editions/registries: `docs/model/2026-12-14/typed-claims.md:5-8` (`model:price-core@2026-12-25`, registry `2026-12-25.1`, contract `../2026-12-25/price-core.md`); `docs/model/2026-12-17/multi-model-contracts.md:4-7` (`Current legacy model: model:price-core@2026-12-25`, registry `2026-12-25.1`); `docs/model/2026-12-17/trend-volatility-indicators.md:4-5` (registry `2026-12-17.2`, current edition 2026-12-25); `docs/workflows/model-change.md:89-90` (example `model:price-core@2026-12-25`); `docs/config/2026-11-13/run-v4-strategy.md:19` and `docs/config/2026-11-22/research-artifact-packs.md:207` (current config examples `"model_id": "model:price-core@2026-12-25"`).
- Root cause: Edition updates touched main status/index docs but missed current-status subsidiary model/config docs and examples; existing model-identity/living-docs checks do not scan all of them.
- Impact: Contract readers and AI agents are directed to superseded model/registry definitions and example configs.
- Affected contracts/docs: the listed documents; `docs/model/README.md` current index; `docs/registry/README.md`.
- Dependencies: Model edition freeze; governance doc checkers. | Effort: S-M
#### Options
A. Update every `Status: Current` model/config/workflow doc and example to the current edition/registry (or mark superseded docs `Historical`/`Superseded` with links), and add a checker scanning active-status docs for stale model/registry identifiers.
B. Keep historical example identities only in clearly labeled historical sections and add a checker that rejects unlabeled non-current identifiers in active docs.
#### Recommendation
Option A.
#### Verification
`rg` over active docs/workflows/config for old edition/registry returns only historical records; updated checker and `check --all` pass.
#### Links
—

### AUD-2026-12-29-16 — `tools/secrets.sh` writes unescaped passwords into sourceable `compose.env`

- Severity: Major | Area: security | Status: Fixed
- Expected invariant: Generated `compose.env` is always safely parseable by both shell/dotenv consumers and Docker Compose; raw credentials and URL-encoded credentials represent the same value; operator-supplied passwords never execute shell syntax.
- Observed: `tools/secrets.sh:49-56` sources an existing `compose.env` with `. "$env_file"` assuming URL-safe hex values, while `:92-106` writes operator-supplied `QR_*_PASSWORD` values unquoted with `printf '%s\n'` and only percent-encodes for URL secret files. `docs/manual/08-operations.md:280-283` tells operators to export those variables without a charset restriction. Reproduction with three passwords containing spaces wrote unquoted lines (`QR_POSTGRES_PASSWORD=abc def`, etc.); sourcing produced `def: orden no encontrada` / `horse` / `staple` errors and empty variables. Shell metacharacters in values can execute when sourced.
- Root cause: Raw dotenv writing plus shell sourcing without validation/escaping.
- Impact: Valid operator-chosen passwords can break `make secrets`/`make remote`/stack startup or execute shell syntax; URL and raw secrets diverge.
- Affected contracts/docs: `tools/secrets.sh`, `docs/manual/08-operations.md`, `docs/config/2026-11-23/secret-files.md`, `tools/remote.sh`.
- Dependencies: Shell tooling and Compose env parsing; secret files. | Effort: M
#### Options
A. Restrict and validate infrastructure passwords to a documented safe character set before writing, and avoid shell-sourcing untrusted values.
B. Serialize `compose.env` with safe quoting/escaping, validate it with a parser before writing, and replace `. "$env_file"` with a safe key-value reader; add tests for spaces, quotes, `$`, backticks, and newlines.
#### Recommendation
Option B (with Option A as a compatibility fallback for unsupported characters).
#### Verification
Temp-dir script test with spaces/quotes/`$`/backticks: both shell-safe parsing and `docker compose --env-file` accept the file without executing syntax; generated URL secrets decode to the same raw password; `bash -n tools/secrets.sh`.
#### Links
—

### AUD-2026-12-29-17 — Dashboard and ELPM panels retain previous-profile data

- Severity: Major | Area: shell | Status: Fixed
- Expected invariant: Profile switch or gateway loss clears every profile-scoped panel and drops reads started under the previous scope; no previous-profile rows remain visible (`docs/architecture/client.md:81-92`, `docs/manual/10-gui-reference.md:136-137`).
- Observed: `DashboardPanel.svelte:29-65` keeps `runs`, `selected`, `detail`, `config`, `report`, `analysis` in local state and runs `loadRuns()` in a one-time `$effect` with no dependency on `profiles().active`/`scopeRevision()` and no scope generation guard for `runs`. `ElpmReportPanel.svelte:18-53` keeps its report locally with no scope guard or generation check and loads only on button click. Unlike scoped stores, they are not reset by `clearProfileScope()`.
- Root cause: Panel-local state outside the scoped-store lifecycle.
- Impact: Switching profiles or losing the gateway can keep the prior profile's succeeded runs, analysis/report values, config context, and ELPM report visible under the new active profile; late responses can repopulate them.
- Affected contracts/docs: `docs/architecture/client.md` section 4, `docs/manual/10-gui-reference.md`.
- Dependencies: Browser profile scope/session state; Playwright fixtures. | Effort: M
#### Options
A. Add reactive scope handling in both panels (depend on `profiles().active` and `scopeRevision()`, clear local values on change, reload only when connected, guard every state mutation with a generation counter).
B. Move these reads into profile-scoped stores/controllers registered with `clearProfileScope()`, or remount panels using a profile/revision key.
#### Recommendation
Option A immediately, plus a shared scope-guard helper and regression tests.
#### Verification
Playwright fixture with distinct `default`/`alpha` `/runs`, `/report`, `/analysis`, `/catalog/configs`, and `/model/elpm` responses: switch profiles and assert no default rows/report remain; induce unreachable/401 and assert panels clear; hold a prior-profile response and assert it is dropped.
#### Links
—

### AUD-2026-12-29-18 — History table retains previous-profile rows on scope loss

- Severity: Major | Area: shell | Status: Fixed
- Expected invariant: Losing the gateway, an unauthorized token, or a contract mismatch clears every profile-scoped row, including the history table used for archive/erase controls.
- Observed: `HistoryPanel.svelte:82` tracks only `profiles().active`; its effect at `:98-119` clears only when the active profile id changes. `isStale()` at `:153-163` checks requested profile against `active` but not `scopeRevision()`. `clearProfileScope()` increments the revision and resets scoped stores but leaves the active profile id unchanged (`profileScope.svelte.ts:37-47`, `connection.svelte.ts:132,159,170`); it does not reset history entries. A late response can still restore rows.
- Root cause: History is not a profile-scoped store and watches only profile id.
- Impact: On 401/unreachable/contract mismatch, previous profile's history rows and archive/erase controls remain visible; a late response may repopulate them.
- Affected contracts/docs: `docs/architecture/client.md:81-92`, `docs/manual/10-gui-reference.md:136-137`.
- Dependencies: `profileScope`/connection state; history API client. | Effort: S-M
#### Options
A. Watch `scopeRevision()` alongside `profiles().active`, increment generation, clear entries/actions/selections on revision change, include revision in `isStale()`, and reload only when the connection is usable.
B. Move history entries into a scoped store reset by `clearProfileScope()`, matching runs/signals/packs.
#### Recommendation
Option A as the minimal fix.
#### Verification
Playwright: load history, trigger unreachable/token invalidation, assert no prior rows/actions remain; hold an old request past `clearProfileScope()` and assert it is discarded; profile switch still reloads.
#### Links
—

### AUD-2026-12-29-19 — Mutation controls remain enabled while unreachable/unauthorized

- Severity: Minor | Area: shell | Status: Fixed
- Expected invariant: The browser disables submission when a token is required or the gateway is unreachable, and no mutating request is issued in those states (`docs/architecture/client.md:88`, `docs/manual/10-gui-reference.md:138`).
- Observed: `blocksData()` blocks only `mismatch`/`contract_mismatch` (`connection.ts:21-24`); `App.svelte:63,298-304` gates content only on `contractBlocked`. Mutation forms disable only their own busy/validation flags (e.g., `DatasetsPanel.svelte:236-250`, `OptionForm.svelte:48,139`, `SimulationRunsPanel.svelte:359-366`, `ResearchRegistrationSummary.svelte:177-182`, `ConfigSubmitCard.svelte:316-326`). No shared mutation gate exists in `api.ts`.
- Root cause: Connection state is an app-content gate for contract mismatch only, not a shared mutation predicate.
- Impact: In unreachable/unauthorized states users can submit forms that reliably fail, and the documented client safety state is violated.
- Affected contracts/docs: `docs/architecture/client.md` section 4, `docs/manual/10-gui-reference.md`.
- Dependencies: Connection state and all mutation forms; API transport. | Effort: M
#### Options
A. Add a shared `canMutate()` predicate covering unknown/unreachable/unauthorized/mismatch/contract_mismatch and apply it to every mutation control; also reject mutating methods in `api.ts` while blocked.
B. Only disable controls visibly and rely on server rejection; weaker and does not prevent programmatic requests.
#### Recommendation
Option A (defense in depth).
#### Verification
Playwright unreachable and 401 fixtures: all mutation controls disabled and no POST/PUT/PATCH/DELETE request; restore connection and verify valid forms work.
#### Links
—

### AUD-2026-12-29-20 — Account existence enumeration via `/auth/request`

- Severity: Minor | Area: security | Status: Fixed
- Expected invariant: A syntactically valid email receives the same accepted response whether or not an account exists/eligible (`docs/architecture/http-api-extensions.md:97`); the route comment promises indistinguishable behavior.
- Observed: `request_login` returns `202` immediately when `!allowed` (unknown email, unverified under closed registration, inactive) before rate-limit accounting (`gateway/src/auth/routes.rs:77-93`). An eligible verified existing account goes through `record_request_if_allowed`; a second request within the cooldown returns `429 auth.rate_limited` (`:94-118`), while an unknown address keeps returning `202`.
- Root cause: Eligibility is checked before the uniform request-rate-limit path.
- Impact: An unauthenticated caller can test whether an email is an active verified account by comparing the second response status (or timing/side effects).
- Affected contracts/docs: `docs/architecture/http-api-extensions.md:94,97`.
- Dependencies: Auth store rate-limit table and mailer. | Effort: S-M
#### Options
A. Apply a uniform per-address/global admission throttle to every valid email before/independent of eligibility, return identical responses, and suppress only the mail side effect for ineligible addresses.
B. Process eligibility/mail asynchronously behind one uniform accepted response with rate limiting enforced identically on admission.
#### Recommendation
Option A, keeping the global bucket invisible to anonymous callers if saturation is reachable.
#### Verification
Regression test sends two requests for a known verified email and an unknown email; assert identical status sequence (and no account-existence side channel).
#### Links
—

### AUD-2026-12-29-21 — Decided simulation `check_result` can be overwritten

- Severity: Minor | Area: store | Status: Fixed
- Expected invariant: A simulation decision is terminal; a decided record is immutable.
- Observed: `run_check` has no decided-status guard (`simulation-service/src/routes/check.rs:41-52`). Postgres `record_check` locks the row but ignores the returned status and updates `check_result` while preserving `status = 'decided'` (`postgres.rs:872-899`); memory store does the same (`tests/common/store.rs:451-470`). Migration `0016_simulation_concurrency.sql:13-22` trigger freezes `decision`, `decided_at`, and `status`, not `check_result`.
- Root cause: Route/repositories accept check writes after decision; trigger does not cover the field.
- Impact: A terminal simulation record can be mutated after decision, changing the stored audit state.
- Affected contracts/docs: `docs/workflows/simulation-research.md`, simulation concurrency contract.
- Dependencies: Simulation routes/store/migration trigger. | Effort: S
#### Options
A. Reject `record_check` when the locked status is `Decided` in both repositories, with a check-after-decision regression test.
B. Extend the terminal trigger to reject changes to `check_result` (and other frozen columns) as defense in depth.
#### Recommendation
Option A, optionally supported by Option B.
#### Verification
Record a decision, then call check route/store; assert refusal and unchanged `check_result`.
#### Links
—

### AUD-2026-12-29-22 — `consume_login` precedence differs between stores

- Severity: Minor | Area: store | Status: Fixed
- Expected invariant: The same verify request has identical credential precedence and attempt accounting in Postgres and memory stores, or ambiguous dual credentials are rejected.
- Observed: `/auth/verify` computes both `link_hash` and `code_hash` when both are supplied (`gateway/src/auth/routes.rs:233-240,296-306`). Postgres checks the `code_hash + email` path first (`adapters/postgres/auth.rs:206-208`); memory checks `link_hash` first (`auth/store.rs:363-370`).
- Root cause: Request schema allows both forms; stores encode different precedence.
- Impact: Same request can succeed or fail depending on backend; verify limiter key and attempt budget can diverge.
- Affected contracts/docs: auth verify contract (`docs/architecture/http-api-extensions.md`, accounts config).
- Dependencies: Auth stores and verify route. | Effort: S
#### Options
A. Reject requests supplying both `token` and `code` at the route with the existing validation error.
B. Define one precedence in the store contract and implement it identically in both stores with a shared test matrix.
#### Recommendation
Option A; explicit mutual exclusion removes ambiguity.
#### Verification
Shared dual-credential test matrix across memory/Postgres; route rejection test.
#### Links
—

### AUD-2026-12-29-23 — Postgres bootstrap exposes role passwords in `psql` argv

- Severity: Minor | Area: security | Status: Fixed
- Expected invariant: Secrets are never passed on command lines where other local users can observe them.
- Observed: `deploy/postgres/bootstrap.sh:51-59` passes all eight role passwords as `-v name="$password"` arguments to `psql`, making them visible in process arguments for the command lifetime.
- Root cause: `psql` variables supplied via command-line arguments instead of stdin/environment.
- Impact: Local users able to inspect process arguments can observe database role passwords during bootstrap/rotation.
- Affected contracts/docs: `docs/config/2026-11-23/secret-files.md`, `docs/architecture/security.md`.
- Dependencies: `psql` script/bootstrap environment. | Effort: S
#### Options
A. Feed variable assignments through stdin (`\set`/`\getenv` script) or environment variables so passwords never appear in argv.
B. Run bootstrap in an isolated context restricting process-argument visibility.
#### Recommendation
Option A; add a script check and test.
#### Verification
Static script test forbids password values as command-line arguments; bootstrap test with distinct role passwords.
#### Links
—

### AUD-2026-12-29-24 — Simulation bundle accepts duplicate open timestamps

- Severity: Minor | Area: model | Status: Fixed
- Expected invariant: Bundle bars have a strict, unambiguous time order.
- Observed: `simulation-service/src/bundle.rs:199-209` sorts by `(timestamp, bar)` and rejects duplicate `bar` ids; the following `windows(2)` check compares `pair[0].timestamp == pair[1].timestamp && pair[0].bar == pair[1].bar`, which cannot be true after duplicate-bar rejection. Two bars with the same timestamp and different bar ids pass, despite the “not totally ordered” error message.
- Root cause: Ordering check compares the already-unique tuple instead of timestamp monotonicity.
- Impact: Window/event timestamp filters and chart axes can become ambiguous or non-deterministic in interpretation.
- Affected contracts/docs: `docs/workflows/simulation-research.md`, simulation bundle contract.
- Dependencies: Simulation bundle loader and fixtures. | Effort: S
#### Options
A. Reject `pair[0].timestamp >= pair[1].timestamp` after sorting and add equal-timestamp fixture coverage.
B. Define/document allowed duplicate timestamps and make consumers handle them explicitly.
#### Recommendation
Option A unless a documented fixture needs equal timestamps.
#### Verification
Bundle with two bars `(bar 0, T)` and `(bar 1, T)` fails with `BundleError::Malformed`.
#### Links
—

### AUD-2026-12-29-25 — Research list filters after fixed 1,000-row fetch

- Severity: Minor | Area: store | Status: Fixed
- Expected invariant: Tier/state filters apply to the full eligible set before the requested limit; a filtered query never misses older matching records.
- Observed: `routes/research/create.rs:180-194` clamps `limit`, fetches `store.list(profile, 1_000)`/`list_including_archived(profile, 1_000)`, then filters by tier/state and `.take(limit)` in memory. The store API has no tier/state filter (`research/ledger/store.rs:217-240`).
- Root cause: Route-side filtering after a hardcoded newest-first cap.
- Impact: With more than 1,000 records in a profile, older tier/state matches can return empty/incomplete lists.
- Affected contracts/docs: `docs/architecture/http-api.md` research list semantics; `docs/architecture/stage-surface.md`.
- Dependencies: Research ledger store/query. | Effort: S-M
#### Options
A. Push `tier`/`state` filters into the store query with `LIMIT`, or page until `limit` matches are collected.
B. Document the 1,000-record window and expose a continuation cursor; still risks hidden matches.
#### Recommendation
Option A.
#### Verification
Memory-store test with 1,001 records where newest 1,000 are another tier/state; query older tier returns matching records.
#### Links
—

### AUD-2026-12-29-26 — Python guard misses absolute paths and over-broad CI exemption

- Severity: Minor | Area: workflow | Status: Fixed
- Expected invariant: The repository/CI guard detects Python interpreter invocations regardless of path form and does not exempt unrelated commands on the same line.
- Observed: `interpreter_reference` skips a match when the preceding character is alphanumeric or one of `_ . / -` (`governance/src/checks/py_guard.rs:186-216`), so `/usr/bin/python3 script.py` is missed. `line_exception` exempts any line in `.github/workflows/release.yml` containing `command -v python3 || command -v bun` (`:126-128`), even if another interpreter invocation appears after `&&`/`;`.
- Root cause: Path separator treated as identifier boundary; CI exception matches whole line by substring.
- Impact: A Python invocation in repository/CI can pass the no-Python gate.
- Affected contracts/docs: AGENTS.md section 3 zero-Python invariant; Python guard.
- Dependencies: Governance py-guard and tests. | Effort: S
#### Options
A. Treat `/` as a valid token boundary while excluding longer identifiers, restrict CI exemption to an exact trimmed command/token pattern, and add regression tests.
B. Replace heuristics with a shell/command parser for interpreter references and exact allowlist entries.
#### Recommendation
Option A.
#### Verification
Unit tests: `interpreter_reference("/usr/bin/python3 x.py")` returns a match; release.yml line with guard plus `; python3 x.py` is not exempt.
#### Links
—

### AUD-2026-12-29-27 — Panel provenance swallows file-read errors to empty hash

- Severity: Minor | Area: model | Status: Fixed
- Expected invariant: Model bundle provenance either records a real content hash for every consumed panel source or fails closed.
- Observed: `panel_provenance` resolves a source path that may have a missing tail, then `fs::read(&path).map(...).unwrap_or_default()` (`app/src/artifact/model_bundle/provenance.rs:246-256`) turns unreadable/missing files into `content_hash: ""` and `data_version: "content:"`.
- Root cause: I/O error discarded by `unwrap_or_default`; path resolver deliberately allows a missing tail.
- Impact: Provenance can claim a consumed panel source with an empty content identity, breaking reproducibility; normal stage load usually fails earlier, but the public function is fail-open.
- Affected contracts/docs: `docs/architecture/research-artifacts.md`, model-portfolio/provenance contract.
- Dependencies: Spec path resolver, panel provenance, stage model loader. | Effort: S
#### Options
A. Return an error when panel source read fails and require a regular file before hashing.
B. Keep path resolver permissive but make `panel_provenance` explicitly fail if the source is absent/non-file.
#### Recommendation
Option B (or A with a separate output-path helper).
#### Verification
Tests with missing file and directory source return an error, not `Ok` with empty hash.
#### Links
—

### AUD-2026-12-29-28 — Malformed `timestamp_convention` provenance defaults to `open`

- Severity: Minor | Area: analytics | Status: Fixed
- Expected invariant: Only absent/legacy provenance defaults to `open`; an unsupported or malformed timestamp convention fails or reports unavailable.
- Observed: `evidence-service/src/routes/runs/artifact_read.rs:35-47` parses the field then `.filter(|value| value == "close").unwrap_or_else(|| "open".to_owned())`; any non-`close` token, including `"sideways"`, becomes `open`. `TimestampConvention` defines only `open`/`close` (`crates/quantrule-data/src/metadata.rs:20-29`; config contract `docs/config/2026-10-30/data-v3.md:53`).
- Root cause: Helper returns `String` and conflates unknown/malformed with legacy missing.
- Impact: Analysis/chart candle times can shift by one timeframe under an invalid convention instead of failing closed.
- Affected contracts/docs: data v3 metadata contract; analysis/chart read models.
- Dependencies: Provenance parsing and `TimestampConvention`. | Effort: S
#### Options
A. Return `Result<Option<TimestampConvention>>`/fail with an invalid-provenance error for unknown tokens while defaulting only absent/legacy provenance to `open`.
B. Use `TimestampConvention::parse` and propagate `None` as an error, with explicit legacy detection.
#### Recommendation
Option A.
#### Verification
Provenance with `"timestamp_convention":"sideways"` fails; absent field still defaults to `open`; `"close"` preserved.
#### Links
—

### AUD-2026-12-29-29 — Simulation error text calls protected run “evidence”

- Severity: Minor | Area: docs | Status: Fixed
- Expected invariant: Simulation is a research plane and never evidence; protection wording must not imply evidence status.
- Observed: `simulation-service/src/routes/runs.rs:190-195` returns `"a {} simulation run is evidence and cannot be erased"` for protected checked/decided runs; `simulation-service/src/store.rs:74-75` documents `Protected` as “the run is checked or decided and is evidence.” `docs/architecture/history-retention.md:20,41` treats simulation as research-plane record with protected states; `docs/architecture/research-artifacts.md:115,145-148` says simulation is a separate hindsight plane and never evidence.
- Root cause: Wording copied from evidence-protected records.
- Impact: User-facing error and API documentation misstate the system boundary and may lead support/clients to treat simulations as evidence.
- Affected contracts/docs: `docs/architecture/research-artifacts.md`, `docs/architecture/history-retention.md`.
- Dependencies: Simulation erase route/store docs/tests. | Effort: XS
#### Options
A. Reword to “protected”/“checked or decided and cannot be erased” without “evidence”; update tests/UI strings.
B. Keep wording but add a footnote explaining it is not evidence (weaker; not recommended).
#### Recommendation
Option A; keep `history.protected` error code unchanged.
#### Verification
`rg -n "simulation run is evidence|is evidence" crates/quantrule-simulation-service/src` returns no simulation-as-evidence wording.
#### Links
—

### AUD-2026-12-29-30 — Excursion fields publish `Some(0.0)` without entry ATR

- Severity: Minor | Area: backtest | Status: Fixed
- Expected invariant: `mfe_atr`/`mae_atr` are `None` when the engine has no excursion basis; the fields are expressed in entry ATR (`docs/config/2026-11-10/strategy-position-excursions.md:23-25`).
- Observed: `position_view` always publishes `Some(position.mfe_atr)` and `Some(position.mae_atr)` (`backtest/src/execution/engine/mod.rs:697-719`), while `update_excursions` returns early when `entry_atr` is missing/non-positive (`:752-755`), leaving default zeros. A price-stop entry can be accepted without ATR, making the path reachable.
- Root cause: Position stores non-optional excursion scalars with zero defaults and publishes them unconditionally.
- Impact: Strategies cannot distinguish unknown excursion basis from measured zero; exit conditions/diagnostics may treat zero as observed.
- Affected contracts/docs: `docs/config/2026-11-10/strategy-position-excursions.md`; `StrategyPosition`.
- Dependencies: Execution engine position/excursion handling. | Effort: S
#### Options
A. Publish `None` for `mfe_atr`/`mae_atr` when entry ATR absent/non-positive, matching `unrealized_atr`, with a price-stop no-ATR test.
B. Amend contract to define zero as unavailable (weakens contract; not recommended).
#### Recommendation
Option A.
#### Verification
Tests with `entry_atr=None` / `Some(0.0)` assert `None` for ATR-dependent fields; normal ATR still updates MFE/MAE.
#### Links
—

### AUD-2026-12-29-31 — `price-core` doc excludes coupled session event 178

- Severity: Minor | Area: docs | Status: Fixed
- Expected invariant: The model contract's coupled event list matches the scoped implementation and registry.
- Observed: `docs/model/2027-01-02/price-core.md:24-30` says only opening-range breakout (133) and fade (134) are coupled session signal events and “all other ... session events remain spec-only diagnostics.” `model/src/timeframe/scoped.rs:71-75,177-197` includes `SIGNAL_OPENING_RANGE_EXTENSION` (178) in the coupled session allowlist/filter; `docs/model/2026-12-17/model-constructs.md:55-58` documents 178 as published alongside 133/134.
- Root cause: Price-core contract not updated when event 178 entered coupled scope.
- Impact: Strategy authors/auditors receive contradictory statements about whether 178 is strategy-available.
- Affected contracts/docs: `docs/model/2027-01-02/price-core.md`, `docs/model/2026-12-17/model-constructs.md`, registry event 178.
- Dependencies: Scoped session filter; doc checker. | Effort: XS
#### Options
A. Update the price-core contract to list 178 as a coupled signal event and add a doc/allowlist consistency test.
B. Remove 178 from coupled scope (reviewed behavior change) and update all docs/registry/tests.
#### Recommendation
Option A, matching existing model-constructs/scoped implementation.
#### Verification
Test compares documented coupled session list with `scoped.rs` allowlist/registry roles for 133/134/178.
#### Links
—

### AUD-2026-12-29-32 — Token entry/recovery does not reload profiles

- Severity: Minor | Area: shell | Status: Fixed
- Expected invariant: After entering a valid bearer token or recovering from unreachable/unauthorized, profile discovery/scope loads and the profile switcher is populated.
- Observed: `useToken` calls only `refresh()` (`connection.svelte.ts:57-68`); `refresh()` calls `clearProfileScope()` on unauthorized/unreachable (`:159,170`), resetting `profiles().items` to `[]` while keeping active id (`profiles.svelte.ts:94-98`). `ConnectionPanel.svelte:26-31` calls `useToken` and does not reload profiles; `App.svelte` calls `loadProfiles()` only initial non-accounts boot (`:281`) and explicit sign-in (`:178`); connection-state effect (`:148-161`) only calls `loadCounts()`.
- Root cause: Connection/auth transitions not coupled to profile-scope loading.
- Impact: Profile switcher/list can remain empty after token entry or gateway recovery until full reload/another explicit action.
- Affected contracts/docs: `docs/architecture/client.md`, account/token-mode client behavior.
- Dependencies: Connection, profile scope, App boot effect, Playwright fixtures. | Effort: S-M
#### Options
A. On successful transition to authorized/reachable, trigger guarded profile load (`loadProfiles`/`loadProfileScope`) from App or a connection callback.
B. Centralize transition in `connection.svelte.ts` with generation checks, avoiding duplicate initial loads.
#### Recommendation
Option B.
#### Verification
Playwright fixture where `/profiles` returns 401 until valid token: entering token triggers `/profiles`, populates switcher, resolves active profile; unreachable→Refresh does the same.
#### Links
—

### AUD-2026-12-29-33 — Strategy evidence renders raw numeric state codes

- Severity: Minor | Area: shell | Status: Fixed
- Expected invariant: Registry codes map to generated words in the browser; unknown code renders as `unknown(<code>)` (`docs/architecture/client.md:93-97`).
- Observed: `StrategyEvidence.svelte:3-7` documents code-to-word mapping, but `stateText` at `:83-90` renders `${field} = ${formatInteger(value)}`, e.g. `ema_stack = 1`. Generated state tables exist (`labels.generated.ts:209`) and are used by `SimulationMetaPanel.svelte:75,175`.
- Root cause: `stateText` has no field-to-generated-label-table resolver.
- Impact: Strategy explanation view shows raw ordinal codes, inconsistent with simulation/meta displays and harder to read.
- Affected contracts/docs: `docs/architecture/client.md` section 5; `docs/design.md`.
- Dependencies: Generated labels; strategy evidence component/tests. | Effort: S
#### Options
A. Add a shared state-field label resolver mapping state fields to generated tables with `codeLabel`/`unknownCode`, preserving raw record in `data-value`.
B. Generate a field-keyed resolver in `labels.generated.ts` and consume it in `StrategyEvidence`.
#### Recommendation
Option B, avoiding drift as state tables evolve.
#### Verification
Unit test `evidenceLines([{kind:"state", field:"ema_stack", value:1}])` uses generated label; unknown code -> `unknown(<code>)`; Playwright strategy fixture has no raw `ema_stack = 1`.
#### Links
—

### AUD-2026-12-29-34 — Shell global-flag pre-pass strips option values

- Severity: Minor | Area: shell | Status: Fixed
- Expected invariant: Global flags may be placed anywhere without consuming literal values of command options; `--` terminates option parsing.
- Observed: `extract_globals` scans all argv tokens and removes exact `--json`, `--color`, `--plain`, `--profile`, `--token` regardless of position (`shell/src/command/parse/mod.rs:132-183`); `parse_options` takes the next token as value unconditionally (`:263-300`); no `--` terminator is supported. `run annotate <id> --note --json` removes `--json`, leaving `--note` without value; `--note --profile alpha` steals `alpha` as global profile.
- Root cause: Grammar-free global pre-pass runs before option-aware parsing.
- Impact: Literal note/tag values equal to global flags cannot be passed and can alter profile/token context.
- Affected contracts/docs: shell command parser contract (`docs/architecture/command-surface-reference.md`), help/completion.
- Dependencies: Generated option specs, parser tests. | Effort: S-M
#### Options
A. Make global extraction command/option-aware (skip tokens that are values of value-taking options), support `--`, and keep anywhere-placement elsewhere.
B. Restrict global flags to a prefix position and add `--` for literals, updating help/completion/tests.
#### Recommendation
Option A.
#### Verification
Parser/fixture tests for `--note --json`, `--note --profile alpha`, `--token=abc` literal, and `-- --json`; intended payload sent, no global flag consumed; existing global-flag tests pass.
#### Links
—

### AUD-2026-12-29-35 — Single-user Account screen shows failing Sign out action

- Severity: Minor | Area: shell | Status: Fixed
- Expected invariant: In single-user/open mode, account-only actions are absent or disabled and do not invoke disabled auth routes.
- Observed: `AccountPanel.svelte:300-302` renders `auth-logout` unconditionally; `accountsDisabled`/single-user notice (`:66-68,305-312`) does not gate it. `signOut()` (`:240-249`) calls `logout()`; gateway `POST /auth/logout` returns `auth.mode_disabled` when accounts are off (`gateway/src/auth/routes.rs:427-435`), producing an alarming “sign-out was not confirmed; the session is still active. Try again.” message.
- Root cause: Account-only logout control not gated by accountsDisabled and error text assumes an active account session.
- Impact: Dead action in single-user mode invites impossible retries.
- Affected contracts/docs: `docs/architecture/client.md`, `docs/manual/10-gui-reference.md`, accounts config.
- Dependencies: Account panel and gateway auth route. | Effort: XS
#### Options
A. Hide/disable `auth-logout` and account-only session/token actions when `accountsDisabled` is true.
B. Keep control but handle `auth.mode_disabled` with a neutral disabled state.
#### Recommendation
Option A.
#### Verification
Playwright single-user fixture: control absent/disabled, no `/auth/logout` request, no failure notice; accounts fixture still signs out and clears scope.
#### Links
—

### AUD-2026-12-29-36 — Release image-pin/blocker counts disagree

- Severity: Minor | Area: docs | Status: Fixed
- Expected invariant: Workflow release body, release template, and config index agree with registry/reference-topology contract: 16 `images.*` keys; 13 deployable pins plus Patroni base resolved; blockers are app, `minio`, `minio_client`, derived Patroni.
- Observed: `.github/workflows/release.yml:621` says “The 16 `images.*` infrastructure pins are fixtures.” `docs/releases/README.md:221-222` says “14 `images.*` digests are resolved; the app, `minio`, and `minio_client` remain blockers” (omits derived Patroni). `docs/config/README.md:17-18` says “14 resolved pins plus 3 blockers”/“14 resolved infrastructure pins.” Authoritative `docs/config/2026-11-24/registry.md:41-44` and `reference-topologies.md:238-251` say 16 keys, 13 deployable + Patroni base resolved, four blockers (app, minio, minio_client, derived Patroni); `deploy/v3/deploy.example.json` has 16 keys.
- Root cause: Hardcoded prose not derived from registry/descriptor; no count checker.
- Impact: Published release boundary and contributor guidance misstate supply-chain pin status.
- Affected contracts/docs: listed workflow/template/config docs; `docs/config/2026-11-24/registry.md`.
- Dependencies: Release workflow body generation, descriptor image fixture list. | Effort: XS-S
#### Options
A. Correct workflow body/template/index prose to authoritative counts and add a release-workflow test/checker deriving counts from descriptor/denylist.
B. Generate the sentence from a checked registry/descriptor summary at release time and reference the same source in docs.
#### Recommendation
Option A, with B as follow-up to prevent drift.
#### Verification
`jq`/grep count check; release workflow test asserts published sentence; `qr-governance check --all`.
#### Links
—

### AUD-2026-12-29-37 — `change-scope.md` omits compiled inputs and CI Compose parse

- Severity: Minor | Area: workflow | Status: Fixed
- Expected invariant: The change-scope reference agrees with the authoritative classifier `BUILD_INPUTS` and CI job contents.
- Observed: `docs/workflows/change-scope.md:46-50` lists only `docs/registry/indicators.json` as a `full` trigger under `docs/`; `governance/src/gate.rs:223-228` defines `BUILD_INPUTS` with `indicators.json`, `validation.json`, and `claim-relationships.json` (covered by tests at `:299-308`). `docs/workflows/change-scope.md:108` describes `plan-and-check` as classify/`check --all`/project-sync, while `.github/workflows/ci.yml:93-101` also runs Compose parse.
- Root cause: Doc path/CI table not updated when classifier/CI grew.
- Impact: Readers may misclassify validation/claim-relationship changes as docs-only or overlook Compose parsing in the check job.
- Affected contracts/docs: `docs/workflows/change-scope.md`, `crates/quantrule-governance/src/gate.rs`, `.github/workflows/ci.yml`.
- Dependencies: Gate classifier and CI workflow. | Effort: XS
#### Options
A. Add the two paths and Compose-parse step to the doc tables and add a governance test/check comparing documented paths with `BUILD_INPUTS`.
B. Remove duplicated table and link to generated classifier summary as single source.
#### Recommendation
Option A.
#### Verification
`qr-governance gate plan --files docs/registry/validation.json,docs/registry/claim-relationships.json --field mode` returns `full`; doc consistency check passes.
#### Links
—

### AUD-2026-12-29-38 — `Makefile` platform/help guidance and backup messages are stale

- Severity: Minor | Area: docs | Status: Fixed
- Expected invariant: Operator help/comments agree with README, support matrix, and present scripts.
- Observed: `Makefile:3-4` calls `make up` the “Linux and macOS path”; support contract `docs/config/2026-11-25/support-and-licence.md:18` and README `:58-59,233` say macOS is unsupported. `Makefile:28` Windows help runs `wsl bash tools/secrets.sh`/`pki.sh` then `docker compose ... up -d`, omitting `build`, `create gateway`, and `QR_IMAGE_DIGEST` required by README `:99-113` (server without digest refuses submissions). `Makefile:184-188` says `tools/backup.sh`/`restore.sh` “is not in this tree yet; it lands with DIST-080 (#671)” although both scripts exist and are used.
- Root cause: Makefile comments/help not updated with support decision, Windows digest requirement, and landed scripts.
- Impact: Windows operator following `make help` can start a stack that refuses run/stage submissions; docs contradict support matrix; stale messages mislead about script availability.
- Affected contracts/docs: `Makefile`, `README.md`, `docs/config/2026-11-25/support-and-licence.md`.
- Dependencies: Operator docs/support matrix; Makefile targets. | Effort: XS
#### Options
A. Update Makefile comments/help to mirror README Windows steps/support matrix and replace obsolete missing-script wording.
B. Generate/share help text from one operator documentation block and add a doc comparison test.
#### Recommendation
Option A.
#### Verification
`make help`; follow Windows commands through `docker compose ... up -d --wait` with digest set; `rg 'not in this tree yet|Linux and macOS' Makefile` empty.
#### Links
—

### AUD-2026-12-29-39 — Verify self-test unwired and accounts overlay unparsed in CI/Make

- Severity: Minor | Area: workflow | Status: Fixed
- Expected invariant: Repository shell self-tests and all Compose overlays are exercised by CI and the local gate/tooling path.
- Observed: `tools/test_verify.sh` exists and passes locally (`verify self-test ok`) but is not referenced by CI, Makefile, `tools/gate.sh`, or docs contract paths. CI `.github/workflows/ci.yml:88-101` and `Makefile:97-102` parse only `compose.yaml -f compose.remote.yaml`; `compose.accounts.yaml` is never parsed there. `tools/gate.sh:73-80` does not run project-sync or Compose parse while CI `plan-and-check` does.
- Root cause: Standalone tooling and overlay checks were not wired into every entry point.
- Impact: Regressions in verify header handling or accounts overlay can reach `main`; local full gate can pass while CI plan-and-check fails or vice versa.
- Affected contracts/docs: AGENTS.md gate/test tier rules, `docs/workflows/change-scope.md`, tools README.
- Dependencies: CI workflow, gate script, Makefile, Compose validation. | Effort: S
#### Options
A. Add `bash tools/test_verify.sh` and accounts-overlay `docker compose config -q` to CI and local gate/Makefile paths; align gate script checks with CI.
B. Add one shared `tools/tooling-checks.sh` invoked by CI and `tools/gate.sh` so entry points cannot drift.
#### Recommendation
Option B.
#### Verification
Run shared tooling checks; break verify contract header or accounts overlay key and confirm CI/gate fail; `docker compose ... -f compose.yaml -f compose.accounts.yaml config -q` passes.
#### Links
—

### AUD-2026-12-29-40 — `run-contract.md` labels retired Python tooling as current

- Severity: Minor | Area: docs | Status: Fixed
- Expected invariant: Current workflow docs reflect the retired Python boundary: no current tooling path is described as Python tooling.
- Observed: `docs/workflows/run-contract.md:9-10` says “`tools/improvement/` (Python) is historical v2 tooling.” `tools/improvement/README.md:3-10` says the Python improvement scripts/tests were retired, are not current tooling, are not invoked by CI, and the directory contains only the boundary README; AGENTS.md section 3 forbids Python in repository/product.
- Root cause: Historical tooling note not updated after Python removal.
- Impact: Readers are directed to non-existent Python tooling; contradicts zero-Python boundary.
- Affected contracts/docs: `docs/workflows/run-contract.md`, `tools/improvement/README.md`.
- Dependencies: Workflow documentation; governance terms/link checks. | Effort: XS
#### Options
A. Reword to state historical v2 tooling exists only in Git history/records and `tools/improvement/` holds only its boundary README; keep Rust evidence commands current.
B. Link directly to `tools/improvement/README.md` and remove the parenthetical.
#### Recommendation
Option B.
#### Verification
`rg 'tools/improvement.*Python|\(Python\)' docs/workflows docs/architecture README.md` has no stale current claim; governance check passes.
#### Links
—

## Hypotheses and unexamined areas

- **Cross-code profile event suppression (unconfirmed):** `push_unique` (`events/extended/profile.rs:9-33`) compares source/bar/direction/reference/primary/reference values but ignores `event_code`, `event_type`, and `subtype`; a concrete candle fixture where two required registered profile events collide was not constructed. Confirm whether the no-double-count policy intentionally covers all profile events or add `event_code`/type/subtype to the dedup key.
- **Simulation oracle same-bar ordering (unconfirmed):** `oracle.rs:349-387` can record a favorable high on the same bar as a bad stop as the “perfect exit before bad stop” because OHLC has no intrabar order. Whether this matches the intended recorded-bundle semantics needs a dedicated fixture/contract decision.
- **Research protocol checker unreadable-file skip (unconfirmed):** `governance/src/checks/research_contracts.rs:67-70` silently skips unreadable/malformed protocol files; with exactly 15 other parsable protocols, a malformed file may avoid a diagnostic.
- **Manifest-key path validation (defense-in-depth):** `backtest-service/src/backtest/model_input.rs:147-196,270-278`, `backtest-service/src/stage/model.rs:131-155`, and `strategy-service/src/resolve.rs:324-354` validate manifest keys mostly by prefix/suffix; server-derived keys currently prevent a client exploit, but canonical path-segment validation should be shared.
- **Backtest workspace config paths (defense-in-depth):** `backtest-service/src/backtest/workspace.rs:40-54` uses `data_key`/`strategy_key` without `safe_key` while `stage/portfolio.rs:344-355` validates both; upstream config validation should prevent traversal, but the worker should not rely solely on it.
- **Migration advisory-lock cancellation (unconfirmed):** `runtime/src/adapters/postgres.rs:127-150` drops a pooled connection without explicit close if the migration future is cancelled while holding a session advisory lock; startup/process-exit makes exploitation unlikely.
- **Weekly return bucket alignment (observation/contract ambiguity):** `quantrule-research/src/analysis/calendar.rs:121-140` groups by `timestamp.div_euclid(604_800)` (Unix epoch Thursday–Wednesday) while the comment says “UTC week”; metric dictionary does not define the week start. Clarify and, if Monday/Sunday is intended, implement calendar-week grouping with boundary tests.
- **Unexamined:** `deploy/v3/evidence` (permission-denied), live Docker/Compose/Postgres/RabbitMQ/MinIO/Swarm/composed/multi-host/HA/Playwright tiers, network/GHCR release assets/CVE/SBOM verification, and historical work-item/assessment/course/release records. All findings are on the fixed baseline; Planner should reproduce and triage every finding before remediation.

## Limitations

- Static code/document review plus the commands listed in “Baseline verification”; runtime behavior for service/DB/queue/browser scenarios was not executed.
- A stale prebuilt `target/gate/debug/qr-governance` binary from 2026-12-25 initially emitted four false checker errors (stale labels/registry); it was discarded, the checker was rebuilt from current source, and `check --all` passed. No finding relies on the stale binary.
- Existing `docs/audits/` records were intentionally not read, so no claim is made about overlap with or status of prior audits.
- Severity/effort are audit recommendations; the human owns acceptance and remediation routing.
