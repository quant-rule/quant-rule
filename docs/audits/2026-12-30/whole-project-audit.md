# Whole-Project Audit — 2026-12-30

- Date: 2026-12-30 (UTC)
- Status: Published
- Remediation plan: [`whole-project-audit-remediation.md`](../../execution-plans/2026-12-30/whole-project-audit-remediation.md)
- Baseline: `main` at `0202aa99` (clean audit worktree)
- Scope: code, tests, services, gateway, clients, tooling, governance checks, docs, README, contracts, workflows
- Claim type: audit record; no model, strategy, or edge claim
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md)

## Scope and method

Read-only audit of the whole repository. Existing audit, refactor, assessment, and
execution-plan records were not used as evidence. Every finding below was checked
against the current tree with the cited source lines or commands.

Checks run in this worktree:

| Check | Observed |
|---|---|
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` (exit 0) |
| `cargo test -p quantrule-governance --quiet` | 522 unit/integration tests plus 27 test binaries, 0 failed |
| `cargo fmt --all -- --check` | exit 0 |
| `tools/tooling-checks.sh` | `tooling checks ok` (shell self-tests and Compose parse) |
| `target/debug/qr-governance check --checker private-keys --root /tmp/opencode/private-key-fixture` | reproduced nested-`pki` skip (`other/server.key` found, `deploy/v3/pki/server.key` not found) |

Not run: full workspace `cargo test`/clippy/rustdoc gate, Bun unit/build/e2e, composed
stack, multi-host, HA/DR lab, and browser tests. Those remain unverified for this
audit.

## Findings table

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-30-01 | Critical | gateway/deploy | v3 ingress traffic is rejected by the gateway Host gate | `crates/quantrule-gateway/src/server/routes.rs:159-234`; `crates/quantrule-deploy/src/render/swarm.rs:221-257`; `crates/quantrule-deploy/src/render/ingress.rs:106-116`; `crates/quantrule-deploy/tests/fixtures/render-v3/expected/stack.yaml:449-469` | Every request through `https://quantrule.dev` reaches the gateway with `Host: quantrule.dev`; the gateway allows only localhost, IP literals, `QR_PUBLIC_URL`, or `QR_ALLOWED_HOSTS`, none of which v3 renders. All v3 ingress probes, clients, and HA/DR checks return `404 route.not_found` | A: render `QR_ALLOWED_HOSTS`/`QR_PUBLIC_URL` in v3 gateway env; B: disable Traefik host forwarding and allow the backend host | A | Render a v3 stack, confirm gateway env accepts `quantrule.dev`, and run an ingress `Host: quantrule.dev` request plus a gateway unit test | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-02 | Major | docs/config | Config index says `config/research` was purged and not current, and says model schema v4 is current | `config/README.md:29,34-37`; `config/defaults/model.json:2` (`quantrule.model/v5`); tracked `config/research` file count 247; current docs and registry reference `config/research/...` | Operators/agents are told the current research config tree is purged and forbidden, while 247 tracked files in `config/research` are active research inputs referenced by the registry; the default model uses schema v5, not v4 | A: update the config index to list `config/research` and both model schemas; B: move/delete the research configs and change the default to v4 (not viable for current evidence) | A | `config/README.md` lists `config/research` and v5; `jq -r .schema config/defaults/model.json`; tracked `config/research` count is 247 | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-03 | Major | docs | Current backup/restore docs disagree on whether the v3 in-place DR/PITR drill is Measured or Unverified | `docs/config/2026-11-22/four-databases.md:112,139`; `docs/config/2026-11-24/backup-restore.md:3,29-31,326-328`; `docs/architecture/ha.md:57,162`; `docs/architecture/operations.md:125-130`; measured evidence `docs/reports/2026-11-25/ha-014/lab.md:3,41` and `dr.json` | An operator cannot tell whether the v3 DR claim is measured or still open; one current contract says Unverified while others say Measured, and the backup contract ends by saying no live lab was exercised | A: align the stale `four-databases` lines and the final `backup-restore` sentence with the recorded 2026-11-25 in-place `Measured` drill and its scope; B: withdraw the Measured claim across all docs until a fresh drill is recorded | A | Grep the four current docs for the status terms and confirm one consistent status | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-04 | Major | workflow | Model Research presents the closed model-amplification programme as unapproved Proposed | `docs/workflows/model-research.md:135-138`; `docs/governance/2026-12-14/model-amplification.md:3-7`; `docs/improvement/programmes.md:14-21` | Agents may treat `PROGRAM-2026-12-14-01` as awaiting approval or restart it, although it was approved on 2026-12-14 and closed `no_edge` with CELL-03 retired | A: update the workflow section to closed `no_edge` with report links; B: keep the programme record authoritative and remove the stale Proposed paragraph | A | Workflow says approved/closed and links both campaign and validation reports | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-05 | Major | workflow | Engine Execution says stage records are local workspace data | `docs/workflows/engine-execution.md:163-164`; `docs/architecture/stage-surface.md:117-129`; `docs/architecture/http-api.md:58-71`; `docs/architecture/services.md:160-168` | Stage state lives in the evidence service's profile-scoped `stage` schema and is reached through the gateway/API, not a local workspace; the workflow misstates ownership and expiry behavior | A: replace with evidence-service ownership, profile scope, and `QR_STAGE_RETENTION_DAYS`; B: remove the sentence and link to Stage Surface | A | Workflow and Stage Surface agree; `rg -n 'local to the workspace' docs/workflows` empty | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-06 | Major | docs/ops | Multi-host runbook says to copy four core env files when six are required | `docs/manual/14-multi-host.md:56`; `deploy/multi-host/compose.core.yaml:11-13,27-28,40-41,53-54` | The core role has three service env files plus three matching `*-migrate.env` files; following the runbook omits three files and can stop the core host from starting | A: correct to six core env files and list them; B: change Compose/renderer to fewer files (not recommended) | A | Step 9 names `env/{data,evidence,simulation}{,-migrate}.env`; Compose parse/start on a clean core host succeeds | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-07 | Major | architecture | Multi-host doc claims "real HA is HA-014" | `docs/architecture/multi-host.md:131`; `docs/architecture/README.md:73`; `docs/architecture/ha.md:169`; `docs/manual/15-ha-deployment.md:12,174`; ADR-PC-001 | Real HA is a permanent non-goal; HA-014 is the 23-row failure/chaos matrix, not Real HA. The statement reintroduces a forbidden product claim | A: replace with the ADR-PC-001 non-goal and describe HA-014 correctly; B: record a human ADR change before claiming Real HA (not supported) | A | `rg -n 'real HA is HA-014' docs` empty; docs name HA-014 as matrix and Real HA as non-goal | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-08 | Major | docs/improvement | Improvement docs call the superseded 2026-12-25 baseline "current" | `docs/improvement/README.md:40-42`; `docs/manual/07-improvement.md:40`; `docs/architecture/README.md:47,51`; `docs/architecture/model-portfolio.md:19` | Current model is `model:price-core@2027-01-02` and no baseline is accepted for it; calling `MODEL-2026-12-25-01` current can send a researcher into a strategy selection the evidence gate rejects | A: qualify it as the last accepted baseline for the superseded edition and state no baseline is accepted for the current edition; B: accept a new baseline for the current edition after the proper protocol | A | Both improvement docs state no current-edition baseline; `baseline show model` behavior and docs agree | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-09 | Major | model | `level.profile_va_reentry` emits on a full jump across the value area | `crates/quantrule-model/src/events/extended/profile.rs:325-352`; `docs/model/2027-01-02/volume-profile-fibonacci.md:134` | From above VAH, `close <= vah` is true even when `close < val`; the mirror is true too. A gap that closes outside the opposite side is classified as a reentry with the wrong side | A: require `close` inside `[val, vah]` for reentry on both sides; B: define gap-through behavior as a separate documented event | A | Add boundary tests for close above VAH → below VAL and mirror; re-entry only emits when close is inside | Triaged | Routed to separate Quant change (model edition required); [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-10 | Major | model | `level.vwap_cross` treats equality as a cross and reports the wrong direction | `crates/quantrule-model/src/events/extended/vwap.rs:41-46,59-71`; `docs/registry/indicators.json` event 21 formula `cross_up(C, VWAP) or cross_down(C, VWAP)`; `crates/quantrule-model/src/events/extended/shared.rs:150-166` | A close exactly at VWAP makes `crossed` true because of `<= 0.0` and inequality; direction falls through to `-1`, so an upward touch emits a bearish cross. Shared cross semantics are strict | A: use strict crossing predicates (`now > level && previous <= level` / mirror) and direction from side; B: implement a shared `crossed` helper and test equality on both sides | A | Tests for equality from above/below produce no event; strict cross emits expected side | Triaged | Routed to separate Quant change (model edition required); [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-11 | Major | model/registry | `signal.profile_skew` and `signal.profile_concentration` are `signal` in the contract but `context` in the registry | `docs/model/2027-01-02/volume-profile-fibonacci.md:138-139`; `docs/registry/indicators.json:4141-4167` (`role: context`); `crates/quantrule-backtest/src/strategy/event.rs:201` | Strategy matching ignores directions for non-signal roles, so both events cannot select a side despite the contract calling them signals; this is a live contract/registry role drift | A: decide authoritative role, then update registry + contract + generated/validation records and tests; B: if context is intended, change contract wording and claim semantics | A (role decision by human) | Registry, contract, generated registry, validation records, and strategy role tests agree | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-12 | Major | model | Ichimoku/Bollinger signal events swap primary and reference values | `crates/quantrule-model/src/events/extended/trend_volatility.rs:62-72,106-116`; `docs/model/2026-12-17/trend-volatility-indicators.md:62-65,81-84` | Contract says Ichimoku primary is the crossed cloud boundary and Bollinger primary is the crossed band with reference close; code publishes primary=close and reference=boundary/band in both | A: swap `primary`/`reference` arguments and update row/golden fixtures; B: update the contract if close-primary is intended (requires Quant change record) | A | Row contract and golden fixture expect boundary as primary and close as reference | Triaged | Routed to separate Quant change (model edition required); [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-13 | Major | security/governance | Private-key checker skips every directory named `pki`, including tracked nested directories | `crates/quantrule-governance/src/checks/private_keys.rs:13-25,116-119`; reproduction with temp tree: `qr-governance check --checker private-keys` reported `other/server.key` but ignored `deploy/v3/pki/server.key` | A committed key under `deploy/v3/pki/` or any nested `pki` directory passes the gate, defeating the stated private-key control | A: skip only the repository-root `pki/` (and ignored local trees), not basename `pki` at any depth; B: keep a fixture allowlist for `deploy/v3/pki` instead of the broad skip | A | Temp-root regression with `deploy/v3/pki/server.key` produces a finding; existing root-pki test still passes | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-14 | Minor | docs/model | Current model-contract docs state pre-ELPM counts | `docs/model/2026-12-17/claim-contract.md:8` (87 indicators, 174 events, 448 claims); `docs/model/2026-12-17/multi-model-contracts.md:176-177`; `docs/improvement/programmes.md:106-107` (15 artifacts); `docs/config/2026-12-17/canonical-ohlcv.md:128` (15 programmes); actual registry `jq`: 88 indicators, 187 active events, 464 claims, 16 executable models | Current docs understate the model surface and can mislead reviewers about coverage and ownership | A: update counts to 88/187/464 and 16 models; B: state the dated snapshot explicitly where historical programme scope is meant | A | All current docs match the registry counts and model portfolio status | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-15 | Minor | docs/config | Research-artifact contract says current command surface is 101 commands | `docs/config/2026-11-22/research-artifact-packs.md:325`; `contracts/client-surface.json` has 111 commands; `README.md:48` and `docs/architecture/command-surface.md:3` say 111 | A client-contract reader sees a stale count; the governance checker only checks root/architecture counts | A: update to 111 or remove the count and link the command surface; B: add this file to the command-count check | A | `docs/config/2026-11-22/research-artifact-packs.md` matches the 111-command contract | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-16 | Minor | docs | Changelog says the same audit finding was fixed and remains open | `CHANGELOG.md:41-42`; `docs/registry/model-freeze-exceptions.json` (`approved_on: 2026-12-29`) | Readers cannot tell whether `AUD-2026-12-29-03` is closed or awaiting a human decision | A: remove the stale "remains open" sentence now that the exceptions/decision exist; B: state the remaining human decision if one truly remains and remove the fixed claim | A | `rg -n 'AUD-2026-12-29-03' CHANGELOG.md` has one consistent status | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-17 | Minor | workflow | Recordkeeping names `docs/README.md` as the global status index, conflicting with the single status index in Architecture | `docs/workflows/recordkeeping.md:119`; `docs/architecture/README.md:38-39`; `docs/workflows/README.md:141-143`; `docs/README.md:37-54` | Two documents claim authority for current status, weakening the single-source rule | A: change recordkeeping to name `docs/architecture/README.md`; B: change the architecture/workflow references to the chosen document | A | All three documents name one status index | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-18 | Minor | workflow | Workflow diagram still presents retired qualification/analytics as an active stage | `docs/workflows/README.md:112`; `docs/architecture/README.md:43`; `docs/architecture/command-surface-reference.md:110-111` | The current workflow map shows a retired stage path as active, contrary to the no-hidden-legacy rule | A: replace with current `/runs/{id}/analysis` and `/runs/{id}/report` read models or remove the node; B: mark it explicitly historical outside the current flow | A | Workflow diagram contains no retired run stage | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-19 | Minor | docs/release | Release index lists published v2.0.0–v2.0.3 tags with Commit `pending` | `docs/releases/README.md:91-94`; `git rev-parse v2.0.0^{commit}` etc. return actual commits | The authoritative release index gives stale metadata for published tags | A: populate the four commit hashes and reconcile historical notes by addendum if needed; B: mark the table explicitly historical with a pointer to Git tags | A | Each row matches `git rev-parse <tag>^{commit}` | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-20 | Minor | docs | End-to-end tutorial expects a stale composed-tier output line | `docs/tutorials/2026-11-17/end-to-end-verification.md:121-125`; `tools/composed.sh:68`; `docs/workflows/full-run.md:148` | A successful composed run prints a longer line with queue isolation, quorum/DLQ, and v4/v5 parity; comparing exact output appears as a mismatch | A: update the tutorial expected line to the actual text or a documented placeholder; B: simplify `composed.sh` output to match the tutorial | A | Tutorial expected line equals `tools/composed.sh` output | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-21 | Minor | docs/manual | Simulation manual has wrong mark output and wrong `check_incomplete` recovery | `docs/manual/18-simulation.md:33,75`; `crates/quantrule-shell/src/command/dispatch/simulation.rs:272-281`; `crates/quantrule-simulation-service/src/research.rs:55-57,655-662`; `docs/manual/12-troubleshooting.md:40` | Operators expect an updated mark count the command never prints, and are told to add marks for an underpowered (<30 events) check, which will not fix it; the correct cause/action is already in troubleshooting | A: align chapter 18 with the shell output (`mark_id` only) and with troubleshooting's <30 events guidance; B: change the command/service error contract to match the manual (not recommended) | A | Chapter 18 and shell/service behavior agree; a mark test and check-underpowered test cover the text | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-22 | Minor | docs | Observability tutorial prints retired product version `1.5.2` | `docs/tutorials/2026-11-22/runtime-observability.md:34`; `Cargo.toml:27` (2.5.2) | A reader comparing the sample metric label to the current release sees a stale version | A: update the sample to 2.5.2 or use a clearly marked placeholder | A | Sample version matches workspace version | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-23 | Minor | architecture | Module map claims a withdrawn v1.5.0 release | `docs/architecture/module-map.md:3`; `docs/releases/README.md:74-76`; `docs/architecture/README.md:89` | Release provenance is inconsistent; v1.5.0 is withdrawn and architecture index lists module-map from v0.9.0 | A: correct both metadata lines to the actual baseline; B: remove release provenance from the map and link the release index | A | Module map and architecture index agree with release index | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-24 | Minor | docs/manual | Accounts manual shell block omits the `quantrule` executable prefix | `docs/manual/17-accounts.md:77-81` | Copy-pasting the block runs bare `account`/`auth` commands and fails with command-not-found | A: prefix all lines with `quantrule`; B: mark the block as a partial fragment (not recommended) | A | All lines execute from a normal shell after `make accounts` setup | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-25 | Minor | shell | `run analysis` human output drops `available` and `note` | `crates/quantrule-shell/src/output/run.rs:242-392`; `contracts/client-surface.json` `run.analysis` notes; `apps/web/src/lib/RunAnalysisPanel.svelte:124-125` | For a queued/running/failed/cancelled run the shell prints empty sections with no explanation; the browser shows the note, so the clients differ on an important state | A: print `available`/`note` (and suppress empty tables) in shell human output; B: require `--json` for availability and document that limitation | A | Shell test with `available=false` contains the note; CLI and browser parity fixture covers it | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-26 | Minor | shell | Local output writes are inconsistent and can lose or redirect previous files | `crates/quantrule-shell/src/command/dispatch/simulation.rs:200`; `crates/quantrule-shell/src/command/artifact_commands.rs:304`; `crates/quantrule-shell/src/client.rs:386-393`; `crates/quantrule-shell/src/command/document_export.rs:238-291` | Chart/pack/signal writes use `fs::write` (non-atomic, follow symlinks), and `run fetch`/`stage fetch` removes the old target before rename on Unix; a failed rename loses a previously valid file | A: route all local artifact writes through one atomic writer with explicit overwrite/symlink policy; B: keep direct writes only where contract says so and remove target only on Windows | A | Failure-injection tests leave previous target intact; symlink target test matches documented policy | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-27 | Minor | client contract | `StageInput::ModelArtifacts` is absent from the client contract/view | `crates/quantrule-api/src/stage.rs:151-157,313-319`; `contracts/client-surface.json` `views.StageInput`; `apps/web/src/lib/types.ts:556-559` | The API supports multi-model strategy stage input (selection digest + sorted ids), but the client contract and browser view cannot represent it; multi-model stage details are hidden/unsupported in clients | A: add `model_artifacts` and its fields to the contract, regenerate, and extend the browser type/view; B: explicitly declare multi-model stage inputs API-only with a typed waiver | A | Contract view lists all four StageInput variants and fields; conformance test covers it | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-28 | Minor | docs/security | Client conformance doc falsely says the shell never writes the token to state files | `docs/architecture/client-conformance.md:67-69`; `crates/quantrule-shell/src/auth_store.rs:151-156`; `docs/architecture/command-surface-reference.md:76-78`; `docs/architecture/security.md:58-59` | Accounts-mode `session.json` stores the session token in plaintext at mode 600; the conformance doc contradicts both the implementation and command reference, misleading operators about token-at-rest storage | A: correct the conformance sentence to distinguish token mode (no stored token) from accounts mode (`session.json` mode 600/ACL); B: move the token to an OS credential store and update both docs/tests | A | Docs, command reference, and `auth_store` describe the same storage behavior; token-file test confirms mode 600 | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-29 | Minor | client parity | `config upload` default name differs between shell and browser | `crates/quantrule-shell/src/command/dispatch/config.rs:51-59`; `apps/web/src/lib/ConfigUploadForm.svelte:58`; `crates/quantrule-shell/src/command/types.rs:205-208` | CLI defaults the name to the directory basename; browser defaults to `files[0].name` (usually `run.json`), so the same bundle gets different catalog names and the documented behavior is not shared | A: browser derives the directory basename from `webkitRelativePath`, with a documented fallback for flat file selection; B: define one shared default in the server/contract and send it from both clients | A | Browser directory upload and CLI upload with no `--name` send the same catalog name; parity test covers it | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-30 | Minor | shell | Parser family usage strings are hardcoded and drift from the generated contract | `crates/quantrule-shell/src/command/parse/parse_pack.rs:12`; `crates/quantrule-shell/src/command/parse/parse_stage.rs:10`; `contracts/client-surface.json` `pack list` generated usage uses concrete enum values (`strategy, portfolio, execution`; `draft, validated, frozen, retired`) | Usage errors show a different grammar than generated help for the same command family | A: replace all hand-written `FAMILY` strings with `help::family_usage`; B: add a test asserting every family usage matches generated leaf usages | A | Family usage test passes for every family and error output matches help | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-31 | Minor | docs/api | HTTP API table documents the stage-list filter as `state` while the service/client use `status` | `docs/architecture/http-api.md:66`; `crates/quantrule-evidence-service/src/routes/stages/mod.rs:42-45,157-168`; `apps/web/src/lib/stages.svelte.ts:127` | A client following the API table sends `state`, which the service ignores; stage list filtering silently does not work | A: change the table to `status` and add a route/doc conformance check; B: accept both query names in the service and document precedence | A | API doc field matches route deserializer; documented request filters correctly | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-32 | Minor | docs/client | Shell artifact-download retry policy is documented as 3 attempts but implements 2 | `docs/architecture/client.md:70-71`; `crates/quantrule-shell/src/client.rs:80-81,265-277`; `crates/quantrule-shell/src/retry.rs:5-18` | Large artifact downloads get one fewer attempt than the documented resilience guarantee | A: use the shared 3-attempt retry policy for downloads or B: document the 2-attempt download exception explicitly | A | Shell test asserts 3 attempts for a retryable download failure; docs match | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-33 | Minor | web/accessibility | Interactive event/mark markers are nested inside an SVG with `role="img"` | `apps/web/src/lib/SimulationChartSurface.svelte:39-44,174-213`; `docs/design.md:191-199`; `docs/architecture/client.md:140-145` | In ARIA, descendants of `role="img"` are presentational; the focusable `role="button"` markers may not be exposed as buttons to assistive technology, violating the design contract | A: give the SVG a non-img role / expose markers as real controls or an adjacent list; B: add semantic overlay controls and keep the SVG decorative | A | Accessibility tree exposes marker controls as buttons with names; keyboard and screen-reader test | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-34 | Minor | simulation/retention | `reviewed` simulation runs are erasable although the retention table says draft/marking only | `docs/architecture/history-retention.md:20,41,104`; `crates/quantrule-simulation-service/src/postgres.rs:606-612`; `crates/quantrule-api/src/simulation.rs:34-45` | `Reviewed` is not protected by the store (only `Checked`/`Decided` are), so a reviewed run with human/oracle marks can be archived/erased while the API table says it cannot | A: align the API table to draft/marking/reviewed (matching protected-state list and code); B: protect `Reviewed` in the store and update the protected list; whichever is chosen, make all three statements identical | A (or human decision on B) | Retention table, protected-state list, and store/route tests agree; erase of a reviewed run behaves identically in memory and Postgres | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |
| AUD-2026-12-30-35 | Minor | model/contract | Cross-event dedup can drop distinct registered profile events without a contract rule | `crates/quantrule-model/src/events/extended/profile.rs:15-43`; `crates/quantrule-model/src/events/extended/tests/audit.rs:247-275`; `docs/model/2027-01-02/volume-profile-fibonacci.md:130,143`; `crates/quantrule-model/src/events/extended.rs:358-370` | `OccurrenceKey` omits `event_code`, so `level.profile_poc_test` (30) and `level.profile_session_poc_test` (183) with identical bar/direction/close/level collapse to one event; the contract defines them as separate events and final dedup elsewhere keys by event code | A: include `event_code` in the profile dedup key and update the test/golden data; B: document the cross-code suppression rule in the model contract and keep it intentional | A (if distinct events are required) | Both codes emit when both conditions hold; contract, test, and dedup key agree | In progress | [Plan](../../execution-plans/2026-12-30/whole-project-audit-remediation.md) |

