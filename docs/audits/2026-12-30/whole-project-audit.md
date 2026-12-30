# Whole-Project Audit

- Date: 2026-12-30 (UTC)
- Status: Published
- Audit ID: `AUD-2026-12-30`
- Scope: whole repository — documentation, README, tests, engine and service code, shell, browser client, tooling, CI, deployment
- Baseline: `main` at `0202aa99`, audited read-only in the fresh worktree `quant-rule--audit-fresh-2026-12-30` (branch `docs/audit-fresh-2026-12-30`)
- Workflow: [`docs/workflows/audit-workflow.md`](../../workflows/audit-workflow.md), [`docs/audits/README.md`](../README.md)
- Remediation plan (In Progress): [`docs/execution-plans/2026-12-30/whole-project-audit-remediation.md`](../../execution-plans/2026-12-30/whole-project-audit-remediation.md)
- Claim type: Behaviour Claim (read-only audit record)
- Method: independent code, contract, documentation, registry, tooling, and test inspection; repository self-checks and focused probes. No existing audit, refactor, assessment, execution-plan, or transparency-log finding was used as input.
- Limitations: no live Docker/Swarm/Compose stack, database migration, object-store, broker, or release publication was run; the full workspace Rust and Bun suites were not run in this audit. See [Baseline verification](#baseline-verification) and [Limitations and unexamined areas](#limitations-and-unexamined-areas).

## Summary

The audit records **2 Critical**, **25 Major**, **22 Minor**, and **1 Info** findings, all `Triaged` in the published remediation pass; findings `AUD-2026-12-30-01`..`AUD-2026-12-30-49` are marked `Fixed` in the remediation worktree (pending independent verification and merge), while the optional Info finding remains `Planned`. The highest-risk defects are a silent model-artifact reuse mismatch that can execute a different data window and timestamp convention than the submitted config records, and a published analytics metric that returns the wrong value for every non-flat portfolio. The remaining findings cover security/deployment secret handling, services lifecycle and resource bounds, shell/web contract and parity gaps, tooling and CI gate gaps, and current-status documentation drift.

## Findings table

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-30-01 | Critical | backtest / model | Promoted model reuse does not bind the configured period or timestamp convention | `crates/quantrule-api/src/digest.rs:47-64`; `crates/quantrule-app/src/config/fingerprint.rs:145-167`; `crates/quantrule-backtest-service/src/backtest/model_input.rs:35-144`; `crates/quantrule-app/src/stages/backtest_from_model.rs:163-185`; `crates/quantrule-app/src/stages/backtest/feed.rs:183-198`; `crates/quantrule-app/src/stages/backtest.rs:342-343` | A promoted/staged model computed for one period/convention can seed a run configured for another; the run executes the bundle window/convention while recording the config period | A / B | A | Worker test with a promoted model from another period/convention must fail; matching config must pass | Fixed | — |
| AUD-2026-12-30-02 | Critical | analytics | `position_concentration` is always `1.0` for any non-flat portfolio and `unavailable` when flat | `crates/quantrule-research/src/analysis/metrics_cost_statistics.rs:579-581,643-651`; `docs/manual/21-metric-dictionary.md:207`; `crates/quantrule-shell/src/command/generated.rs:4189` | Published derived analysis reports a silently wrong concentration metric and wrong flat-portfolio availability | A / B | A | Golden test for 10% vs 100% position concentration and flat series | Fixed | — |
| AUD-2026-12-30-03 | Major | analytics | `monthly_returns` loops forever and allocates without bound on unsorted equity dates | `crates/quantrule-research/src/analysis/calendar.rs:7-46`; `crates/quantrule-research/src/analysis/mod.rs:360-390`; duplicate algorithm `crates/quantrule-backtest/src/portfolio/ledger.rs:558-602` | Malformed or reversed cross-month input hangs the evaluation thread and grows memory until timeout/OOM | A / B | A | Reversed cross-month equity test completes deterministically; existing annualization test remains | Fixed | — |
| AUD-2026-12-30-04 | Major | security / deploy | v2 deploy secrets accept whitespace/shell metacharacters and are written raw to `infra.env`, which multi-host backup/restore source | `crates/quantrule-deploy/src/validate/v2.rs:780-820`; `crates/quantrule-deploy/src/render/v2.rs:431-440`; `deploy/multi-host/backup.sh:55-60`; `deploy/multi-host/restore.sh:48-55` | Shell injection on the infrastructure host and password mismatch between `infra.env` consumers and rendered secret URLs | A / B | A | Validator rejects spaces/metacharacters; shell-quote or binary encode env; round-trip test | Fixed | — |
| AUD-2026-12-30-05 | Major | shell | Shell caps every GET at ~15 s while the gateway grants 15 minutes to long operations | `crates/quantrule-shell/src/retry.rs:20-21`; `crates/quantrule-shell/src/client.rs:70-81,196-213`; `crates/quantrule-gateway/src/server/proxy/mod.rs:84-111`; `crates/quantrule-shell/src/command/document_export.rs:122`; `crates/quantrule-shell/src/command/dispatch/run.rs:108` | Long PDF exports, chart exports, event reads, and other long gateway GETs time out locally before the server deadline | A / B | A | Shell HTTP fake delays a long GET past 15 s; command succeeds within the route deadline | Fixed | — |
| AUD-2026-12-30-06 | Major | backtest / strategy | Strategy, signal, explain, and coupled paths fail open when a referenced event or state is not published | `crates/quantrule-app/src/stages/strategy/context.rs:68-105`; `crates/quantrule-app/src/stages/strategy/run.rs:167,291`; `crates/quantrule-app/src/signal/compute.rs:46-56`; `crates/quantrule-app/src/stages/backtest_from_model.rs:60-100`; `crates/quantrule-backtest/src/strategy/event.rs:137-177`; `crates/quantrule-backtest/src/strategy/claim.rs:154-170` | A strategy can silently emit all-hold decisions instead of a validation error when the bundle lacks an event or state column | A / B | A | Missing event/state bundle test fails closed across coupled, standalone strategy, explain, and signal paths | Fixed | — |
| AUD-2026-12-30-07 | Major | strategy | Latched early-exit decision evidence is evaluated at the eligible bar, not the condition bar | `crates/quantrule-app/src/stages/strategy/run.rs:414-447`; `crates/quantrule-app/src/stages/execution/policy.rs:228-277`; `crates/quantrule-app/src/stages/backtest.rs:208-215`; `crates/quantrule-app/src/stages/strategy/evidence.rs:26-90` | Decision artifact evidence for a minimum-holding exit can be empty or unrelated to the condition that actually fired | A / B | A | Latched exit over non-contiguous condition span publishes the condition-bar snapshot | Fixed | — |
| AUD-2026-12-30-08 | Major | strategy / packs | Strategy packs reject the documented typed `quantrule.strategy/v11`/`v12` grammar | `crates/quantrule-app/src/pack/strategy.rs:65-198`; `crates/quantrule-app/src/config/strategy.rs:88-225`; `docs/config/2026-12-16/strategy-typed-consumption.md:192`; `crates/quantrule-app/src/pack/strategy/tests.rs` | Claim-citing typed strategies cannot be installed as signal/fold packs; contract says pack path uses the same parser | A / B | A | Typed v11/v12 pack fixtures parse, validate, freeze, and compute a signal | Fixed | — |
| AUD-2026-12-30-09 | Major | web | Browser strategy evidence maps only 4 of the 12 server state fields; the rest render `unknown(<code>)` | `crates/quantrule-app/src/stages/strategy/evidence.rs:283-297`; `apps/web/src/lib/strategyEvidence.ts:26-46`; `apps/web/src/lib/labels.generated.ts:209-230`; `docs/design.md:283`; `docs/architecture/client.md:93-97` | Readable strategy evidence is materially misleading for 10 published state fields; shell likewise prints raw evidence arrays | A / B | A | Generated state tables cover every published field; web and shell evidence tests show words, unknown fallback only for truly unknown codes | Fixed | — |
| AUD-2026-12-30-10 | Major | web | A transient `503 service.unavailable` permanently disables signal create until reload/profile reset | `apps/web/src/lib/signals.svelte.ts:79-94,121-155`; `apps/web/src/lib/packsPanel.svelte.ts:218-223` | After one temporary strategy-service outage the Signals screen stays disabled even after the service returns | A / B | A | Restore fake strategy service and create succeeds without reload; unavailable status clears on load/retry | Fixed | — |
| AUD-2026-12-30-11 | Major | web / parity | Dataset history list is always truncated to 50 rows in the browser while the shell returns all rows when `--limit` is omitted | `apps/web/src/lib/history.ts:94-100,155-161`; `crates/quantrule-shell/src/command/parse/history.rs:25-32`; `crates/quantrule-shell/src/command/dispatch/history.rs:89-99`; `contracts/client-surface.json` (`history list` note) | Browser cannot see datasets past row 50 while shell can; clients disagree on the same query | A / B | A | Browser and shell tests with 51+ datasets and no explicit limit return the same rows | Fixed | — |
| AUD-2026-12-30-12 | Major | web / UX | Command palette loses keyboard focus when choosing a panel, metric, or recent record | `apps/web/src/lib/CommandPalette.svelte:144-156,187-207` | Keyboard and assistive-technology users lose their place after palette navigation; only command choices focus a destination | A / B | A | Palette e2e asserts a meaningful focused target after each choice kind | Fixed | — |
| AUD-2026-12-30-13 | Major | services | Uploads spool the full body before the ingest permit and leak temp directories on flush error or cancellation; data service has no stale-upload sweep | `crates/quantrule-data-service/src/routes/datasets.rs:70-102,126-146`; `crates/quantrule-data-service/src/upload.rs:117-149`; `crates/quantrule-data-service/src/main.rs:108-145`; `crates/quantrule-runtime/src/config.rs:46-47` | Concurrent 512 MiB uploads can exhaust `/tmp` before the single ingest permit; failed/cancelled requests leave orphaned directories | A / B | A | Delayed/parallel upload test enforces bounded spooling; flush/cancel removes directory; startup sweep removes stale dirs | Fixed | — |
| AUD-2026-12-30-14 | Major | services | Research dataset-reference registration/erase can leak permanent `research:<id>` references across crash windows | `crates/quantrule-evidence-service/src/routes/research/create.rs:98-157,348-383,404-474`; `crates/quantrule-evidence-service/src/research/ledger/postgres.rs:519-618`; `crates/quantrule-evidence-service/src/reconcile.rs:43-147,164-225` | A crash after data-service registration or after erase commit leaves an un-releasable reference that blocks dataset erase forever | A / B | A | Restart/retry test injects failure between register and create/erase; reconciler releases orphaned reference | Fixed | — |
| AUD-2026-12-30-15 | Major | services | Compute-heavy model and signal routes have no concurrency or memory bound | `crates/quantrule-model-service/src/routes/compute.rs:33-66`; `crates/quantrule-model-service/src/routes/inputs.rs:121-144`; `crates/quantrule-model-service/src/routes/bundle.rs:114-127`; `crates/quantrule-strategy-service/src/resolve.rs:37-56`; contrast `crates/quantrule-data-service/src/state.rs:96-98,151` | Concurrent authenticated requests can spawn unlimited blocking computations, each holding full dataset/model memory, exhausting the service | A / B | A | Semaphore/config-limit test proves N+1 concurrent compute waits or returns a stable busy error | Fixed | — |
| AUD-2026-12-30-16 | Major | tooling / recovery | Single-host backup/restore ignores `secrets/compose.env` and custom `SECRETS_DIR`/`PKI_DIR` | `tools/backup_lib.sh:48-53`; `tools/restore.sh:252,269`; `Makefile:20,53-60,184-189`; `tools/test_backup.sh:126-128`; contrast `deploy/multi-host/backup.sh:55-67` | Restore on a generated-secret `make up` stack uses default credentials/paths and can fail to bootstrap or recreate containers | A / B | A | Backup/restore round trip on a random-secret stack with custom dirs passes; test uses generated env | Fixed | — |
| AUD-2026-12-30-17 | Major | tests / composed tier | Two ignored Postgres suites are absent from the composed tier's target list | `tools/postgres_composed.sh:45-66`; `crates/quantrule-evidence-service/tests/reconcile_marks.rs:8`; `crates/quantrule-gateway/tests/auth_conformance.rs:421` | Profile-scoped reconcile-mark and Postgres auth-store conformance are never run by the fast, composed, or release gates | A / B | A | Every `needs QR_TEST_DATABASE_URL` target is executed or a check fails on omission | Fixed | — |
| AUD-2026-12-30-18 | Major | security / tooling | `tools/secrets.sh --out` accepts dangerous destinations and changes their permissions/writes secrets | `tools/secrets.sh:22-49,68-73`; contrast `tools/pki.sh:60-87`; `crates/quantrule-deploy/tests/tooling_safety.rs` | `--out /`, `--out "$HOME"`, or symlink/unmarked paths can chmod 700 and overwrite arbitrary directories | A / B | A | Safety test rejects empty, `/`, `$HOME`, symlink, non-directory, and unmarked non-empty destinations | Fixed | — |
| AUD-2026-12-30-19 | Major | security / governance | Private-key checker skips every directory named `pki`, including tracked nested fixtures | `crates/quantrule-governance/src/checks/private_keys.rs:13-25,106-120`; `git ls-files deploy/v3/pki`; `deploy/v3/pki/README.md` | A committed private key or PEM block under any nested `pki/` directory passes `check --all` | A / B | A | Nested `deploy/v3/pki/real.key` and PEM-block fixture fail `private-keys`; root ignored `pki/` remains skipped | Fixed | — |
| AUD-2026-12-30-20 | Major | CI / release | Release workflow does not verify release-note `Commit:`/`Image digest:` against the tag and built image | `.github/workflows/release.yml:87-125,164,585-648`; `crates/quantrule-governance/src/checks/releases/mod.rs:133-170,230-244`; `crates/quantrule-governance/src/checks/releases/supply_chain.rs:40-55`; `.github/workflows/ci.yml:86` | A stale/incorrect note can be published as release evidence; manual recovery artifacts are named for `github.sha`, not the resolved tag commit | A / B | A | Release workflow rejects mismatched note commit/digest before publish; evidence name uses resolved tag commit | Fixed | — |
| AUD-2026-12-30-21 | Major | tests / parity | Conformance and parity tests do not exercise populated or rendered client behavior | `apps/web/src/lib/contractBinding.test.ts:39-49`; `apps/web/src/lib/clientParity.test.ts:541-623`; `apps/web/e2e/palette.e2e.ts:50-56`; `apps/web/e2e/visual.e2e.ts:127-164` | Parity gates can stay green while real state labels, focus behavior, and populated screens are broken | A / B | A | Tests render populated fixtures, assert focused elements, and run contract operations against typed responses | Fixed | — |
| AUD-2026-12-30-22 | Major | docs / model | Current model contract describes events 39 and 40 as `signal`; registry and code role is `context` | `docs/model/2027-01-02/volume-profile-fibonacci.md:138-139`; `docs/registry/indicators.md:142-143`; `jq` role query on `docs/registry/indicators.json` | Strategy authors following the model contract can treat context-only events as entry signals and build invalid packs | A / B | A | Current and dated editions say `context` consistently with registry; role query and strategy validation tests pass | Fixed | — |
| AUD-2026-12-30-23 | Major | docs / config | Strategy source-code range is documented as `1..=57` and “currently up to 60”, while registry codes reach 93/94 | `docs/config/2026-11-06/strategy-config.md:114,130`; `docs/registry/indicators.json`; `crates/quantrule-backtest/src/strategy/registry.rs:208-266,297-312` | Valid current registered sources are documented as out of bounds; the document contradicts itself | A / B | A | Docs state registered-source rule/current maximum (or generate it); parser and registry tests cover current sources | Fixed | — |
| AUD-2026-12-30-24 | Major | docs / analytics | Metric contracts define Monte Carlo as trade-order reshuffles and bootstrap p-value as raw share, but implementation samples with replacement and uses add-one smoothing | `contracts/client-surface.json:21524-21565`; `crates/quantrule-shell/src/command/generated.rs:4179-4182,4236`; `crates/quantrule-research/src/analysis/statistics.rs:41-42,50-81`; `crates/quantrule-research/src/stats.rs:94-95`; `docs/manual/21-metric-dictionary.md:191,197-200` | Published metric definitions/formulas do not describe the numbers actually computed | A / B | A | Contract text, generated tables, and manual match the chosen statistic; deterministic edge tests pin both | Fixed | — |
| AUD-2026-12-30-25 | Major | docs / model | Current-status model contracts carry stale registry counts and false test assertions | `docs/model/2026-12-17/claim-contract.md:4,8`; `docs/model/2026-12-17/multi-model-contracts.md:4,6-7,176-177`; `docs/registry/contracts.json`; `crates/quantrule-model/src/portfolio/tests.rs:58,68`; `docs/model/README.md:16-17` | Readers are told the current contract is 87/174/448 and tests prove 87/174, while actual registry and tests are 88/187/464 | A / B | A | Docs match registry query (88/187/464) and describe the actual assertions; current-status claims remain accurate | Fixed | — |
| AUD-2026-12-30-26 | Major | docs / architecture | “One call, with named exceptions” lists omit `simulation chart` and `auth whoami`, which issue two GETs | `README.md:283-285`; `docs/architecture/command-surface-reference.md:18-20,34-36`; `docs/architecture/stage-surface.md:112`; `docs/architecture/README.md:57`; `crates/quantrule-shell/src/command/dispatch/simulation.rs:160-184`; `crates/quantrule-shell/src/command/auth_commands.rs:188-194`; `contracts/client-surface.json` ops counts | Architecture contract misstates client request behavior and omits real partial-failure/latency cases | A / B | A | Exception lists include both commands; shell test counts requests and flags undocumented multi-call commands | Fixed | — |
| AUD-2026-12-30-27 | Major | tooling / gate | `tools/tooling-checks.sh` checks only a subset of shell scripts while change-scope claims all tooling and deploy shell scripts | `tools/tooling-checks.sh:24-28`; `docs/workflows/change-scope.md:98-101`; `git ls-files '*.sh'` | Syntax errors in multi-host, Docker entrypoint, PKI init, lab, or Patroni scripts pass local gate and CI | A / B | A | Gate checks every tracked shell script (`bash -n`, `sh -n` for POSIX); invalid nested fixture fails | Fixed | — |
| AUD-2026-12-30-28 | Minor | backtest / model | Single-model manifest verification omits `model_version`; multi-model verification checks it | `crates/quantrule-backtest-service/src/backtest/model_input.rs:147-196`; `crates/quantrule-backtest-service/src/stage/model.rs:87-137,423-447` | A tampered/incorrect single-model manifest model identity is not rejected; multi-model path is stricter | A / B | A | Mutating `manifest.model_version` fails both stage and run verification tests | Fixed | — |
| AUD-2026-12-30-29 | Minor | backtest | `BundleManifest::load` rejects valid backtest bundles | `crates/quantrule-app/src/artifact/backtest.rs:317-337`; `crates/quantrule-app/src/stages/backtest/manifest.rs:83-108`; `crates/quantrule-app/src/artifact/model_bundle/bundle.rs:372-382` | Public app manifest loader compares model provenance `config_hash` (model-input hash) to manifest `config_id` (full config hash); no current workspace caller masks it | A / B | A | Golden valid bundle loads; tampered stage still fails | Fixed | — |
| AUD-2026-12-30-30 | Minor | services | RFC 3339 validator panics on a 20-byte timestamp containing a multibyte non-ASCII character | `crates/quantrule-evidence-service/src/governance/validate.rs:228-251`; `crates/quantrule-evidence-service/src/routes/governance.rs:180-193,568-570` | Authenticated request to append a governance experiment with `2026-01-01T1é23456Z` panics the handler task instead of returning invalid | A / B | A | Route returns `research.invalid`; multibyte/cross-boundary timestamp unit tests pass | Fixed | — |
| AUD-2026-12-30-31 | Minor | shell | `--plain` transliterates raw SVG stdout from `simulation chart --stdout` through the ASCII writer | `crates/quantrule-shell/src/command/dispatch/mod.rs:55-63,115-125`; `crates/quantrule-shell/src/command/dispatch/simulation.rs:184-188`; `crates/quantrule-shell/src/output/ascii.rs:22-65`; `crates/quantrule-simulation/src/svg.rs:326-334`; `crates/quantrule-shell/tests/cases/simulation.rs:359-367` | Documented raw SVG bytes are altered (`·` becomes `.`, other characters `?`), so the output stream no longer matches the server SVG | A / B | A | `simulation chart --stdout --plain` equals server bytes; test covers `--plain` | Fixed | — |
| AUD-2026-12-30-32 | Minor | web | Repeated `ActionButton` instances emit duplicate DOM ids and ambiguous `aria-describedby` targets | `apps/web/src/lib/ActionButton.svelte:58-65`; `apps/web/src/lib/StagePanel.svelte:209-217` | Multiple artifact fetch buttons share `action-reason-fetch`; assistive technologies bind descriptions to the wrong element | A / B | A | DOM test/Playwright asserts all ids unique and each `aria-describedby` resolves to its own description | Fixed | — |
| AUD-2026-12-30-33 | Minor | web | Simulation display controls truncate fractions and allow context > 10,000 while shell rejects invalid values | `apps/web/src/lib/SimulationChartWindowControls.svelte:38-51,67-76`; `crates/quantrule-simulation-service/src/research.rs:328-345`; `crates/quantrule-shell/src/command/parse/simulation.rs:82-86,116-118` | Clients present different validation behavior for the same form; browser silently changes user input | A / B | A | Shared invalid-value tests: browser rejects/annotates fractions and out-of-range values like shell | Fixed | — |
| AUD-2026-12-30-34 | Minor | shell | Pack/signal and simulation chart local writes are non-atomic | `crates/quantrule-shell/src/command/artifact_commands.rs:284-305`; `crates/quantrule-shell/src/command/dispatch/simulation.rs:195-200`; contrast `crates/quantrule-shell/src/command/document_export.rs:255-290` | Interrupted writes leave truncated files at the destination, unlike PDF export and verified artifact downloads | A / B | A | Fault-injection test leaves no partial destination; atomic rename used | Fixed | — |
| AUD-2026-12-30-35 | Minor | web | Masthead sign-out leaves the remembered active profile in the profile store/localStorage | `apps/web/src/App.svelte:118-130`; `apps/web/src/lib/AccountPanel.svelte:244-257`; `apps/web/src/lib/profiles.svelte.ts:110-146`; `apps/web/src/lib/profileScope.svelte.ts:37-48` | Sign-out from the account panel clears profile storage/active id; masthead sign-out only resets rows, leaving stale selection across sessions | A / B | A | Both sign-out paths clear profile storage/active id; e2e asserts clean sign-in state | Fixed | — |
| AUD-2026-12-30-36 | Minor | governance | Execution-plan AI-log gate accepts a missing or broken link if the plan contains the text `AI log:` | `crates/quantrule-governance/src/checks/execution_plans.rs:88-127,328-341` | A plan with `- AI log: missing.md` or `AI log: none` passes; keyword-only log checks accept weak records | A / B | A | Missing/broken AI-log target fails; structural field tests added | Fixed | — |
| AUD-2026-12-30-37 | Minor | governance | Markdown link checker allows repository-escaping paths, skips nested `data/` trees, and ignores reference-style links | `crates/quantrule-governance/src/checks/links.rs:9,118-133,182-198` | Broken reference-style links pass; a link to an existing path outside the repository passes | A / B | A | Unit fixtures cover escaping link, reference definition/use, and nested data markdown | Fixed | — |
| AUD-2026-12-30-38 | Minor | tooling | Documented `tools/test_tiers.sh --preview` command is not implemented | `docs/adr/2026-12-03/five-test-tiers.md:57`; `tools/test_tiers.sh:20-42`; `crates/quantrule-deploy/tests/preview_flag.rs` | The accepted ADR's documented preview command prints usage and exits 2 | A / B | A | `bash tools/test_tiers.sh --preview` lists tiers and exits 0; preview tool test includes it | Fixed | — |
| AUD-2026-12-30-39 | Minor | tooling | `tools/pki.sh` readiness check omits generated CA copies and splits paths containing whitespace | `tools/pki.sh:89-99`; generated files at `:116-117,133,180,190,194,201` | Missing CA copies make a "ready" PKI fail later, or a spaced path is reported missing and regenerated | A / B | A | Array-based quoted required list includes all generated certs; removed-cert and spaced-path tests pass | Fixed | — |
| AUD-2026-12-30-40 | Minor | governance | `remediation.md` issue template lacks YAML front matter; claims checker does not require it | `.github/ISSUE_TEMPLATE/remediation.md:1`; `.github/ISSUE_TEMPLATE/*.md`; `crates/quantrule-governance/src/checks/claims.rs:20-45,78-104` | GitHub may not expose the remediation template selectably, and template metadata drift passes the gate | A / B | A | All issue templates have front matter; claims check fails a missing-front-matter fixture | Fixed | — |
| AUD-2026-12-30-41 | Minor | tooling | Make targets and soak/remote helpers bypass `COMPOSE_ENV` or ignore custom `SECRETS_DIR`/`PKI_DIR`; `make scale` refers to a nonexistent profile | `Makefile:105-130,179`; `tools/remote.sh:77-85`; `tools/soak.sh:135-136,168-169`; `README.md:137` | Custom directory overrides produce inconsistent stacks; `scale`/`down`/`logs`/`ps` can use wrong env; README describes a profile that does not exist | A / B | A | All operator targets route through one env helper; docs and behavior match | Fixed | — |
| AUD-2026-12-30-42 | Minor | docker | Local `Dockerfile` runtime differs from release image and several builder/test images use mutable tags | `Dockerfile:12,84-87`; `Dockerfile.release:34-38`; `compose.accounts.yaml:15`; `tools/quorum_composed.sh:21`; `compose.yaml:367,527,557` | Local stack tests a different package surface than the release image; builder/test images can drift between runs | A / B | A | Dockerfile purge sets align or are explicitly tested; all non-release images pin digests | Fixed | — |
| AUD-2026-12-30-43 | Minor | docs | Stale status and cross-reference statements across config, architecture, and workflow indexes | `docs/config/README.md:17,26,27`; `docs/config/2026-10-30/data-v3.md:12-14,125-128`; `docs/config/2026-11-23/secret-files.md:41`; `docs/config/2026-11-22/research-artifact-packs.md:325`; `docs/config/2026-11-22/deploy-v3.md:178`; `docs/architecture/client-conformance.md:29-33`; `docs/workflows/README.md:112`; `docs/workflows/engine-execution.md:163-164`; `docs/workflows/recordkeeping.md:119` | Readers act on wrong phase/status, wrong command count, stale shell capability, wrong status index, or overstated host separation | A / B | A | Docs match source docs/code; status/contract checks catch drift | Fixed | — |
| AUD-2026-12-30-44 | Minor | docs | Manual/config artifact, error, upload-progress, and `run charts` documents omit or misstate implemented behavior | `docs/manual/03-model.md:45`; `docs/config/2026-11-06/engine-artifacts.md:120-135`; `crates/quantrule-app/src/artifact/model_bundle/bundle.rs:338-355,397-405`; `docs/workflows/full-run.md:196`; `docs/manual/18-simulation.md:75`; `docs/manual/12-troubleshooting.md:40`; `crates/quantrule-simulation/src/check.rs:27`; `docs/architecture/client.md:18,124`; `docs/manual/10-gui-reference.md:63`; `apps/web/src/lib/DatasetsPanel.svelte:257-269,578-584`; `contracts/client-surface.json:1277-1281`; `docs/manual/09-command-reference.md:35`; `crates/quantrule-shell/src/command/dispatch/run.rs:168-223`; `docs/manual/22-cli-visual-guide.md:72-74` | Operators miss `simulation-*.json` files, follow wrong check-incomplete guidance, expect byte-progress UI that is not shown, and do not know chart export path restrictions | A / B | A | Docs and contract notes match implementation; doc checks cover listed behavior | Fixed | — |
| AUD-2026-12-30-45 | Minor | analytics | Weekly return buckets use Unix-epoch Thursday boundaries, not Monday UTC weeks | `crates/quantrule-research/src/analysis/calendar.rs:121-142`; `crates/quantrule-research/src/analysis/tests.rs:801-830`; `docs/manual/21-metric-dictionary.md:124-125` | Weekly metrics are offset by days; Sunday-to-Monday moves can land in different buckets | A / B | A | Monday-based boundary test around Sunday/Monday; missing-week test remains | Fixed | — |
| AUD-2026-12-30-46 | Minor | simulation | `simulation::exit::non_overlapping` depends on caller entry order and can drop valid entries | `crates/quantrule-simulation/src/exit.rs:240-260,291-305,632-660`; `crates/quantrule-simulation-service/src/routes/exit_lab.rs:118-142` | Same entry set in different order yields different exit-lab counts; public API is not order-invariant | A / B | A | Reversed and shuffled entry slices produce identical selected entries | Fixed | — |
| AUD-2026-12-30-47 | Minor | model | `level.measured_move_target_test` emits only on target/state transition, which the registry formula does not state | `crates/quantrule-model/src/events/extended/domain_events.rs:239-274`; `docs/registry/indicators.json` event 176; `docs/model/2027-01-02/price-core.md:271-272` | Event history differs from a literal reading of the registered formula; target identity is approximated by target price | A / B | A | Registry/doc formula states the transition and identity rule, or code re-emits on repeated touches; regression tests for both | Fixed | — |
| AUD-2026-12-30-48 | Minor | model | `ModelSpecV2` validation accepts `profile_value_area = 0.0`, which makes profile computation return all-null readings | `crates/quantrule-model/src/spec/v2.rs:857-875`; `crates/quantrule-model/src/readings/extended/profile.rs:153-160`; `crates/quantrule-app/src/config/spec/v2.rs:199-212,712-720` (app parser rejects overrides) | Public library validation succeeds for a config that silently publishes no profile/balance-price readings | A / B | A | `profile_value_area = 0.0` is rejected at validation (or defined/handled); test covers both | Fixed | — |
| AUD-2026-12-30-49 | Minor | model | Registry `inputs` omit `pivots` for five pivot-consuming indicators | `docs/registry/indicators.json` (`fibonacci`, `horizontal_band`, `level_strength`, `swing_structure`, `bos_choch`); `crates/quantrule-model/src/readings/extended/fibonacci.rs:282`; `band.rs:59`; `structure.rs:128,205`; `crates/quantrule-model/src/portfolio.rs:195` | Dependency closure/cache fingerprints understate shared inputs; masked today by `structure` ownership | A / B | A | Registry lists `pivots`; closure test asserts it; registry checker validates dependencies | Fixed | — |
| AUD-2026-12-30-50 | Info | governance / tests | Residual observations: Python guard ignores hyphenated flags; accounts fixture README is stale | `crates/quantrule-governance/src/checks/py_guard.rs:189-218`; `crates/quantrule-governance/src/improvement/model_cell.rs:447`; `tools/accounts/README.md:13,48`; `tests/fixtures/accounts/users.csv`; `tools/accounts/seed.sh:40,168` | No Python execution or `.py` file was found; the fixture is not read by the seed script and its `carol` profile differs from the README | A | A | Decide whether to tighten the guard/fixture or document the exemption | Planned | — |

## Detail blocks

### AUD-2026-12-30-01 — Promoted model reuse ignores configured period and timestamp convention

- Expected invariant: A promoted or staged model artifact may be reused across strategy-only config changes, but never across model inputs that change the model output or the run's data window; the run must execute and record the same period and timestamp convention as its submitted config.
- Observed: `model_input_hash` covers only `data_version`, `model.json` bytes, and the ladder (`crates/quantrule-api/src/digest.rs:53-64`; `crates/quantrule-app/src/config/fingerprint.rs:152-167`). `data.json` fields `from`, `to`, and `timestamp_convention` are absent. `load_promoted_model` verifies only dataset, model version, and that hash (`crates/quantrule-backtest-service/src/backtest/model_input.rs:35-144`). `run_resolved` checks only data-version labels, timeframe presence, and event availability (`crates/quantrule-app/src/stages/backtest_from_model.rs:163-185`); `BundleFeed::timestamp_convention` returns the bundle's convention (`crates/quantrule-app/src/stages/backtest/feed.rs:196-198`), and the stage manifests record the config period (`crates/quantrule-app/src/stages/backtest.rs:342-343`). A promoted model computed for `2024-01` can therefore execute `2024-01` bars for a config that records `2024-02`, or with the bundle's `close` convention while the config declares `open`.
- Root cause: The model-input identity excludes data-window and convention metadata, and there is no verification step comparing model-bundle provenance period/timestamp convention with the resolved run config.
- Impact: A run's artifacts and canonical digest can silently represent a different data window or bar convention than its config and recorded provenance, contaminating research partitions and violating determinism/evidence expectations.
- Affected contracts/docs: `docs/architecture/data-plane.md`; `docs/config/2026-11-22/research-artifact-packs.md`; `docs/architecture/stage-surface.md`; run/model identity contract in `docs/architecture/identity-and-naming.md`.
- Dependencies: none for the fix; model artifacts already carry `period_from`, `period_to`, and `timestamp_convention` in provenance.
- Effort: M

#### Options
A. Require explicit equality of the model bundle's `period_from`/`period_to`/`timestamp_convention` with the resolved config wherever a model artifact is reused, and add those fields (or a canonical model-input descriptor) to `model_input_hash`; add worker tests for period and convention mismatch.
B. Recompute/slice the model from the raw dataset in the worker whenever config period or convention disagrees with the bundle, refusing reuse instead of failing; keep the current hash as a fast-path check.

#### Recommendation
A: it is the fail-closed fix, preserves strategy-only reuse, and makes the recorded identity match what was executed.

#### Verification
Add an integration test that publishes a model stage for period/convention A and submits a promoted run with the same data version/model config but period or convention B; it must fail with a model-input/provenance mismatch. A matching promotion must still succeed and match the full-run digest.

#### Links
—

### AUD-2026-12-30-02 — `position_concentration` is always 1.0 for any non-flat portfolio

- Expected invariant: The published exposure metric must match its contract formula: `mean(abs(position_value) / gross_position_value)`, and zero when flat (`docs/manual/21-metric-dictionary.md:207`; generated shell spec `crates/quantrule-shell/src/command/generated.rs:4189`).
- Observed: The implementation computes only whether any equity point has a non-zero position: `any(|point| point.position_value != 0.0)` then `Some(1.0)` (`crates/quantrule-research/src/analysis/metrics_cost_statistics.rs:579-581`), and returns unavailable reason `"flat"` when all positions are zero (`:643-651`). A 10% position and a 100% position both publish `1.0`; an all-flat portfolio publishes unavailable instead of `0.0`.
- Root cause: Placeholder predicate was left in place of the documented ratio aggregation.
- Impact: Every non-flat run's derived analysis misreports position concentration; flat runs misreport availability. Comparisons cannot distinguish low from high exposure.
- Affected contracts/docs: `docs/manual/21-metric-dictionary.md`; `contracts/client-surface.json` generated metric spec; any analysis golden fixtures.
- Dependencies: none.
- Effort: S

#### Options
A. Implement the documented mean absolute position-to-gross-position ratio, with `0.0` for flat bars/portfolio, and add 10%, 100%, and flat golden tests.
B. If single-instrument concentration is intentionally binary, rename the metric and change the dictionary/generated contract to say so; remove the contradictory “zero when flat” definition.

#### Recommendation
A: the metric name and contract describe a magnitude ratio; implement it.

#### Verification
`cargo test -p quantrule-research` with new tests asserting distinct values for 10% vs 100% exposure and `0.0` for flat. Run `cargo run -p quantrule-governance -- check --all` after regenerating the contract if required.

#### Links
—

### AUD-2026-12-30-03 — `monthly_returns` hangs on unsorted equity dates

- Expected invariant: Evaluation is total and bounded for any `AnalysisInput`; malformed/unordered dates return a deterministic error or result, never hang or allocate without bound.
- Observed: `monthly_returns` starts at the first point's month, advances one month at a time until it equals the last point's month, and never checks that the first month precedes the last (`crates/quantrule-research/src/analysis/calendar.rs:7-46`). Equity dates `[2024-02-01, 2024-01-01]` advance `2024-02, 2024-03, ...` forever, pushing `MonthlyReturn` rows until memory exhaustion. `period` explicitly tolerates reversed dates (`crates/quantrule-research/src/analysis/mod.rs:392-398`). The portfolio ledger duplicates the same loop (`crates/quantrule-backtest/src/portfolio/ledger.rs:558-602`). The existing reversal test uses the same month, masking the cross-month case.
- Root cause: Month-range loop trusts order and uses a sentinel that can be skipped; no sortedness validation.
- Impact: A public evaluation API (`quantrule_research::evaluate_analysis`) and the evidence-service analysis route (`crates/quantrule-evidence-service/src/routes/runs/analysis.rs:194-232`) can hang a blocking thread and exhaust memory on malformed artifacts/custom inputs.
- Affected contracts/docs: `docs/architecture/data-plane.md`; analysis API `crates/quantrule-research/src/analysis/mod.rs`.
- Dependencies: none.
- Effort: S

#### Options
A. Sort a copy of equity points by date (or validate ascending order and return a stable error) before all calendar calculations, and replace the sentinel loop with a bounded month-key walk; add a reversed cross-month regression test.
B. Keep the loop but bound it by the number of calendar months between min/max dates computed from the data, dropping empty months deterministically; also validate order and add the same test.

#### Recommendation
A: it removes the reliance on caller order across every metric, not only monthly returns.

#### Verification
Add a test calling `evaluate` on equity dated `2024-02-01` then `2024-01-01` (or sorted validation) under a short timeout; it must finish with a deterministic result. Run the existing `quantrule-research` tests.

#### Links
—

### AUD-2026-12-30-04 — v2 deploy secrets allow injection and are consumed raw by backup/restore

- Expected invariant: Operator secrets validate against shell-safe/dotenv-safe characters or are encoded safely; generated `infra.env` is never interpreted as shell code when sourced; database secrets and URLs agree on the same value.
- Observed: `check_secret_quality` only checks minimum length and placeholder substrings for `QR_POSTGRES_PASSWORD`, `QR_OBJECT_STORE_PASSWORD`, `QR_QUEUE_PASSWORD`, and bearer token (`crates/quantrule-deploy/src/validate/v2.rs:780-820`). `write_env` writes `KEY=value` without quoting or escaping (`crates/quantrule-deploy/src/render/v2.rs:431-440`). A temporary render with `QR_POSTGRES_PASSWORD='  spaced-secret-123456  '` validated and wrote unquoted spaces to `infra.env`; `docker compose --env-file ... config` trimmed them, while `secrets/gateway_database_url` retained the percent-encoded spaces, producing mismatched credentials. With `QR_POSTGRES_PASSWORD='$(printf INJECTED >&2)-secret-1234'`, validation accepted it and `source infra.env` executed the command substitution, printing `INJECTED`. `deploy/multi-host/backup.sh:55-60` and `restore.sh:48-55` source `infra.env`.
- Root cause: Secret validation does not reject whitespace/shell metacharacters, and env rendering does not quote or encode values that the multi-host wrappers source as shell.
- Impact: A compromised or careless operator secret value can execute commands on the infrastructure host; even without injection, leading/trailing or internal spaces produce mismatched credentials and failed backups/restores/services.
- Affected contracts/docs: `deploy/multi-host/README.md`, `deploy/multi-host/secrets.example.env`, `docs/architecture/security.md`.
- Dependencies: none.
- Effort: S

#### Options
A. Restrict v2 secrets to a documented shell/URL-safe character set (or percent-encode and decode at consumption) and render `infra.env` with single-quoted shell-safe values; have the wrappers parse env data instead of sourcing shell code.
B. Keep arbitrary secrets but stop sourcing `infra.env`: use a parser/export helper that reads `KEY=value` as data and passes values via Compose environment files; validate that rendered URLs and env values agree byte-for-byte.

#### Recommendation
A: rejecting unsafe characters at validation plus safe quoting is the narrowest fix and matches the v3 URL-safe secret contract; B is also required if arbitrary spaces are meant to remain accepted.

#### Verification
Add tests with spaces, `$()`, backticks, quotes, `#`, and `=` in each secret: validation rejects or the rendered env round-trips safely; `docker compose --env-file` and the rendered database URL agree; sourcing the env file cannot execute shell syntax. Safely re-run `bash tools/test_secrets.sh` and `cargo test -p quantrule-deploy`.

#### Links
—

### AUD-2026-12-30-05 — Shell GET deadline is 15 seconds while gateway long routes allow 15 minutes

- Expected invariant: The shell's transport budget for a command must be compatible with the deadline the gateway assigns to that route; long reads must not fail at 15 s.
- Observed: `TOTAL_DEADLINE` is 15 s (`crates/quantrule-shell/src/retry.rs:20-21`). Every `Client::get` caps its timeout at `remaining.min(REQUEST_TIMEOUT)`, so from the first attempt the effective timeout is at most 15 s (`crates/quantrule-shell/src/client.rs:196-213`). The gateway grants 900 s to dataset/artifact/signal-byte/report/comparison/review GETs (`crates/quantrule-gateway/src/server/proxy/mod.rs:84-111`; documented in `docs/architecture/http-api.md:97`). `run export --format pdf` uses `client.get` (`crates/quantrule-shell/src/command/document_export.rs:122`), as do `run charts` (`crates/quantrule-shell/src/command/dispatch/run.rs:108`), `stage events`, `inspect`, and other reads.
- Root cause: The retry policy's 15 s total deadline is applied to every GET request timeout rather than to per-attempt/retry scheduling, and long routes have no shell-specific timeout.
- Impact: Supported long-running reads (PDF generation for a large run, chart ZIP export, large event/candle reads) fail with a local transport timeout although the gateway would complete them.
- Affected contracts/docs: `docs/architecture/http-api.md:97`; `crates/quantrule-shell/src/client.rs`; retry tests.
- Dependencies: none.
- Effort: S

#### Options
A. Give GET requests a route-appropriate timeout (e.g. 900 s for known long routes and 120 s default) while keeping the 15 s retry *budget* separate from a single attempt's allowed duration, or retry long reads with a non-expiring deadline.
B. Have the shell always use the gateway maximum for GET and rely on the gateway deadline; document the budget as a retry-schedule bound, not a request timeout.

#### Recommendation
A: keep a bounded retry schedule but let one long request live up to the route's gateway deadline, mirroring `download` (`DOWNLOAD_TIMEOUT = 300 s`, `client.rs:78-81`).

#### Verification
Add a shell HTTP-fake test where a long route delays >15 s but <gateway deadline; the command succeeds. Add a test that a genuinely hanging route still returns a stable timeout within the configured long budget.

#### Links
—

### AUD-2026-12-30-06 — Strategy paths fail open when events or states are not published

- Expected invariant: A strategy that references a registered event or state not present in the model bundle must fail validation, never silently produce no-entry/all-hold decisions.
- Observed: Coupled runs call only `validate_context` on timeframes (`crates/quantrule-app/src/stages/strategy/run.rs:167,291`; `crates/quantrule-app/src/stages/strategy/context.rs:68-105`). Standalone `strategy run`/`explain` and signal compute likewise only validate context (`crates/quantrule-app/src/stages/strategy/run.rs:167,291`; `crates/quantrule-app/src/signal/compute.rs:46-56`). `validate_event_availability` exists only in the coupled staged backtest and only checks conditions with an explicit `event_code` (`crates/quantrule-app/src/stages/backtest_from_model.rs:60-100`); it never checks states or event conditions without a code. At runtime, a missing state returns `None` and compares unequal (`crates/quantrule-backtest/src/strategy/event.rs:486-500`; `:167-176`), and a missing event matches no candidate (`:137-165`). Claim conditions behave the same (`crates/quantrule-backtest/src/strategy/claim.rs:154-170`).
- Root cause: Availability validation is limited to one event-code subset in one path; engine matching treats absence as ordinary false.
- Impact: A pack or strategy config can be accepted against a model bundle that lacks the event family or state column, producing silent all-hold output instead of an error.
- Affected contracts/docs: `docs/model/2027-01-02/price-core.md`; `docs/config/2026-11-06/strategy-config.md`; `docs/workflows/strategy-research.md`.
- Dependencies: none.
- Effort: M

#### Options
A. Add one shared validator used by coupled run, staged backtest, standalone strategy/explain, and signal compute that checks every referenced event and state (including code-less event triples and typed claim conditions) against the bundle's published columns, failing with a stable error before any bar.
B. Keep runtime matching fail-closed per condition by returning an error (rather than false) when a required column is absent, and make all callers propagate it.

#### Recommendation
A: validation before execution gives a clear stable error and keeps the pure per-bar engine simple.

#### Verification
Add tests per path with a model bundle missing a referenced event and missing a state column; all paths return a validation error. Add parity tests for event conditions without `event_code` and typed claim conditions.

#### Links
—

### AUD-2026-12-30-07 — Latched early-exit evidence is evaluated on the wrong bar

- Expected invariant: The evidence attached to an exit decision is the published snapshot of the bar on which the exit condition fired, matching `condition_bar_index`/`condition_open_time`; an eligible-bar record must not synthesize unrelated evidence.
- Observed: The minimum-holding gate latches the early exit and emits it later (`crates/quantrule-app/src/stages/execution/policy.rs:228-277`; called from `crates/quantrule-app/src/stages/backtest.rs:208-215`). `decision_record` sets `condition_bar_index` from the latched exit but calls `decision_evidence(config, input, decision)` with the current eligible bar's `input` (`crates/quantrule-app/src/stages/strategy/run.rs:414-447`). `decision_evidence` filters conditions that match the supplied current snapshot (`crates/quantrule-app/src/stages/strategy/evidence.rs:26-90,123-145`), so if the exit condition no longer holds at the eligible bar, the published evidence list is empty or reflects unrelated current-bar state.
- Root cause: The latched `Exit` carries its condition bar but not the condition snapshot; evidence is rebuilt from the execution-bar snapshot.
- Impact: The decision artifact (and any consumer reading its evidence) misstates why the exit happened, breaking auditability of the rule evaluation.
- Affected contracts/docs: `docs/model/2027-01-02/price-core.md` (event evidence); strategy decision artifact contract; `docs/workflows/run-contract.md`.
- Dependencies: none.
- Effort: M

#### Options
A. Capture the condition-bar evidence snapshot when the early exit is first observed and carry it inside the latched exit (or store the condition bar's projected snapshot) so the record publishes exactly the conditions that fired; add a test spanning a non-contiguous condition.
B. Rebuild the historical input snapshot for the condition bar from the model bundle when emitting the latched exit, using the same projection as the feed, and verify it contains the matched conditions.

#### Recommendation
A: it avoids re-projecting and makes the evidence an immutable part of the decision event.

#### Verification
Test a strategy with `min_holding_bars` where an exit condition is true at bar N, false at the eligible bar N+k; assert `condition_bar_index == N` and evidence equals the N-bar matched condition. Test normal immediate exits unchanged.

#### Links
—

### AUD-2026-12-30-08 — Strategy packs cannot use the documented v11/v12 typed grammar

- Expected invariant: The strategy pack path uses the same parser and `quantrule.strategy/v11`/`v12` rules as the run strategy file, per `docs/config/2026-12-16/strategy-typed-consumption.md:192`.
- Observed: `StrategyPackPayload::parse` allows only `event_composite` and `compression_bracket` fields (`crates/quantrule-app/src/pack/strategy.rs:65-198`), and `StrategyEngine::parse` has only `event_composite`/`compression_bracket` branches (`crates/quantrule-app/src/config/strategy.rs:88-225`). The typed parser `parse_v2` is reached only from the standalone `load` path for schema `v11`/`v12` (`crates/quantrule-app/src/config/strategy.rs:588-614`). Pack payloads carry `mode`/`engine`/v1 fields and have no `schema` field in the allowed list; typed claim/measurement conditions cannot parse.
- Root cause: Pack schema predates typed claims and reuses only the v1 engine parser instead of the schema-dispatching strategy parser.
- Impact: A user cannot upload/freeze a signal-mode or fold-mode strategy pack with typed claims/measurements; the documented signal-artifact path and the coupled run path support different strategy languages.
- Affected contracts/docs: `docs/config/2026-12-16/strategy-typed-consumption.md`; `docs/config/2026-12-17/model-portfolio.md`; `docs/config/2026-11-22/research-artifact-packs.md`; signal artifact contract.
- Dependencies: none.
- Effort: M

#### Options
A. Route strategy pack payloads through the same schema-aware strategy parser (adding the typed fields and `schema` support to the pack envelope/payload), with v11/v12 fixtures and lifecycle tests.
B. If packs are intentionally v1-only, correct the typed-strategy contract, pack docs, and signal documentation to state the limitation and expose it in validation errors; add a negative test for typed packs.

#### Recommendation
A: typed strategies are the direction of the strategy contract and signal artifacts are a primary research surface.

#### Verification
Add `StrategyPack::parse`/`freeze`/signal-compute tests using v11 and v12 payloads; validation must reject a typed condition on a v1 pack and accept a valid typed pack.

#### Links
—

### AUD-2026-12-30-09 — Strategy evidence labels cover only 4 of 12 state fields

- Expected invariant: Both clients map every published state code to words via generated tables (`docs/design.md:283`; `docs/architecture/client.md:93-97`), with `unknown(<code>)` only for truly unregistered codes.
- Observed: The server emits 12 state fields (`ema_stack`, `rsi_zone`, `macd_state`, `macd_histogram_state`, `adx_regime`, `adx_slope`, `di_state`, `rvol_regime`, `vol_regime`, `structure_state`, `progression_stage`, `progression_leg_direction`) (`crates/quantrule-app/src/stages/strategy/evidence.rs:283-297`). The browser's `STATE_LABELS` maps only `ema_stack`, `rsi_zone`, `atr_bucket`, and `fib_leg_state` (`apps/web/src/lib/strategyEvidence.ts:26-46`); generated tables exist only for those four (`apps/web/src/lib/labels.generated.ts:209-230`; generator list `crates/quantrule-governance/src/labels.rs:24-27`). The remaining state fields render `unknown(<code>)`; the shell's `stage_explain` renders the evidence array through `value_text` (`crates/quantrule-shell/src/output/stage.rs:120-155`), not through generated words.
- Root cause: Registry/generated label tables were never extended beyond the first four state fields, and the browser resolver assumes any missing field is an unknown code.
- Impact: Most strategy evidence lines are not human-readable, violating the numbers-to-words presentation boundary and making strategy stage/explain diagnostics misleading.
- Affected contracts/docs: `docs/design.md`; `docs/architecture/client.md`; `docs/registry/indicators.json`; `docs/model/2027-01-02/price-core.md`.
- Dependencies: needs registry semantics for each state field's codes.
- Effort: M

#### Options
A. Add registry code tables for every published state field (reusing `stages`/direction tables where applicable), generate both client tables, and map all fields in browser and shell; keep `unknown(<code>)` for out-of-range values.
B. If a table is not meaningful for a field, render the raw numeric code with an explicit `state <field>=<code>` format rather than pretending it is an unknown enum, and update the presentation contract.

#### Recommendation
A: the model contract defines these as discrete states and the clients are required to render words from generated tables.

#### Verification
Generate labels; unit tests cover all 12 fields in web and shell (`ema_stack`, `macd_state`, `adx_regime`, `progression_stage`, etc.); an unknown code still renders `unknown(<code>)`. Playwright strategy stage test asserts no raw `= 1` state values.

#### Links
—

### AUD-2026-12-30-10 — Transient 503 permanently disables signal create

- Expected invariant: A temporary `503 service.unavailable` from the strategy service must not permanently disable the command; a later successful read/retry must restore create availability.
- Observed: Any 503/service.unavailable during create sets `current.unavailable = true` (`apps/web/src/lib/signals.svelte.ts:141-152`). `load()` never resets `unavailable` (`:79-94`), and the create button requires `!view.unavailable` (`apps/web/src/lib/packsPanel.svelte.ts:218-223`). Only `reset()` (profile change/reload) clears it. The UI remains stuck even after the strategy service is healthy.
- Root cause: Deployment-capability state is conflated with a transient create failure and is not revalidated.
- Impact: One temporary outage or gateway timeout permanently blocks signal creation until the user reloads or switches profiles.
- Affected contracts/docs: `docs/architecture/client.md`; Packs/Signals screen behavior.
- Dependencies: none.
- Effort: S

#### Options
A. Clear `unavailable` on every `load()` or successful retry, and only set it after a capability probe/sustained 503; allow create retry after a transient failure.
B. Treat 503 as an ordinary recoverable error (no sticky flag) and let the server answer each retry; show the existing service-unavailable message without disabling the form.

#### Recommendation
A: preserve the helpful unavailable message on initial detection but re-probe/re-enable on subsequent loads and successful service responses.

#### Verification
Playwright unit test: create returns 503, button disables/message shows; next `load()` returns 200, button enables and create succeeds without reload.

#### Links
—

### AUD-2026-12-30-11 — Dataset history limit differs between browser and shell

- Expected invariant: The same `history list --kind dataset` request has the same result in both clients; the contract note says a dataset list is capped client-side only when `--limit` is given.
- Observed: The browser always computes `safeLimit` from the declared default 50 and slices the dataset list to it (`apps/web/src/lib/history.ts:51-60,94-100,155-161`). The shell leaves an omitted `--limit` as `None` (`crates/quantrule-shell/src/command/parse/history.rs:25-32`), fetches the full dataset list, and truncates only when `Some(limit)` (`crates/quantrule-shell/src/command/dispatch/history.rs:89-99`). The contract options declare a default of `50` even though the shell parser does not apply it (`contracts/client-surface.json`, `history list`).
- Root cause: The browser treats the generated option default as an always-applied cap while the shell's optional limit semantics differ; the dataset branch has no server query parameter.
- Impact: With more than 50 datasets, the browser silently hides rows the shell shows; users cannot reach older datasets from the browser history view. This is a client parity gap.
- Affected contracts/docs: `contracts/client-surface.json` (`history list` note/options); browser/shell history tests.
- Dependencies: none.
- Effort: S

#### Options
A. Decide one semantics for omitted `--limit`: either both clients return all dataset rows (and browser fetches/caps only when a limit is explicitly selected), or both apply the declared default 50. Update the contract note/option default and both tests to match.
B. Add a server-side dataset list limit/page parameter so both clients use the same query and pagination.

#### Recommendation
A: it is the minimal parity fix; the contract note already states the cap applies only when `--limit` is given, so the browser should not slice by default.

#### Verification
Tests with 60 datasets: `history list --kind dataset` and browser history list with no explicit limit show the same rows. With an explicit limit both return the same capped rows.

#### Links
—

### AUD-2026-12-30-12 — Command palette loses focus on non-command choices

- Expected invariant: Closing the palette returns focus to the opener or to a meaningful destination control for every item kind; keyboard users retain context.
- Observed: The open/close effect restores the opener only when `!choosing` (`apps/web/src/lib/CommandPalette.svelte:144-156`). `choose()` sets `choosing = true` before every choice (`:187-207`), but only the `command` branch calls `focusControl` (`:193-197`); panel, metric, and recent-record branches navigate and close with nothing focused, leaving focus on `document.body`.
- Root cause: Focus restoration was implemented only for command entries and explicitly suppressed for all other entries.
- Impact: Keyboard and screen-reader users lose focus and context after palette navigation; the main keyboard navigation path is degraded.
- Affected contracts/docs: `docs/design.md` accessibility; `apps/web/src/lib/CommandPalette.svelte`.
- Dependencies: none.
- Effort: S

#### Options
A. Restore the opener for panel/metric/recent choices (or focus a stable target control after navigation) and only use `focusControl` for commands; update palette e2e to assert the focused element test id for every item kind.
B. Implement a focus fallback helper that resolves a destination test id or returns to the opener if the target is not present; add tests for all branches.

#### Recommendation
A: use the existing opener/destination focus machinery and add explicit e2e assertions.

#### Verification
Extend `apps/web/e2e/palette.e2e.ts`: after choosing a command, panel, metric, and recent record, assert `document.activeElement` is the expected test id or opener, never `body`.

#### Links
—

### AUD-2026-12-30-13 — Upload spooling precedes the ingest permit and leaks temp directories

- Expected invariant: Upload work is bounded before it consumes disk/CPU; every failure/cancellation path removes its spool directory; startup/recurrent sweep removes stale upload dirs.
- Observed: `create_dataset` and `create_dataset_tolerant` call `spool_upload` before acquiring `ingest_permit` (`crates/quantrule-data-service/src/routes/datasets.rs:70-102,126-146`). The ingest semaphore has one permit (`crates/quantrule-data-service/src/state.rs:96-98,151`), so unlimited concurrent requests can each spool up to the default 512 MiB limit (`crates/quantrule-runtime/src/config.rs:46-47`) to `/tmp` before waiting. `spool` cleans up on open/spool_to errors but not when `file.flush()` fails (`crates/quantrule-data-service/src/upload.rs:141-148`), and dropping the request future during body streaming leaves the created directory because `Spool` has not been constructed yet and there is no drop guard. The data service starts artifact/object sweeps only; it has no stale `quantrule-upload-*` sweep (`crates/quantrule-data-service/src/main.rs:120-136`).
- Root cause: Resource admission happens after the expensive I/O/buffering step; cleanup relies on a final `Spool` value rather than a scope guard; no startup sweep exists.
- Impact: Concurrent uploads can fill `/tmp` and block ingest; large failed/cancelled uploads leave unbounded secret/upload files on disk.
- Affected contracts/docs: `docs/architecture/node-and-runtime.md` (if present) / data service operations docs; `tools/tools` temp cleanup conventions.
- Dependencies: none.
- Effort: M

#### Options
A. Acquire an upload/ingest permit before spooling (or bound concurrent spools with a separate semaphore), wrap the temp directory in an RAII guard immediately after creation, clean up on flush error and cancellation, and add a startup sweep for stale `quantrule-upload-*` dirs with a configurable age.
B. Keep spooling concurrent but enforce a global temp-disk quota and clean up on a timer; acquire the ingest permit before parsing the spooled file.

#### Recommendation
A: it bounds both memory/disk and matches the existing stage/model sweep pattern (`crates/quantrule-backtest-service/src/main.rs:55-64`).

#### Verification
Add tests: (1) a slow/paused upload does not consume more than the configured permit count; (2) a writer that fails on flush or whose future is dropped leaves no temp dir; (3) startup sweep deletes only stale `quantrule-upload-*` dirs.

#### Links
—

### AUD-2026-12-30-14 — Research dataset-reference leaks across crash windows

- Expected invariant: Dataset references registered for a research record are released when the record fails to create or is erased, even if the process crashes between the evidence commit and the data-service call.
- Observed: `create` registers `research:<id>` in the data service (`crates/quantrule-evidence-service/src/routes/research/create.rs:98-112`), then calls `store.create` (`:113-157`). In-process failures call `release_failed_reference` with a durable tombstone (`:450-474`), but a crash between `:112` and `:113` leaves a reference with no evidence row and no tombstone. `erase` commits the Postgres delete/tombstone (`crates/quantrule-evidence-service/src/research/ledger/postgres.rs:519-618`) without inserting a release row (unlike run erase `crates/quantrule-evidence-service/src/postgres_erase.rs:68-83` and stage erase `stage/postgres/delete.rs:121-133`), then records the release after the commit (`routes/research/create.rs:348-383`). `reconcile.rs` registers references for existing rows and retries release tombstones (`:43-225`), but never scans/releases orphan `research:*` references. A crash in the erase window leaves the reference permanently blocking dataset erase.
- Root cause: The release tombstone is not part of the research create/erase database transaction; the reconciler is one-directional for research references.
- Impact: Dataset erasure can be permanently refused by a phantom research reference after a crash; the user must repair data-service reference state manually.
- Affected contracts/docs: `docs/architecture/cross-database-consistency.md`; `docs/architecture/data-active-active.md`; dataset reference lifecycle contract.
- Dependencies: needs a research-side release tombstone table or a data-service orphan reconciliation path.
- Effort: M

#### Options
A. Add research reference-release tombstones in the research schema and write the release tombstone in the same Postgres transaction as create-cancel/erase; add a reconciler that also detects orphan `research:<id>` references (no live row) and releases them.
B. Persist a create intent/pending reference row before calling data service and have the reconciler finish/release pending intents after restart; move the erase tombstone into the erase transaction.

#### Recommendation
A: it matches the existing run/stage pattern and closes both bootstrapping and erase windows.

#### Verification
Inject a failure between data registration and record creation, and between erase commit and release recording; restart the service; the reconciler must release the reference. Add Postgres reconciliation tests.

#### Links
—

### AUD-2026-12-30-15 — Compute-heavy model/signal routes are unbounded

- Expected invariant: Expensive public/internal compute routes must have a bounded concurrency/memory budget and fail predictably under overload rather than exhausting the process.
- Observed: Model service `compute_model` and bundle compute run `spawn_blocking` per request with no semaphore (`crates/quantrule-model-service/src/routes/compute.rs:33-66`; `crates/quantrule-model-service/src/routes/bundle.rs:114-127`; `routes/elpm.rs:112-139`; `routes/events.rs:107-128`). `load_inputs` downloads the entire dataset object into memory before computing (`routes/inputs.rs:121-144`), and bundle build can materialize gigabytes (`model-service/src/bundle.rs:69-73,142-165`). Strategy service signal compute similarly spawns unbounded blocking work (`crates/quantrule-strategy-service/src/resolve.rs:37-56`) and holds the entire model bundle/readings in memory (`:42-56`). Neither service state has a semaphore; contrast data service's explicit `ingest_gate` (`crates/quantrule-data-service/src/state.rs:96-98,151`). The gateway gives these routes 15-minute deadlines (`route proxy/mod.rs:84-111`), extending the overlap window.
- Root cause: No admission control or concurrency configuration on CPU/memory-heavy HTTP routes.
- Impact: Concurrent authenticated requests (or retries/stage workers) can exhaust CPU, blocking threads, and memory, degrading or killing the service and delaying runs.
- Affected contracts/docs: `docs/architecture/services.md`; observability/alerting capacity; runtime config.
- Dependencies: needs a shared concurrency config/state pattern.
- Effort: M

#### Options
A. Add configurable semaphore permits to model and strategy service state, acquire before loading inputs/computing, and return a stable `503 service.unavailable`/busy error when the limit is reached or queue with a bounded timeout; emit a metric for permits in use.
B. Bound work in the gateway with per-profile/global concurrency limits and have services reject over-budget work; add process-level memory limits.
C. Combine A with streaming dataset/config reads where possible and enforce a smaller dataset memory cap.

#### Recommendation
A (plus the memory accounting in C where practical): it aligns with the existing data-service gate and is locally testable.

#### Verification
Add route tests with a semaphore of 1: two concurrent compute requests produce one completion and one bounded busy/wait result; metrics record saturation. Test that no permit leaks on error/cancel.

#### Links
—

### AUD-2026-12-30-16 — Single-host backup/restore ignores `compose.env` and custom dirs

- Expected invariant: Backup and restore operate on the same stack configuration (env file, secrets dir, PKI dir) as `make up`; restore must bootstrap with the generated credentials.
- Observed: `backup_compose()` runs `(cd root && docker compose "$@")` with no `--env-file`, `QR_SECRETS_DIR`, or `QR_PKI_DIR` (`tools/backup_lib.sh:48-53`). `tools/restore.sh:252,269` uses it for `up postgres minio` and `run db-bootstrap`; `compose.yaml` defaults passwords/paths when env is absent. The Makefile supplies `--env-file "$(abspath $(SECRETS_DIR))/compose.env"` to `make up` (`Makefile:20,53-60`) but runs backup/restore without it (`Makefile:184-189`). `tools/test_backup.sh:126-128` starts its isolated stack with `backup_compose` without generated secrets, so it cannot catch the mismatch. Multi-host wrappers set `COMPOSE_ENV_FILES` (`deploy/multi-host/backup.sh:55-67`), showing the intended pattern.
- Root cause: `backup_compose` only inherits `COMPOSE_PROJECT_NAME` and ignores the repository's env-file convention.
- Impact: On a normal generated-secret `make up` stack, restore may recreate Postgres/MinIO with default credentials/paths and `db-bootstrap` fails with the wrong password; custom `SECRETS_DIR`/`PKI_DIR` are ignored.
- Affected contracts/docs: `docs/config/2026-11-24/backup-restore.md`; `tools/README.md`; Makefile targets.
- Dependencies: none.
- Effort: S

#### Options
A. Make `backup_compose` take/use the resolved env file (`--env-file "${QR_SECRETS_DIR:-$root/secrets}/compose.env"`), export `QR_SECRETS_DIR`/`QR_PKI_DIR`, and pass them from the Makefile backup/restore targets; update `tools/test_backup.sh` to start with generated secrets.
B. Set `COMPOSE_ENV_FILES` to the resolved compose env path and export both dirs in the backup/restore wrappers, mirroring multi-host; add generated-secret coverage to the backup test.

#### Recommendation
A: one shared helper resolves the env file/dirs, and the test exercises the real generated-secret path.

#### Verification
`make up` with random secrets and a custom `SECRETS_DIR`/`PKI_DIR`, create data, `make backup`, `make restore FILE=...`; restore must bootstrap and pass the existing backup verification. Unit/self-test must assert the compose command includes `--env-file` and exports both dirs.

#### Links
—

### AUD-2026-12-30-17 — Two ignored Postgres suites are omitted from the composed tier

- Expected invariant: Every test that only runs against a disposable Postgres database must be executed by the composed/release tier, or the gate must fail because it is unlisted.
- Observed: `tools/postgres_composed.sh:45-66` lists 20 targets. Searching all files with `#[ignore = "needs QR_TEST_DATABASE_URL..."]` yields 23 files; after mapping `conformance/sweep.rs` to its `stage_conformance` target, two suites are unlisted: `crates/quantrule-evidence-service/tests/reconcile_marks.rs:8` and `crates/quantrule-gateway/tests/auth_conformance.rs:421` (the latter has a running memory half and an ignored Postgres half). No other script runs `--ignored` for these targets.
- Root cause: Manually maintained target array drifted from the actual ignored test inventory.
- Impact: Migration 0043 profile-scoped reconcile-mark behavior and the Postgres auth-store conformance suite never run in the fast, composed, or release gates; regressions pass release verification.
- Affected contracts/docs: `docs/workflows/change-scope.md`; `docs/architecture/services.md`; tests tiers ADR.
- Dependencies: none.
- Effort: S

#### Options
A. Add both targets to `tools/postgres_composed.sh` and add a governance/tooling check that derives all ignored-output targets from source and fails if any is absent from the target list.
B. Generate the target list at runtime from the test sources/targets and run every suite requiring `QR_TEST_DATABASE_URL`.

#### Recommendation
A (with B as a longer-term simplification): add the two suites and a drift guard so future omissions fail the gate.

#### Verification
`rg -l '#\\[ignore = "needs QR_TEST_DATABASE_URL' crates` and the target list match; run `tools/postgres_composed.sh` (or inspect its dry run) and confirm both suites execute and pass in the composed tier.

#### Links
—

### AUD-2026-12-30-18 — `tools/secrets.sh --out` accepts unsafe destinations

- Expected invariant: A secret-generation tool refuses empty, root, home, symlink, non-directory, and unmarked non-empty destinations before creating or changing permissions.
- Observed: `tools/secrets.sh` accepts any `--out`, runs `mkdir -p "$out"` and `chmod 700 "$out"` before any validation, and only rejects an unmarked directory when it contains non-compose secret files (`tools/secrets.sh:22-49,68-73`). `--out /` would attempt to chmod `/` and write `/compose.env` plus secret files; `--out "$HOME"` changes home permissions and writes credentials. In contrast `tools/pki.sh:60-87` rejects empty, `/`, `$HOME`, symlink/non-directory, and unmarked destinations and preserves unrelated files. `crates/quantrule-deploy/tests/tooling_safety.rs` tests the pki guards but not secrets destinations.
- Root cause: Destination-safety logic exists only in the PKI script; secrets script lacks an ownership marker and path checks.
- Impact: Operator typo or hostile argument can change permissions on sensitive directories and overwrite/write credential files in arbitrary locations.
- Affected contracts/docs: `tools/README.md`; `docs/config/2026-11-23/secret-files.md`; deployment operator instructions.
- Dependencies: none.
- Effort: S

#### Options
A. Port the `pki.sh` canonical-path guards and marker semantics to `secrets.sh` (dedicated marker, refuse `/`, empty, `$HOME`, symlinks, non-directories, unmarked non-empty dirs; only allow `--force` inside a marked directory), and add self-tests/tooling_safety cases.
B. Extract a shared shell helper for safe dedicated-directory validation used by both scripts and test it once across both.

#### Recommendation
B: one implementation prevents drift; keep the marker file rule so `--force` never touches unrelated files.

#### Verification
Add tests invoking `tools/secrets.sh --out` with empty, `/`, `HOME` (with sentinel file), symlink, file path, and unmarked non-empty directory; all fail without changing permissions/files. A marked directory with `--force` continues to work.

#### Links
—

### AUD-2026-12-30-19 — Private-key checker skips every `pki/` directory

- Expected invariant: Only the ignored repository-root operator PKI directory is skipped; tracked nested directories named `pki` are scanned for committed key material.
- Observed: `SKIP` includes `"pki"` (`crates/quantrule-governance/src/checks/private_keys.rs:13-25`), and `collect()` skips any directory whose basename is in `SKIP` (`:106-120`). `deploy/v3/pki/` is tracked and its README claims the checker stays honest, but scanning never visits it (`git ls-files deploy/v3/pki` returns `README.md`, `ingress.crt`, `ingress-key.pem`).
- Root cause: The local operator `pki/` exclusion is implemented as a basename skip at every depth instead of a root-relative path exclusion.
- Impact: A real `.key`/PEM private key committed under any nested `pki/` directory (including `deploy/v3/pki/`) passes the private-key gate.
- Affected contracts/docs: `deploy/v3/pki/README.md`; `crates/quantrule-governance/src/checks/private_keys.rs`; security contract.
- Dependencies: none.
- Effort: S

#### Options
A. Skip only the root-relative ignored `pki/` path (e.g. `path == root.join("pki")` encountered at depth 0) and continue scanning nested `pki/` dirs; add a regression test with a nested `.key` and a PEM-block file.
B. Remove `pki` from `SKIP` entirely and rely on `.gitignore`/tracked-file inventory; test the local operator directory behavior separately.

#### Recommendation
A: it preserves the operator-local exclusion while making the coverage claim true.

#### Verification
Unit test with a `deploy/v3/pki/fake.key` and a PEM block returns a `private-keys` diagnostic; a root `pki/` directory remains skipped. `cargo test -p quantrule-governance` and `check --all` pass with the tracked fake fixture.

#### Links
—

### AUD-2026-12-30-20 — Release workflow does not verify release-note evidence fields

- Expected invariant: Before publishing a release, the resolved tag commit and built image digest must match the release note's `- Commit:` and `- Image digest:` fields; evidence artifact names must use the resolved commit.
- Observed: `release.yml` gate job verifies annotated tag, main ancestry, and note existence (`:87-125`) but never runs `qr-governance check --all` or the release note checker. The publish job copies the note into the body and appends the built digest (`:585-648`) without checking the note's commit/digest lines. `crates/quantrule-governance/src/checks/releases/mod.rs:133-170` compares `- Commit:` only when `tag_commit()` resolves the tag (`:230-244`); normal main CI ran before the tag existed, and release.yml never re-runs it. `supply_chain.rs:40-55` validates only digest syntax. The image job output names evidence `release-evidence-${{ github.sha }}` (`release.yml:164`), which on manual recovery is the dispatch ref SHA, not the resolved tag commit (`steps.commit.outputs.sha`, `:127-129`).
- Root cause: Release-time checks rely on pre-tag CI and syntax checks; the release digest is discovered only after publishing and is never compared with the note.
- Impact: A stale or incorrect commit/digest in a release note can be published as release evidence; manual recovery attaches evidence under the wrong commit name.
- Affected contracts/docs: `docs/releases/README.md`; `docs/workflows/release-operations.md`; `crates/quantrule-governance/src/checks/releases/*`.
- Dependencies: Rust toolchain or a small prebuilt governance binary in the release gate; or jq checks equivalent to the note checker.
- Effort: M

#### Options
A. Run `qr-governance check --all` (or a dedicated note checker) in the release gate/publish jobs with the resolved tag, and fail if note `- Tag:`, `- Commit:`, or `- Image digest:` disagree with `git rev-parse "$tag^{commit}"` and the built image digest before `gh release create`; use `needs.gate.outputs.commit` for evidence/local image names.
B. Add a pre-release staging step that writes/verifies commit and digest into the note and workflow outputs, then have publish consume that verified record; keep equivalent checks in CI for tag pushes.

#### Recommendation
A: it closes the verification gap at the point of publication and fixes evidence naming.

#### Verification
Workflow/unit tests with a mismatched note commit and mismatched note digest must fail before publish; a matching note and tag passes. Manual-recovery dispatch evidence name equals resolved tag commit.

#### Links
—

### AUD-2026-12-30-21 — Parity/conformance tests do not exercise rendered or populated behavior

- Expected invariant: A parity test must actually render populated fixtures and assert the user-visible behavior it claims to prove; cover coverage claims in AGENTS section 4.
- Observed: `contractBinding.test.ts:39-49` only searches the Svelte source text for `data-testid="<id>"`; it does not render the component. `clientParity.test.ts:541-623` stubs every response with `{}` and checks only method/path/query/body; it never decodes typed responses or exercises rendered states. `palette.e2e.ts:50-56` is named “restores focus to the page” but does not assert `document.activeElement`. `visual.e2e.ts:127-164` runs accessibility/layout checks only against `emptyBackend` routes returning empty lists/zero counts, so populated tables, controls, and errors are not covered. Findings 09-12 are concrete defects this gap allowed to remain green.
- Root cause: Conformance tests were written as source/route presence checks rather than behavior tests; e2e accessibility/visual checks use only the empty screen.
- Impact: The repository's claimed client-parity and accessibility gates can pass while strategy labels, focus management, populated screens, and typed responses are broken.
- Affected contracts/docs: `docs/architecture/client-conformance.md`; `docs/workflows/change-scope.md`; AGENTS section 4 coverage claims.
- Dependencies: populated fixtures exist in `apps/web/src/lib/clientParityFixture.ts` and e2e fixtures; need to reuse them.
- Effort: M

#### Options
A. Strengthen the tests: render components in DOM tests or assert via Playwright with populated fixtures, assert `activeElement` for focus behavior, make the parity harness return fixture-shaped responses, and add accessibility/visual checks on at least one populated screen per group.
B. Add a contract-level test that drives each browser data module against typed fixture responses (not `{}`), plus focused e2e checks for the known focus/labels/empty-state cases; narrow the docs' claim until coverage catches up if any area remains untested.

#### Recommendation
A: the fixture already exists; use it across contract binding, parity, palette, and visual/accessibility checks.

#### Verification
Each new test fails on the corresponding finding before the fix (e.g., state label unknown, focus body, empty-vs-populated screen) and passes after. Run `bun test` and the relevant Playwright projects.

#### Links
—

### AUD-2026-12-30-22 — Model contract role mismatch for events 39 and 40

- Expected invariant: The model contract, registry, and runtime role agree for every event; an event documented as `signal` can satisfy a strategy's required signal entry.
- Observed: `docs/model/2027-01-02/volume-profile-fibonacci.md:138-139` labels `signal.profile_skew` (39) and `signal.profile_concentration` (40) “signal”. The registry says both are `context` (`jq -r '.events[] | select(.code==39 or .code==40) | [.id,.code,.role]|@tsv' docs/registry/indicators.json` -> `signal.profile_skew 39 context`, `signal.profile_concentration 40 context`); `docs/registry/indicators.md:142-143` agrees with the registry. The same role text appears in the 2026-12-30, 2026-12-31, and 2027-01-01 edition files.
- Root cause: Prose event table used the event type (`signal`, because event type 3 is Signal) in the role column; the registry's role is `context`.
- Impact: Strategy authors reading the model contract may expect these context events to satisfy the mandatory signal entry condition and produce packs that are rejected or mis-specified.
- Affected contracts/docs: all `docs/model/*/volume-profile-fibonacci.md` editions; registry docs; strategy language docs.
- Dependencies: if the role should change, registry contracts/code/claims/tests must change together (larger change).
- Effort: S

#### Options
A. Correct the current edition and add dated correction notes to the earlier edition files so the role says `context` consistently with the registry; add a model-contract/registry role check or test.
B. If `signal` is the intended role, change the registry role, code/data metadata, claims, validation, generated labels, and model/strategy tests; treat this as a model change with Quant validation.

#### Recommendation
A: registry and runtime currently enforce `context`; fix the prose.

#### Verification
`jq` role query matches every event row in the current model contract; `cargo run -p quantrule-governance -- check --all`; strategy validation tests for context-only events remain passing.

#### Links
—

### AUD-2026-12-30-23 — Strategy source-code range documentation is stale

- Expected invariant: Strategy documentation states the actual registered-source contract and current range; authors are not told valid sources are out of bounds.
- Observed: `docs/config/2026-11-06/strategy-config.md:114` says source is `1..=57`; `:130` says “currently up to 60”. The registry has active event sources up to 93 and registered source codes up to 94 (`jq -r '[.events[]|select(.status=="active")|([.source]+(.sources//[]))[]]|max' docs/registry/indicators.json` -> 93; `jq -r '.codes.sources|keys|map(tonumber)|max' ...` -> 94). `crates/quantrule-backtest/src/strategy/registry.rs:208-266,297-312` resolves registered source identities rather than enforcing a fixed cap.
- Root cause: Hard-coded numeric ranges were not updated as registry sources grew; two passages in the same file disagree.
- Impact: Valid registered sources above 60 are documented as invalid; reviewers/agents may reject valid strategies or misunderstand the parser's registry-driven rule.
- Affected contracts/docs: `docs/config/2026-11-06/strategy-config.md`; registry README; strategy parser docs.
- Dependencies: none.
- Effort: S

#### Options
A. Replace both hard-coded ranges with “any registered source code; current registry maximum 94 (active maximum 93)” and add a governance check or generated token that keeps the number current.
B. Enforce a real cap of 60 in the registry/parser and retire or renumber current sources above 60 so code matches docs (model change requiring Quant validation).

#### Recommendation
A: parser behavior is already registry-driven and current sources must remain valid.

#### Verification
Re-run both `jq` queries; `cargo test -p quantrule-backtest strategy::registry` and a strategy parser test using source 93/94 pass; docs no longer contain `1..=57` or `up to 60`.

#### Links
—

### AUD-2026-12-30-24 — Metric contract definitions disagree with statistics implementation

- Expected invariant: Every published metric definition/formula describes the exact computation, and generated client docs/manual agree.
- Observed: `contracts/client-surface.json:21524-21565` defines all four Monte Carlo metrics as “5000 seeded trade-order reshuffles”; the text is generated into `crates/quantrule-shell/src/command/generated.rs:4179-4182` (and the chart description at `:4236`). The implementation samples returns with replacement (`crates/quantrule-research/src/analysis/statistics.rs:50-81`), and the manual already says “bootstrap resamples (with replacement)” (`docs/manual/21-metric-dictionary.md:197-200`). Separately, the manual defines `bootstrap_p_value` as the raw share of bootstrap means <= 0 (`:191`), while `statistics.rs:41-42` and `crates/quantrule-research/src/stats.rs:94-95` return `(count + 1)/(resamples + 1)`.
- Root cause: Contract prose was written from an intended permutation/raw-share definition while the implementation uses bootstrap sampling and add-one smoothing (or the reverse for p-value).
- Impact: Users and reviewers interpret the metrics as a different statistic than computed; findings/reports can be misdescribed even though deterministic computations run.
- Affected contracts/docs: `contracts/client-surface.json`; generated Rust/TypeScript tables; `docs/manual/21-metric-dictionary.md`; `crates/quantrule-research/src/stats.rs` docs.
- Dependencies: regenerate contract clients after changing contract text.
- Effort: S

#### Options
A. Define Monte Carlo as seeded bootstrap resampling with replacement and document the add-one p-value convention in the contract/manual/generated tables; keep implementation unchanged, regenerate clients, and add deterministic edge tests (all-positive/all-negative).
B. Keep the contract's trade-order reshuffle/raw share definitions and change `monte_carlo` to a seeded permutation and `bootstrap_p_value` to raw count/resamples (updating manual/stat tests accordingly).

#### Recommendation
A: the manual already documents the bootstrap behavior, and add-one smoothing is a deliberate finite-sample convention; align the contract and generated text with it.

#### Verification
`cargo run -p quantrule-governance -- check --checker contract` (and contract generate/regenerate if needed); tests assert the exact documented values for an all-positive sample; `docs/manual/21-metric-dictionary.md` and generated shell/web specs no longer say “reshuffles”.

#### Links
—

### AUD-2026-12-30-25 — Current-status model documents have stale counts and false test claims

- Expected invariant: Documents marked `Current` state the current registry counts and accurately describe test assertions, or are marked historical.
- Observed: `docs/model/2026-12-17/claim-contract.md:4` is `Status: Current` but `:8` says active records are “87 indicator, 174 event, 448 claim”. `docs/model/2026-12-17/multi-model-contracts.md:4` is `Current`, and `:176-177` says tests assert ownership completeness for “87 indicators, 174 active events”. Actual counts from `docs/registry/contracts.json` are 88 indicators, 187 events, 464 claims; `crates/quantrule-model/src/portfolio/tests.rs:58,68` assert 88 and 187. `docs/model/README.md:16-17` lists both documents as `Current`.
- Root cause: Registry grew (new indicator/events/claims) after the 2026-12-17 documents; counts were hand-written and not regenerated or checked.
- Impact: Current-status documentation misstates the model contract and what the tests prove, undermining audit traceability and model-change review.
- Affected contracts/docs: `docs/model/2026-12-17/claim-contract.md`; `docs/model/2026-12-17/multi-model-contracts.md`; `docs/model/README.md`; registry counts.
- Dependencies: none.
- Effort: S

#### Options
A. Update the counts to 88/187/464 and describe the actual test assertions (or reference a generated count query), and add a governance check that compares hand-written current counts with `contracts.json`.
B. Mark both 2026-12-17 documents as historical snapshots in `docs/model/README.md` and link to the current model/registry contract, while still correcting the false test description.

#### Recommendation
A: the documents are referenced as current contracts and are still normative; keep them accurate and add a drift guard.

#### Verification
`jq '{indicators:(.indicators|length),events:(.events|length),claims:(.claims|length)}' docs/registry/contracts.json` -> `88/187/464`; `cargo test -p quantrule-model portfolio`; grep confirms no stale counts in current-marked docs.

#### Links
—

### AUD-2026-12-30-26 — “One call, with named exceptions” lists are incomplete

- Expected invariant: Architecture/README statements about shell request behavior must list every command that makes more than one gateway call.
- Observed: `README.md:283-285`, `docs/architecture/command-surface-reference.md:18-20,34-36`, `docs/architecture/stage-surface.md:112`, and `docs/architecture/README.md:57` name only `run fetch`, `stage fetch`, `stage explain`, and `stage events`. However `simulation chart` makes two sequential GETs (`/series` at `crates/quantrule-shell/src/command/dispatch/simulation.rs:160-165`, then `/chart.svg` at `:176-184`) and `auth whoami` makes two sequential GETs (`/auth/session` at `crates/quantrule-shell/src/command/auth_commands.rs:188-190`, then `/auth/status` at `:192-194`). Both commands have two ops in `contracts/client-surface.json`.
- Root cause: Manual exception lists were not kept in sync with new commands; no test enforces the “one call” rule against actual request counts.
- Impact: Documented latency, partial-failure, and gateway-load assumptions are wrong; operators/agents cannot reason about multi-request commands.
- Affected contracts/docs: `README.md`; `docs/architecture/command-surface-reference.md`; `docs/architecture/stage-surface.md`; `docs/architecture/README.md`.
- Dependencies: none.
- Effort: S

#### Options
A. Add `simulation chart` and `auth whoami` to every exception list (or replace the lists with a link/query to the contract), clarify that route-selecting commands still make one call, and add a shell/contract test that flags any multi-request command not documented.
B. Combine each pair into one gateway route (e.g., chart response carrying SVG, combined whoami payload) so the one-call rule remains literal; update handlers, contract, and docs.

#### Recommendation
A: the calls are stateful/derived composition; documenting the named exceptions and enforcing completeness is lower risk than new endpoints.

#### Verification
Update the four docs; add a test counting requests for each shell command against an HTTP fake and comparing with a declared exception list; `cargo test -p quantrule-shell` passes.

#### Links
—

### AUD-2026-12-30-27 — `bash -n` coverage omits many shell scripts

- Expected invariant: The gate's shell-syntax check covers every tracked shell script (with `sh -n` for POSIX scripts), matching the change-scope claim.
- Observed: `tools/tooling-checks.sh:24-28` checks only `project-sync.sh`, `tools/*.sh`, `tools/accounts/*.sh`, `deploy/v3/*.sh`, and `deploy/v3/dr/*.sh`. `docs/workflows/change-scope.md:98-101` claims “`bash -n` over the tooling and deploy shell scripts”. Untracked-by-check files include `deploy/multi-host/{backup,restore,test}.sh`, `deploy/pki/init.sh`, `deploy/postgres/bootstrap.sh`, `deploy/v3/chaos/*.sh`, `deploy/v3/images/**/*.sh`, `deploy/v3/lab/*.sh`, `docker/entrypoint.sh`, `docker/check-no-python.sh`, and `tools/course/build_pdfs.sh`; generated expected fixture scripts are also not checked. `docker/*.sh` are POSIX `sh` and need `sh -n`.
- Root cause: The check uses fixed directory globs instead of the tracked file inventory and has no self-test for omitted paths.
- Impact: A syntax error in image startup, multi-host recovery, PKI init, lab, or build tooling passes local gate and CI and only fails at deploy/runtime.
- Affected contracts/docs: `docs/workflows/change-scope.md`; `tools/tooling-checks.sh`; CI tooling job.
- Dependencies: none.
- Effort: S

#### Options
A. Iterate `git ls-files '*.sh'`, run `bash -n` for bash scripts and `sh -n` for `docker/*.sh`/known POSIX scripts (or detect shebang); exclude only generated fixture expectations if intentionally not syntax-checked, and document that.
B. Keep an explicit complete list plus a self-test that a deliberately broken nested script fails `tooling-checks.sh`.

#### Recommendation
A: deriving from tracked files cannot drift; shebang detection handles POSIX scripts cleanly.

#### Verification
Add a temporary nested `tools/bad.sh` with a syntax error (or unit fixture) and confirm `tools/tooling-checks.sh` fails; all currently tracked scripts pass `bash -n`/`sh -n`.

#### Links
—

### AUD-2026-12-30-28 — Single-model manifest verification omits `model_version`

- Expected invariant: Both single-model and multi-model model artifact verification reject a manifest whose `model_version` disagrees with the run record.
- Observed: Multi-model `verify_model_manifest` calls `verify_manifest` and then checks `manifest.model_version != model_id` (`crates/quantrule-backtest-service/src/backtest/model_input.rs:170-181`). Single-model `verify_manifest` checks schema, data version, config id, and config hash only (`:147-167`). The stage model executor similarly checks schema/data/config/artifacts but not `manifest.model_version`/`record.provenance.model_version` (`crates/quantrule-backtest-service/src/stage/model.rs:87-137`). The stage test at `:439-447` truthfully asserts the fixture manifest equals the record, not that a mismatch is rejected.
- Root cause: Model-version check was added only to the multi-model path; single-model verification was not updated.
- Impact: A corrupted or tampered single-model manifest with a wrong model identity is accepted by stage/run verification; inconsistency between reuse paths remains.
- Affected contracts/docs: Model bundle manifest contract; `docs/architecture/stage-surface.md`.
- Dependencies: none.
- Effort: S

#### Options
A. Add `manifest.model_version == record.model_version` (or `record.provenance.model_version`) to both single-model verifiers and mutation tests for each; ensure provenance's own model version is also compared if present.
B. Centralize model manifest verification in one shared function used by all paths, with model version including model selection IDs.

#### Recommendation
A/B: implement one shared verifier so single and multi paths cannot drift; at minimum add the check and tests.

#### Verification
Mutating `manifest.model_version` causes stage and run verification to fail; matching manifest passes.

#### Links
—

### AUD-2026-12-30-29 — `BundleManifest::load` rejects valid bundles

- Expected invariant: A valid backtest bundle written by `manifest_bytes`/model provenance loads successfully; tampered provenance still fails.
- Observed: `BundleManifest::load` reads the manifest's `config_id` (the full run config hash, written at `crates/quantrule-app/src/stages/backtest/manifest.rs:89-100`) and requires every non-strategy stage provenance field `config_id` to equal it (`crates/quantrule-app/src/artifact/backtest.rs:317-337`). For the model stage it uses `config_hash`, which the model bundle writes as `config.model_input_hash` (`crates/quantrule-app/src/artifact/model_bundle/bundle.rs:372-382`), not the full config hash. Therefore a valid bundle's model stage compares unequal and `BundleManifest::load` returns an error. No current workspace caller was found by `rg`, so the defect is latent in the public app API.
- Root cause: Stage-specific config identity semantics were flattened into one comparison; model `config_hash` means model-input hash, while manifest `config_id` means full config hash.
- Impact: Any future or external caller of the public loader cannot load a valid bundle; latent API bug.
- Affected contracts/docs: `docs/config/2026-11-06/engine-artifacts.md`; `crates/quantrule-app/src/artifact/backtest.rs`.
- Dependencies: none.
- Effort: S

#### Options
A. Compare the model provenance `config_hash` against a recorded model-input hash (add it to the manifest or recompute from the bundle), while comparing strategy/execution/portfolio `config_id` against the manifest `config_id`; add a round-trip test that writes a bundle and loads it with `BundleManifest::load`.
B. If the manifest should carry one identity for all stages, write the full config hash into model provenance as a separate field and verify that; keep `config_hash` as model-input hash.

#### Recommendation
A: add the model-input hash (or model config identity fields) to the manifest and verify each stage against its own declared identity.

#### Verification
Test writing a valid backtest bundle and loading it via `BundleManifest::load` succeeds; tampering with model provenance hash/config fails.

#### Links
—

### AUD-2026-12-30-30 — RFC 3339 validator can panic on multibyte input

- Expected invariant: Library/route validation returns a structured error for any string, never panics on invalid UTF-8 boundaries.
- Observed: `parse_rfc3339_utc` checks `value.as_bytes().len() == 20`, byte 10 is `T`, byte 19 is `Z`, then slices `value[11..13]`, `value[14..16]`, `value[17..19]` without verifying ASCII/alphanumeric boundaries (`crates/quantrule-evidence-service/src/governance/validate.rs:228-251`). A 20-byte string such as `2026-01-01T1é23456Z` has a non-char-boundary at byte 13 and panics when sliced. `append_experiment` calls `validate_experiment` on request JSON (`crates/quantrule-evidence-service/src/routes/governance.rs:180-193`, route registered at `:568-570`).
- Root cause: Byte-length check reused as character-index slice guard; `str` indexing is unchecked on byte boundaries.
- Impact: An authenticated request can trigger a handler panic (connection abort/500, noisy logs) instead of a stable `research.invalid` response; violates no-panic library rule.
- Affected contracts/docs: `crates/quantrule-evidence-service/src/governance/validate.rs`; governance experiment route contract.
- Dependencies: none.
- Effort: S

#### Options
A. Parse timestamp fields with `str::get(range)`/`bytes()` after validating all expected positions are ASCII digits and separators, returning `GovernanceError` on mismatch; add multibyte and boundary tests.
B. Use a small strict parser over bytes that checks digits/separators first and constructs hour/minute/second from ASCII bytes; no slicing at non-ASCII boundaries.

#### Recommendation
A: minimal change; make all slices checked and tests cover multibyte characters at every slice boundary.

#### Verification
Route test posting `{"preregistered_at":"2026-01-01T1é23456Z",...}` returns `400`/`research.invalid` without panic; unit tests for non-ASCII at each position and valid timestamps.

#### Links
—

### AUD-2026-12-30-31 — `--plain` alters raw SVG stdout

- Expected invariant: `simulation chart --stdout` emits the server's SVG bytes unchanged; `--plain` ASCII transformation applies to human text output, not binary/document payloads.
- Observed: `dispatch::execute` wraps stdout in `AsciiWriter` whenever `--plain` is set and not `--json`, except for `writes_raw_pdf_stdout` (only `run export --format pdf` with no `--out`) (`crates/quantrule-shell/src/command/dispatch/mod.rs:55-63,115-125`). `simulation chart --stdout` writes `response.body` directly (`crates/quantrule-shell/src/command/dispatch/simulation.rs:184-188`), and the SVG contains non-ASCII text such as `·` (`crates/quantrule-simulation/src/svg.rs:326-334`). `AsciiWriter` maps `·` to `.` and other non-ASCII to `?` (`crates/quantrule-shell/src/output/ascii.rs:22-65`). The existing stdout test runs without `--plain` (`crates/quantrule-shell/tests/cases/simulation.rs:359-367`).
- Root cause: Raw-payload exemption list covers PDF only, not SVG `--stdout`.
- Impact: A documented global flag silently corrupts exported SVG bytes and can make golden/client comparisons differ.
- Affected contracts/docs: `docs/manual/09-command-reference.md` (`simulation chart`); `docs/manual/22-cli-visual-guide.md` `--plain` behavior.
- Dependencies: none.
- Effort: S

#### Options
A. Extend the raw-output exemption to `Command::SimulationChart { stdout: true, .. }` (and any future binary/stdout export), and add a test that `--plain` equals the server bytes.
B. Treat `--plain` as a no-op for all document/image payloads and apply it only to renderers' human text; document the rule.

#### Recommendation
A/B: raw payloads must never pass through the text transliterator; add test coverage for `--plain`.

#### Verification
Test `simulation chart --stdout --plain` output equals the HTTP fixture SVG byte-for-byte and contains `·`; existing human-output `--plain` tests still pass.

#### Links
—

### AUD-2026-12-30-32 — Duplicate DOM ids in artifact action buttons

- Expected invariant: All DOM ids are unique and each `aria-describedby` refers to its own description.
- Observed: `ActionButton` uses `id="action-reason-${action}"` for its hidden description and `aria-describedby` pointing to it (`apps/web/src/lib/ActionButton.svelte:58-65`). The stage artifact actions render one `ActionButton action="fetch"` per artifact file (`apps/web/src/lib/StagePanel.svelte:209-217`), producing multiple `action-reason-fetch` ids and ambiguous described-by targets.
- Root cause: Description id is derived only from the action name, not the button/record identity.
- Impact: Assistive technologies may read the wrong description; duplicate ids are invalid HTML and break accessibility tests that look up ids.
- Affected contracts/docs: `docs/design.md` accessibility; component tests/e2e.
- Dependencies: none.
- Effort: S

#### Options
A. Accept a unique id/record key (or use Svelte `$props.id()`/record id) in `ActionButton` for the description id; ensure each caller supplies uniqueness; add a DOM duplicate-id assertion to the accessibility e2e test.
B. Render description with `aria-describedby` not needed (use `title`/visible text) if multiple actions share identical explanation; remove duplicate ids.

#### Recommendation
A: preserve accessible descriptions while making ids unique per rendered instance.

#### Verification
Playwright test loads a bundle with multiple artifacts, asserts `document.querySelectorAll('[id]')` has no duplicates, and each `[aria-describedby]` resolves to a non-empty description.

#### Links
—

### AUD-2026-12-30-33 — Simulation display controls diverge from shell validation

- Expected invariant: Browser controls enforce the same option ranges/integer semantics as the shell contract and server; invalid input is rejected with a message rather than silently altered.
- Observed: `SimulationChartWindowControls.svelte` only checks `Number.isFinite`, truncates fractional input with `Math.trunc`, clamps candles, and allows context through `Math.max(0, ...)` without the 10,000 cap (`apps/web/src/lib/SimulationChartWindowControls.svelte:38-51`; input has `max=10000` at `:67-76` but function does not enforce it). The server silently clamps context to 10,000 and candles to window (`crates/quantrule-simulation-service/src/research.rs:328-345`). The shell parser rejects non-integer candles/context and context >10,000 (`crates/quantrule-shell/src/command/parse/simulation.rs:82-87,116-119`).
- Root cause: Browser validation was reimplemented locally rather than reading the generated option constraints/using shared validation.
- Impact: The same inputs behave differently across clients; browser users can submit out-of-contract numbers without an error while shell returns usage errors.
- Affected contracts/docs: `contracts/client-surface.json` `simulation series/chart` options; `docs/design.md` parity.
- Dependencies: none.
- Effort: S

#### Options
A. Apply the generated min/max/integer rules in the browser and show a validation error for non-integers/out-of-range values, matching shell; add unit/e2e tests for boundary values.
B. Relax the shell parser to truncate/clamp like the browser and server; document the shared semantics.

#### Recommendation
A: the contract declares integer/bounds, so both clients should reject invalid input consistently.

#### Verification
Unit tests for fractional, negative, >10,000, and valid boundaries in browser and shell; Playwright applies invalid input and asserts error without a request.

#### Links
—

### AUD-2026-12-30-34 — Local download/chart writes are non-atomic

- Expected invariant: A failed or interrupted local write leaves no partial destination; verified downloads and document exports use the existing atomic part/rename pattern.
- Observed: `write_verified` validates digest then calls `fs::write(file, body)` directly (`crates/quantrule-shell/src/command/artifact_commands.rs:284-305`); `simulation chart --out` calls `std::fs::write(out, &response.body)` directly (`crates/quantrule-shell/src/command/dispatch/simulation.rs:195-200`). In contrast document export writes a sibling `.part-*` file then renames (`crates/quantrule-shell/src/command/document_export.rs:255-290`), and verified artifact downloads use `PartFile` + rename (`crates/quantrule-shell/src/client.rs:244-279`).
- Root cause: Two write paths did not adopt the shared atomic-write helper.
- Impact: Disk-full, crash, or interrupt can leave truncated files at the target path, which may later be treated as a valid download/existing export.
- Affected contracts/docs: Shell local-file behavior; `docs/architecture/command-surface-reference.md` local paths.
- Dependencies: none.
- Effort: S

#### Options
A. Route both paths through the existing atomic write helper (`part` in target directory, write/flush, rename; remove on error) and add fault-injection tests that assert no destination exists on failure.
B. Have the verified download path use the streaming `Client::download` atomic path for bodies with known digest/size, and use atomic write for simulation charts.

#### Recommendation
A: one tested helper prevents future non-atomic writes.

#### Verification
Unit tests with a failing writer/permission error show no destination file left; successful writes produce exact bytes atomically.

#### Links
—

### AUD-2026-12-30-35 — Masthead sign-out does not clear remembered active profile

- Expected invariant: Both sign-out controls clear the same client state (auth, profile rows, remembered active profile/localStorage) before returning to login.
- Observed: `AccountPanel.signOut` calls `clearProfiles()` and `clearProfileScope()` (`apps/web/src/lib/AccountPanel.svelte:244-257`). `App.svelte` masthead `signOut` calls `clearAuth()` and `clearProfileScope()` (`apps/web/src/App.svelte:118-130`) but not `clearProfiles()`. `clearProfileScope()` calls `resetProfiles()`, which clears rows but keeps `active` and localStorage (`apps/web/src/lib/profileScope.svelte.ts:37-48`; `apps/web/src/lib/profiles.svelte.ts:110-146`). Only `clear()` resets active to `default` and removes storage (`profiles.svelte.ts:136-146`).
- Root cause: Two sign-out implementations diverged; profile scope reset intentionally keeps active id for profile switching.
- Impact: After masthead sign-out, a stale active profile id/preference remains in memory/localStorage across sign-in; state differs depending on which sign-out button was used.
- Affected contracts/docs: `docs/architecture/client.md` profile/session behavior; auth e2e.
- Dependencies: none.
- Effort: S

#### Options
A. Have the masthead call `clearProfiles()` too (or move a shared `signOutAndClearClientState()` into the auth/profile scope module) and add an e2e assertion that both sign-out paths clear storage/active id.
B. Make `clearProfileScope()` accept/normalize a logout mode that also calls `clearProfiles()`; use it from both call sites.

#### Recommendation
A: one shared cleanup function prevents divergence.

#### Verification
Playwright test signs in, selects a non-default profile, signs out via masthead and account panel, and asserts `localStorage` remembered profile is gone and next sign-in starts from default.

#### Links
—

### AUD-2026-12-30-36 — AI-log checker accepts missing/broken logs when text contains `AI log:`

- Expected invariant: Every execution plan with a same-date AI-log requirement must link to an existing log file under `docs/ai-transparency-log/`; a placeholder/broken link is a finding.
- Observed: `execution_plans.rs:88-95` suppresses the missing-log diagnostic whenever the plan text contains `"AI log:"`, regardless of whether a log path resolves or exists. `ai_log_path` returns `Some(...)` for a path extracted from the line even if the file does not exist (`:328-341`). Content checks only run if the log file exists and only look for lowercase keyword substrings (`:97-127`).
- Root cause: The “no recorded link” check is a substring test, and the link resolver does not verify existence as a requirement.
- Impact: A plan with `- AI log: missing.md` or `AI log: none` passes the gate without an AI log; weak keyword-stuffed logs satisfy content checks.
- Affected contracts/docs: `docs/workflows/execution-plan.md`; `AGENTS.md` section 6.
- Dependencies: none.
- Effort: S

#### Options
A. Require the resolved AI-log path to be an existing file under `docs/ai-transparency-log/` for every plan at/after the baseline; reject missing/out-of-tree links, and validate required headings/fields structurally; add tests for missing, broken, and keyword-only logs.
B. Keep substring acceptance only for explicit human-written exemptions recorded in a checked-in allowlist; all other plans require an existing log.

#### Recommendation
A: no silent exemption should pass the structural gate.

#### Verification
Add governance unit tests: plan with broken `AI log:` link fails; plan with missing log fails; valid log with required sections passes; keyword-only log fails.

#### Links
—

### AUD-2026-12-30-37 — Markdown link checker is too permissive

- Expected invariant: Every relative Markdown link resolves inside the repository; reference-style links are checked; all relevant Markdown trees are covered.
- Observed: `links.rs:9` excludes any directory named `data` at every depth; `:118-133` only extracts inline `](...)` targets and ignores reference definitions/uses such as `[id]: path.md` / `[text][id]`; `resolve()` joins `source.parent().join(target)` without ensuring the result stays under `root` (`:182-198`), and `:42` only tests `.exists()`. A link to an existing path outside the repository (e.g., `../../../../etc/hosts`) is accepted. `docs/README.md` and workflow docs may contain reference-style links that are silently unchecked.
- Root cause: Minimal inline-link parser and path join without containment check; broad excluded-name list.
- Impact: Broken reference links and escaping paths pass `check --all`; Markdown under nested `data/` dirs is never checked.
- Affected contracts/docs: `crates/quantrule-governance/src/checks/links.rs`; docs governance.
- Dependencies: none.
- Effort: S

#### Options
A. Canonicalize resolved paths (including normalization) and reject anything not `starts_with(root)`; parse reference definitions and reference uses/images; restrict exclusions to specific ignored paths (not every `data` basename); add unit fixtures for all cases.
B. Use a small Markdown link extractor (or scan both inline and reference syntax) and a shared path containment helper; test escaping/nested/reference cases.

#### Recommendation
A/B: harden the existing checker and keep fast unit tests around each edge.

#### Verification
Governance unit tests: escaping link to an existing outside file fails; reference-style broken link fails; a broken link in a nested `data/` dir fails; valid links pass.

#### Links
—

### AUD-2026-12-30-38 — `tools/test_tiers.sh --preview` is not implemented

- Expected invariant: The command documented by the accepted five-test-tiers ADR lists the five tiers without Docker and exits 0.
- Observed: `docs/adr/2026-12-03/five-test-tiers.md:57` states “`tools/test_tiers.sh --preview` lists the five tiers without Docker.” `tools/test_tiers.sh:20-42` accepts only `fast|parity|composed|multi-host|ha`; ran `bash tools/test_tiers.sh --preview` -> prints usage and exits 2. `crates/quantrule-deploy/tests/preview_flag.rs` omits `test_tiers.sh` from its preview-tool list.
- Root cause: Script evolved without the documented preview branch; preview test list was not updated.
- Impact: Documented operator/agent preview command fails; ADR verification claim cannot pass.
- Affected contracts/docs: `docs/adr/2026-12-03/five-test-tiers.md`; `tools/test_tiers.sh`; `docs/workflows/change-scope.md`.
- Dependencies: none.
- Effort: S

#### Options
A. Add a Docker-free `--preview` branch that prints the five tiers and commands before dispatch; add `test_tiers.sh` to `PREVIEW_TOOLS`/tests.
B. If preview was intentionally removed, amend the ADR and docs to remove the claim and document the replacement.

#### Recommendation
A: preview is useful for operators/agents and the ADR explicitly promises it.

#### Verification
`bash tools/test_tiers.sh --preview` exits 0 and lists all five tiers without Docker; preview-flag test includes the script.

#### Links
—

### AUD-2026-12-30-39 — `pki.sh` readiness check omits generated CA certs and mishandles spaced paths

- Expected invariant: A PKI directory is reported ready only when every file needed by deployed services exists; paths with whitespace are handled safely.
- Observed: `required` lists `ca.crt`, CA keys, service leaf certs/keys, and `minio/CAs/ca.crt` only (`tools/pki.sh:89`). It omits `ca/root.crt` and `ca/intermediate.crt` (`:116-117,133`), `postgres/ca.crt` (`:180`), `etcd/ca.crt` (`:190`), and `rabbitmq/ca.crt` (`:194`). The loop `for path in $required` is unquoted (`:92`), so an output path containing spaces splits into fragments and appears missing; non-force mode then regenerates the PKI.
- Root cause: Required-file list was hand-maintained and string-expanded in a shell variable.
- Impact: Deleting a CA copy can leave `pki.sh` reporting “ready” while deployment later fails; spaced paths cause unnecessary regeneration and potential key overwrite behavior.
- Affected contracts/docs: `tools/README.md`; `tools/pki.sh`; deploy PKI contract.
- Dependencies: none.
- Effort: S

#### Options
A. Store required relative paths in an array, quote every path, include every generated cert/CA copy, and add tests removing one CA certificate and using a spaced output directory.
B. Generate the required list from the script's output/creation steps in one place and use a loop over array entries with `[ -f "$out/$rel" ]`.

#### Recommendation
A/B: single quoted array plus regression tests.

#### Verification
Test deletes `postgres/ca.crt` and expects a missing/regeneration path, not “ready”; `--out` with a space succeeds without spurious missing files.

#### Links
—

### AUD-2026-12-30-40 — Remediation issue template lacks YAML front matter

- Expected invariant: Every file in `.github/ISSUE_TEMPLATE/` carries valid GitHub front matter (`name`, `about`, `title`, `labels`, `assignees`) and the claims checker enforces it.
- Observed: `.github/ISSUE_TEMPLATE/remediation.md:1` begins `Goal:`; all other issue templates begin `---` front matter. `crates/quantrule-governance/src/checks/claims.rs:20-45,78-104` only checks the file contains `Claim type:` and all four claim type names; it does not check front matter or template metadata.
- Root cause: New template copied the body without front matter; claims checker only validates claim text.
- Impact: GitHub may not present the remediation template as a selectable issue template; metadata drift is not caught by the gate.
- Affected contracts/docs: `.github/ISSUE_TEMPLATE/remediation.md`; `AGENTS.md` audit remediation workflow.
- Dependencies: none.
- Effort: S

#### Options
A. Add standard front matter to `remediation.md`; extend `claims.rs` to require front matter and required template fields for every `.github/ISSUE_TEMPLATE/*.md`, with a missing-front-matter fixture test.
B. If non-front-matter templates are intentionally allowed, document that and make the gate skip/validate them consistently; still add the front matter to make the template selectable.

#### Recommendation
A: match existing templates and enforce it.

#### Verification
`head -1 .github/ISSUE_TEMPLATE/remediation.md` is `---`; `cargo test -p quantrule-governance` includes a missing-front-matter failure case; `check --all` passes.

#### Links
—

### AUD-2026-12-30-41 — Make/soak/remote targets bypass shared env and custom dirs

- Expected invariant: All operator targets that touch the Compose stack use the same env file and `QR_SECRETS_DIR`/`QR_PKI_DIR` overrides; help/docs describe real Compose behavior.
- Observed: `Makefile:105-117` `down`/`reset`/`logs`/`ps` and `:119-130` `scale` use bare `$(COMPOSE)` without `--env-file`/dir variables; `Makefile:179` `remote` passes `QR_SECRETS_DIR` but not `QR_PKI_DIR`; `tools/remote.sh:77-85` then defaults pki to `$root/pki`. `tools/soak.sh:135-136,168-169` hardcodes `$root/secrets` and `$root/pki`. `README.md:137` says `make scale` requires the “multi-worker profile”, but `compose.yaml` has no `profiles:` entries and `Makefile:119-130` simply checks whether `model`/`backtest` are active services.
- Root cause: Each target builds its own Compose command instead of using the shared `COMPOSE_ENV` helper; README was not updated when profiles were removed/never added.
- Impact: Operators using non-default `SECRETS_DIR`/`PKI_DIR` get inconsistent stacks or failures on `make scale`/`remote`; stale README sends developers looking for a nonexistent profile.
- Affected contracts/docs: `Makefile`; `README.md`; `tools/remote.sh`; `tools/soak.sh`; docs manual operator chapters.
- Dependencies: none.
- Effort: S

#### Options
A. Route all operator targets through one shared `COMPOSE_ENV`-style helper that exports `QR_SECRETS_DIR`/`QR_PKI_DIR` and `--env-file`; make `remote`/`soak` honor overrides; update README/Makefile wording to “when model and backtest are active services”.
B. Add a real Compose profile gate for scaling if profile-gated scaling is intended, and make the Makefile/README match it; still route env through the helper.

#### Recommendation
A: one helper and accurate docs; no new Compose profile needed.

#### Verification
Run `make -n` (or script unit test) with custom `SECRETS_DIR`/`PKI_DIR` and assert every Compose command includes the env file/exports; README/Makefile error text consistent; `tools/tooling-checks.sh` Compose config still passes.

#### Links
—

### AUD-2026-12-30-42 — Local Dockerfile differs from release image; several images use mutable tags

- Expected invariant: Local and release runtime images have the same package surface (or an explicit tested difference), and all build/test images are digest-pinned for reproducibility.
- Observed: `Dockerfile:84-87` purges only `perl-base`, `liblastlog2-2`, `libsqlite3-0`; `Dockerfile.release:34-38` additionally purges `apt`, `libapt-pkg7.0`, `libssl3t64`, `openssl-provider-legacy` after the CVE remediation. `Dockerfile:12` uses mutable `rust:1.99.1-slim-trixie`; `compose.accounts.yaml:15` uses `axllent/mailpit:v1.27.8`; `tools/quorum_composed.sh:21` defaults to mutable `rabbitmq:4-management`, while `compose.yaml` stateful images are digest-pinned (`:367,527,557`).
- Root cause: Release-only CVE purge was not backported to the local image; builder/test image pins were not normalized.
- Impact: Local `make up`/CI tests exercise a different runtime package surface than the published image; mutable tags can change test/build behavior between runs.
- Affected contracts/docs: `docs/architecture/deployment.md`; support matrix; supply-chain contract.
- Dependencies: none.
- Effort: S

#### Options
A. Align runtime package purges between Dockerfiles (or add a test documenting and guarding the intentional difference); pin builder/test images to digests and add a check for non-release images.
B. Switch the local build to use `Dockerfile.release`/prebuilt binaries for the stack tests, eliminating the divergence; pin test images.

#### Recommendation
A: keep fast local builds while aligning the final runtime layer and pinning all images.

#### Verification
Diff/show runtime package lists from both images in a build test or CI check; `docker compose config`/image-pin test verifies every `image:` is digest-pinned except explicit local-build placeholders.

#### Links
—

### AUD-2026-12-30-43 — Stale status and cross-reference documentation

- Expected invariant: Index/status documents describe the current contract and code; source-of-truth status lives in the designated index.
- Observed: Verified mismatches:
  - `docs/config/README.md:17` says reference topologies are current for “PLAT-008 phase 1”, while `docs/config/2026-11-24/reference-topologies.md:4` says phases 1-2; `:26` says backup/restore “phases 1a and 2” while `backup-restore.md:4` says phases 1a, 2, and 3; `:27` says HA-22/HA-23 remain `Unverified`, while `chaos-matrix.md:4-7` and `chaos-matrix.json` say `Permanent non-goal`.
  - `docs/config/2026-10-30/data-v3.md:12-14` says “The current shell has no strategy file”; `:125-128` says execution/strategy are not part of the current run, while run v4/v5 and configs support strategy/execution/portfolio.
  - `docs/config/2026-11-23/secret-files.md:41` says `QR_QUEUE_URL_FILE` is read by evidence/backtest only; `compose.accounts.yaml:46-55` passes it to gateway and gateway opens `ControlQueue` in accounts mode (`crates/quantrule-gateway/src/bin/qr_gateway.rs:185-204`).
  - `docs/config/2026-11-22/research-artifact-packs.md:325` says the current client surface is 101 commands; `jq '.commands|length' contracts/client-surface.json` is 111.
  - `docs/config/2026-11-22/deploy-v3.md:178` claims “four observability units on distinct alerting hosts”; validator only forbids all four on one host and requires Prometheus != Alertmanager (`crates/quantrule-deploy/src/validate/v3.rs:889-932`), and the example co-locates Grafana with Prometheus and Loki with Alertmanager (`deploy/v3/deploy.example.json`).
  - `docs/architecture/client-conformance.md:29-33` lists only chart SVG export/gestures as `presentation_only`; contract has eight entries (simulation/backtest/run SVG export/gestures plus run report/research comparison/simulation review print).
  - `docs/workflows/README.md:112` still shows retired `QUALIFICATION / ANALYTICS (evidence, no verdict)` as the pipeline end; architecture docs say qualification/analytics stages are retired in favor of derived read models.
  - `docs/workflows/engine-execution.md:163-164` says stage records are local to the workspace and expire; evidence service owns the `stage` schema and retention.
  - `docs/workflows/recordkeeping.md:119` calls `docs/README.md` the global status index; `docs/README.md:37-45` and `docs/architecture/README.md` assign current status to `docs/architecture/README.md`.
- Root cause: Hand-maintained indexes were not updated from their source-of-truth documents/contracts after later changes.
- Impact: Readers act on stale phase/status/ownership/capability claims; the documentation tree contains contradictory authority.
- Affected contracts/docs: the files listed above.
- Dependencies: none.
- Effort: S

#### Options
A. Update each listed sentence from its source of truth (or replace repeated status tables with links to the owner) and add/extend governance checks for the statically checkable items (command count, chaos-matrix statuses, template/contract lists, workflow status vocabulary).
B. If any linked source document is itself wrong, reconcile the source first, then regenerate/update the index; mark truly historical documents Historical/Superseded rather than editing them as current.

#### Recommendation
A/B: update current-status claims from their owners and add checks where mechanical.

#### Verification
Re-run the specific source-of-truth queries/checks listed in the Evidence column; `cargo run -p quantrule-governance -- check --all`; manual review of the updated index rows.

#### Links
—

### AUD-2026-12-30-44 — Manual/config artifact, error, and contract behavior drift

- Expected invariant: Manuals and command contracts describe the files/errors/restrictions the implementation actually produces.
- Observed:
  - `docs/manual/03-model.md:45` lists eight model artifact files and `docs/config/2026-11-06/engine-artifacts.md:120-135` omits simulation files, while the bundle writer adds `simulation-<timeframe>.json` (`crates/quantrule-app/src/artifact/model_bundle/bundle.rs:338-355,397-405`) and `docs/workflows/full-run.md:196` expects 12 files.
  - `docs/manual/18-simulation.md:75` says `simulation.check_incomplete` means “marks that do not exist yet”; the actual cause is fewer than 30 events (`crates/quantrule-simulation/src/check.rs:27`; `crates/quantrule-simulation-service/src/research.rs:57,655-661`) and `docs/manual/12-troubleshooting.md:40` already states that.
  - `docs/architecture/client.md:18,124` and `docs/manual/10-gui-reference.md:63` say dataset upload shows bytes progress; `DatasetsPanel.svelte:257-269,578-584` shows an indeterminate animated bar plus file name/size, with no value/percent or `aria-valuenow`.
  - `contracts/client-surface.json:1277-1281` (`run charts` notes) and `docs/manual/09-command-reference.md:35` omit the relative/empty/non-symlink/non-empty target restrictions enforced in `crates/quantrule-shell/src/command/dispatch/run.rs:168-223` and already documented in `docs/manual/22-cli-visual-guide.md:72-74`.
- Root cause: Feature docs and generated contracts were updated in some surfaces but not all; UI copy/behavior diverged from docs.
- Impact: Operators miss bundle files, follow wrong remediation for underpowered checks, expect a progress percentage that is absent, and do not know chart export path rules until failure.
- Affected contracts/docs: listed files; generated manual/contract checks.
- Dependencies: none.
- Effort: S

#### Options
A. Align docs/contract text with current implementation (list simulation files, correct check-incomplete cause, change upload copy to “indeterminate progress” or implement real byte progress, add chart target restrictions to contract/manual); add governance checks for occurrences that are statically verifiable.
B. Change implementation to match docs where the documented behavior is the desired UX (e.g., real upload progress bytes, missing-marks error path), and update tests/docs accordingly.

#### Recommendation
A for simulation files/check-incomplete/chart restrictions; choose based on UX intent for upload progress (either truthful indeterminate copy or real progress meter with accessibility values).

#### Verification
Generated contract/manual checks pass; docs review shows the four behaviors; browser upload screenshot/test matches documented progress semantics; `run charts` docs include the restrictions.

#### Links
—

### AUD-2026-12-30-45 — Weekly return buckets use epoch-Thursday boundaries

- Expected invariant: “UTC week” has a documented start day; weekly return buckets align to it consistently with daily/monthly calendar metrics.
- Observed: `weekly_returns` groups by `point.date.div_euclid(604_800)` (`crates/quantrule-research/src/analysis/calendar.rs:125-142`). Unix epoch day 0 was Thursday 1970-01-01, so buckets run Thursday 00:00 through Wednesday 23:59, not Monday-Sunday (ISO) or Sunday-Saturday. The existing gap test uses `base = 10 * WEEK` and never checks weekday alignment (`crates/quantrule-research/src/analysis/tests.rs:801-830`); the metric dictionary does not define the boundary (`docs/manual/21-metric-dictionary.md:124-125`).
- Root cause: Week index derived directly from epoch days without an offset to the intended weekday; contract omits boundary definition.
- Impact: Weekly return metrics are shifted by several days; Sunday/Monday moves can land in different buckets than users expect.
- Affected contracts/docs: `docs/manual/21-metric-dictionary.md`; `crates/quantrule-research/src/analysis/calendar.rs`; generated metric docs.
- Dependencies: none.
- Effort: S

#### Options
A. Define the boundary explicitly as Monday 00:00 UTC and compute a Monday-based week index; add a test with Sunday/Monday points and update the dictionary.
B. Document the epoch-Thursday boundary as intentional and keep the implementation; add a test locking it.

#### Recommendation
A: Monday UTC weeks are conventional; if the project prefers another boundary, document and test it explicitly rather than leaving it implicit.

#### Verification
Test points on Sunday and Monday show the expected bucket membership; weekly-return missing-week test still passes; dictionary states the boundary.

#### Links
—

### AUD-2026-12-30-46 — Exit-lab entry filter depends on caller order

- Expected invariant: The non-overlap filter is deterministic and order-invariant for the same entry set, consistent with the determinism rule.
- Observed: `non_overlapping(entries, horizon)` iterates entries in input order, keeping an entry iff its index exceeds `last_by_side` (`crates/quantrule-simulation/src/exit.rs:289-305`). `entries_from_events` sorts before returning (`:285`), so the service route passes sorted entries (`crates/quantrule-simulation-service/src/routes/exit_lab.rs:118-142`), but `entries_from_marks` preserves mark order (`:240-260`) and `build_with_entries` is public (`:632-660`). Inputs `[Entry{index:10,..}, Entry{index:0,..}]` with horizon 5 select index 10 and drop index 0, while the reverse order keeps both.
- Root cause: The filter assumes sorted input without enforcing it or documenting it.
- Impact: Public API callers passing the same set in a different order get different exit-lab counts; determinism and idempotence promises fail for unsorted input.
- Affected contracts/docs: `docs/workflows/simulation-research.md`; simulation API docs; determinism contract.
- Dependencies: none.
- Effort: S

#### Options
A. Sort a copy by `(index, side)` inside `non_overlapping` (mirroring `entries_from_events`) before filtering; add an order-invariance test. Sort `entries_from_marks` too if emitted order matters.
B. Document and validate an ascending-index precondition, returning a stable error for unsorted input.

#### Recommendation
A: sorting inside the pure filter makes every caller deterministic and keeps the function total.

#### Verification
Test both `[10,0]` and `[0,10]` entry slices yield identical selected entries/counts; route exit-lab digest unchanged for current sorted input.

#### Links
—

### AUD-2026-12-30-47 — `measured_move_target_test` formula omits transition and identity rules

- Expected invariant: The registry formula and model contract define exactly when `level.measured_move_target_test` emits, including whether repeated touches emit and how target identity is determined.
- Observed: `domain_events.rs:239-274` emits `signal.measured_move_target_hit` only when `state == 1.0` and either the numeric target changed or the previous state was not hit, and emits `level.measured_move_target_test` only when `touching && (new_target || previous_measured_state != 1.0)`. `previous_measured_target` compares only the numeric target value (`:241`), not a pivot-pair/identity. The registry formula for event 176 says only “bar range intersects measured-move target within test_atr*ATR” (`jq` on `docs/registry/indicators.json`), and the model contract says `measured_move_target_state` is sticky per confirmed target identity (`docs/model/2027-01-02/price-core.md:271-272`). A second intersection after the first hit therefore emits nothing, and two pivot pairs with the same target price are indistinguishable.
- Root cause: Implementation added band-entry/once-per-target transition semantics and price-equality identity that the registry formula does not state.
- Impact: Event history/counts differ from a literal registry reading; tests comparing target identity behavior can disagree with the contract.
- Affected contracts/docs: `docs/registry/indicators.json` event 176; `docs/model/2027-01-02/price-core.md`; `docs/registry/indicators.md`.
- Dependencies: if identity should be pivot-pair based, readings need an identity field; otherwise doc-only.
- Effort: M

#### Options
A. Keep the implementation's transition behavior but document it in the registry/model contract, including numeric target equality; add tests for repeated touch after sticky hit and equal-price targets.
B. Change implementation to emit on every intersection and/or track target identity by pivot pair, updating code/tests/registry; treat as a model change.

#### Recommendation
A: the sticky-state semantics are already documented for the hit/state; make the level formula accurate without changing model behavior.

#### Verification
Update registry event 176 formula and model docs; add regression tests for second touch after a hit and two pairs with same target price; existing golden fixtures remain unchanged.

#### Links
—

### AUD-2026-12-30-48 — `ModelSpecV2` accepts a zero value-area fraction that nulls profile readings

- Expected invariant: A configuration accepted by `ModelSpecV2::validate` computes the readings its contract advertises; invalid fractions are rejected or handled explicitly.
- Observed: `extended_is_valid` permits `(0.0..=1.0).contains(&config.profile_value_area)` (`crates/quantrule-model/src/spec/v2.rs:857-875`), so `profile_value_area = 0.0` validates. `ProfileSeries::compute_with_convention` returns an all-null series when `config.profile_value_area <= 0.0` (`crates/quantrule-model/src/readings/extended/profile.rs:153-160`), suppressing POC/skew/concentration/session/composite/naked-POC and balance-price outputs. The normal app config parser rejects the `extended` key (`crates/quantrule-app/src/config/spec/v2.rs:199-212,712-720`), so CLI paths are masked; library consumers can hit it.
- Root cause: Validator range allows zero while compute treats zero as “disabled/all-null”.
- Impact: Public library contracts validate a config that silently publishes no profile/balance-price readings.
- Affected contracts/docs: `docs/model/2027-01-02/volume-profile-fibonacci.md`; `docs/model/2026-11-06/engine-artifacts.md`; model spec v2 validation.
- Dependencies: none.
- Effort: S

#### Options
A. Tighten `extended_is_valid` to strictly positive (e.g., `(0.0, 1.0]`) or reject `<= 0.0` in `ProfileSeries::compute_with_convention` with an error; add tests through `ModelSpecV2::validate` and profile compute.
B. Define `0.0` as valid and let non-value-area profile outputs publish (skipping only value-area-derived fields), or expose an explicit disabled state rather than silent nulls.

#### Recommendation
A: value area fraction >0 is required for the contract's profile outputs; fail validation early.

#### Verification
Test constructing `ExtendedConfig { profile_value_area: 0.0, .. }` through `ModelSpecV2::validate` fails (or produces documented non-null outputs under B); existing valid configs pass.

#### Links
—

### AUD-2026-12-30-49 — Registry inputs omit `pivots` for pivot-consuming indicators

- Expected invariant: Every indicator's registry `inputs` includes the readings its formula/code consumes, so dependency closure and cache fingerprints are complete.
- Observed: `jq` on `docs/registry/indicators.json` shows `swing_structure`, `level_strength`, `bos_choch`, `fibonacci`, and `horizontal_band` omit `"pivots"` from `inputs` (e.g., `fibonacci` inputs `high,low,close,atr`; `horizontal_band` `high,low,close,atr`). Code reads confirmed pivots/levels (`crates/quantrule-model/src/readings/extended/fibonacci.rs:282`; `band.rs:59`; `structure.rs:128,205`), and `indicator_dependency_closure("fibonacci")` returns only `["atr","close","high","low"]` (`crates/quantrule-model/src/portfolio.rs:195`). It is currently masked for executable models because `pivots` is owned by `structure` alongside these indicators.
- Root cause: Registry dependency lists were hand-maintained and not cross-checked against formula/code references.
- Impact: Understated shared computation dependency graph/fingerprints; a future consumer could silently miss pivots when resolving inputs/caches.
- Affected contracts/docs: `docs/registry/indicators.json`; `docs/registry/README.md`; `docs/model/2026-12-17/multi-model-contracts.md`.
- Dependencies: none.
- Effort: S

#### Options
A. Add `"pivots"` to each indicator's `inputs`, regenerate build tables/docs, add a portfolio closure test asserting `pivots`; add a registry checker validating referenced readings against declared inputs.
B. Have dependency closure infer `pivots` from formula/code metadata instead of editing hand lists; still verify all indicators and add tests.

#### Recommendation
A: keep the registry explicit and add a checker so future omissions are caught.

#### Verification
`jq` shows `pivots` in all five inputs; `indicator_dependency_closure("fibonacci")` includes it; `cargo test -p quantrule-model portfolio` and registry checks pass.

#### Links
—

### AUD-2026-12-30-50 — Residual observations

- Observed: `py_guard` treats `-` as an identifier character before `python`, so a CLI flag such as `"--python"` (present in `crates/quantrule-governance/src/improvement/model_cell.rs:447`) is not flagged (`crates/quantrule-governance/src/checks/py_guard.rs:189-218`). No Python execution or tracked `.py` file was found in the repository. Separately, `tools/accounts/README.md:13,48` says the fixture is `tests/fixtures/accounts/` and lists carol's profile as `personal`, while `tests/fixtures/accounts/users.csv` has `carol-research` and `tools/accounts/seed.sh:40,168` uses `config/examples/verify-mini/candles.csv` and real auth rather than reading the fixture CSV.
- Root cause: Minor guard heuristic breadth and stale development-harness documentation.
- Impact: Observation only; no product behavior or gate failure observed.
- Affected contracts/docs: Python guard; accounts harness README.
- Dependencies: none.
- Effort: S

#### Options
A. Decide whether to tighten the guard for hyphenated flags and either update the accounts README/fixture or remove the unused fixture.
B. Document both behaviors as intentional and leave them unchanged.

#### Recommendation
A: keep documentation and guard rules explicit; no code change is required for this observation.

#### Verification
If changed: py_guard tests include `--python`; accounts fixture/README match; otherwise no action.

#### Links
—

## Baseline verification

Commands observed in the fresh audit worktree while deriving this record:

| Command | Observed result |
|---|---|
| `cargo fmt --all -- --check` | pass |
| `cargo run -p quantrule-governance -- check --all` | `governance check ok` |
| `cargo test -p quantrule-governance` | pass |
| `bash tools/tooling-checks.sh` | `tooling checks ok` |
| `bash tools/test_verify.sh` | `verify self-test ok` |
| `bash tools/test_secrets.sh` | `secrets self-test ok` |
| `bash tools/test_project_sync.sh` | `project sync ok` |
| `bash tools/test_release_contract.sh` | `release contract test ok` |
| `bash tools/test_tiers.sh --preview` | prints usage, exits 2 (finding 38) |
| `bash tools/test_tiers.sh parity` | `governance check ok`, exit 0 |
| `bash tools/release.sh --preview`; `tools/stateful.sh --preview`; `tools/observability.sh --preview`; `tools/test_backup.sh --preview` | exit 0 |
| `for f in $(git ls-files '*.sh'); do bash -n "$f"; done` | all tracked shell scripts parse |
| `for f in docker/*.sh; do sh -n "$f"; done` | pass |
| `git ls-files \| grep -E '\.py$'` | no tracked Python files |
| `cargo test -p quantrule-model --test level_events_golden` | 5/5 passed (focused golden check during this audit) |
| v2 secret render probe (temporary files outside repo) | validation accepted spaced and `$()` values; `infra.env` rendered raw; `source` executed `INJECTED`; Compose trimmed spaces while secret URLs kept `%20` |

Working tree: `git status --short --branch` clean before this audit document was written; this document is the only file added by the audit. No code, test, issue, PR, or legacy audit/refactor/assessment record was modified.

## Limitations and unexamined areas

- No live Docker, Compose, Swarm, PostgreSQL, object-store, RabbitMQ, Mailpit, HA lab, backup/restore round trip, or release publication was executed; findings based on static code/config/command inspection or isolated unit/self-test behavior are marked accordingly.
- The full Rust workspace test suite, clippy/doc builds, and Bun check/test/build/Playwright suites were not completed in this audit; the baseline checks in the table and one model golden suite were observed. Findings depending on runtime behavior beyond those probes are source-confirmed and list explicit reproduction tests.
- GitHub Actions runtime behavior, remote registry/CVE metadata, and the contents of old audit/refactor/assessment/execution-plan/AI-log records were not inspected. Old audit and related documents were deliberately excluded from input; the findings above were derived from current code, contracts, docs, registries, and tooling only.
- Documentation review focused on current-status and cross-referenced documents and representative dated editions; an exhaustive line-by-line historical comparison of every dated record was not performed.
- The model engine audit did not exhaustively verify every indicator formula against historical editions or run the complete service/app integration suites; findings 01-03, 45-49 were independently re-read and confirmed against the cited source before inclusion.
