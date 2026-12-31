# Audit Follow-Up — 2026-12-30

- Date: 2026-12-30 (UTC)
- Status: Published
- Audit ID: `AUD-2026-12-30`
- Baseline: `main` at `0202aa99` (independent fresh audit reconciled with merged PR #1861)
- Scope: net-new program, client, deployment, security, documentation, and workflow findings not covered by `whole-project-audit.md`
- Remediation plan: [`audit-follow-up-remediation.md`](../../execution-plans/2026-12-30/audit-follow-up-remediation.md)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md)
- Claim type: Behaviour Claim (audit record)

## Scope and method

This independent fresh audit was read-only at baseline `0202aa99`, without using
prior audit, refactor, assessment, or execution-plan records as evidence.
Another fresh audit remediation merged first as PR #1861 (`4fc7883d`), covering
overlapping findings. This supplement records only the remaining findings,
numbered after PR #1861's `AUD-2026-12-30-50` so no finding ID is reused.
Findings `51`–`79` below were fixed in the follow-up branch (some rows retained
stale `In progress` status) and reconciled with merged PR #1862; findings
`58`–`60` were model-behavior defects deferred to a separate
Quant/model-edition change. `-59` was fixed by the `model:price-core@2027-01-03`
edition (`docs/reports/2026-12-30/whole-project-independent-audit-model-validation.md`);
`-58` and `-60` were fixed by the `model:price-core@2027-01-05` edition
([validation record](../../reports/2026-12-31/model-audit-58-60-validation.md)).

Baseline checks were `qr-governance check --all`, governance tests, formatting,
and `tools/tooling-checks.sh`. The follow-up branch was reconciled with
`origin/main`; the full gate, web checks/tests/build, and targeted tests passed
on the reconciled tree. Composed, multi-host, HA/DR, and browser e2e tiers were
not run.