## Detail blocks

### AUD-2026-12-30-01 — v3 ingress traffic is rejected by the gateway Host gate

- Expected invariant: Every v3 environment (`swarm-ha`, `single-az`, `lab-single-host`) accepts requests routed through the ingress for the descriptor DNS name `quantrule.dev`.
- Observed: Traefik matches `Host(\`quantrule.dev\`)` and forwards to `http://<stack>_gateway:8080` with the host header preserved (`passHostHeader` unset); the gateway's outer `host_origin_gate` allows only localhost, an IP literal, `QR_PUBLIC_URL`, or `QR_ALLOWED_HOSTS` (`routes.rs:159-234`). The v3 gateway renderer sets none of those (`swarm.rs:221-257`; fixture `stack.yaml:449-469`; renderer grep finds no `QR_ALLOWED_HOSTS`/`QR_PUBLIC_URL`).
- Root cause: The DNS-rebinding Host gate was added to the gateway without adding the v3 ingress DNS to the rendered gateway environment.
- Impact: Every client, probe, and DR/HA check through `https://quantrule.dev` receives `404 route.not_found`; the v3 profile is effectively unusable despite reporting healthy internal checks.
- Affected contracts/docs: `docs/architecture/http-api.md`, `docs/config/2026-11-23/ingress.md`, `docs/architecture/ha.md`, `docs/config/2026-11-22/deploy-v3.md`, v3 render fixtures.
- Dependencies: `crates/quantrule-deploy/src/render/swarm.rs`, `crates/quantrule-gateway/src/server/routes.rs`, rendered stack fixtures and ingress/HA checks.
- Effort: Small.
- Options:
  A. Render `QR_ALLOWED_HOSTS: "<descriptor.ingress.dns>"` (or `QR_PUBLIC_URL: "https://<dns>"`) in the gateway environment, update the golden render fixtures, and add a render assertion plus gateway host test.
  B. Set Traefik `passHostHeader: false` and add the backend service host name to the allowlist; couples the gateway to ingress internals and weakens origin/Host assumptions.
