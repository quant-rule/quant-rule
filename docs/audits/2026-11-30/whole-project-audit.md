# Whole-Project Audit — 2026-11-30

- Date: 2026-11-30 (UTC)
- Audit ID: `AUDIT-2026-11-30-whole-project`
- Status: Published; 1 Critical, 28 Major, and 14 Minor findings `Fixed`
  under the approved remediation plan; 0 `Open`; the plan's V22 was
  human-accepted. No finding is claimed independently `Verified`.
- Baseline: `main` at `81c9d366b3f196c4cb204618cc1e96d5b43179b1` (clean
  working tree)
- Scope: the whole repository — data engine and data service, model engine
  and model service, backtest strategy/execution/portfolio and backtest
  service, shared application service, `quantrule.api/v1` and
  `quantrule.internal/v1` contracts, runtime adapters, gateway, the seven
  services (including strategy and simulation), command shell, browser
  client, the research and simulation planes, the gate, CI, release
  automation, configuration, data partitions, and the current
  documentation, workflows, plans, audits, and records.
- Workflow: [`audit-workflow.md`](../../workflows/audit-workflow.md)
- Claim type: program audit; no model, strategy, edge, or profitability claim.
- Auditor: Audit Agent (AI), read-only pass. Area passes were delegated to
  separate agent sessions; every included finding was re-read against the
  code and docs by the orchestrator. This is not an independent human review
  and is not claimed as exhaustive coverage.

## Summary

| Severity | Count |
|---|---:|
| Critical | 1 |
| Major | 28 |
| Minor | 14 |
| Info | 0 |

The baseline is a gated, clean tree. On `81c9d366`, `tools/gate.sh` printed
`gate passed: full`; the workspace suite reported 3,506 passed, 0 failed,
and 38 ignored, and `qr-governance check --all` printed `governance check ok`.
The browser suite and the composed and HA tiers were not run in this audit.

The prior audit, `AUDIT-2026-11-29-whole-project`, recorded 75 findings at
`220f10b7`; 12 are now `Fixed` (`AUD-2026-11-29-01`, `-02`, `-03`, `-05`,
`-06`, `-07`, `-08`, `-09`, `-10`, `-18`, `-32`, and `-33`) and 63 remain
`Triaged` under the approved remediation plan. That document remains the
authority for those 63; this audit does not restate them. It reports only
new defects or residuals in a fixed area that the current evidence does not
already record.

The Critical finding is a submission-reference ambiguity: a run or stage
store that commits its row and then fails the post-commit read returns an
error, and the submission route releases the dataset, stage, and signal
references of the record that already exists. A live run can then have its
dataset erased underneath it, and a stage can lose its dataset reference.
The same route also leaks stage/signal references when a pre-row call fails.

The Major findings fall into eight groups:

1. **Reference graph.** Stage references are inserted outside the
   cross-replica gate, pre-fix citations are not backfilled, a shared-run
   erase leaks the erasing profile's citations, and erase reports success
   before bytes are durably removed.
2. **Gate and operator tooling.** The change-scope classifier treats the
   compiled registry as documentation, the deploy renderer can delete the
   operator PKI/secrets, and the release plan still instructs signing.
3. **Backtest and stage.** The worker does not compare its image digest, the
   manifest write is not lease-fenced, the strategy stage's giveback exit
   can never fire and its time stop is early, and the stage cannot run a v5
   config.
4. **Runtime and transport.** Unknown `QR_*` variables are ignored, so a
   misspelled token variable starts the gateway unauthenticated; internal
   typed calls read the response body outside the request deadline.
5. **Research and simulation.** Validation/holdout access is not one-shot;
   the dataset-coverage gate is skipped when both dates are present;
   criteria typos silently change the tested side or ATR bucket; a two-sided
   check can report `passed: true` with one side failing; the check response
   hides the event, window, cost, control, and filter and can default to the
   numerically lowest event.
6. **Data.** A whole-bucket gap passes the documented quality gate because
   gap evidence is not published, and a repository v5 config is listed valid
   without resolving its pack/signal references.
7. **Model.** Duplicate configured thresholds emit duplicate events, the
   trend-continuation direction is not tracked, session-range comparison
   crosses the session boundary, a terminal leg publishes a stage with an
   unstable target, and new registry formulas still differ from the code.
8. **Clients.** Research action responses can replace a different selected
   run, a missing static asset is cached as immutable HTML, and the shell
   has no `simulation show` for the detail the browser can read.

The Minor findings cover the signal-create ordering, the legacy identity
serde default, the refactor closure's self-check and test count, the stale
`Unreleased` claim, `make pki`'s missing key check, two release-checker
binding gaps, the backtest workflow's model-only-v3 statement, a missing
check measurement published as zero, the catalog-summary `inspect candles`
response, the uncalled signal-artifact collection pass, the stale source
guide, a lower-band Donchian event publishing upper-band values, and the
ADX availability off-by-one.

The model findings (`AUD-2026-11-30-34`–`-38`, `-42`, and `-43`) touch the
model measurements, events, progression, or registry. They require the Quant
Researcher, Quant Developer, and Quant Validator before implementation, even
though this audit makes no edge or profitability claim. The retention,
stage, gate, runtime, data, client, and records findings are program and
operational defects; no Quant Validator record is required for those. No
finding changes a strategy rule.

## Remediation status (2026-11-30)

The approved remediation batch merged PRs #1309–#1327. All 43 findings are
`Fixed`. The signal-citation half of `AUD-2026-11-30-03` is backfilled by the
one-shot `qr-strategy --backfill-signal-refs <profile>` command in #1327; the
run-citation half merged in #1310. P11.1 closure remains before a release.

## Gate evidence

| Check | Observed |
|---|---|
| Baseline | `git rev-parse HEAD` → `81c9d366b3f196c4cb204618cc1e96d5b43179b1`; `git status --short --branch` → clean on the task branch |
| Full gate | `tools/gate.sh` → `gate passed: full` (worktree-local `target/gate`) |
| Test totals | 189 `test result:` lines; 3,506 passed, 0 failed, 38 ignored |
| Governance | `qr-governance check --all` → `governance check ok` |
| Browser | Not run: `apps/web/node_modules` is absent; `bun` is installed but no install was attempted |
| Composed tier | Not run: no Compose stack was started; the 38 ignored tests include the live Postgres, RabbitMQ, and TLS/host suites |
| Area passes | Data, model, backtest, evidence/simulation/shell, contracts/runtime/gateway, browser, and docs/governance/release/deploy passes launched; every included finding was re-read by the orchestrator against `81c9d366` |

The gate was run on the same commit before the audit document was written.
The audit worktree is the same commit; no source file differs. Ignored tests
and the composed and HA tiers remain unverified in this audit.

## Prior findings rechecked

The 12 `Fixed` findings were re-read for regressions in their area. The
retention fixes are present, but the reference graph has the uncovered
paths recorded as `AUD-2026-11-30-01`, `-02`, `-03`, `-04`, and `-05`; those
are new findings, not a reversal of the prior `Fixed` status.
`AUD-2026-11-29-13` (release index), `-14` (current-release markers), `-18`
(legacy identity), and `-19` (execution-plan attribution) remain `Triaged`;
`-19`, `-24`, `-25`, `-50`, `-51`, `-52`, `-54`, `-55`, and `-67` are the
nearest open records for the new Minor findings below. The model findings
`-37` and `-38` broaden `AUD-2026-11-29-37` and `-39`; `-43` is the ADX
analogue of `-42`; the data findings `-32`, `-33`, and `-41` are distinct
from `-15`, `-27`, `-30`, and `-35`.