## Findings table

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-30-51 | Critical | gateway/deploy | v3 ingress traffic is rejected by the gateway Host gate | `crates/quantrule-gateway/src/server/routes.rs:159-234`; `crates/quantrule-deploy/src/render/swarm.rs:221-257`; `crates/quantrule-deploy/tests/fixtures/render-v3/expected/stack.yaml:449-469` | Traefik forwards `Host: quantrule.dev`, but the gateway allows only localhost, IP literals, `QR_PUBLIC_URL`, or `QR_ALLOWED_HOSTS`; v3 renders none, so ingress requests return `404 route.not_found` | A: render `QR_ALLOWED_HOSTS` from descriptor ingress DNS; B: disable forwarded Host and allow backend host | A | Render test and golden fixtures show `QR_ALLOWED_HOSTS: "quantrule.dev"` | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-52 | Major | docs/config | Config index says `config/research` was purged and model v4 is current | `config/README.md:29,34-37`; `config/defaults/model.json:2` (`quantrule.model/v5`); tracked `config/research` files | Operators are told active research configs and v5 model inputs are not current | A: list `config/research` and both accepted model schemas with v5 default; B: purge configs and revert default | A | `config/README.md` lists current research tree and v4/v5 schemas | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-53 | Major | docs | Backup/restore docs disagree on whether the v3 DR/PITR drill is Measured or Unverified | `docs/config/2026-11-22/four-databases.md:109-112,139`; `docs/config/2026-11-24/backup-restore.md:323-331`; evidence `docs/reports/2026-11-25/ha-014/lab.md` | Operators cannot tell the current DR evidence status | A: align on recorded 2026-11-25 single-host lab `Measured` scope; B: withdraw claim until rerun | A | Current docs state the measured lab scope and empty-broker limitation consistently | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-54 | Major | workflow | Model Research presents the closed model-amplification programme as Proposed | `docs/workflows/model-research.md:135-138`; `docs/governance/2026-12-14/model-amplification.md` | Agents may restart an approved, closed `no_edge` programme | A: state approved/closed `no_edge` and link reports; B: remove stale paragraph | A | Workflow links campaign and validation reports and says closed `no_edge` | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-55 | Major | docs/ops | Multi-host runbook says copy four core env files when six are required | `docs/manual/14-multi-host.md:56`; `deploy/multi-host/compose.core.yaml:11-13,27-28,40-41,53-54` | Missing migration env files can prevent core host startup | A: name all six core env files; B: change Compose/renderer | A | Step 9 names three service env files and three matching migrate env files | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-56 | Major | architecture | Multi-host doc claims "real HA is HA-014" | `docs/architecture/multi-host.md:131`; ADR-PC-001; `docs/architecture/ha.md` | Reintroduces a forbidden product claim; HA-014 is the failure/chaos matrix | A: state Real HA is a permanent non-goal and HA-014 is the matrix; B: record an ADR change | A | Doc says non-goal and names HA-014 as matrix | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-57 | Major | docs/improvement | Improvement docs call the superseded 2026-12-25 baseline current | `docs/improvement/README.md:40-42`; `docs/manual/07-improvement.md:40` | Researchers can attempt a strategy selection the evidence gate rejects | A: qualify as last accepted for superseded edition and state current edition has none; B: accept a new current-edition baseline | A | Both docs state no baseline is accepted for current model edition | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-58 | Major | model | `level.profile_va_reentry` emits on a full jump across the value area | `crates/quantrule-model/src/events/extended/profile.rs:325-352`; `docs/model/2027-01-02/volume-profile-fibonacci.md:134` | A gap from above VAH to below VAL is classified as a reentry with the wrong side | A: require close inside `[VAL, VAH]` for reentry; B: document gap-through separately | A | Boundary tests for jumps outside both sides and mirror | Fixed | [Plan](../../execution-plans/2026-12-31/model-audit-58-60.md); [Validation](../../reports/2026-12-31/model-audit-58-60-validation.md) |
| AUD-2026-12-30-59 | Major | model | `level.vwap_cross` treats equality as a cross and reports the wrong direction | `crates/quantrule-model/src/events/extended/vwap.rs:41-46,59-71` | A close exactly at VWAP emits a cross, with fallthrough direction `-1` | A: strict crossing predicates and direction from side; B: shared cross helper and equality tests | A | Equality produces no event; strict crosses emit expected side | Fixed | [Validation](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md); fixed by `model:price-core@2027-01-03` |
| AUD-2026-12-30-60 | Major | model | Ichimoku/Bollinger signal events swap primary and reference values | `crates/quantrule-model/src/events/extended/trend_volatility.rs:62-72,106-116`; `docs/model/2026-12-17/trend-volatility-indicators.md:62-65,81-84` | Published event fields misstate boundary versus close | A: swap to contract values and update golden fixtures; B: change contract if close-primary is intended | A | Row contract and fixtures align boundary/close fields | Fixed | [Plan](../../execution-plans/2026-12-31/model-audit-58-60.md); [Validation](../../reports/2026-12-31/model-audit-58-60-validation.md) |
| AUD-2026-12-30-61 | Minor | docs | Changelog says `AUD-2026-12-29-03` was fixed and remains open | `CHANGELOG.md` entry; `docs/registry/model-freeze-exceptions.json` | Contradictory status misleads operators | A: remove stale open sentence; B: state remaining decision and remove fixed claim | A | One consistent status in changelog | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-62 | Minor | docs/release | Release index lists v2.0.0–v2.0.3 tags with Commit `pending` | `docs/releases/README.md:91-94`; `git rev-parse` returns actual commits | Authoritative release index has stale metadata | A: populate hashes; B: mark historical and point to Git tags | A | Each row matches `git rev-parse <tag>^{commit}` | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-63 | Minor | docs | End-to-end tutorial expects stale composed-tier output line | `docs/tutorials/2026-11-17/end-to-end-verification.md:121-125`; `tools/composed.sh:68` | Successful composed run looks like a mismatch | A: update expected line; B: simplify script output | A | Tutorial line equals current script output template | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-64 | Minor | docs/manual | Simulation manual says mark output includes updated mark count | `docs/manual/18-simulation.md:33`; shell `simulation mark` prints only `mark_id` | Operator waits for output that does not exist | A: align expectation with server-assigned mark id; B: change command output | A | Manual step matches shell output | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-65 | Minor | docs | Observability tutorial prints retired version `1.5.2` | `docs/tutorials/2026-11-22/runtime-observability.md:34`; `Cargo.toml` version `2.5.2` | Sample metric label contradicts current version | A: update sample to `2.5.2`; B: use explicit placeholder | A | Sample matches workspace version | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-66 | Minor | architecture | Module map claims a withdrawn v1.5.0 release | `docs/architecture/module-map.md:3`; `docs/architecture/README.md:89`; release index | Release provenance inconsistent | A: correct both metadata lines; B: remove release provenance and link release index | A | Both docs match release index | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-67 | Minor | docs/manual | Accounts manual shell block omits `quantrule` executable prefix | `docs/manual/17-accounts.md:77-81` | Copy-paste commands fail with command not found | A: prefix all lines; B: label as partial fragment | A | All lines run from a normal shell | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-68 | Minor | shell | `run analysis` human output drops `available` and `note` | `crates/quantrule-shell/src/output/run.rs:242-392`; `apps/web/src/lib/RunAnalysisPanel.svelte:124-125` | Unavailable analysis prints empty sections with no explanation | A: print availability/note and suppress empty sections; B: require JSON | A | Unit test with unavailable analysis contains note and no sections | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-69 | Minor | shell | Local artifact replacement follows symlinks and pre-deletes Unix targets | `crates/quantrule-shell/src/client.rs:386-393`; `crates/quantrule-shell/src/command/artifact_commands.rs:304`; `document_export.rs:238-291` | Failed rename can lose previous file; symlink writes redirect instead of replacing link | A: use one shared atomic writer with symlink-safe replacement and Windows-only pre-delete; B: document direct-write policy | A | Symlink test keeps target and replaces link; Windows/Unix atomic path documented | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-70 | Minor | client contract | `StageInput::ModelArtifacts` is absent from the client contract/view | `crates/quantrule-api/src/stage.rs:140-319`; `contracts/client-surface.json` `views.StageInput`; `apps/web/src/lib/types.ts:556-559` | Multi-model strategy stage details cannot be represented by clients | A: add `model_artifacts` and fields, regenerate, update browser type/labels/test; B: declare API-only waiver | A | Contract view has four variants and regenerated artifacts match | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-71 | Minor | docs/security | Client conformance falsely says shell never writes token to state files | `docs/architecture/client-conformance.md:67-69`; `crates/quantrule-shell/src/auth_store.rs:151-156` | Misleads operators about token-at-rest storage in accounts mode | A: distinguish token mode from accounts `session.json` mode 600; B: move token to OS credential store | A | Conformance, command reference, and auth store agree | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-72 | Minor | client parity | `config upload` default name differs between shell and browser | `crates/quantrule-shell/src/command/dispatch/config.rs:51-59`; `apps/web/src/lib/ConfigUploadForm.svelte:55-65` | Same bundle gets different catalog names | A: browser derives directory basename from `webkitRelativePath` with flat fallback; B: shared server default | A | Shared browser helper test matches shell rule | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-73 | Minor | shell | Parser family usage strings are hardcoded and drift from generated contract | `crates/quantrule-shell/src/command/parse/parse_pack.rs:12`; `parse_stage.rs:10`; generated enum options | Usage errors show different grammar than generated help | A: use `help::family_usage` for every family and test; B: add family usage conformance check | A | Family usage error tests and help leaf test pass for all families | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-74 | Minor | docs/api | HTTP API table documents stage-list filter as `state` while service/client use `status` | `docs/architecture/http-api.md:66`; `crates/quantrule-evidence-service/src/routes/stages/mod.rs:42-45` | Following the table sends a filter the server ignores | A: document `status`; B: accept both with precedence | A | Doc parameter matches route deserializer | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-75 | Minor | docs/client | Shell artifact downloads document three attempts but implement two | `docs/architecture/client.md:70-73`; `crates/quantrule-shell/src/client.rs:80-81,257-279` | Large downloads get one fewer attempt than documented | A: use shared three-attempt retry and backoff; B: document two-attempt exception | A | Shell test sends three requests on persistent retryable failure; docs match | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-76 | Minor | web/accessibility | Interactive event/mark markers are nested inside SVG `role="img"` | `apps/web/src/lib/SimulationChartSurface.svelte:39-44,174-213`; `apps/web/src/lib/SimulationChart.svelte:449` | ARIA makes descendants presentational; focusable buttons may be hidden from assistive tech | A: non-img SVG group role and toolbar `role=group`; B: adjacent accessible controls | A | Source guard keeps marker buttons under group roles | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-77 | Minor | simulation/retention | `reviewed` simulation runs are erasable although retention table says draft/marking only | `docs/architecture/history-retention.md:20,41,104`; `crates/quantrule-simulation-service/src/postgres.rs:606-612` | Table contradicts protected-state list and store behavior | A: align table/API to draft/marking/reviewed (existing behavior); B: protect Reviewed and update list | A | Retention table, protected list, and store agree | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-78 | Minor | model/contract | Cross-event dedup suppresses distinct profile events without a contract rule | `crates/quantrule-model/src/events/extended/profile.rs:15-43`; `tests/audit.rs:247-275`; `docs/model/2027-01-02/volume-profile-fibonacci.md:125-145` | Rolling and session POC tests collapse to one event without documented precedence | A: include event code in dedup key and update golden data; B: document existing cross-code suppression precedence | B (no behavior change) | Contract states the same-bar suppression rule and code 30 precedence; locked test unchanged | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |
| AUD-2026-12-30-79 | Minor | docs/model | Current programme docs still state 15 executable models after ELPM addition | `docs/improvement/programmes.md:106-107`; `docs/config/2026-12-17/canonical-ohlcv.md:128`; `docs/architecture/README.md:47` | Readers undercount the 16 executable domain-model lines | A: update both to 16 and name ELPM; B: mark dated 15-model snapshot explicitly | A | Both current docs state 16 executable models | In progress | [Plan](../../execution-plans/2026-12-30/audit-follow-up-remediation.md) |