- Recommendation: A.
- Verification: Render `swarm-ha`; assert gateway env contains the allowed host; gateway unit/integration request with `Host: quantrule.dev` is routed instead of 404; run the v3 ingress probe/HA lab against the deployed stack.
- Links: none.

### AUD-2026-12-30-02 — Config index contradicts the current config tree

- Expected invariant: `config/README.md` describes the current config tree and schema versions.
- Observed: lines 34-37 say `config/research` was purged and is not current, while `git ls-files config/research` has 247 tracked files actively referenced by `docs/registry/validation.json`, governance docs, and `docs/improvement/programmes.md`; line 29 says model schema v4 is current while `config/defaults/model.json` is `quantrule.model/v5` and `config/defaults/README.md` documents v5.
- Root cause: The config index was not updated after post-reset research configs and the v5 default model were added.
- Impact: Operators and agents receive false guidance about the active config tree and model schema; the config boundary documentation is unreliable.
- Affected contracts/docs: `config/README.md`, `config/defaults/README.md`, `docs/config/README.md`, registry preregistration paths.
- Dependencies: config tree, `docs/registry/validation.json`.
- Effort: Small.
- Options:
  A. Add `config/research/` to the current config table, describe the active programme/strategy config trees, and state `quantrule.model/v4` and `v5` supported with v5 default.
  B. Purge the new research configs and revert default to v4; conflicts with current registry preregistrations and evidence.