One residual is recorded by the prior audit itself: a collected signal can
leave its conservative model-stage citation behind (`AUD-2026-11-29-10`
execution note). That over-retention is not re-reported as a new finding; it
is a known residual for the Improvement Verifier to accept or return.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-11-30-01 | Critical | evidence/retention | A run or stage store that commits its row and then fails the post-commit read makes the submission route release the live record's dataset/stage/signal references; pre-row failures also leave unowned references | `crates/quantrule-evidence-service/src/routes/runs.rs:288-393`; `postgres_runs.rs:116-124`; `runs/memory.rs:314-318`; `routes/stages.rs:353-381`; `stage/postgres.rs:320-326` | A live run can have its dataset reference released and the dataset erased; a committed stage can lose its dataset reference; a failed pre-row submission can pin a stage/signal with no owner | A / B / C | A + B | A store that inserts then returns `Err` leaves the refs present; a data-client failure on signal add or dataset register leaves no refs; a failed stage create after commit leaves the stage ref; a retry succeeds | Fixed | [AUD-2026-11-29-02](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-02 | Major | evidence/retention | Stage artifact references are inserted outside the cross-replica stage gate, so retention can delete a stage between its reference check and the reference insert | `crates/quantrule-evidence-service/src/routes/stage_internal.rs:172-199`; `routes/runs.rs:288-313`; delete/TTL gate at `routes/stages.rs:619-624` and `stage/retention.rs:128-132`; `stage/gate.rs:1-14`; data-side analogue `crates/quantrule-data-service/src/artifacts/routes.rs:459-465` | A live run or signal can cite a stage that retention has deleted; the consumer loses its model stage and a later signal-mode run fails | A / B / C | A + B | A two-session/interleaving test adds a reference while delete is between its check and commit; the stage survives and the citation is readable | Fixed | [AUD-2026-11-29-08/-10](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-03 | Major | evidence/retention | Migration 25 creates `stage.artifact_references` but does not backfill existing run or signal citations; only consumers created after the fix are protected | `crates/quantrule-evidence-service/migrations/0025_stage_artifact_references.sql`; `reconcile.rs:29-84` (dataset refs only); `routes/runs.rs:281-313`; `crates/quantrule-strategy-service/src/resolve.rs:86-106` | A run or signal created before #1289 can lose its model stage after the 30-day window; its lineage dangles and a new signal-mode run fails | A / B / C | A + B | Seed a pre-migration run/signal with its stage, run the startup reconcile, and assert both citations exist; TTL skips the stage | Fixed | [AUD-2026-11-29-09/-10](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-04 | Major | evidence/retention | A shared run's first-profile erase removes the submission but not that profile's stage/signal citations; the last erase releases only the last profile's citations | `crates/quantrule-evidence-service/src/postgres_runs.rs:451-525`; `routes/runs.rs:591-635`; `stage/postgres.rs:719-731,828-836`; `tests/retention.rs:163-208` | The first profile's citations remain forever; a shared model stage or signal becomes permanently protected from delete/TTL, and the workaround is direct database surgery | A / B / C | A + C | Two-profile shared promoted run: erase A, assert A's citation is gone and B's remains; erase B, assert stage delete succeeds; a failed release is retried | Fixed | [AUD-2026-11-29-09/-10](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-05 | Major | evidence/simulation/retention | Erase reports success before object bytes are durably deleted; simulation mark mirrors are never deleted | `crates/quantrule-simulation-service/src/postgres.rs:613-630`; `research.rs:630-643`; `routes/runs.rs:129-136`; `crates/quantrule-evidence-service/src/routes/runs.rs:591-599`; `routes/stages.rs:644-655`; `docs/architecture/history-retention.md:19-23,31-33,61` | Erased simulation marks remain readable; a transient store failure permanently leaves run/stage bytes while the tombstone/receipt says they were removed | A / B / C | A + C | A store that fails one delete leaves a pending tombstone and the next sweep removes the object; the receipt reports pending or actual bytes, never a false zero; an erased simulation has no `simulation/runs/<id>/` object | Fixed | [AUD-2026-11-29-50](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-06 | Major | deploy/render/security | The v3 renderer unconditionally deletes `secrets/`, `pki/`, and other fixed names in `--out`; a broad `--out` can destroy the operator's local CA keys | `crates/quantrule-deploy/src/render/mod.rs:129-136,260-320,398-415`; `docs/config/2026-11-22/deploy-v3.md:214-216`; test `render/mod.rs:565-602` | `qr-deploy render … --out .` or any populated output directory deletes the operator PKI (including `ca/root.key`) and secret files; recovery rotates every certificate | A / B / C | A + C | A pre-created `pki/ca/root.key`, `secrets/token`, and foreign `stack.yaml` survive or the command refuses before deleting; a legitimate re-render still removes its own stale files | Fixed | [deploy-v3](../../config/2026-11-22/deploy-v3.md) |
| AUD-2026-11-30-07 | Major | gate/change-scope | `docs/registry/indicators.json` is compiled into `quantrule-backtest` and `quantrule-app` but the change-scope classifier runs only `docs` checks for it | `crates/quantrule-governance/src/gate.rs:223-272`; `crates/quantrule-backtest/build.rs:29-30`; `crates/quantrule-app/src/config/spec/mod.rs:23`; `docs/workflows/change-scope.md:43-44`; `gate plan --files docs/registry/indicators.json` → `mode: docs` | A registry-only change can alter generated event roles and config parsing without compiling or testing the engines; the gate is green on a wrong skip | A / B / C | A + B | `gate plan --files docs/registry/indicators.json` prints `full`; a classifier test covers every build-time input; the backtest/app tests run on that path | Fixed | [change-scope](../../workflows/change-scope.md) |
| AUD-2026-11-30-08 | Major | release/tooling | The release runbook still prints an active manual signing step, while the workflow, release note, and ADR-PC-001 record an unsigned boundary | `tools/release.sh:125-151`; `Makefile:123-130`; `.github/workflows/release.yml:7`; `docs/workflows/release-operations.md:203`; `docs/releases/2026-11-29/v1.6.3.md:12`; `./tools/release.sh --plan` reproduces the signing sequence | An operator following `make release-plan` attempts an unsupported signing step and expects a signature asset; the runbook contradicts the workflow and ADR | A / B / C | A | `./tools/release.sh --plan` contains no positive signing step; `make help` marks signing historical; no current release instruction names a signature | Fixed | [AUD-2026-11-29-13](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-09 | Major | backtest/provenance | The backtest and stage workers never compare the recorded image digest with their own build | `crates/quantrule-evidence-service/src/routes/runs.rs:205-214`; `crates/quantrule-backtest-service/src/backtest/worker.rs:72-145`; `stage/worker.rs:61-105`; `main.rs:53-64,137-151`; `docs/workflows/run-contract.md:385-387` | A run submitted under image A can be claimed and executed by a worker running image B; the record still names A, so the build identity and reproduction claim are false during a rolling deploy | A / B / C | A + B | A worker with `QR_IMAGE_DIGEST=sha256:other` does not claim or fails a run submitted under the default digest; the same-digest worker succeeds; the stage equivalent passes | Fixed | [AUD-2026-11-29-66](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-10 | Major | strategy stage | The standalone strategy stage's giveback exit can never fire and its time-stop count is one decision bar early | `crates/quantrule-app/src/stages/strategy/run.rs:241-269`; `crates/quantrule-backtest/src/intent.rs:262-317`; `crates/quantrule-backtest/src/strategy/event.rs:445-475`; `execution/engine/mod.rs:592-613` | A supported `giveback_atr` config never exits in `strategy run`; a `time_stop_bars` config exits one bar early; the diagnostic sequence is silently wrong | A / B / C | A + C | A giveback fixture produces the same exit bar in the stage and the coupled fold; `time_stop_bars = 1` matches; the test fails before the fix | Fixed | [AUD-2026-11-29-17](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-11 | Major | stage/v5 | The strategy and portfolio stages cannot run a valid v5 config, the current research config | `crates/quantrule-backtest-service/src/stage/strategy.rs:204-219`; `crates/quantrule-app/src/config/run.rs:537-552`; `stage/portfolio.rs:158-171`; `crates/quantrule-app/src/stages/execution/run.rs:191-192`; `docs/architecture/stage-surface.md:79-81` | A valid v5 stage submission is queued and then fails; the Workbench/CLI diagnostic surface cannot inspect current research configs | A / B / C | A; B as a guard | `stage run strategy`/`portfolio` over a v5 fixture produce decisions/fills; or a v5 submission returns `stage.invalid` before queuing; a v5 stage fixture exists | Fixed | [stage-surface](../../architecture/stage-surface.md) |
| AUD-2026-11-30-12 | Major | backtest/publish | The run manifest write is not fenced by the lease term; a stale worker can overwrite a live attempt's manifest | `crates/quantrule-backtest-service/src/backtest/worker.rs:341-380,434-449`; `crates/quantrule-service-api/src/manifest.rs:112-116`; `crates/quantrule-evidence-service/src/evidence/artifacts.rs:28-45` | A worker whose lease moved can still pass `stopped`, upload artifacts, overwrite the shared manifest, then have `computed` reject the stale term; finalization can fail with a manifest/record mismatch | A / B / C | A + B | A newer-lease record plus a stale worker leaves the live manifest readable; a cancel after the last check leaves no manifest; a stale-then-live attempt ends correctly | Fixed | [AUD-2026-11-29-57](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-13 | Major | runtime/config | Unknown `QR_*` variables are silently ignored, so a misspelled token-file name starts the gateway unauthenticated | `crates/quantrule-runtime/src/config.rs:562-637,640-853`; `crates/quantrule-gateway/src/auth.rs:44-46`; `docs/architecture/deployment.md:132` | A single-character deployment typo disables the only application authentication control on a reachable remote gateway | A / B / C | B now, A as the end state | A child process with `QR_BEARER_TOKEN_FIL` and no exact token variable returns a typed config error and never serves; a valid token file still authenticates | Fixed | — |
| AUD-2026-11-30-14 | Major | runtime/client | Internal typed calls read the response body outside every request deadline | `crates/quantrule-runtime/src/client/http.rs:274-303,457-486`; `crates/quantrule-runtime/src/client/model.rs:60-70`; `crates/quantrule-runtime/src/client/evidence.rs:112-130,180-205` | A stalled evidence or model body can hang a worker's claim/completion or model-bundle call forever; the documented 30-second deadline is false for those calls | A / B / C | A | A fake upstream sends headers and stalls the body; `EvidenceClient::computed` and `ModelClient::bundle` return `ClientError::Timeout` within the deadline; the test wraps the call in an outer timeout | Fixed | [AUD-2026-11-29-68](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-15 | Major | browser/research | A research submit/compare/decide response can replace a different selected improvement run | `apps/web/src/lib/research.svelte.ts:156-218`; `apps/web/src/lib/ResearchPanel.svelte:251,285,330`; `apps/web/src/lib/selection.ts:2-9` | A late A response is shown under B, and a human decision can post to A; research memory is corrupted or materially misleading | A / B / C | A + C | A deferred A/B test opens B while A's action is in flight; B remains selected and no decision posts to A | Fixed | [2026-11-17 audit](../2026-11-17/whole-project-audit.md) -28 |
| AUD-2026-11-30-16 | Major | gateway/static | A missing `/assets/` file falls back to `index.html` with a one-year immutable cache | `crates/quantrule-gateway/src/static_files.rs:29-52`; `tests/static_client.rs:49-75`; `docs/architecture/client.md:10-12` | After a deploy, a renamed asset returns HTML as a JS module, the app fails to load, and the immutable cache keeps the poisoned response for a year | A / B / C | A + C | `GET /assets/missing.js` returns 404, or at minimum `no-cache` and `text/html`, never `immutable`; the unknown-page test still passes | Fixed | — |
| AUD-2026-11-30-17 | Major | shell/simulation parity | The simulation run detail is browser-only; the shell has no `simulation show` | `apps/web/src/lib/SimulationRunDetail.svelte:104-134`; `apps/web/src/lib/SimulationRunsPanel.svelte:150-160`; `crates/quantrule-shell/src/command/help.rs:351-413`; `output/simulation.rs:16-25`; `docs/architecture/command-surface.md:90-97` | A browser-created run cannot be reproduced or audited from the shell; the agent cannot read its inputs, seed, criteria, bundle, or identity | A / B / C | A | A shell test runs `simulation show` and asserts the detail fields; the parity fixture includes the command; the browser maps it to the detail | Fixed | [AUD-2026-11-29-49](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-18 | Major | evidence/research | Validation and holdout access is not one-shot; the ledger has no access counter | `crates/quantrule-evidence-service/src/routes/research/create.rs:35-119`; `routes/research/mod.rs:187-190`; `routes/research/decision.rs:97-112`; `docs/workflows/run-contract.md:272-292`; `crates/quantrule-research/src/split.rs:139-167` (no service caller) | The 2025 holdout and validation partitions can be read repeatedly under new hypotheses or small config changes, defeating the data-snooping control while the record says `final` | A / B / C | A + C | First holdout submit succeeds; a second returns `research.conflict`; a byte-identical rerun is idempotent; a human reset permits exactly one more access and names its index | Fixed | — |
| AUD-2026-11-30-19 | Major | simulation/criteria | Criteria typos silently drop a side or invert the ATR filter | `crates/quantrule-simulation-service/src/criteria.rs:296-307`; `crates/quantrule-simulation/src/check.rs:421-427`; `docs/workflows/simulation-research.md:89-98` | `sides: {"lng": …}` silently runs only the valid side; `atr_bucket: "ge2"` behaves as `lt1`; the filtered set differs from the declared rule and the strict-parse claim is false | A / B / C | C | `atr_bucket: "ge2"` and `sides: {"lng": …}` return `simulation.mark_invalid`; valid `ge1`/`lt1` and long/short pass; a known-bar test asserts the exact count | Fixed | — |
| AUD-2026-11-30-20 | Major | simulation/verdict | A two-sided check can report `passed: true` while one side fails; the failure list covers only the first side | `crates/quantrule-simulation/src/check.rs:648-660`; `crates/quantrule-simulation-service/src/research.rs:540-588`; `crates/quantrule-shell/src/output/simulation.rs:42-89` | A one-sided survivor is presented as a passed check and can be promoted; the failing side is invisible in the top-level summary | A / B / C | A + C | Long `survives` + short `no_pattern` returns `passed=false` and a short failure; both survive returns true; a one-side config is based on that side | Fixed | [AUD-2026-11-29-48](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-21 | Major | simulation/verdict | The check response hides the event, window, cost, control, and filter; prose criteria default to the lowest event code | `crates/quantrule-simulation-service/src/research.rs:165-209,589-614`; `crates/quantrule-simulation/src/check.rs:223-261`; `crates/quantrule-simulation-service/src/criteria.rs:185-200,267-270`; `docs/workflows/simulation-research.md:139-140` | A check can run on an event the premise never named, and neither client can see the event, window, 6 bps cost, control, or filter; the verdict cannot be tied to the rule | A / B / C | C | A prose criterion over codes `[1,149]` is refused or its default is named; the response includes event/window/cost/control/filter; the shell prints them | Fixed | [AUD-2026-11-29-52](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-22 | Major | evidence/research | Research create accepts a validation/holdout run whose dataset does not cover the declared window | `crates/quantrule-evidence-service/src/routes/research/mod.rs:302-314`; `create.rs:56-67`; `docs/workflows/run-contract.md:272-292` | A validation or holdout can be recorded on a dataset that does not contain the window; a partial result can be accepted as the one-shot validation | A / B / C | A + B | A 2024 config with a 2023-ending dataset returns `research.invalid`; a full 2024 dataset passes; a partial dataset is refused or the decision is blocked with a coverage reason | Fixed | [AUD-2026-11-29-07](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-23 | Minor | strategy/signal | Signal creation registers the signal artifact before its model-stage reference and does not compensate on evidence failure | `crates/quantrule-strategy-service/src/resolve.rs:86-106`; `crates/quantrule-strategy-service/tests/signal.rs` | A crash or evidence error leaves a live signal with an unprotected model stage; retention can delete the stage and the signal's provenance dangles | A / B | A | A fake evidence client fails the reference call; no signal row/object remains, or the reference exists before the row | Fixed | [AUD-2026-11-29-10](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-24 | Minor | api/legacy | `config_hash_available` and `image_digest_available` default to `true` on deserialization, so an old internal `RunRecord` still projects a synthetic digest | `crates/quantrule-service-api/src/run.rs:125-135,224-241`; `crates/quantrule-api/src/run.rs:198-215`; `crates/quantrule-evidence-service/src/postgres.rs:189-205` | A rolling upgrade or old queue payload can expose `sha256("unknown-config")` as a real identity; the prior legacy-identity bug persists for that path | A / B / C | A | Deserialize a `RunRecord` JSON without the two fields and project it; both public fields are null with a reason | Fixed | [AUD-2026-11-29-18](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-25 | Minor | execution-plans/refactor | The 2026-11-30 refactor follow-up is `Verified` on implementer self-checks, and V03 claims 8 release tests where 14 exist | `docs/execution-plans/2026-11-30/refactor-followups.md:4,144-157`; `crates/quantrule-governance/src/checks/releases/tests.rs` (14 `#[test]`); `docs/refactors/2026-11-29/whole-project-refactor.md:4`; `docs/workflows/refactor-workflow.md:74-81` | The closure overstates independent verification and records a wrong test count; a reader cannot tell self-check from the Refactor Verifier's pass | A / B / C | A | The count is 14; a Refactor Verifier row exists, or the plan/assessment move back to `In Review`; a checker fixture with only an implementer reviewer fails | Fixed | [AUD-2026-11-29-19](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-26 | Minor | docs/currency | The architecture status index says `Unreleased` is empty after the 2026-11-30 fixes added ten entries | `docs/architecture/README.md:55`; `CHANGELOG.md:19-59` | A release operator believes no change is pending and can miss the entries in a release checklist | A / B | A + B | The row no longer says empty; a checker fixture with Unreleased entries fails the comparison | Fixed | [AUD-2026-11-29-14](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-27 | Minor | deploy/TLS | `make pki` checks only certificates; a missing private key is reported as `pki: ready` and fails at stack startup | `tools/pki.sh:55-64`; `Makefile:31-32`; key generation at `tools/pki.sh:110-158` | An operator is misled by a green ready message; recovery is `--force` (rotating every certificate) or manual OpenSSL | A / B / C | A + B | Remove `pki/postgres/server.key` from a temporary PKI; rerun the script; it regenerates the key or exits nonzero, and a complete PKI still reports ready | Fixed | — |
| AUD-2026-11-30-28 | Minor | release/checker | The release checker does not bind a note's `- Commit:` line or a current-tag map key to the tag/note it names | `crates/quantrule-governance/src/checks/releases/mod.rs:77-102`; `checks/releases/tags.rs:117-140`; `docs/releases/2026-11-29/v1.6.3.md:5`; `.github/workflows/release.yml:566-591` | A note can claim a different commit than the tag; a map key can publish another note under the wrong version; the release record is not reproducible from its note | A / B / C | A + C | A fixture with a wrong `Commit:` or a map key pointing at another note fails; the current notes and the documented `v0.2.0` alias pass | Fixed | [AUD-2026-11-29-13](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-29 | Minor | release/checker | `release-audit` selects the latest note by full-path lexical order, not by semantic version or date | `crates/quantrule-governance/src/checks/release_audit.rs:76-94` | A same-date `v1.6.9`/`v1.6.10` pair can make the gate validate the older note; a missing audit status on the actual latest note passes | A / B / C | A | A fixture with `v1.9.0` and `v1.10.0` selects `v1.10.0`; the current tree selects `v1.6.3`; a missing audit status on the selected note fails | Fixed | [AUD-2026-11-29-12](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-30 | Minor | docs/backtest | The Backtest Workflow says a model-only `quantrule.run/v3` config is allowed for the model tier; both `run submit` and `research create` refuse it | `docs/workflows/backtest.md:53-58`; `docs/workflows/run-contract.md:175-179`; `crates/quantrule-evidence-service/src/routes/runs.rs:163-168`; `routes/research/mod.rs:249-263` | A researcher following the backtest runbook freezes a config that no evidence path accepts; the three documents contradict each other on the model tier's identity | A / B / C | A + C | The doc no longer says v3 is allowed; a `run submit` v3 test returns `run.invalid`; a doc check fails when the workflow and run contract disagree | Fixed | [AUD-2026-11-29-21](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-31 | Minor | simulation/verdict | A missing check measurement is published as zero | `crates/quantrule-simulation-service/src/research.rs:540-549`; `crates/quantrule-simulation/src/check.rs:151-166`; `crates/quantrule-shell/src/output/simulation.rs:52-58` | An empty filtered set is presented as a measured zero mean/hit rate; a reader can misinterpret it as a zero-edge result | A / B | A | A check with an empty filtered set returns null and prints `none`; a valid zero mean prints `0`; a test covers both | Fixed | [AUD-2026-11-29-50](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-32 | Major | data/gap | Gap evidence is not published; a whole-bucket gap passes the documented quality gate | `crates/quantrule-data/src/timeframe_set.rs:20-33,123-127,164-180`; `crates/quantrule-data/src/ladder.rs:60-66,129-160`; `crates/quantrule-data-service/src/inspect.rs:97-132`; `docs/workflows/data-lifecycle.md:72,138`; `docs/manual/02-data.md:74-75` | A ten-minute M1 gap aligned to M5 boundaries yields two complete M5 bars and `partial_buckets: 0`; the engine records the gap but no route, API field, status, or report publishes it; `inspect` uses `LadderSummary`, which has no gap state | A / B / C | A + B | An M1 `00:00–00:04` + `00:15–00:19` fixture returns M5 `bars: 2, partial_buckets: 0, gaps: 1, missing: 2`; a complete fixture returns zero gaps; a mid-series partial reports a gap, not a trailing partial | Fixed | [AUD-2026-11-29-35](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-33 | Major | data/configs | Repository v5 configs are listed valid without resolving pack/signal references; submit then reports the config unknown | `crates/quantrule-data-service/src/configs/scan.rs:90-108`; `routes/configs.rs:103-145`; `configs/store.rs:22-25`; `configs/references.rs:42-51`; `crates/quantrule-runtime/src/client/http.rs:418-431`; `client.rs:288-293`; `crates/quantrule-evidence-service/src/routes/runs.rs:87-125`; `config/examples/verify-v5/run.json:8-20` | `config list` and the browser show a v5 example as `valid` while its all-zero pack references cannot resolve; `run submit` gets `pack.not_found`, the runtime client flattens the 404 to `None`, and evidence reports `config.invalid: config ... is unknown`; the upload path refuses the same config | A / B / C | A + C | On a stack with no packs, `config list` shows the example invalid with the missing pack id; `run submit` returns `pack.not_found`, not "config is unknown"; replacing the references with registered frozen packs lists valid and submits; a wrong-hash upload still returns `config.invalid` | Fixed | [AUD-2026-11-29-27](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-34 | Major | model/events | Duplicate configured RSI thresholds and EMA pairs emit duplicate event records | `crates/quantrule-app/src/config/model_v4.rs:371-431`; `crates/quantrule-model/src/events/signal.rs:262-324`; `crates/quantrule-model/src/timeframe.rs:302` | `rsi_levels: [50,50,70]` emits two identical `signal.rsi_threshold` records on the 50 crossing; duplicate `ema_pairs` emit two identical `signal.ema_pair_cross` records; the parser checks count and ordering but not uniqueness | A / B / C | C | A duplicate-level/pair config is rejected; a detector test with duplicate pairs emits one record per distinct relationship; the signal golden fixture is unchanged | Fixed | — |
| AUD-2026-11-30-35 | Major | model/events | Trend-continuation suppresses a new-direction conjunction | `crates/quantrule-model/src/events/trend.rs:86,104`; `docs/registry/indicators.json:2132` | `previous` is a `bool`, so a direct `+1 → -1` flip with no false bar emits no short-side `signal.trend_continuation`; the record carries a direction and the registry formula includes it; the intended flip semantics need Quant confirmation | A / B | A | A synthetic +1 → -1 fixture without a false bar emits two records; the aligned-uptrend test still passes; a model behavior change needs the Quant roles | Fixed | — |
| AUD-2026-11-30-36 | Major | model/events | Session-range expansion/contraction compares across the session boundary | `crates/quantrule-model/src/events/session.rs:129-168`; `docs/registry/indicators.json:4328,4346` | At the first bar of a new session, `previous_inside` is false and the comparison uses the prior session's `last_inside_range`; a first-bar range of 1.6 ATR after a prior last range of 1.0 ATR emits an expansion even though the new session never crossed 1.5 within itself | A / B | A | A two-session fixture with a prior last range ≤1.5 and a next first range >1.5 emits no expansion; a within-session ≤1.5 → >1.5 transition still emits | Fixed | — |
| AUD-2026-11-30-37 | Major | model/progression | A terminal progression leg publishes stage 5 while its target is unstable (the target-stability clause of AUD-37) | `crates/quantrule-model/src/progression/leg.rs:376-380,832-851`; `AGENTS.md:163` | The terminal branch sets `stage = Some(5)` before the `!target_stable` guard; the test asserts stage 5 while `target_stable` is false; the contract says stage is null while the target is unstable; a strategy/report selecting a terminal leg sees a terminal stage before readiness | A / B | A | A terminal leg revised one bar before termination publishes `stage_code = None` until `target_stable`; a bar invariant asserts `target_stable_code == 0` implies `stage_code.is_none()`; AUD-37's origin case also publishes `None` | Fixed | [AUD-2026-11-29-37](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-38 | Major | model/registry | Registry formulas still differ from the implemented predicates for new event rows | `docs/registry/indicators.json:2184,2209,3300,4446-4454`; `crates/quantrule-model/src/events/compression.rs:290-309,358-381`; `crates/quantrule-model/src/readings/extended/structure.rs:197`; `crates/quantrule-model/src/events/session.rs:408-409`; `crates/quantrule-model/src/events/signal.rs:415-454` | `signal.compression_range` names `coiling_atr*ATR` but the code uses the `COILING_CODE` context; `compression_range_onset` says first bar but emits at the last bar of the first completed window; `opening_range_sweep` omits the prior-bar test; `level.strength_test` says 0.2 ATR while the reading uses 0.25; `ema_stack_change` says a two-way sign change but the code uses the three-way state; the verification matrix marks formula evidence | A / B / C | A + C | One fixture per row asserts the chosen semantics; the registry and matrix name the real evidence; the five rows already in AUD-39 are not repeated | Fixed | [AUD-2026-11-29-39](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-39 | Minor | data/inspect | `inspect candles` discards the recomputed inspection and returns the catalog summary | `crates/quantrule-data-service/src/routes/inspect.rs:86-93`; `crates/quantrule-data-service/src/inspect.rs:1-5`; `crates/quantrule-shell/src/command/help.rs:292-296`; `docs/manual/02-data.md:35,79-81` | `load_inspection` reads and verifies the bytes and computes `inspect(&bytes)`, then the route binds `_inspection` and returns `record.summary`; a catalog/bytes divergence is invisible, and the help/manual call the command evidence | A / B / C | A | Seed a correct-hash catalog row with wrong counts; `inspect candles` returns the recomputed values or a typed inconsistency; `dataset show` still returns the catalog row | Fixed | — |
| AUD-2026-11-30-40 | Minor | data/artifacts/retention | Signal-artifact retention has no production caller, and its cross-replica object delete is unguarded | `crates/quantrule-data-service/src/artifacts/routes.rs:51,500-554`; `artifacts/mod.rs:5-8,28`; `state.rs:68-71`; `docs/architecture/research-artifacts.md:129-133`; `docs/architecture/data-active-active.md:120-124`; `rg "artifacts/collect"` finds only the route and tests | The 30-day collect route is never scheduled or called; if wired, a two-replica `collect` (row delete → commit → object delete) can interleave with `register_artifact` (put → insert) and leave a row without bytes; the active/active doc says the artifact routes do not delete bytes | A / B / C | A | A clock-injected test keeps a referenced signal and collects an expired one; a two-store register/collect race keeps the new row readable; `rg` finds a real caller/scheduler | Fixed | [AUD-2026-11-29-10](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-41 | Minor | data/docs | The source guide names retired commands and a nonexistent CSV contract; the accepted shape is undocumented and common encodings fail | `data/sources/README.md:8,15-19`; `docs/architecture/command-surface.md:236-240`; `crates/quantrule-shell/src/command/help.rs:739-754`; `docs/manual/02-data.md:15`; `crates/quantrule-data-service/src/ingest.rs:326-353`; `crates/quantrule-data/src/time.rs:83-101` | `data/sources/README.md` tells the operator to run `quantrule fetch`, `timeframes`, and `market-state`, all retired; it points to a "CSV contract in the repository README" that does not exist; the exact 5/6-column, case-insensitive header, `+00:00` timestamp, and no-BOM/quotes/ISO-Z rules are only in code | A / B / C | A | `rg` finds no retired command in the source guide; the CSV contract link resolves; a file following the exact shape uploads; a BOM/ISO-Z file uploads or returns an error naming the expected shape | Fixed | [AUD-2026-11-29-30](../2026-11-29/whole-project-audit.md) |
| AUD-2026-11-30-42 | Minor | model/events | A lower Donchian-band test publishes the upper-band values | `crates/quantrule-model/src/events/extended/levels.rs:81-101`; `docs/registry/indicators.json:3246` | The test accepts a high-near-DH or low-near-DL touch but always publishes `primary_value = high` and `reference_value = upper`; a lower-band touch is indistinguishable from an upper-band touch; the per-row test asserts only presence | A / B | A | A lower-side fixture asserts `primary_value == low` and `reference_value == DL`; the upper-side case is unchanged; a lower-side golden row is added | Fixed | — |
| AUD-2026-11-30-43 | Minor | model/registry | ADX availability is one bar earlier than the first published value | `docs/registry/indicators.json:330`; `crates/quantrule-model/src/readings/adx.rs:50,354-362` | The registry says `2*n-1` closed bars; the first ADX is at index `2*period-1`, which is `2*period` closed bars (period 14 publishes at bar 28, not 27); the matrix availability row is `n/a` | A / B | A | A registry/doc assertion pins `2*n`; a model test pins the first ADX at index `2n-1`; the matrix is updated | Fixed | [AUD-2026-11-29-42](../2026-11-29/whole-project-audit.md) |

## Critical detail

### AUD-2026-11-30-01 — a committed submission can lose its references

- **Expected invariant:** A reference exists if and only if a live record
  owns it. A submission that returns an error must leave either no record
  and no reference, or the committed record with every reference.
- **Observed:** Run submission registers stage and signal artifact references
  before the run row exists, then registers the dataset reference
  (`crates/quantrule-evidence-service/src/routes/runs.rs:288-327`). It calls
  `runs.submit` and releases the references in the `Err` arm
  (`:348-393`). The Postgres store commits the run row and its outbox intent,
  then calls `load_run(...).await?`; a post-commit read failure returns
  `Err` with the row already committed (`postgres_runs.rs:116-124`). The
  memory store inserts the run, then records lineage and returns `Err` if
  that fails (`runs/memory.rs:314-318`). The stage path has the same shape:
  it registers the dataset reference, calls `stages.create`, and releases
  the dataset reference on `Err` (`routes/stages.rs:353-381`), while the
  Postgres store commits and then loads (`stage/postgres.rs:320-326`).
  Separately, a `?` on a stage add, signal add, `register_dataset_reference`,
  or the `clock::now_utc()` argument returns before any release, leaving
  `run:<id>` references with no run row.
- **Root cause:** The route treats every store `Err` as “no row was written”
  and compensates only the dataset reference, while the stores have a
  commit-then-read sequence and the artifact references are a separate,
  unguarded set of remote writes.
- **Impact:** A live queued run can lose its dataset reference; the dataset
  can then be erased while the run cites it. A committed stage can lose its
  dataset reference. A run can lose its model-stage or signal citation, so
  the stage/signal can be deleted while the run still cites it. A failed
  pre-row submission can pin a stage or signal with no run to release it,
  and the run cannot be erased because it does not exist.
- **Affected contracts/docs:** `docs/architecture/history-retention.md`;
  `docs/architecture/cross-database-consistency.md`;
  `docs/workflows/run-contract.md`; the stage surface.
- **Options:**
  A. Make the store return a committed outcome even when the post-commit read
  fails (for example, construct the record from the written `NewRun`/`NewStageRun`),
  and have the route check row existence before releasing anything.
  B. Write a durable submission intent/reference set before the remote
  registrations and let one reconciler either complete or release it; the
  route never releases on an ambiguous store error.
  C. Compensate every failure path and make the store expose whether the row
  was committed.
- **Recommendation:** A + B. The store must not turn a committed write into
  an ambiguous `Err`; the reference set should have one durable owner.
- **Verification:** A fake run store that inserts and then returns `Err`
  leaves the dataset/stage/signal references present. A fake stage store that
  commits and then returns `Err` leaves the stage dataset reference present.
  A fake data client that fails the signal add or the dataset register leaves
  no `run:<id>` stage/signal reference. A retry of either submission
  succeeds. The existing memory stores can be wrapped for the fault
  injection.
- **Links:** `AUD-2026-11-29-02` (the same commit-then-release class for
  research), `AUD-2026-11-29-09`/`-10` (the reference graph this fix added).

## Major detail

### AUD-2026-11-30-02 — stage references are added outside the retention gate

- **Expected invariant:** A reference insert and a stage delete/TTL are one
  critical section (`stage/gate.rs:1-14`; `AUD-2026-11-29-08`, `-10`).
- **Observed:** `delete_stage` takes `state.stage_gate`
  (`routes/stages.rs:619-624`), and retention takes it
  (`stage/retention.rs:128-132`). The reference-add route does not
  (`routes/stage_internal.rs:172-199`), and run submission calls
  `StageStore::add_artifact_reference` directly without it
  (`routes/runs.rs:288-313`). The data service’s parallel artifact route does
  take its `artifact_gate` (`crates/quantrule-data-service/src/artifacts/routes.rs:459-465`).
- **Impact:** Retention can select an expired stage because it sees no
  reference, then the add commits after the delete and before the blob
  removal. The run/signal cites a deleted model stage; a later signal-mode
  run fails.
- **Options:** A. Take `stage_gate` in the add/release routes and the
  run-submission reference block. B. Move the insert under the stage store’s
  advisory lock/transaction. C. Add a deletion tombstone and re-check.
- **Recommendation:** A + B.
- **Verification:** A two-session/interleaving test adds a citation while
  delete is between its check and commit; the stage and blob survive.

### AUD-2026-11-30-03 — pre-fix citations are not backfilled

- **Expected invariant:** A live run or signal citation protects its model
  stage after an upgrade (`docs/architecture/history-retention.md:40,70-81`).
- **Observed:** Migration 25 creates the table and index only; the startup
  reconcile scans dataset references, not stage citations
  (`reconcile.rs:29-84`); the new write paths add citations only for new
  records.
- **Impact:** A run or signal created before #1289 can lose its model stage
  after the 30-day TTL; the run becomes unreproducible and a new
  signal-mode run fails.
- **Options:** A. Backfill run citations from `runs.runs.model_artifact_id`
  and `runs.run_lineage_references`. B. Backfill signal citations from the
  signal document’s `model_artifact_id`, or require a one-time recomputation.
  C. Record a dated human residual for pre-fix records.
- **Recommendation:** A for runs, B or C for signals.
- **Verification:** Seed a pre-migration run/signal, run reconcile, assert the
  citations, then assert TTL skips the stage.

### AUD-2026-11-30-04 — a shared-run erase leaks the first profile’s citations

- **Expected invariant:** A profile’s citation is released when its
  submission is removed; the remaining profile’s citation still protects the
  artifact.
- **Observed:** `erase` deletes only the profile’s `runs.submissions` row and
  sets `removed_run = remaining == 0` (`postgres_runs.rs:451-525`). The
  route releases stage/signal citations only inside `if receipt.removed_run`
  (`routes/runs.rs:591-635`). Stage delete/TTL protects an artifact if any
  profile cites it (`stage/postgres.rs:719-731,828-836`). The existing test
  checks only that the shared run row survives (`tests/retention.rs:163-208`).
- **Impact:** The first profile’s citation remains forever; the shared model
  stage or signal is permanently protected, defeating TTL/delete. The only
  workaround is direct database surgery.
- **Options:** A. Release the erasing profile’s citations whenever its
  submission is removed, with a durable release tombstone. B. Store one
  run-level citation and release it when the last submission and the run row
  are removed. C. Add a sweep for citations whose `(profile, reference_id)`
  has no submission.
- **Recommendation:** A + C.
- **Verification:** Two-profile shared promoted run: erase A, assert A’s
  citation is gone and B’s remains; erase B, assert stage delete succeeds; a
  failed release is retried.

### AUD-2026-11-30-05 — erase reports success before bytes are durably deleted

- **Expected invariant:** An erase removes the record and its bytes; a failed
  object delete is recorded and retried; the receipt reports the bytes
  actually removed or explicitly unavailable (`docs/architecture/history-retention.md`).
- **Observed:** Simulation erase deletes only the database row and writes
  `bytes=0` (`crates/quantrule-simulation-service/src/postgres.rs:613-630`);
  the two mark mirrors under `simulation/runs/<id>/` are never deleted
  (`research.rs:630-643`). Run and stage erase delete the row in a
  transaction, then attempt object deletion outside it and only log a
  failure (`routes/runs.rs:591-599`; `routes/stages.rs:644-655`); once the
  row is gone there is no retry path.
- **Impact:** Erased simulation marks remain readable. A transient store
  failure permanently leaves run/stage bytes while the tombstone/receipt
  says they were removed.
- **Options:** A. Write an object-deletion tombstone in the delete transaction
  and sweep it; report bytes only after success. B. Delete objects before the
  row and keep a `deleting` state. C. Add the simulation mirror keys to the
  delete and count their bytes.
- **Recommendation:** A + C.
- **Verification:** A store that fails one delete leaves a pending tombstone
  and the next sweep removes the object; the receipt reports pending or the
  actual bytes; an erased simulation has no mirror object.

### AUD-2026-11-30-06 — the renderer deletes operator secrets and PKI

- **Expected invariant:** The deploy contract says the renderer “removes only
  its own outputs, leaves an operator's file alone”
  (`docs/config/2026-11-22/deploy-v3.md:214-216`).
- **Observed:** `render_v3` calls `prepare_output` after loading the
  descriptor values. `prepare_output` checks only for a filesystem root and a
  symlink, then removes `secrets`, `pki`, `stack.yaml`, `render.json`, and
  other fixed names unconditionally (`crates/quantrule-deploy/src/render/mod.rs:260-320`).
  `remove_existing` uses `remove_dir_all` (`:398-415`). The test only proves
  a `keep.txt` survives (`:565-602`). The `render.json` marker is in the
  deletion list and is never read.
- **Impact:** `qr-deploy render … --out .` on a directory containing the
  local `pki/` and `secrets/` deletes the root/intermediate CA private keys
  and source secret files; the rendered `pki/` has public bundles and leaves,
  not the offline root key. Recovery rotates every certificate.
- **Options:** A. Require an empty directory or a renderer-owned
  `render.json` and delete only its listed paths. B. Render to a temp
  directory and atomically rename. C. Refuse when a fixed name exists and is
  not in the existing manifest.
- **Recommendation:** A + C.
- **Verification:** A pre-created `pki/ca/root.key`, `secrets/token`, and
  foreign `stack.yaml` survive or the command refuses before deleting; a
  legitimate re-render still removes its own stale files.

### AUD-2026-11-30-07 — a compiled registry is classified as docs

- **Expected invariant:** A path compiled into an engine runs the full gate
  (`AGENTS.md` §4; `docs/workflows/change-scope.md`).
- **Observed:** `class_path` sends every `docs/**` path except port-parity to
  `Mode::Docs` (`crates/quantrule-governance/src/gate.rs:223-272`). The
  registry is read by `quantrule-backtest/build.rs:29-30` and embedded by
  `quantrule-app/src/config/spec/mod.rs:23`. `gate plan` prints `mode: docs`.
- **Impact:** A registry-only PR can change generated event roles and config
  parsing while only the documentation checkers run; the tests that would
  catch the change are skipped.
- **Options:** A. Classify the registry and every build-time input as
  `full`. B. Move the build input under `crates/` and generate the docs
  mirror. C. Generate a checked-in Rust table and gate it as `full`.
- **Recommendation:** A + B.
- **Verification:** `gate plan` prints `full`; a classifier test covers the
  path; the backtest/app tests run.

### AUD-2026-11-30-08 — the release plan still instructs signing

- **Expected invariant:** The release boundary is unsigned by design
  (`docs/workflows/release-operations.md:203`;
  `docs/releases/2026-11-29/v1.6.3.md:12`).
- **Observed:** `./tools/release.sh --plan` prints a live “operator signs”
  step followed by `sign`, `verify`, and `bundle`
  (`tools/release.sh:125-151`); the Makefile calls `release-verify` “Verify a
  signed digest locally” (`Makefile:123-130`); the workflow header still
  names the manual signing step (`.github/workflows/release.yml:7`).
- **Impact:** An operator follows an unsupported step and expects a signature
  asset; the runbook contradicts the workflow and ADR-PC-001.
- **Options:** A. Update the plan/Makefile/CI comment to the unsigned path
  and label the signing commands historical. B. Keep signing optional with
  a checker. C. Remove the commands.
- **Recommendation:** A.
- **Verification:** `--plan` has no positive signing step; `make help` marks
  signing historical; no current release instruction names a signature.

### AUD-2026-11-30-09 — the worker does not compare its image digest

- **Expected invariant:** A worker executes only a run/stage whose recorded
  `image_digest` equals its own build (`docs/workflows/run-contract.md:385-387`).
- **Observed:** The evidence service records its `QR_IMAGE_DIGEST`
  (`routes/runs.rs:205-214`). `WorkerServices` and `StageWorkerServices`
  carry no image digest (`backtest/worker.rs:72-87`; `stage/worker.rs:61-70`),
  and the process functions never compare one. The worker reads its digest
  only for logging and metrics (`main.rs:53-64,137-151`).
- **Impact:** A run submitted under image A can be claimed and executed by a
  worker running image B; the record still names A. The canonical digest is
  attributed to the wrong build during a rolling deploy.
- **Options:** A. Pass the worker digest into the services and refuse a
  claim on mismatch. B. Have the claim endpoint take the worker digest and
  filter. C. Remove the image from the identity (not recommended).
- **Recommendation:** A + B.
- **Verification:** `QR_IMAGE_DIGEST=sha256:other` does not claim or fails a
  run submitted under the default digest; the same-digest worker succeeds;
  the stage equivalent passes.

### AUD-2026-11-30-10 — the strategy stage's giveback never fires and its time stop is early

- **Expected invariant:** The stage position has the same entry/excursion
  semantics as the execution position, or the stage refuses a config that
  needs execution feedback.
- **Observed:** `strategy/run.rs` builds `StrategyPosition::opened`, which
  leaves `entry_price`, `entry_atr`, `unrealized_atr`, `mfe_atr`, and
  `mae_atr` as `None` (`crates/quantrule-backtest/src/intent.rs:262-275`).
  The giveback exit requires `mfe_atr` and `giveback_atr()`
  (`strategy/event.rs:459-475`), so it can never fire. The stage increments
  `bars_held` at the top of the next iteration (`strategy/run.rs:246-249`),
  while the engine computes `last_bar - entry_bar` on the fill bar as 0
  (`execution/engine/mod.rs:592-613`), so `time_stop_bars` exits one decision
  bar early. `compression_bracket` is refused; `giveback_atr` is not.
- **Impact:** A supported event-composite exit is silently absent from the
  diagnostic decisions, and the documented time-stop differs from the
  coupled run.
- **Options:** A. Simulate the next-open fill and excursion fields in the
  stage, sharing the execution engine. B. Refuse `giveback_atr` and document
  the time-stop offset. C. Run the stage through the real execution seam.
- **Recommendation:** A + C.
- **Verification:** A giveback fixture matches the coupled exit bar;
  `time_stop_bars = 1` matches; the test fails before the fix.

### AUD-2026-11-30-11 — the stages cannot run a v5 config

- **Expected invariant:** A stage command accepts a valid current config, or
  rejects the unsupported schema at submission with a typed error.
- **Observed:** `stage/strategy.rs:204-219` requires `run.json.strategy`; v5
  rejects `strategy` and points to `strategy_pack`
  (`crates/quantrule-app/src/config/run.rs:537-552`). The portfolio stage
  calls `run_execution`, whose `RunConfig::load` uses `NoReferences` and
  cannot resolve a v5 `strategy_pack` (`stage/portfolio.rs:158-171`;
  `stages/execution/run.rs:191-192`). The stage surface lists both commands
  without a schema caveat (`docs/architecture/stage-surface.md:79-81`).
- **Impact:** A valid v5 stage submission is queued and then fails; the
  Workbench/CLI cannot inspect the current research configs.
- **Options:** A. Resolve the v5 references in the stage executors. B. Reject
  v5 at stage submission and document v4-only. C. Export a v4 config.
- **Recommendation:** A; B as a short-term guard.
- **Verification:** v5 stage fixtures produce decisions/fills, or a v5
  submission returns `stage.invalid` before queuing.

### AUD-2026-11-30-12 — the manifest write is not lease-fenced

- **Expected invariant:** Only the current lease term can write the shared
  run manifest.
- **Observed:** The worker checks `stopped` before the manifest write
  (`backtest/worker.rs:341-355`), but `stopped` returns true only for a lost
  heartbeat or a `Cancelled` run (`:434-449`), not for a `Running` record
  with a newer `lease_term`. It then writes
  `runs/<id>/manifest.json` unconditionally (`:356-366`) and only afterward
  calls `computed`, which rejects the stale term (`:367-380`). The manifest
  key is run-scoped, not term-scoped (`service-api/src/manifest.rs:112-116`).
- **Impact:** A stale worker can overwrite a live attempt's manifest and make
  finalization fail with a manifest/record mismatch.
- **Options:** A. Evidence writes the manifest from the computed refs; the
  worker never writes the shared key. B. Use a term-scoped key. C. Re-check
  the term or use a conditional put.
- **Recommendation:** A + B.
- **Verification:** A newer-lease record plus a stale worker leaves the live
  manifest readable; a cancel after the last check leaves no manifest.

### AUD-2026-11-30-13 — a misspelled token variable starts the gateway unauthenticated

- **Expected invariant:** An unknown `QR_*` secret-adjacent variable is
  rejected or warned; a missing token is not silently treated as the
  deliberate unauthenticated profile.
- **Observed:** `Config::from_env` collects every `QR_*` key
  (`crates/quantrule-runtime/src/config.rs:562-566`), but
  `from_values_with_reader` resolves only the six listed secret variables and
  `from_resolved_map` reads only the fixed known keys (`:600-853`). Unknown
  keys are ignored. The gateway auth middleware returns `next.run` when
  `token_source` is `None` (`crates/quantrule-gateway/src/auth.rs:44-46`).
- **Impact:** `QR_BEARER_TOKEN_FIL` (or any near miss) is ignored; no token
  source is configured; every API route bypasses the bearer check. A
  one-character deployment typo disables the only application auth control.
- **Options:** A. Declare a complete allowlist and reject any other `QR_*`.
  B. Reject near misses of secret-bearing prefixes and warn for other unknown
  keys. C. Document the ignore and add a deployment preflight.
- **Recommendation:** B now, A as the stricter end state.
- **Verification:** A child process with `QR_BEARER_TOKEN_FIL` and no exact
  token variable returns a typed config error and never serves; a valid
  token file still authenticates.

### AUD-2026-11-30-14 — the body read is outside the request deadline

- **Expected invariant:** Every internal call is bounded by the documented
  30-second deadline for headers and body.
- **Observed:** `send_once` wraps only `self.transport.send(request)` in the
  timeout (`crates/quantrule-runtime/src/client/http.rs:280-283`); the
  `Limited::collect` body read is outside it (`:295-303`). `post_json`
  (`:457-486`), the model bundle (`client/model.rs:60-70`), and the evidence
  lifecycle calls (`client/evidence.rs:112-130,180-205`) use that path.
- **Impact:** A stalled response body can hang a worker claim/completion or
  model-bundle call indefinitely, holding a worker slot and lease.
- **Options:** A. Move the timeout around the entire body read. B. Add a
  per-chunk/body deadline. C. Configure a hyper read timeout.
- **Recommendation:** A.
- **Verification:** A fake upstream sends headers and stalls the body;
  `EvidenceClient::computed` and `ModelClient::bundle` return
  `ClientError::Timeout` within the deadline; the test has an outer timeout.

### AUD-2026-11-30-15 — a research action can replace a different selected run

- **Expected invariant:** An action response belongs to the run on screen; a
  human decision posts to the selected run.
- **Observed:** `submit`, `compare`, and `decide` check only
  `at !== generation` (`apps/web/src/lib/research.svelte.ts:156-218`);
  `select` clears detail/comparison and sets the new id (`:105-126`), but a
  late A response still writes `detail`/`comparison` under B. The panel
  renders `view.detail` without checking `selected`
  (`apps/web/src/lib/ResearchPanel.svelte:251,285,330`).
- **Impact:** A human can read A’s comparison under B and record a decision
  against A. Research memory is corrupted or materially misleading.
- **Options:** A. Discard unless `selectionIsCurrent(at, id, generation,
  selected)`. B. Add a per-selection action token. C. Render detail only when
  `detail.improvement_id === selected`.
- **Recommendation:** A + C.
- **Verification:** A deferred A/B test keeps B selected and posts no
  decision to A.

### AUD-2026-11-30-16 — a missing asset is cached as immutable HTML

- **Expected invariant:** An unknown page falls back to `index.html`; a
  missing asset is not a page and is not cached as an immutable response.
- **Observed:** `serve` falls back to `index.html` for any missing path
  (`crates/quantrule-gateway/src/static_files.rs:29-35`). The cache header is
  chosen from the request path, so `/assets/missing.js` gets
  `public, max-age=31536000, immutable` while the body is `index.html`
  (`:40-52`). The test covers an existing asset and an unknown page, not a
  missing asset (`tests/static_client.rs:49-75`).
- **Impact:** After a deploy, a renamed asset returns HTML as a JS module;
  the app fails to load and the immutable cache keeps the poison.
- **Options:** A. Return 404 for missing `/assets/` paths and keep the SPA
  fallback for pages. B. Fall back only for `Accept: text/html` and
  `no-cache`. C. Never emit immutable for the fallback.
- **Recommendation:** A + C.
- **Verification:** `/assets/missing.js` returns 404, or at minimum `no-cache`
  and `text/html`; the existing unknown-page test passes.

### AUD-2026-11-30-17 — the shell has no `simulation show`

- **Expected invariant:** Both clients reach one use case; the shell can read
  the detail the browser shows (`AGENTS.md` §2/§3).
- **Observed:** The browser detail shows premise, bundle, inputs, digest,
  seed, criteria, data/model/registry identity, and partition
  (`apps/web/src/lib/SimulationRunDetail.svelte:104-134`). The shell registers
  only list/create/windows/mark/marks/oracle/check/decide
  (`crates/quantrule-shell/src/command/help.rs:351-413`) and prints only
  `sim_id status windows marks premise` (`output/simulation.rs:16-25`).
- **Impact:** A browser-created run cannot be reproduced or audited from the
  shell; the agent cannot name its identity.
- **Options:** A. Add `simulation show <sim_id>` with the detail fields.
  B. Extend `simulation list` (changes an existing output). C. Declare the
  detail browser-only.
- **Recommendation:** A.
- **Verification:** A shell test runs `simulation show` and asserts the
  fields; the parity fixture includes the command.

### AUD-2026-11-30-18 — validation and holdout access is not one-shot

- **Expected invariant:** Validation is one-shot per hypothesis; the holdout
  is opened once, with every access recorded
  (`docs/workflows/run-contract.md:272-292`;
  `docs/workflows/improvement-workflow.md:126,144`).
- **Observed:** `research create` accepts every create without consulting
  prior partition access (`routes/research/create.rs:35-119`); every
  `portfolio_holdout` run is labeled `holdout_access: final`
  (`routes/research/mod.rs:187-190`); the decision records only the human
  note (`routes/research/decision.rs:97-112`). `ValidationLedger` exists in
  `crates/quantrule-research/src/split.rs:139-167` but has no service caller.
- **Impact:** The 2025 holdout and validation partitions can be read
  repeatedly under new ids or small config changes, defeating the
  data-snooping control while the record still says `final`.
- **Options:** A. Add an access ledger keyed by profile/tier/partition/
  hypothesis and enforce one access with a unique index; a human reset writes
  a new access. B. Enforce a partial unique index for holdout and a
  per-hypothesis validation counter. C. Persist `ValidationLedger` per
  program and copy the access index into the decision note.
- **Recommendation:** A + C, with the human approving the reset policy.
- **Verification:** The first holdout submit succeeds; a second returns
  `research.conflict`; a byte-identical rerun is idempotent; a human reset
  permits exactly one more access and names the index.

### AUD-2026-11-30-19 — criteria typos silently change the tested set

- **Expected invariant:** A criteria JSON that begins with `{` is strict; a
  typo is refused (`crates/quantrule-simulation-service/src/criteria.rs:155-168`).
- **Observed:** `sides.retain(|side, _| side == "long" || side == "short")`
  silently drops every other key (`:296-307`). `atr_bucket` treats any value
  other than `"ge1"` as the `lt1` branch (`crates/quantrule-simulation/src/check.rs:421-427`).
  `sides: {"lng": …}` runs only the valid side; `atr_bucket: "ge2"` behaves as
  `lt1`.
- **Impact:** A mistyped criteria document produces a different filtered set
  than declared; a one-sided check can be read as if both sides were tested.
- **Options:** A. Make `atr_bucket` an enum. B. Validate every side key and
  filter value in `check_config`. C. Do both and validate the other string
  fields.
- **Recommendation:** C.
- **Verification:** `atr_bucket: "ge2"` and `sides: {"lng": …}` return
  `simulation.mark_invalid`; valid `ge1`/`lt1` and long/short pass.

### AUD-2026-11-30-20 — a two-sided check passes with one failing side

- **Expected invariant:** A two-sided rule passes only when every declared
  side survives, or the criteria name one tested side.
- **Observed:** The overall verdict is `Survives` if **any** side survives
  (`crates/quantrule-simulation/src/check.rs:648-660`); `passed` is that
  verdict (`research.rs:551`); `failures` is built from
  `record.results.first()` only (`:553-588`); the shell prints those fields
  (`output/simulation.rs:42-89`).
- **Impact:** Long surviving and short failing yields `passed: true` with an
  empty failure list; a one-sided survivor can be promoted.
- **Options:** A. Require every declared side to survive, or add a
  `tested_side`. B. Remove the flattened summary and require the sides table.
  C. Require a primary side for two-sided criteria.
- **Recommendation:** A + C.
- **Verification:** Long `survives` + short `no_pattern` returns
  `passed=false` and a short failure; both survive returns true.

### AUD-2026-11-30-21 — the check response hides the tested identity

- **Expected invariant:** The check response identifies the event, event
  code, window, cost, control, identity, and per-side filter
  (`docs/workflows/simulation-research.md:139-140`).
- **Observed:** `CheckView` has only `inputs_digest`, `events`, the first
  side’s aggregate numbers, `passed`, `failures`, `verdict`, `thresholds`,
  and `sides` (`crates/quantrule-simulation-service/src/research.rs:165-209`);
  it omits `event`, `event_code`, `from`, `to`, `cost_bps`, the control mode,
  and each side’s filter. `window_spec` defaults to every bundle event, and
  `check_config` defaults to the numerically lowest code
  (`criteria.rs:185-200,267-270`). The shell prints only the summary
  (`output/simulation.rs:42-89`).
- **Impact:** A check can run on an event the premise never named; neither
  client can verify the rule, event, cost, or window behind the verdict.
- **Options:** A. Include the identity and filter fields in `CheckView` and
  print them. B. Require an explicit event/filter for prose criteria when the
  bundle has more than one code. C. Do both and include the record identity
  in the run detail.
- **Recommendation:** C.
- **Verification:** A bundle with codes `[1,149]` and prose criteria is
  refused or its default is named; the response includes event/window/cost/
  control/filter; the shell prints them.

### AUD-2026-11-30-22 — research create skips dataset coverage when both dates are present

- **Expected invariant:** A validation/holdout run reads data covering its
  declared window (`docs/workflows/run-contract.md:272-292`).
- **Observed:** `ensure_partition_window` returns `Ok(())` as soon as both
  `from` and `to` are present and inside the partition
  (`crates/quantrule-evidence-service/src/routes/research/mod.rs:302-314`);
  it fetches and compares the dataset only when a bound is missing
  (`:316-350`). `create` calls this helper before submitting
  (`create.rs:56-67`).
- **Impact:** A 2024 validation config with a 2023-ending dataset is
  accepted; the run can fail at the data stage or produce a partial-window
  result that is recorded as the one-shot validation.
- **Options:** A. Always fetch the dataset and require it to cover the
  declared window. B. Record coverage and block the decision when the window
  is not covered. C. Both.
- **Recommendation:** A + B.
- **Verification:** A 2024 config with a 2023-ending dataset returns
  `research.invalid`; a full 2024 dataset passes; a partial dataset is
  refused or the decision is blocked with a coverage reason.

## Data and model detail

### AUD-2026-11-30-32 — a whole-bucket gap is not published

- **Expected invariant:** A gap is recorded and inspectable; the
  data-lifecycle quality gate can reject or annotate an unexplained gap
  (`docs/workflows/data-lifecycle.md:72,138`).
- **Observed:** `TimeframeSet` records `Gap`s (`crates/quantrule-data/src/timeframe_set.rs:20-33,123-127,164-180`),
  but `LadderSummary`/`TimeframeCoverage` has no gap field
  (`crates/quantrule-data/src/ladder.rs:147-160`), `inspect` builds from
  `LadderSummary` and publishes only `bars`/`partial_buckets`
  (`crates/quantrule-data-service/src/inspect.rs:97-132`), and the only
  gap-bearing `TimeframeSet` path has no route caller.
- **Impact:** A ten-minute M1 gap aligned to M5 boundaries yields two
  complete M5 bars and `partial_buckets: 0`; the gap is invisible to
  `inspect timeframes`, the quality report, and the run artifacts.
  `partial_buckets` is documented as “trailing” although the writer emits a
  partial for any incomplete bucket, including a mid-series gap.
- **Options:** A. Add gap count/missing-minute fields to
  `LadderSummary`/`TimeframeCoverage` and publish them in the inspection.
  B. Reuse `TimeframeSet::gaps()` through a bounded series path and add the
  gap count to the tolerant quality report. C. Remove the “gap is recorded”
  claim.
- **Recommendation:** A + B.
- **Verification:** An M1 `00:00–00:04` + `00:15–00:19` fixture returns M5
  `bars: 2, partial_buckets: 0, gaps: 1, missing: 2`; a complete fixture
  returns zero; a mid-series partial reports a gap.

### AUD-2026-11-30-33 — a repository v5 config is valid without resolvable references

- **Expected invariant:** `valid` means the same on `config list`, `config
  show`, upload, and submit; a missing pack is `pack.not_found`, not an
  unknown config.
- **Observed:** The scan marks a v5 config `valid: true` after
  `RunConfig::load_v5_references` without resolving packs/signals
  (`crates/quantrule-data-service/src/configs/scan.rs:90-108`); `list_configs`
  returns it (`routes/configs.rs:103-118`); `internal_config` resolves it
  and returns `404 pack.not_found` (`:143-145`); the runtime client maps any
  404 to `None` (`crates/quantrule-runtime/src/client/http.rs:418-431`;
  `client.rs:288-293`); evidence reports `config.invalid: config ... is
  unknown` (`crates/quantrule-evidence-service/src/routes/runs.rs:87-125`).
  The shipped `config/examples/verify-v5/run.json` has all-zero pack ids.
- **Impact:** The list and browser show the example as runnable; Submit
  reports the config as unknown while the real defect is a missing pack.
  The upload path refuses the same config.
- **Options:** A. Resolve references for v5 configs in `list_configs` (or a
  cached validate step), set `valid: false` with the missing/retired pack,
  and preserve the upstream reference code through the client. B. Split
  `valid` into schema/reference validity. C. Replace the example references
  with registered frozen packs and exclude the zero-id examples from the
  runnable mount.
- **Recommendation:** A + C.
- **Verification:** With no packs, `config list` shows the example invalid
  with the missing pack id; `run submit` returns `pack.not_found`; replacing
  the references with registered frozen packs lists valid and submits; a
  wrong-hash upload still returns `config.invalid`.

### AUD-2026-11-30-34 — duplicate configured thresholds emit duplicate events

- **Expected invariant:** One underlying occurrence is never emitted twice
  (`AGENTS.md` §4).
- **Observed:** The v4 parser accepts exactly three `rsi_levels` and
  `ema_pairs` but does not require uniqueness
  (`crates/quantrule-app/src/config/model_v4.rs:371-431`); the detectors loop
  every configured value (`crates/quantrule-model/src/events/signal.rs:262-324`).
  `rsi_levels: [50,50,70]` emits two identical `signal.rsi_threshold`
  records; duplicate `ema_pairs` emit two identical
  `signal.ema_pair_cross` records.
- **Impact:** `events.csv` and the flat report count the same occurrence
  twice; a research event study overcounts.
- **Options:** A. Reject duplicate levels/pairs in the parser. B. Deduplicate
  by event identity in the detector. C. Both.
- **Recommendation:** C.
- **Verification:** A duplicate-level/pair config is rejected; a detector
  test with duplicate pairs emits one record per distinct relationship; the
  signal golden fixture is unchanged.

### AUD-2026-11-30-35 — trend-continuation discards the previous direction

- **Expected invariant:** The event marks the first bar on which the
  direction-specific conjunction becomes true; the registry formula includes
  `d` (`docs/registry/indicators.json:2132`).
- **Observed:** `previous` is a `bool`; `previous = active.is_some()` discards
  the direction (`crates/quantrule-model/src/events/trend.rs:86,104`). A
  direct `+1 → -1` flip with no false bar emits no short-side event.
- **Impact:** A signal-role event is missing on a sharp reversal; a strategy
  waiting for the short continuation cannot enter until the conjunction
  breaks and re-forms.
- **Options:** A. Track `Option<i8>` and emit whenever the active direction
  changes. B. Keep one event per continuous conjunction regardless of
  direction and document that a flip is not a new event (contract change).
- **Recommendation:** A, subject to Quant confirmation of the flip semantics.
- **Verification:** A synthetic `+1 → -1` fixture without a false bar emits
  two records; the aligned-uptrend test still passes.

### AUD-2026-11-30-36 — session-range comparison crosses the session boundary

- **Expected invariant:** The expansion/contraction comparison is within one
  session (`docs/registry/indicators.json:4328,4346`).
- **Observed:** At the first bar of a new session, `previous_inside` is false
  and `previous_range` is `last_inside_range` from the prior session
  (`crates/quantrule-model/src/events/session.rs:129-134`); the update at
  `:168` never resets it at the session end. A first-bar range of 1.6 ATR
  after a prior last range of 1.0 ATR emits an expansion even though the new
  session never crossed 1.5 within itself.
- **Impact:** A false context signal at the session open can pass a strategy
  filter; the event is not a within-session transition.
- **Options:** A. Reset the comparison baseline at the session boundary or
  require `previous_inside`. B. Document the cross-session comparison and
  update the registry/matrix.
- **Recommendation:** A, subject to Quant confirmation.
- **Verification:** A two-session fixture with a prior last range ≤1.5 and a
  next first range >1.5 emits no expansion; a within-session ≤1.5 → >1.5
  transition still emits.

### AUD-2026-11-30-37 — a terminal leg publishes a stage with an unstable target

- **Expected invariant:** A leg's stage is null while its target is unstable,
  terminal or not (`AGENTS.md:163`).
- **Observed:** The terminal branch sets `stage = Some(5)` before the
  `!target_stable` guard (`crates/quantrule-model/src/progression/leg.rs:376-380`).
  The test `a_terminal_leg_regains_target_stability` asserts `stage == Some(5)`
  while `target_stable` is false (`:832-851`).
- **Impact:** A strategy or report selecting a terminal leg sees a terminal
  stage before the target is stable; `readiness` is Provisional while
  `stage_code` claims terminal completion. This is the target-stability
  clause of the same invariant as `AUD-2026-11-29-37`; the origin case is
  separate.
- **Options:** A. Add `!target_stable` to the terminal guard and publish
  `None` until the target stabilises. B. Amend the contract to allow terminal
  stage 5 with an unstable target (human methodology change).
- **Recommendation:** A.
- **Verification:** A terminal leg revised one bar before termination
  publishes `stage_code = None` until `target_stable`; a bar invariant
  asserts `target_stable_code == 0` implies `stage_code.is_none()`.

### AUD-2026-11-30-38 — new registry formulas still differ from the code

- **Expected invariant:** The registry formula is the exact predicate that
  emits the event, and the verification matrix marks real evidence
  (`docs/registry/README.md:76`).
- **Observed:** New mismatches beyond `AUD-2026-11-29-39`:
  `signal.compression_range` names `coiling_atr*ATR` but the code uses the
  `COILING_CODE` context (`crates/quantrule-model/src/events/compression.rs:290-309`);
  `compression_range_onset` says “first bar” but emits at the last bar of
  the first completed window (`:358-381`); `opening_range_sweep` omits the
  prior-bar test (`events/session.rs:408-409`); `level.strength_test` says
  0.2 ATR while the reading uses 0.25
  (`readings/extended/structure.rs:197`); `ema_stack_change` says a two-way
  sign change but the code uses the three-way state
  (`events/signal.rs:415-454`). The matrix still marks formula evidence.
- **Impact:** A researcher implementing the registry gets a different event
  set; a strategy can be built on a definition the model never publishes.
- **Options:** A. Update the registry/matrix to the implemented predicates
  (the model docs already match the code for the compression rows).
  B. Change the detectors to the published formulas (model behavior; Quant
  roles). C. Add a generated formula test table and a checker.
- **Recommendation:** A for the compression/level/EMA rows, C as the
  durable guard; B only if the human/Quant chooses the registry semantics.
- **Verification:** One fixture per row asserts the chosen semantics; the
  registry and verification checkers pass; the five rows in `AUD-39` are
  not repeated.

## Minor findings

The table carries the evidence, options, recommendation, and verification for
each Minor finding. The common pattern is a lower-impact correctness or
records gap:

- `AUD-2026-11-30-23`: the signal artifact is published before its
  model-stage citation, so an evidence failure or crash leaves a live signal
  unprotected. A fake evidence failure must leave no visible signal, or the
  reference must exist first.
- `AUD-2026-11-30-24`: the legacy identity flags default to available on
  deserialization, so an old internal `RunRecord` can still project
  `sha256("unknown-config")`. The default must be unavailable.
- `AUD-2026-11-30-25`: the refactor follow-up is `Verified` on implementer
  self-checks only, and V03 says 8 release tests where the file has 14. The
  Refactor Verifier record or a downgrade is required.
- `AUD-2026-11-30-26`: the architecture index says `Unreleased` is empty
  while the changelog has ten entries.
- `AUD-2026-11-30-27`: `make pki` checks certificates but not private keys,
  so a missing key is reported as ready.
- `AUD-2026-11-30-28`: the release checker does not bind a note’s `- Commit:`
  line or a current-tag map key to the tag/note it names.
- `AUD-2026-11-30-29`: `release-audit` selects the latest note by full-path
  lexical order rather than semantic version.
- `AUD-2026-11-30-30`: the Backtest Workflow says a model-only v3 config is
  allowed, while `run submit` and `research create` refuse it.
- `AUD-2026-11-30-31`: a missing check measurement is published as zero
  instead of null with an unavailable reason.
- `AUD-2026-11-30-39`: `inspect candles` reads and verifies the bytes, then
  returns the upload-time catalog summary; a catalog/bytes divergence is
  invisible.
- `AUD-2026-11-30-40`: the 30-day signal-artifact collection route has no
  scheduler or production caller, so signal artifacts never expire; if wired,
  its cross-replica object delete is unguarded.
- `AUD-2026-11-30-41`: `data/sources/README.md` names retired commands and a
  nonexistent CSV contract; the exact accepted shape is undocumented.
- `AUD-2026-11-30-42`: a lower Donchian-band touch publishes the upper-band
  high/reference values.
- `AUD-2026-11-30-43`: `adx.availability` says `2*n-1` closed bars; the first
  value is at `2*n`.

## Coverage and limitations

| Area | Examined | Result |
|---|---|---|
| Data engine and data service | Ingest, tolerant/strict CSV shape, catalog, configs, packs, datasets, artifacts, partitions, ladder | The 2026-11-29 CSV/route fixes hold; the new data findings are the unpublished gap evidence, the unresolved v5 config references, the `inspect candles` summary, the uncalled artifact collection pass, and the stale source guide |
| Model engine and model service | Readings, events, levels, progression, registry, bundles, reports | The new model findings are duplicate configured events, the trend-direction flip, the cross-session range comparison, the terminal progression stage, and new registry formula mismatches; the prior model findings remain open |
| Backtest, execution, portfolio | Strategy, signal replay, fills, ledger, sizing, worker, stage surfaces | The Critical submission ambiguity and the Major worker/image, stage/position, v5, and manifest findings |
| Evidence, research, simulation | Run/stage/lineage, research ledger, baselines, retention graph, simulation identity, criteria, check | The Critical and the retention, one-shot, coverage, criteria, and verdict findings |
| App, API, runtime, gateway | V5 config load, contracts, routes, auth, health, migrations | The unknown-`QR_*` auth, body-deadline, and legacy-identity findings |
| Clients | Shell command contracts, help, history, browser parity and types | The research-selection, static-asset, and `simulation show` findings |
| Gate, CI, release, deploy, records | Gate classifier, renderer, release tools/checkers, execution plans, changelog, PKI | The renderer, classifier, runbook, and records/checker findings |

Limitations:

- The browser suite (`bun run check`, `bun test`, `bun run build`, Playwright)
  was not run: `apps/web/node_modules` is absent and no install was attempted.
- The composed tier (Postgres, RabbitMQ, MinIO, gateway, services) was not
  run; the 38 ignored tests and the HA/two-replica interleavings remain
  unverified.
- Area passes were delegated to separate agent sessions; the orchestrator
  re-read every included finding, but this is not an independent human review
  and is not a claim that every file was read line by line. The model
  findings `-35` and `-36` depend on the intended direction/session
  semantics; the Quant roles must confirm the contract before implementation.
- The GitHub Project board, issues, pull requests, and Actions logs were not
  queried; release-workflow evidence is static code reading.
- Historical records under `docs/improvement/`, `docs/reports/`,
  `docs/analytics/`, `docs/course/`, and pre-reset experiment directories were
  sampled for link/table integrity, not re-audited as current behavior.
- The destructive renderer and PKI findings were confirmed by code reading,
  not executed; no operator PKI or secret file was deleted by this audit.
- The Critical and the retention/backtest findings were confirmed by code
  reading; the fault-injection and two-session tests are proposed
  verifications, not observed results.
- Lower-impact observations not filed as separate findings: the strategy
  `/ready` dependency omission is already `AUD-2026-11-29-67`; the profile
  store’s `500` mapping, the `https://`-accepted-plaintext client, the
  documented-but-absent `GET /hypotheses`, the `RunId` rustdoc formula, the
  Workbench label/stale-state minors, the Operations verify binding, the
  history stage-archive path, and the strategy-stage Windows path guard are
  candidate Minor items that overlap the open client/API/path findings. The
  Planner should fold them into those work items rather than open a new
  finding each.
- At publication the findings were `Open`; the `audit-backlog` checker
  rejects a Critical/Major `Open` finding. The Planner triaged them on
  2026-11-30 under the approved plan; all 43 are `Triaged` and
  `qr-governance check --all` passes. This is the Stage 1/Stage 2 boundary;
  the status change is the Planner's, not a rewrite of the audit evidence.

## Recommended next step

The Planner should triage the 43 findings against `81c9d366`, mark any stale
or duplicate finding with a dated note, and map each to a fix issue. The
Critical and the retention/erase findings (`-01`–`-05`, `-23`) belong with
the existing retention remediation work item; the gate/renderer/release
findings (`-06`–`-08`, `-27`–`-29`) need a bounded operator-tooling plan; the
backtest/stage findings (`-09`–`-12`, `-30`) need a backtest work item; the
runtime/auth/client findings (`-13`–`-17`, `-24`) need a runtime/client work
item; the research/simulation findings (`-18`–`-22`, `-31`) need a
research-control work item; the data findings (`-32`, `-33`, `-39`–`-41`)
need a data-quality/config item; and the model findings (`-34`–`-38`,
`-42`–`-43`) need the Quant Researcher, Quant Developer, and Quant Validator
before implementation. The 63 prior `Triaged` findings remain the larger
remediation backlog; this audit does not displace them.

The human should approve the remediation plan before implementation. The
model findings change or confirm measurement/event/registry behavior and
require the Quant roles; no finding changes a strategy rule or claims an
edge, and the program/operational findings do not require a Quant Validator
record.

This audit makes no model, strategy, edge, or profitability claim.

## Planner note (2026-11-30)

The human approved
[`docs/execution-plans/2026-11-30/whole-project-audit-remediation.md`](../../execution-plans/2026-11-30/whole-project-audit-remediation.md)
on 2026-11-30. The Planner re-read all 43 findings at `81c9d366`; none is
`Stale` or `Duplicate`; all 43 are `Triaged` and mapped in the plan's
work breakdown and traceability table. Fix issues are assigned after the
plan commit. No finding is `Verified`; this audit remains the status record.

## Closure note (2026-12-02)

The 43 findings are `Fixed` and mapped in the 2026-11-30 remediation plan; the
human accepted V22 on 2026-11-30, including the HA lab residual. No finding is
`Open`. This audit makes no independent `Verified` claim: the Improvement
Verifier pass remains the only route to `Verified`, and the plan's V22 records
the human acceptance that closed the remediation.