## Detail blocks

### AUD-2026-12-30-51 — v3 ingress Host gate rejects deployed traffic

- Expected invariant: A request through the descriptor ingress reaches the gateway with the ingress DNS Host accepted.
- Observed: The gateway admits loopback, IP literals, `QR_PUBLIC_URL`, or `QR_ALLOWED_HOSTS`; v3 gateway env renders none of them.
- Root cause: The v3 renderer never translated `descriptor.ingress.dns` into the gateway allowlist.
- Impact: All v3 ingress clients and probes receive `404 route.not_found`.
- Affected contracts/docs: `crates/quantrule-deploy/src/render/swarm.rs`, render fixtures, deployment docs.
- Dependencies: gateway host gate and ingress descriptor.
- Effort: S.
- Options: A. Render `QR_ALLOWED_HOSTS` from ingress DNS. B. Disable Traefik Host forwarding and allow the backend host.
- Recommendation: A.
- Verification: Render test/forward fixture contains `QR_ALLOWED_HOSTS: "quantrule.dev"`.
- Links: Plan.

### AUD-2026-12-30-52 — Config index contradicts current research tree and model schema

- Expected invariant: The config index names current config trees and accepted model schemas.
- Observed: `config/README.md` says `config/research` was purged and v4 is current, while 247 tracked research files exist and default model is v5.
- Root cause: The 2026-12-12 reset text was not updated after post-reset research and v5 configs.
- Impact: Operators and agents may avoid active inputs or misstate schema support.
- Affected contracts/docs: `config/README.md`.
- Dependencies: registry/config tree.
- Effort: S.
- Options: A. List `config/research` and v4/v5 with v5 default. B. Purge research configs and revert default to v4.
- Recommendation: A.
- Verification: `jq -r .schema config/defaults/model.json` and tracked config listing agree with README.
- Links: Plan.