- Recommendation: A.
- Verification: `jq -r .schema config/defaults/model.json` = `quantrule.model/v5`; `git ls-files config/research | wc -l` = 247; docs index names both current trees and both schemas.
- Links: none.

### AUD-2026-12-30-03 — Backup/restore verification status contradicts itself across current docs

- Expected invariant: A current operational contract states one status for the v3 in-place DR/PITR drill, consistent with the recorded evidence.
- Observed: `four-databases.md:112,139` says the v3 live backup/restore/PITR drill is `Unverified`; `backup-restore.md:3,29-31` and `ha.md`/`operations.md` say the 2026-11-25 in-place lab DR is `Measured`; `backup-restore.md:326-328` ends with "No live repository, backup, restore, PITR, archive, queue rebuild, or lab was exercised." The recorded evidence is `docs/reports/2026-11-25/ha-014/lab.md:41` (`In-place DR | Measured`) and `docs/reports/2026-11-25/ha-014/dr.json`.
- Root cause: The 2026-11-25 drill status was updated in some documents but not in `four-databases.md`, and the final backup-contract sentence still describes the earlier static-only verification scope.
- Impact: Operators cannot tell which DR claim is true for the current tree; release readiness and incident recovery decisions may rely on contradictory evidence.
- Affected contracts/docs: `docs/config/2026-11-22/four-databases.md`, `docs/config/2026-11-24/backup-restore.md`, `docs/architecture/ha.md`, `docs/architecture/operations.md`, `docs/manual/15-ha-deployment.md`.
- Dependencies: 2026-11-25 HA lab evidence and DR tooling.
- Effort: Small.
- Options:
  A. Align all current docs on the recorded 2026-11-25 in-place `Measured` drill with its explicit scope (single-host lab, not production/Real HA), and remove/clarify the final sentence.
  B. Withdraw the Measured claim everywhere and mark the drill `Unverified` until re-run; this loses the recorded evidence.
- Recommendation: A.
- Verification: `rg -n 'live backup/restore/PITR|in-place lab DR|Measured|Unverified'` on the four current docs reports one consistent status; docs quote the recorded evidence file.
- Links: none.

### AUD-2026-12-30-04 — Model Research still presents a closed programme as Proposed

- Expected invariant: The workflow's candidate table reflects the recorded governance state.
- Observed: `model-research.md:135-138` says `docs/governance/2026-12-14/model-amplification.md` is `Proposed`, not approved, and names no exact configs; that governance record is `Closed; validation failed; CELL-03 retired; no baseline` and `Approved by: human on 2026-12-14`, while `docs/improvement/programmes.md:14-21` records approved and closed `no_edge`.
- Root cause: Workflow text was not updated after the programme was approved and closed.
- Impact: Agents may restart or treat a completed programme as awaiting approval; undermines the single-record workflow.
- Affected contracts/docs: `docs/workflows/model-research.md`, `docs/governance/2026-12-14/model-amplification.md`, `docs/improvement/programmes.md`.
- Dependencies: programme records and campaign/validation reports.
- Effort: Small.
- Options:
  A. Replace the paragraph with the closed `no_edge` state and links to the campaign and cell-03 validation reports.
  B. Keep the programme record as the authority and remove the stale procedural paragraph.
- Recommendation: A.
- Verification: workflow text and governance record agree; links resolve; `rg` finds no "Proposed" claim for `PROGRAM-2026-12-14-01` outside history.
- Links: none.

### AUD-2026-12-30-05 — Engine Execution misplaces stage records

- Expected invariant: Workflow documentation states the evidence-service ownership and retention of stage records.
- Observed: `engine-execution.md:163-164` says stage records are "local to the workspace and expire"; `stage-surface.md:117-129` and `http-api.md:58-71` document stage state in the evidence service `stage` schema, profile-scoped and reached through the gateway; `services.md:160-168` assigns stage lifecycle to `evidence`.
- Root cause: A local-tool-era sentence remained after the distributed stage surface moved to evidence.
- Impact: Readers may look in local workspaces or assume stage state is not server-side/profile-scoped, which is wrong for the distributed platform.
- Affected contracts/docs: `docs/workflows/engine-execution.md`, `docs/architecture/stage-surface.md`, `docs/architecture/services.md`, `docs/architecture/http-api.md`.
- Dependencies: evidence stage schema and retention.
- Effort: Small.
- Options:
  A. Replace the sentence with evidence-service `stage` schema ownership, profile scoping, and `QR_STAGE_RETENTION_DAYS` expiry.
  B. Remove the sentence and link to Stage Surface.
- Recommendation: A.
- Verification: workflow text agrees with Stage Surface and Services; no current workflow says stage records are local.
- Links: none.

### AUD-2026-12-30-06 — Multi-host core host step omits three migration env files

- Expected invariant: The multi-host runbook tells the operator to copy every env file required by `compose.core.yaml`.
- Observed: `docs/manual/14-multi-host.md:56` says "the four core env files"; `deploy/multi-host/compose.core.yaml` references `env/data-migrate.env`, `env/evidence-migrate.env`, `env/simulation-migrate.env`, `env/data.env`, `env/evidence.env`, and `env/simulation.env` (six files), with header lines 11-13 stating render writes all three service env files and matching migrate files.
- Root cause: Runbook count was not updated when the three one-shot migration env files were introduced.
- Impact: Following the runbook leaves migration env files missing; the core services may fail to start or compose may refuse the host.
- Affected contracts/docs: `docs/manual/14-multi-host.md`, `deploy/multi-host/compose.core.yaml`, `docs/architecture/multi-host.md`.
- Dependencies: v2 render outputs.
- Effort: Small.
- Options:
  A. Change to six core env files and list the three service plus three migrate files explicitly.
  B. Change core Compose to use fewer env files; not compatible with the one-shot owner URL design.
- Recommendation: A.
- Verification: Step 9 lists all six files; clean core host starts with the documented copy set.
- Links: none.

### AUD-2026-12-30-07 — Multi-host document claims Real HA is HA-014

- Expected invariant: Current architecture docs keep Real HA as the ADR-PC-001 permanent non-goal and describe HA-014 as the failure/chaos matrix.
- Observed: `docs/architecture/multi-host.md:131` ends "real HA is HA-014"; `docs/architecture/README.md:73`, `ha.md:169`, `manual/15-ha-deployment.md:12,174` and ADR-PC-001 say Real HA is a permanent non-goal and HA-014 is the 23-row matrix.
- Root cause: Hastily written boundary sentence conflated the matrix record with the Real HA boundary.
- Impact: Reintroduces a forbidden product claim and contradicts the approved programme boundary.
- Affected contracts/docs: `docs/architecture/multi-host.md`, `docs/architecture/ha.md`, `docs/architecture/README.md`, `manual/15-ha-deployment.md`, ADR-PC-001.
- Dependencies: ADR-PC-001 and HA-014 matrix.
- Effort: Small.
- Options:
  A. Replace the sentence with "Real HA remains a permanent non-goal under ADR-PC-001; HA-014 is the 23-row failure/chaos matrix."
  B. Change ADR-PC-001 to allow Real HA and provide evidence; not supported by current programme.
- Recommendation: A.
- Verification: `rg -n 'real HA is HA-014' docs` empty; docs consistently name HA-014 as matrix.
- Links: none.

### AUD-2026-12-30-08 — Improvement docs call the wrong model baseline current

- Expected invariant: The baseline status matches the current model edition and evidence gate.
- Observed: `docs/improvement/README.md:40-42` says "The current model baseline `MODEL-2026-12-25-01` revalidates ... under `model:price-core@2026-12-25`"; `docs/manual/07-improvement.md:40` expects `baseline show model` to return "The current model baseline"; architecture README and model portfolio state the current edition is `model:price-core@2027-01-02` and no baseline is accepted for it.
- Root cause: Text from the 2026-12-25 edition persisted after the model advanced through 2027-01-02.
- Impact: A researcher may believe an eligible current baseline exists and attempt a strategy/baseline selection that the evidence gate rejects.
- Affected contracts/docs: `docs/improvement/README.md`, `docs/manual/07-improvement.md`, `docs/architecture/README.md`, `docs/architecture/model-portfolio.md`, `docs/improvement/baselines.md`.
- Dependencies: model edition freeze and baseline ledger.
- Effort: Small.
- Options:
  A. Qualify `MODEL-2026-12-25-01` as the last accepted baseline for the superseded 2026-12-25 edition and state no baseline is accepted for 2027-01-02.
  B. Accept a new baseline for 2027-01-02 through the model research protocol.
- Recommendation: A.
- Verification: Improvement docs and manual say no current-edition baseline; `baseline show model` and architecture status agree.
- Links: none.

### AUD-2026-12-30-09 — `level.profile_va_reentry` emits on gap-through

- Expected invariant: A reentry event requires a close back inside `[VAL, VAH]`.
- Observed: For a close from above VAH, `close <= vah && previous_close > previous_vah` (`profile.rs:325`) is true even if `close < val`; the mirror at line 339 is also true for a close above VAH from below VAL. The contract says "Close crosses back inside VAH/VAL" (`volume-profile-fibonacci.md:134`).
- Root cause: Only the approached boundary is checked; the opposite bound of the value area is omitted.
- Impact: Spurious reentry events with wrong side on large gap bars; affects event counts and any strategy filtering on this context event.
- Affected contracts/docs: `docs/model/2027-01-02/volume-profile-fibonacci.md`, registry event 34, event tests/golden fixtures.
- Dependencies: profile events, registry event role/formula.
- Effort: Small.
- Options:
  A. Require `close` inside `[val, vah]` for both reentry branches and add gap-through tests.
  B. If gap-through is intended to be a different behavior, define a separate event/contract rule; existing event name is misleading.
- Recommendation: A.
- Verification: New tests for close above VAH → below VAL and mirror produce no reentry; a close landing inside emits the correct side; existing fixtures updated only if intentional.
- Links: none.

### AUD-2026-12-30-10 — `level.vwap_cross` emits on equality with wrong direction

- Expected invariant: `level.vwap_cross` follows `cross_up(C, VWAP) or cross_down(C, VWAP)` with strict side crossing and matching direction.
- Observed: `vwap.rs:41-46` marks `crossed` when `(previous_close - previous_vwap) * (close - vwap) <= 0.0` and the differences are unequal, so a current close exactly at VWAP from either side is a cross; line 68 chooses `if close > vwap {1} else {-1}`, emitting `-1` for an upward touch. Shared cross helpers use strict `now > level && previous <= level` / mirror.
- Root cause: Equality boundary included in product test and direction uses non-strict fallback.
- Impact: False VWAP-cross events on exact touches with wrong side, affecting precedence with reclaim/rejection and downstream strategy conditions.
- Affected contracts/docs: `docs/registry/indicators.json` event 21, `docs/model/2026-12-17/model-constructs.md` VWAP precedence, event tests/golden.
- Dependencies: VWAP event precedence and registry revision.
- Effort: Small.
- Options:
  A. Use strict `cross_up_value`/`cross_down_value` semantics (or explicit predicates) and compute direction only from actual side; add equality tests both directions.
  B. Keep equality as a cross and update the formula/contract and direction rule; changes documented event behavior and requires a model edition.
- Recommendation: A.
- Verification: Upward/downward touches at equality emit no `level.vwap_cross`; strict crosses emit correct direction; precedence tests remain green.
- Links: none.

### AUD-2026-12-30-11 — Profile skew/concentration roles disagree between contract and registry

- Expected invariant: For each event, the model contract, registry, generated strategy registry, and claims agree on role.
- Observed: `volume-profile-fibonacci.md:138-139` labels `signal.profile_skew` (39) and `signal.profile_concentration` (40) as `signal`; `docs/registry/indicators.json:4141-4167` sets both `role: "context"`. `event.rs:201-203` only returns entry directions for `EventRole::Signal`, so the strategy engine treats them as side-less filters despite the contract.
- Root cause: A role change/registration drift between the registry source of truth and the contract table was not reconciled; generated strategy behavior follows the registry.
- Impact: Strategy authors relying on the contract expect side selection; the engine rejects/ignores direction choice for these events; claim semantics are ambiguous.
- Affected contracts/docs: `docs/model/2027-01-02/volume-profile-fibonacci.md`, `docs/registry/indicators.json`, registry revision, claims/validation records, generated labels, strategy role tests.
- Dependencies: model edition/registry revision if behavior changes; Quant Validator if model behavior changes.
- Effort: Small to medium depending role decision.
- Options:
  A. Human decides the authoritative role; if `context`, update the contract (and claims if needed); if `signal`, update registry/contracts/validation/tests and regenerate.
  B. Keep registry `context` and document the two as context filters, renaming or clarifying the `signal.` prefix historical id.
- Recommendation: A with human role decision.
- Verification: Registry, contract, contracts.json, generated tables, and strategy role tests all report the same role; strategy side matching matches the chosen semantics.
- Links: none.

### AUD-2026-12-30-12 — Ichimoku/Bollinger event primary/reference values swapped

- Expected invariant: Event payload `primary_value`/`reference_value` match the documented semantics.
- Observed: `trend_volatility.rs:71-72,84-85` and `115-116,128-129` call `push(..., Some(close), Some(boundary))`, so `primary_value=close` and `reference_value=boundary`. The contract says for Ichimoku (`trend-volatility-indicators.md:65`) primary is the crossed cloud boundary; for Bollinger (`:83-84`) primary is the crossed band and reference is close.
- Root cause: Argument order was reversed when the detectors were written; golden fixtures/row tests lock the inverted fields.
- Impact: Published event records misstate which value is the measured boundary versus the confirming close; any evidence/table/consumer interpreting fields gets wrong semantics.
- Affected contracts/docs: `docs/model/2026-12-17/trend-volatility-indicators.md`, registry events 160/161, golden/row-contract tests.
- Dependencies: model edition/golden fixture update; Quant Validator for behavior change.
- Effort: Small.
- Options:
  A. Swap `primary`/`reference` to boundary/close per contract, update row-contract and golden fixtures; document Ichimoku reference close explicitly.
  B. Change the contract to close-primary and record a model contract change/edition; would contradict the current wording and precedent.
- Recommendation: A.
- Verification: Published event fields equal boundary in `primary_value` and close in `reference_value` for both events; fixtures/tests align.
- Links: none.

### AUD-2026-12-30-13 — Private-key checker skips nested `pki` directories

- Expected invariant: Any committed private-key file or PEM private-key block in the repository is reported; only the ignored root `pki/` local operator tree is exempt.
- Observed: `private_keys.rs:13-25` puts `"pki"` in a basename skip list; `collect` at `:116-119` prunes every directory whose name is `pki` at any depth. Reproduction: a temp root with `pki/server.key`, `deploy/v3/pki/server.key`, and `other/server.key` produced only `other/server.key` as a finding.
- Root cause: The skip is applied by directory basename during recursive traversal instead of only to the repository-root ignored tree.
- Impact: A committed key under the tracked `deploy/v3/pki` fixture tree or any nested `pki` directory bypasses the gate; the security control's stated guarantee is false.
- Affected contracts/docs: `docs/architecture/security.md` §4, `AGENTS.md` security/private-key rules, `private_keys.rs`.
- Dependencies: root `.gitignore` `/pki/`; tracked `deploy/v3/pki` fixture.
- Effort: Small.
- Options:
  A. Only skip the repository-root `pki` directory (and other build/VCS dirs), and explicitly allowlist `deploy/v3/pki/ingress-key.pem` if the fake fixture needs an exception; add nested-directory regression test.
  B. Remove `pki` from the basename skip entirely and let Git-tracked/ignored status filter local files; simpler but needs care not to scan local generated keys.