### AUD-2026-12-30-53 — Backup/restore docs contradict the recorded lab drill status

- Expected invariant: Current backup docs state one status and scope for the recorded 2026-11-25 lab drill.
- Observed: `four-databases.md` calls the v3 drill `Unverified`; `backup-restore.md` ends by saying no live lab was exercised, while the recorded lab reports `Measured` for in-place DR.
- Root cause: The earlier static-only verification sentence and one status row were not updated.
- Impact: Operators cannot judge whether the DR evidence applies.
- Affected contracts/docs: `docs/config/2026-11-22/four-databases.md`, `docs/config/2026-11-24/backup-restore.md`.
- Dependencies: `docs/reports/2026-11-25/ha-014/lab.md`.
- Effort: S.
- Options: A. Align on the recorded single-host lab `Measured` scope and retain empty-broker limitation. B. Withdraw the claim until a new drill.
- Recommendation: A.
- Verification: Both docs agree on measured lab scope and unexecuted empty-broker drill.
- Links: Plan.

### AUD-2026-12-30-54 — Closed model-amplification programme shown as Proposed

- Expected invariant: Workflow status agrees with the approved governance record.
- Observed: `model-research.md` says the campaign is Proposed/unapproved; governance record says approved and closed `no_edge` with CELL-03 retired.
- Root cause: Workflow paragraph was not updated after campaign closure.
- Impact: Agents may restart closed research.
- Affected contracts/docs: `docs/workflows/model-research.md`.
- Dependencies: campaign and validation reports under `docs/reports/2026-12-14/`.
- Effort: S.
- Options: A. State approved/closed `no_edge` and link reports. B. Remove stale paragraph.
- Recommendation: A.
- Verification: Workflow and governance record agree; links resolve.
- Links: Plan.