- Recommendation: A.
- Verification: Temp-root nested `deploy/v3/pki/server.key` produces a diagnostic; root `pki/server.key` remains skipped; existing tests pass.
- Links: none.

### AUD-2026-12-30-14 — Current model docs carry stale pre-ELPM counts

- Expected invariant: Current documentation matches the registry and executable model inventory.
- Observed: `claim-contract.md:8` says 87 indicators/174 events/448 claims; `multi-model-contracts.md:176-177` says ownership completeness 87/174; `programmes.md:106-107` says 15 domain artifacts executable; `canonical-ohlcv.md:128` says all 15 programmes. Actual `jq` counts: 88 indicators, 187 active events, 464 claims; model portfolio status says 16 executable artifacts (15 single-series + cross-asset).
- Root cause: This prose was not updated when ELPM and the volume-profile/Fibonacci and claims were added.
- Impact: Reviewers underestimate model surface and may believe a model/documentation coverage claim is already accounted for.
- Affected contracts/docs: four files above, model portfolio and registry indexes.
- Dependencies: `docs/registry/indicators.json`, `docs/registry/validation.json`, `docs/architecture/model-portfolio.md`.
- Effort: Small.
- Options:
  A. Update current counts to 88/187/464 and 16 models, marking historical programme scope explicitly where 15 was intended.
  B. Add a generated count check for these current docs.
- Recommendation: A, with B as follow-up.
- Verification: `jq` counts match cited docs; `rg` finds no current stale count.
- Links: none.

### AUD-2026-12-30-15 — Research-artifact contract says 101 commands

- Expected invariant: The current command-surface count matches the 111-command client contract.
- Observed: `docs/config/2026-11-22/research-artifact-packs.md:325` says "bring the current surface to 101"; `contracts/client-surface.json` and README/architecture docs say 111.
- Root cause: The compatibility paragraph was not updated after later additive client slices.
- Impact: Misleads client implementers about the current surface and workflow compatibility.
- Affected contracts/docs: `docs/config/2026-11-22/research-artifact-packs.md`, command-surface docs.
- Dependencies: `contracts/client-surface.json`.
- Effort: Small.
- Options:
  A. Update to 111 or remove the literal count and link the generated surface.
  B. Add this file to the command-count checker.
- Recommendation: A.
- Verification: Document agrees with contract count; `rg` finds no stale 101.
- Links: none.

### AUD-2026-12-30-16 — Changelog reports the same finding both fixed and open

- Expected invariant: The `Unreleased` changelog states one current outcome for a finding.
- Observed: `CHANGELOG.md:41` says `AUD-2026-12-29-03` was addressed by dated human-approved exceptions and `model-dates` checker; `CHANGELOG.md:42` ends saying the same finding "remains open for a human identity decision"; `model-freeze-exceptions.json` records the approval.
- Root cause: Later remediation bullet was appended without editing the prior stale sentence.
- Impact: Readers cannot tell whether a governance finding is closed or pending.
- Affected contracts/docs: `CHANGELOG.md`, `model-freeze-exceptions.json`, approval decision record.
- Dependencies: human approval record.
- Effort: Small.
- Options:
  A. Remove the stale "remains open" sentence and state the approved exception outcome once.
  B. If a further decision is genuinely pending, remove the fixed claim and state the remaining decision.
- Recommendation: A.
- Verification: Single consistent status in Unreleased section; `rg` finds one outcome.
- Links: none.

### AUD-2026-12-30-17 — Recordkeeping names a different status index

- Expected invariant: One documented authoritative status index, per `docs/workflows/README.md` "One source of truth".
- Observed: `docs/workflows/recordkeeping.md:119` says `docs/README.md` is the global status index; `docs/architecture/README.md:38` says its status section is the single status index; `docs/workflows/README.md:141-143` names architecture README; `docs/README.md:37-54` maps status ownership to architecture README.
- Root cause: Old status-index wording persisted after ownership moved.
- Impact: Ambiguous source of truth for status verification and document maintenance.
- Affected contracts/docs: `recordkeeping.md`, `docs/README.md`, `docs/architecture/README.md`, `docs/workflows/README.md`.
- Dependencies: none.
- Effort: Small.
- Options:
  A. Change recordkeeping to name `docs/architecture/README.md` as the current status index.
  B. Move status index authority to `docs/README.md` and update all three references; requires broader doc restructuring.
- Recommendation: A.
- Verification: All references name one status index; links resolve.
- Links: none.

### AUD-2026-12-30-18 — Workflow map still shows retired qualification/analytics stage

- Expected invariant: The current workflow diagram shows only current stages/read models.
- Observed: `docs/workflows/README.md:112` ends the flow with `QUALIFICATION / ANALYTICS (evidence, no verdict)`; architecture and command-surface reference state qualification and analytics run stages are retired and current analysis/report are on-demand read models.
- Root cause: Diagram was not updated when the stages were retired.
- Impact: Contradicts the no-hidden-legacy rule and suggests a retired artifact path is a current evidence route.
- Affected contracts/docs: `docs/workflows/README.md`, `docs/architecture/README.md`, `docs/architecture/command-surface-reference.md`.
- Dependencies: none.
- Effort: Small.
- Options:
  A. Replace the node with `/runs/{id}/analysis` and `/runs/{id}/report` read models (non-evidence) or remove it.
  B. Mark it clearly historical outside the current flow.
- Recommendation: A.
- Verification: No retired run stage appears in the current diagram.
- Links: none.

### AUD-2026-12-30-19 — Release index has `pending` commits for existing tags

- Expected invariant: Release index commit hashes match actual annotated tags.
- Observed: `docs/releases/README.md:91-94` lists `v2.0.0`–`v2.0.3` with `pending`; `git rev-parse v2.0.0^{commit}` returns `25f71025…`, `v2.0.1` `a06f0056…`, `v2.0.2` `0b581c67…`, `v2.0.3` `42c9448e…`.
- Root cause: Index rows were never backfilled after tags were cut.
- Impact: Release metadata is stale/incorrect for published tags.
- Affected contracts/docs: `docs/releases/README.md`, possibly historical release notes.
- Dependencies: Git tags; historical note immutability rules.
- Effort: Small.
- Options:
  A. Populate the four commit hashes and add dated addenda if historical notes contain stale fields.
  B. Mark the table as historical and point readers to Git tags.
- Recommendation: A.
- Verification: Each index row equals `git rev-parse <tag>^{commit}`.
- Links: none.

### AUD-2026-12-30-20 — End-to-end tutorial has stale composed output

- Expected invariant: Worked examples show current output shapes.
- Observed: `end-to-end-verification.md:121-125` expects `composed: gateway healthy, product 2.5.2, run parity verified`; `tools/composed.sh:68` prints `composed: gateway healthy, product $product, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified`, also documented in `full-run.md:148`.
- Root cause: Tutorial output line was not updated when composed checks expanded.
- Impact: Readers compare exact output and may treat a successful run as a mismatch.
- Affected contracts/docs: `docs/tutorials/2026-11-17/end-to-end-verification.md`, `docs/workflows/full-run.md`, `tools/composed.sh`.
- Dependencies: none.
- Effort: Small.
- Options:
  A. Update the expected line to the actual text (with product variable/placeholder).
  B. Simplify `composed.sh` and full-run docs to the shorter line.
- Recommendation: A.
- Verification: Tutorial line matches current `tools/composed.sh` output; `rg` finds one format.
- Links: none.

### AUD-2026-12-30-21 — Simulation manual has wrong mark output and check-incomplete cause

- Expected invariant: Manual fields/recovery actions match actual command and service behavior.
- Observed: `18-simulation.md:33` expects mark id and updated mark count; `simulation.rs:280-282` prints only `mark_id` (test asserts `mark_id: mark-1`). `18-simulation.md:75` says `simulation.check_incomplete` is caused by missing marks and says to add marks; service `research.rs:55-57,655-662` and `check.rs:27` require at least 30 events, and `manual/12-troubleshooting.md:40` already states that correct cause/action.
- Root cause: Manual examples were not updated to the implemented output and check gate.
- Impact: Operators look for output that does not exist and follow a non-working remedy for an underpowered check.
- Affected contracts/docs: `docs/manual/18-simulation.md`, `docs/manual/12-troubleshooting.md`, shell mark renderer, simulation check service.
- Dependencies: none.
- Effort: Small.
- Options:
  A. Update the mark expectation to the server-assigned mark id and revise `check_incomplete` to the <30-events cause with the troubleshooting action.
  B. Change the shell/service to match the manual (unneeded behavior change).