### AUD-2026-12-30-55 — Multi-host core host step omits three migration env files

- Expected invariant: The core-host step names every env file required by `compose.core.yaml`.
- Observed: Step says four core env files; Compose references three service and three migrate env files.
- Root cause: Runbook count was not updated when migration env files were added.
- Impact: Core start can fail from missing env files.
- Affected contracts/docs: `docs/manual/14-multi-host.md`.
- Dependencies: `deploy/multi-host/compose.core.yaml`.
- Effort: S.
- Options: A. Name all six files. B. Change Compose/renderer to require fewer files.
- Recommendation: A.
- Verification: Step names `env/{data,evidence,simulation}{,-migrate}.env`.
- Links: Plan.

### AUD-2026-12-30-56 — Multi-host doc claims HA-014 is Real HA

- Expected invariant: Real HA remains a permanent non-goal under ADR-PC-001; HA-014 is identified as the failure/chaos matrix.
- Observed: `multi-host.md` says "real HA is HA-014".
- Root cause: Historical shorthand was left in a current architecture document.
- Impact: Reintroduces a forbidden product claim.
- Affected contracts/docs: `docs/architecture/multi-host.md`.
- Dependencies: ADR-PC-001 and HA matrix docs.
- Effort: S.
- Options: A. Replace with non-goal and matrix description. B. Record an ADR change before claiming Real HA.
- Recommendation: A.
- Verification: `rg` finds no "real HA is HA-014"; text agrees with HA docs.
- Links: Plan.

### AUD-2026-12-30-57 — Superseded baseline called current in improvement docs

- Expected invariant: Current model edition has no accepted baseline; `MODEL-2026-12-25-01` is historical for its edition.
- Observed: Improvement README and manual call it the current model baseline.
- Root cause: Docs were not updated after the 2027-01-02 model edition.
- Impact: Strategy runs can be planned against a baseline the current-edition gate rejects.
- Affected contracts/docs: `docs/improvement/README.md`, `docs/manual/07-improvement.md`.
- Dependencies: accepted baseline ledger and current model identity.
- Effort: S.
- Options: A. Qualify as last accepted superseded-edition baseline and state none current. B. Accept a new current-edition baseline.
- Recommendation: A.
- Verification: Both docs state no current-edition baseline.
- Links: Plan.

### AUD-2026-12-30-58 — `profile_va_reentry` emits on full value-area jumps

- Expected invariant: Reentry requires close inside the value area after being outside.
- Observed: From above VAH, `close <= vah` is true even below VAL; mirror also true.
- Root cause: Condition checks only one side bound instead of interval membership.
- Impact: Gap-throughs publish wrong-side reentry events.
- Affected contracts/docs: model event and volume-profile contract.
- Dependencies: model edition, golden fixtures, Quant Validator.
- Effort: S.
- Options: A. Require `close` in `[VAL, VAH]`. B. Define gap-through as a separate documented event.
- Recommendation: A, separate Quant/model-edition change.
- Verification: Boundary tests for both jumps and inside reentry.
- Links: Plan.

### AUD-2026-12-30-59 — `vwap_cross` treats equality as a cross

- Expected invariant: Cross requires strict side change matching shared cross semantics.
- Observed: `<= 0.0` and inequality mark equality crossed; direction falls through to `-1`.
- Root cause: Custom cross predicate diverged from shared helper.
- Impact: Touch at VWAP can publish opposite-side cross.
- Affected contracts/docs: VWAP event and registry formula.
- Dependencies: model edition, golden fixtures, Quant Validator.
- Effort: S.
- Options: A. Use strict crossing and side-based direction. B. Shared crossing helper with equality tests.
- Recommendation: A, separate Quant/model-edition change.
- Verification: Equality from both sides emits no event; strict cross emits expected side.
- Links: Plan.

### AUD-2026-12-30-60 — Ichimoku/Bollinger events swap primary and reference

- Expected invariant: Published primary/reference values match contract semantics.
- Observed: Both insert close as primary and boundary/band as reference; contract expects the reverse.
- Root cause: Reversed argument order.
- Impact: Event fields misstate measured level versus confirming close.
- Affected contracts/docs: trend/volatility model contract, golden and row tests.
- Dependencies: model edition, golden fixtures, Quant Validator.
- Effort: S.
- Options: A. Swap to boundary/refresh close and update fixtures. B. Change contract to close-primary.
- Recommendation: A, separate Quant/model-edition change.
- Verification: Row contract and golden fields show boundary primary, close reference.
- Links: Plan.

### AUD-2026-12-30-61 — Changelog contradicts audit status

- Expected invariant: Changelog states one status for `AUD-2026-12-29-03`.
- Observed: Entry says both fixed and remains open.
- Root cause: Follow-up fix did not remove stale sentence.
- Impact: Readers cannot tell whether the decision is closed.
- Affected contracts/docs: `CHANGELOG.md`.
- Dependencies: model-freeze exceptions record.
- Effort: S.
- Options: A. Remove stale open sentence. B. State remaining decision and remove fixed claim.
- Recommendation: A.
- Verification: `rg AUD-2026-12-29-03 CHANGELOG.md` has one status.
- Links: Plan.

### AUD-2026-12-30-62 — Release index has pending hashes for existing tags

- Expected invariant: Release index hashes match Git tags.
- Observed: v2.0.0–v2.0.3 show `pending`.
- Root cause: Index rows not backfilled after tags.
- Impact: Release metadata stale.
- Affected contracts/docs: `docs/releases/README.md`.
- Dependencies: Git tags.
- Effort: S.
- Options: A. Populate actual hashes. B. Mark historical and point to tags.
- Recommendation: A.
- Verification: Each row equals `git rev-parse <tag>^{commit}`.
- Links: Plan.

### AUD-2026-12-30-63 — Composed tutorial shows stale success line

- Expected invariant: Tutorial sample matches script output.
- Observed: Tutorial says only `run parity verified`; script prints queue isolation, quorum/DLQ, and v4/v5 parity.
- Root cause: Tutorial not updated when composed checks expanded.
- Impact: Successful run looks mismatched.
- Affected contracts/docs: end-to-end tutorial.
- Dependencies: `tools/composed.sh`.
- Effort: S.
- Options: A. Update tutorial line. B. Simplify script output.
- Recommendation: A.
- Verification: Expected line matches script format with product 2.5.2.
- Links: Plan.

### AUD-2026-12-30-64 — Simulation manual expects unprinted mark count

- Expected invariant: Manual states only the mark id printed by the command.
- Observed: Manual promises mark id and updated mark count.
- Root cause: Manual was not updated to shell output.
- Impact: Operators wait for nonexistent output.
- Affected contracts/docs: `docs/manual/18-simulation.md`.
- Dependencies: shell mark renderer test.
- Effort: S.
- Options: A. Correct to server-assigned mark id. B. Change command output.
- Recommendation: A.
- Verification: Manual step matches shell output.
- Links: Plan.

### AUD-2026-12-30-65 — Observability sample uses retired version

- Expected invariant: Sample metric matches workspace version.
- Observed: Sample shows `1.5.2`; workspace is `2.5.2`.
- Root cause: Example not refreshed after release.
- Impact: Confuses version checks.
- Affected contracts/docs: `docs/tutorials/2026-11-22/runtime-observability.md`.
- Dependencies: `Cargo.toml`.
- Effort: S.
- Options: A. Update to 2.5.2. B. Use placeholder.
- Recommendation: A.
- Verification: Sample version equals workspace version.
- Links: Plan.

### AUD-2026-12-30-66 — Module map claims withdrawn v1.5.0 release

- Expected invariant: Module map release provenance matches release index.
- Observed: Module map says released as v1.5.0; release index marks v1.5.0 withdrawn.
- Root cause: Metadata line stale.
- Impact: Inconsistent provenance.
- Affected contracts/docs: `docs/architecture/module-map.md`, `docs/architecture/README.md`.
- Dependencies: `docs/releases/README.md`.
- Effort: S.
- Options: A. Correct both metadata lines. B. Remove provenance and link release index.
- Recommendation: A.
- Verification: Both docs agree with release index.
- Links: Plan.

### AUD-2026-12-30-67 — Accounts manual omits executable prefix