- Recommendation: A.
- Verification: Manual matches shell test and service error; links point to troubleshooting.
- Links: none.

### AUD-2026-12-30-22 — Observability tutorial shows retired product version

- Expected invariant: Example metric labels use the current product version.
- Observed: `runtime-observability.md:34` shows `version="1.5.2"`; `Cargo.toml:27` is `2.5.2`.
- Root cause: Example was not updated after releases.
- Impact: Stale example can confuse version checks.
- Affected contracts/docs: `docs/tutorials/2026-11-22/runtime-observability.md`.
- Dependencies: none.
- Effort: Small.
- Options:
  A. Change sample to `2.5.2` or a clear `<version>` placeholder.
- Recommendation: A.
- Verification: Sample matches workspace version or placeholder convention.
- Links: none.

### AUD-2026-12-30-23 — Module map claims a withdrawn release

- Expected invariant: Architecture document status lines match the release index.
- Observed: `module-map.md:3` says "released as v1.5.0"; `docs/releases/README.md:74-76` marks v1.5.0 withdrawn (Windows CLI gate failed) and v1.5.2 as recovery; `docs/architecture/README.md:89` lists module-map from v0.9.0.
- Root cause: Status line was not updated when release provenance was reconciled.
- Impact: Inconsistent release history in the architecture index.
- Affected contracts/docs: `docs/architecture/module-map.md`, `docs/architecture/README.md`, `docs/releases/README.md`.
- Dependencies: none.
- Effort: Small.
- Options:
  A. Correct both metadata lines to the actual release baseline.
  B. Remove release provenance from module-map and link the release index.
- Recommendation: A.
- Verification: Module-map and architecture README agree with release index.
- Links: none.

### AUD-2026-12-30-24 — Accounts manual block missing executable prefix

- Expected invariant: Runnable shell examples are executable as printed.
- Observed: `docs/manual/17-accounts.md:77-81` prefixes only the first line with `quantrule`; `account show`, `auth session list`, and `auth session revoke <session-id>` are bare commands.
- Root cause: Code block omitted the executable on continuation lines.
- Impact: Copy-pasting the procedure fails with command-not-found.
- Affected contracts/docs: `docs/manual/17-accounts.md`.
- Dependencies: shell command names.
- Effort: Small.
- Options:
  A. Prefix all lines with `quantrule`.
  B. Mark the block as a fragment; not preferred for operator docs.
- Recommendation: A.
- Verification: Every line in the runnable block starts with the executable; manual checker covers it.
- Links: none.

### AUD-2026-12-30-25 — Shell `run analysis` omits availability and note

- Expected invariant: Human output conveys `available=false` and the explanatory `note` when analysis is unavailable; CLI and browser stay in parity.
- Observed: `output/run.rs:242-392` prints status, period, source, assumptions, metrics, robustness, and views but never `analysis.available`/`analysis.note`; contract notes at `contracts/client-surface.json` require the note; `RunAnalysisPanel.svelte:124-125` displays it.
- Root cause: Shell renderer was not updated when analysis availability fields were added.
- Impact: A human or agent reading non-JSON output sees empty sections with no reason; browser and CLI differ.
- Affected contracts/docs: `contracts/client-surface.json` `run.analysis`, `docs/manual/09-command-reference.md`, shell output tests.
- Dependencies: `RunAnalysis` API type.
- Effort: Small.
- Options:
  A. Print `available` and `note` before sections (and avoid misleading empty headings when unavailable); add shell fixture test.
  B. Require `--json` for availability and document the limitation; weaker parity.
- Recommendation: A.
- Verification: Shell test with `available: false` prints note; parity fixture exercises the state.
- Links: none.

### AUD-2026-12-30-26 — Local output writes can lose or redirect files

- Expected invariant: Local writes are consistent about atomic replacement and symlink behavior, and never destroy an existing valid artifact on failure.
- Observed: `simulation.rs:200` writes charts with `std::fs::write`; `artifact_commands.rs:304` writes pack/signal body with `fs::write`; both are non-atomic and follow symlinks. `client.rs:386-393` removes the existing target on every platform before `rename`, unlike `document_export::atomic_write` which removes only on Windows (`document_export.rs:282-289`).
- Root cause: Three write helpers emerged independently; only document exports got an atomic writer.
- Impact: Interrupted writes can leave partial output; failed rename after removal destroys a prior good file; a symlink target redirects the write.
- Affected contracts/docs: `docs/architecture/command-surface-reference.md` output rules, shell write helpers.
- Dependencies: local path semantics on Windows/Linux.
- Effort: Small to medium.
- Options:
  A. Introduce one shared atomic writer that refuses/replaces symlinks intentionally and uses rename-without-pre-delete on Unix; route charts, packs, signals, and artifact fetch through it.
  B. Keep direct writes and explicitly document non-atomic/symlink behavior; does not fix overwrite loss.
- Recommendation: A.
- Verification: Failure-injection tests show previous target remains; symlink target behavior matches a documented rule; both OS branches tested where possible.
- Links: none.

### AUD-2026-12-30-27 — Client contract omits `StageInput::ModelArtifacts`

- Expected invariant: Every API input variant and field used by a supported stage is represented in the generated client contract/view, or explicitly declared API-only.
- Observed: `stage.rs:151-157,313-319` defines `ModelArtifacts { selection_digest, model_artifact_ids }` with label `model_artifacts`; `contracts/client-surface.json` `views.StageInput` lists only three kinds (`data_version`, `model_artifact`, `decisions_artifact`) and no fields for the selection; `types.ts` mirrors the three variants. The shell output can print `input: model_artifacts <digest>`.
- Root cause: Multi-model stage input was added to the API without extending the client contract/view generator.
- Impact: Browser detail cannot show selection digest/IDs; contract and conformance tests do not catch omitted API fields.
- Affected contracts/docs: `contracts/client-surface.json`, `apps/web/src/lib/types.ts`, generated contract, `docs/architecture/http-api.md`, `docs/architecture/stage-surface.md`.
- Dependencies: multi-model stage feature and contract generator.
- Effort: Medium.
- Options:
  A. Add `model_artifacts` kind and both fields to `StageInput` in the contract, regenerate types/generated view, extend conformance tests.
  B. Explicitly declare multi-model stage inputs API-only in contract/docs with a typed waiver and remove misleading shell label claim.
- Recommendation: A.
- Verification: Contract view lists all four variants and fields; browser detail displays multi-model input; conformance mutation test covers it.
- Links: none.

### AUD-2026-12-30-28 — Client conformance doc misstates token storage

- Expected invariant: Security documentation accurately states where credentials are stored.
- Observed: `client-conformance.md:67-69` says the shell "never writes the token to its state files"; `auth_store.rs:151-156` serializes `"token": session.token` into mode-600 `session.json`; `command-surface-reference.md:76-78` says `session.json` carries the CLI session token; `security.md:58-59` documents the same.
- Root cause: Conformance rationale was written for token mode and not updated for accounts-mode session storage.
- Impact: Operators may believe no plaintext bearer token is persisted; security review expectations and incident response can be wrong.
- Affected contracts/docs: `docs/architecture/client-conformance.md`, `command-surface-reference.md`, `security.md`, shell session store.
- Dependencies: accounts-mode session storage and token-mode behavior.
- Effort: Small.
- Options:
  A. Correct the text to state token mode stores no token, accounts mode stores the opaque session token in mode-600 `session.json` (Windows ACL), with no token in the browser's script-accessible storage.
  B. Move the shell token to an OS credential store and update code/docs/tests.
- Recommendation: A.
- Verification: Docs match implementation; secret-storage tests confirm mode/permissions; no contradictory statement remains.
- Links: none.

### AUD-2026-12-30-29 — Config upload default name differs by client

- Expected invariant: Both clients send the same default catalog name for the same config bundle, and the contract documents it.
- Observed: Shell `dispatch/config.rs:51-59` defaults to the directory basename; browser `ConfigUploadForm.svelte:58` defaults to `files[0]?.name` (usually `run.json`); `types.rs:205-208` documents "the directory name when absent".
- Root cause: Browser form was not aligned with the CLI/command type default.
- Impact: Same bundle uploaded from GUI vs CLI gets a different catalog name; parity tests do not cover the default.
- Affected contracts/docs: `contracts/client-surface.json` `config.upload`, shell/brower upload code, manual command reference.
- Dependencies: browser directory input `webkitRelativePath`.
- Effort: Small.
- Options:
  A. Browser derives directory basename from the selected directory path when available, with documented fallback for flat file selection; share the rule and test it.
  B. Move default naming to server/contract and send it consistently from both clients.