- Expected invariant: Copy-paste shell block uses `quantrule`.
- Observed: Commands omit `quantrule` prefix.
- Root cause: Partial fragment copied into standalone block.
- Impact: Copy-paste fails.
- Affected contracts/docs: `docs/manual/17-accounts.md`.
- Dependencies: none.
- Effort: S.
- Options: A. Prefix all lines with `quantrule`. B. Label block as partial fragment.
- Recommendation: A.
- Verification: Every line is a full command.
- Links: Plan.

### AUD-2026-12-30-68 — `run analysis` omits availability and note

- Expected invariant: Human output explains unavailable analysis like browser does.
- Observed: Empty sections print with no note for queued/running/failed runs.
- Root cause: `run_analysis` rendered fields without availability/note early exit.
- Impact: CLI/browser parity gap and confusing output.
- Affected contracts/docs: `crates/quantrule-shell/src/output/run.rs`.
- Dependencies: analysis contract note field.
- Effort: S.
- Options: A. Print availability/note and return early. B. Require JSON.
- Recommendation: A.
- Verification: Unit test contains note and omits empty sections.
- Links: Plan.

### AUD-2026-12-30-69 — Local writes follow symlinks and pre-delete Unix targets

- Expected invariant: Replacement is atomic, does not redirect through a symlink, and preserves previous target until rename.
- Observed: Some writes used direct writes while downloads removed target first; main's artifact helper used a non-collision-safe part name and lacked Windows replacement handling.
- Root cause: Multiple write paths instead of one shared atomic writer.
- Impact: Failed rename can lose a valid file; symlink target can be overwritten.
- Affected contracts/docs: shell local write paths.
- Dependencies: `document_export::atomic_write`.
- Effort: S.
- Options: A. Route all local writes through shared atomic writer and Windows-only pre-delete. B. Keep separate paths and document policy.
- Recommendation: A.
- Verification: Symlink-replacement and failed-rename tests pass.
- Links: Plan.

### AUD-2026-12-30-70 — Client contract omits `StageInput::ModelArtifacts`

- Expected invariant: Client view represents all API stage input variants.
- Observed: Rust enum supports `model_artifacts`; contract `StageInput` lists only three variants and lacks selection/model id fields.
- Root cause: Contract view not updated when multi-model variant was added.
- Impact: Browser can neither type nor display multi-model stage details.
- Affected contracts/docs: `contracts/client-surface.json`, generated contract, browser types/labels/tests.
- Dependencies: contract generator.
- Effort: S.
- Options: A. Add variant/fields, regenerate, update browser. B. Typed API-only waiver.
- Recommendation: A.
- Verification: Contract view has four variants/fields; generated checks pass.
- Links: Plan.

### AUD-2026-12-30-71 — Conformance doc misstates shell token storage

- Expected invariant: Docs match `auth_store` behavior: no token in token mode; accounts session token in mode-600 `session.json`.
- Observed: Conformance says shell never writes token to state files.
- Root cause: Security doc drifted from accounts implementation.
- Impact: Operators misjudge token-at-rest risk.
- Affected contracts/docs: `docs/architecture/client-conformance.md`.
- Dependencies: `crates/quantrule-shell/src/auth_store.rs`.
- Effort: S.
- Options: A. Correct token-mode/accounts-mode distinction. B. Move token to OS credential store.
- Recommendation: A.
- Verification: Conformance, command reference, and auth store agree.
- Links: Plan.

### AUD-2026-12-30-72 — Config upload default name differs across clients

- Expected invariant: Same bundle gets same default catalog name in shell and browser.
- Observed: CLI uses directory basename; browser uses first file name (`run.json`).
- Root cause: Browser did not read `webkitRelativePath`.
- Impact: Same bundle appears under different names.
- Affected contracts/docs: `apps/web/src/lib/ConfigUploadForm.svelte` and helper test.
- Dependencies: browser directory input.
- Effort: S.
- Options: A. Derive directory basename with flat fallback. B. Server-side shared default.
- Recommendation: A.
- Verification: Shared helper tests directory, explicit, and flat fallback.
- Links: Plan.

### AUD-2026-12-30-73 — Parser family usage strings drift from contract

- Expected invariant: Parser family usage errors match generated help.
- Observed: Multiple parsers carry hand-written `FAMILY` strings that omit generated enum values.
- Root cause: Duplicate grammar source.
- Impact: Usage errors contradict help/contract.
- Affected contracts/docs: shell parser family modules and tests.
- Dependencies: `help::family_usage`.
- Effort: S.
- Options: A. Use `help::family_usage` for every family and test. B. Add a separate conformance test.
- Recommendation: A.
- Verification: Family usage error and leaf-help tests pass for all families.
- Links: Plan.

### AUD-2026-12-30-74 — Stage list API doc uses wrong query name

- Expected invariant: API table matches route (`status`).
- Observed: Table says `state`.
- Root cause: Doc typo/drift.
- Impact: Filter silently not applied.
- Affected contracts/docs: `docs/architecture/http-api.md`.
- Dependencies: stage list route.
- Effort: S.
- Options: A. Correct table to `status`. B. Accept both names with precedence.
- Recommendation: A.
- Verification: Table matches deserializer and web client.
- Links: Plan.

### AUD-2026-12-30-75 — Download retry policy implemented as two attempts

- Expected invariant: Documented three-attempt policy applies to artifact downloads.
- Observed: Download constant is 2 and uses fixed 200 ms sleep; client doc says 3 attempts.
- Root cause: Separate download loop bypassed shared retry policy.
- Impact: One fewer attempt on transient failures.
- Affected contracts/docs: shell client/retry docs and tests.
- Dependencies: `retry.rs`.
- Effort: S.
- Options: A. Use shared three-attempt schedule/backoff. B. Document two-attempt exception.
- Recommendation: A.
- Verification: Integration test sees three requests for persistent retryable download failure.
- Links: Plan.

### AUD-2026-12-30-76 — Interactive markers nested under SVG `role="img"`

- Expected invariant: Focusable chart markers are exposed as buttons to AT.
- Observed: Root SVG uses `role="img"`; descendants are `role="button"`, and toolbar div lacks group role.
- Root cause: Graphic container role conflicts with interactive children.
- Impact: Screen readers may not expose marker controls.
- Affected contracts/docs: chart components and conformance guard.
- Dependencies: `docs/design.md` accessibility rules.
- Effort: S.
- Options: A. Use group role and toolbar group role. B. Add adjacent accessible list.
- Recommendation: A with source guard test.
- Verification: Guard rejects `role="img"` on surface while requiring marker buttons and grouped toolbar.
- Links: Plan.

### AUD-2026-12-30-77 — Reviewed simulations erasable contrary to retention table

- Expected invariant: Retention table, protected-state list, and store agree.
- Observed: Table says draft/marking only; code/protected list allow `Reviewed`.
- Root cause: Table not updated when reviewed state behavior existed.
- Impact: Operators misjudge whether marked research can be erased.
- Affected contracts/docs: `docs/architecture/history-retention.md`.
- Dependencies: simulation store and tests.
- Effort: S.
- Options: A. Align table/API to existing draft/marking/reviewed erasable behavior. B. Protect Reviewed in store and update list.
- Recommendation: A (matches code and protected list; human can choose B separately).
- Verification: Table, API row, protected list, and store agree.
- Links: Plan.

### AUD-2026-12-30-78 — Profile cross-code dedup rule undocumented

- Expected invariant: Model contract states when two registered profile events collapse.
- Observed: `OccurrenceKey` excludes event code and suppresses session POC test when rolling POC test matches; contract did not state rule.
- Root cause: Batch dedup policy predated general event-code-aware dedup.
- Impact: Consumers may expect both codes when only one is published.
- Affected contracts/docs: `docs/model/2027-01-02/volume-profile-fibonacci.md`.
- Dependencies: profile event tests and golden data.
- Effort: S.
- Options: A. Include event code in key and update golden data (model behavior change). B. Document existing suppression and code 30 precedence without changing behavior.
- Recommendation: B (no model behavior change; A would require new model edition and Quant roles).
- Verification: Contract paragraph matches locked profile suppression test and code order.
- Links: Plan.

### AUD-2026-12-30-79 — Programme docs still claim 15 executable models

- Expected invariant: Current docs match 16 executable domain-model lines (15 single-series plus cross-asset).
- Observed: `programmes.md` and `canonical-ohlcv.md` say 15.
- Root cause: ELPM addition was not reflected in both documents.
- Impact: Coverage/governance docs undercount models.
- Affected contracts/docs: `docs/improvement/programmes.md`, `docs/config/2026-12-17/canonical-ohlcv.md`.
- Dependencies: model portfolio contract.
- Effort: S.
- Options: A. Update both to 16 and name ELPM. B. Mark as dated 15-model snapshot.
- Recommendation: A.
- Verification: Both docs state 16 and agree with model portfolio.
- Links: Plan.