- Recommendation: A.
- Verification: Test uploads same directory with no name from both clients and asserts identical `ConfigSummary.name`.
- Links: none.

### AUD-2026-12-30-30 — Parser family usage strings drift from generated contract

- Expected invariant: Parser usage/error text derives from the generated command contract, not hand-written copies.
- Observed: `parse_pack.rs:12` hardcodes `list [--kind <kind>] [--state <state>]` while generated `pack list` is `--kind strategy|portfolio|execution` and `--state draft|validated|frozen|retired`; `parse_stage.rs:10` hardcodes `run model|strategy|portfolio <input> <config_id>` while generated leaf usages are per-kind. Other family parsers keep similar `FAMILY` strings while others use `help::family_usage()`.
- Root cause: Generated contract adoption was incomplete across parsers.
- Impact: Usage errors and help disagree; future contract changes silently drift.
- Affected contracts/docs: shell parser files, generated help/contract.
- Dependencies: contract generator / help family usage helper.
- Effort: Medium.
- Options:
  A. Replace all hand-written `FAMILY` strings with `help::family_usage` for every family.
  B. Add a test asserting every family error/usage equals the generated leaf usages, then fix drift.
- Recommendation: A (with B regression test).
- Verification: Family usage tests pass for every family; `quantrule pack bogus` / `stage bogus` output matches generated help.
- Links: none.

### AUD-2026-12-30-31 — HTTP API stage list query name is wrong

- Expected invariant: HTTP API documentation matches the service query deserializer and clients.
- Observed: `http-api.md:66` lists `kind`, `state`, `limit`; the service `StageListQuery` has `status: Option<String>` (`stages/mod.rs:42-45,157-168`); browser sends `status` (`stages.svelte.ts:127`), and shell uses status.
- Root cause: Documentation copied the stage state field name instead of the query parameter.
- Impact: A client following the API table sends `state`; the service ignores it, returning unfiltered stage lists silently.
- Affected contracts/docs: `docs/architecture/http-api.md`, stage route query, client stores.
- Dependencies: none.
- Effort: Small.
- Options:
  A. Change the API table to `status` and add a route/doc conformance check.
  B. Accept both query names with defined precedence and document both.
- Recommendation: A.
- Verification: API doc parameter matches deserializer; documented request filters stages; conformance test verifies query names.
- Links: none.

### AUD-2026-12-30-32 — Shell download retry count differs from documentation

- Expected invariant: Client retry documentation describes the implemented artifact-download policy.
- Observed: `client.md:70-71` says shell uses 3 attempts; `client.rs:80-81` sets `DOWNLOAD_ATTEMPTS = 2` and `download` loops `1..=2` with fixed 200 ms.
- Root cause: Separate download path bypassed the shared retry policy and docs did not note the exception.
- Impact: Operators relying on documented transient-failure resilience get one fewer attempt for large artifacts.
- Affected contracts/docs: `docs/architecture/client.md`, shell client download code.
- Dependencies: `retry.rs` policy.
- Effort: Small.
- Options:
  A. Use shared `retry::delay_after`/3 attempts for artifact downloads, or B: document the two-attempt download exception in `client.md`.
- Recommendation: A.
- Verification: Shell test counts three attempts for retryable download; docs match; `rg` shows no stale 3-attempt claim for a 2-attempt path.
- Links: none.

### AUD-2026-12-30-33 — Interactive SVG markers nested inside `role="img"`

- Expected invariant: Essential GUI actions are exposed as semantic controls and announced by role.
- Observed: `SimulationChartSurface.svelte:39-44` gives the root SVG `role="img"`; its descendants at `174-213` are `<g role="button" tabindex="0">` event/mark markers. ARIA makes descendants of `role="img"` presentational; interactive elements inside `role="img"` are invalid nesting. `SimulationChart.svelte:449` also puts `aria-label="Mark classes"` on a plain `div` without a role.
- Root cause: Chart markers were given button semantics inside a graphic container without restructuring the accessibility tree.
- Impact: Screen-reader users may not discover marker controls; violates `docs/design.md` §7.3 and client accessibility claims.
- Affected contracts/docs: `docs/design.md` §7.3, `docs/architecture/client.md` §9, browser chart components/e2e/accessibility tests.
- Dependencies: none.
- Effort: Medium.
- Options:
  A. Move marker controls outside the `role="img"` SVG (or give the SVG a non-img role and expose markers via accessible list/overlay buttons) and add `role="group"` to the toolbar.
  B. Keep SVG decorative and add an adjacent accessible marker list with the same select actions.
- Recommendation: A/B combined: SVG decorative plus accessible controls.
- Verification: Accessibility tree shows marker actions as named buttons; keyboard and Playwright checks pass; no `role=button` inside `role=img`.
- Links: none.

### AUD-2026-12-30-34 — `reviewed` simulations are erasable despite retention table

- Expected invariant: The retention table, protected-state list, and store rules state the same erasability for each simulation status.
- Observed: `history-retention.md:20,104` says simulation erase is draft/marking only, checked/decided refuse; `history-retention.md:41` lists only checked/decided as protected; `postgres.rs:606-612` protects only `Checked | Decided`, so `Reviewed` is erasable.
- Root cause: API table and protected-state list diverge; no single status-to-policy source is shared.
- Impact: A reviewed simulation with human/oracle marks can be erased while the operator-facing table says it is protected; potential loss of research marks.
- Affected contracts/docs: `docs/architecture/history-retention.md`, `simulation-service` store/routes, API docs.
- Dependencies: simulation status enum and retention tests.
- Effort: Small.
- Options:
  A. If `reviewed` is erasable, change the table and API wording to draft/marking/reviewed and keep protected list/code unchanged.
  B. If `reviewed` should be protected, add `Reviewed` to the protected match in Postgres/memory store and to the protected list; add route/store regression tests.
- Recommendation: Human chooses A or B; A matches existing code and protected list, B is safer for research data.
- Verification: Table, protected list, memory/Postgres store, and route tests agree; erased/protected behavior identical across stores.
- Links: none.

### AUD-2026-12-30-35 — Profile event dedup suppresses distinct registered events without contract rule

- Expected invariant: Each registered event code follows its own definition; a batch deduplicates repeated occurrences of the same event, not distinct events.
- Observed: `profile.rs:15-43` uses `OccurrenceKey = (source, bar, direction, primary, reference)` without `event_code`; `tests/audit.rs:247-275` locks suppression of `level.profile_poc_test` (30) when `level.profile_session_poc_test` (183) has identical same-bar values. The contract at `volume-profile-fibonacci.md:130,143` defines both as separate events; `extended.rs:358-370` final dedup keys by event code and reference value.
- Root cause: Profile-family dedup key was written before/independently of the general event-code-aware dedup and then locked in a regression test.
- Impact: When rolling POC equals developing session POC (common early in sessions), one valid registered event disappears; event counts and strategy filters dependent on the missing code change.
- Affected contracts/docs: `volume-profile-fibonacci.md`, registry events 30/183, model event tests/golden, dedup helper.
- Dependencies: model edition/golden fixtures; Quant Validator if behavior changes.
- Effort: Small.
- Options:
  A. Include `event_code` in `OccurrenceKey` (matching `deduplicate_occurrences`), update the audit regression test and golden fixtures.
  B. If suppression is intended, document the cross-code suppression rule explicitly in the model contract and keep the test.
- Recommendation: A unless a documented no-double-count rule requires B.
- Verification: Both events emit in the same-bar identical-value case; tests and fixture updated deliberately; contract and dedup keys agree.
- Links: none.

## Limitations and unexamined areas

- This audit depended on code inspection, the governance check suite, governance unit tests, formatting, and shell/Compose tooling checks. Full workspace tests, clippy, rustdoc, Bun type/unit/build/e2e, composed tier, multi-host, and v3 HA/DR lab were not executed in this pass.
- The v3 Host finding was verified by direct code/render-fixture inspection; it was not exercised against a running Traefik/gateway stack.
- Old audit, assessment, refactor, and execution-plan records were intentionally not consulted; no prior finding was copied or revalidated.
- Performance benchmarks and cross-CPU determinism verification were out of scope for this read-only audit.
