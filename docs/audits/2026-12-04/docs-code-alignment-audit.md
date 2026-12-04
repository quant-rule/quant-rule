# Docs and Code Alignment Audit — 2026-12-04

- Date: 2026-12-04 (UTC)
- Audit ID: `AUDIT-2026-12-04-docs-code-alignment`
- Status: Published; 9 findings `Verified`, 1 `In progress` (`AUD-01`, the
  create-gateway residual is fixed and the Linux Compose live check passed; the
  Windows PowerShell/WSL syntax is unexecuted); 0 `Open`.
- Baseline: `main` at `dc654fd54245aaf1ebc20e7f1d75e42df4e89bbe` (clean working tree)
- Scope: the living program documentation against the current code and runtime
  contracts — `README.md`, `AGENTS.md`, `docs/README.md`,
  `docs/architecture/`, `docs/manual/`, `docs/workflows/`,
  `docs/model/2026-11-10/`, the current `docs/config/2026-11-2*` contracts,
  `docs/registry/`, `docs/roles/`, and `tools/README.md`. Historical audits,
  execution plans, AI logs, release notes, refactor assessments, experiments,
  and the deletion/history registries were read only as history and are not
  treated as current claims.
- Workflow: [`audit-workflow.md`](../../workflows/audit-workflow.md)
- Claim type: program audit; documentation and contract alignment; no model,
  strategy, edge, or profitability claim.
- Auditor: Audit Agent (AI), read-only pass. No code, test, issue, PR, or
  release change was made. This is not an independent human review and is not
  claimed as exhaustive coverage.
- Planner triage: 2026-12-04 (UTC). Each finding was re-read against the
  baseline; none is `Stale` or `Duplicate` of a prior audit. Nine findings are
  `Verified`; `AUD-01` remains `In progress` because the Windows PowerShell/WSL
  syntax is unexecuted; the Linux Compose live check passed after the residual
  create-gateway fix. The remediation plan is
  [`docs-code-alignment-audit.md`](../../execution-plans/2026-12-04/docs-code-alignment-audit.md)
  and is `In Review`.

## Summary

| Severity | Count |
|---|---:|
| Critical | 0 |
| Major | 2 |
| Minor | 8 |
| Info | 0 |

The machine-checkable documentation surfaces are aligned. On the baseline,
`qr-governance check --all` printed `governance check ok` and
`qr-governance contract check` printed
`contract ok: 82 commands, 107 views, 37 errors`. The 82-command client
surface matches in the contract, the shell table, the README table, and the
manual command reference. The model registry publishes 49 indicators, 150
active events, and 199 validation claims, matching the architecture status.
Docker Compose defines 16 services: 10 long-running containers, one PKI
staging job, one database bootstrap, and four migration jobs, matching the
README and deployment contract. The image builds the seven `qr-*` service
binaries. The browser client uses Svelte 5 and Bun, as documented.

The audit found two Major defects in supported operator documentation. The
Windows quick start in the deployment contract cannot start the stack because
it omits the host PKI and the image digest, and the client-access chapter
presents an off-host CLI as the normal topology even though the programme
boundary supports the client only on the gateway host. The remaining findings
are incomplete or stale documentation: a credential-storage claim that the
shell code does not support, five workspace crates missing from the README
repository table, a public run route missing from the HTTP API endpoint table,
a simulation endpoint count that does not reproduce, two supported shell
environment variables missing from `help`, release-relative wording left in
the future or at v0.9.0, a historical analytics path cited as current, and a
`/operations` summary that says "startup cleanup" although the service rewrites
the snapshot hourly.

The audit does not restate the open findings of
`AUDIT-2026-11-30-whole-project` or `AUDIT-2026-11-29-whole-project`; it reports
only alignment defects visible in the current living documentation.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-04-01 | Major | docs / deployment | The Windows quick start cannot start the documented stack: it creates secrets but not PKI, and it never sets `QR_IMAGE_DIGEST`. | `docs/architecture/deployment.md:30`; `deploy/pki/init.sh:34,51`; `Makefile:34`; `compose.yaml:512-514`; `docs/architecture/deployment.md:119`; `README.md:69-73` | `pki-init` exits when the host certificates are absent, and PostgreSQL waits for it, so the documented `up --wait` fails. Even with PKI, run and stage submissions refuse without the digest. | A / B / C | A | Follow the snippet on a clean Windows/WSL host; `pki-init` completes, the stack is healthy, and a submission is accepted. | In progress | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-02 | Major | docs / product boundary | The client-access chapter says the CLI runs on the operator's machine, "not on the gateway host", and the agent runbook repeats the off-host instruction. | `docs/manual/13-client-access.md:40-41`; `docs/manual/agent-runbook.md:66`; `docs/architecture/deployment.md:147`; `docs/architecture/services.md:78`; `docs/adr/2026-11-29/1230-programme-boundary.md:51`; `docs/manual/13-client-access.md:76` | The documentation presents an unsupported second-machine client as the normal supported path, contradicting ADR-PC-001 and the same chapter's own same-host statement. | A / B / C | A | The two passages describe the same-host client and label a remote URL as lab-only; a docs consistency check finds no off-host claim. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-03 | Minor | docs / security | The client-access chapter says the CLI stores the API URL, the token, and the default profile. | `docs/manual/13-client-access.md:61`; `crates/quantrule-shell/src/profile.rs:3`; `crates/quantrule-shell/src/token.rs:1-9`; `crates/quantrule-shell/src/session.rs:1-6`; `docs/architecture/command-surface.md:183-184` | The claim misstates credential persistence: only the default profile is written; the URL and token are read from the environment or flags and are never stored. | A / B | A | The manual sentence matches the shell storage code; a reviewer can find no token beside the profile. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-04 | Minor | docs / repository map | The README repository table omits five workspace crates, including the seventh service crate. | `README.md:366-384`; `Cargo.toml:2-22`; `README.md:197-200` | A reader cannot map the workspace or the documented seven services from the README table; `quantrule-strategy-service`, `quantrule-research`, `quantrule-simulation`, `quantrule-deploy`, and `quantrule-governance` are absent. | A / B / C | A | Every workspace member in `Cargo.toml` has a row, or the table states the narrower scope it covers. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-05 | Minor | docs / HTTP contract | The HTTP API endpoint table omits the public `GET /runs/{id}/compare` route used by the documented `run compare` command. | `docs/architecture/http-api.md:46`; `crates/quantrule-gateway/src/server/routes.rs:37`; `crates/quantrule-evidence-service/src/routes/mod.rs:74`; `contracts/client-surface.json` (`run.compare`); `README.md:249` | The HTTP contract reference is incomplete for a command both clients expose. | A / B / C | A | The route appears in the HTTP API table and a route inventory matches the gateway. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-06 | Minor | docs / simulation | The module map and the simulation service module doc say "eleven endpoints"; the router has ten simulation paths and the client contract has twelve method-and-path operations. | `docs/architecture/module-map.md:46`; `crates/quantrule-simulation-service/src/routes/mod.rs:3`; `crates/quantrule-simulation-service/src/routes/mod.rs:32-68`; `docs/architecture/http-api.md:177-190` | The count cannot be reconciled with either the path count or the operation count, so a reader cannot tell whether a route is missing. | A / B / C | A | The doc names one counting unit (ten routes, or twelve operations) and the count matches the router and contract. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-07 | Minor | shell / docs | The shell `help` text omits `QUANTRULE_TOKEN_FILE` and `QUANTRULE_CA_CERT`, and says the only token fallback is `QUANTRULE_TOKEN`. | `crates/quantrule-shell/src/command/help.rs:74,84-92`; `crates/quantrule-shell/src/token.rs:18`; `crates/quantrule-shell/src/client.rs:27`; `README.md:111`; `docs/architecture/deployment.md:101` | `help` is the stable agent interface; two supported environment variables are undiscoverable there and the token default is incomplete. | A / B / C | A | `quantrule help` names both variables and the token line matches the resolver. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-08 | Minor | docs / release status | Living docs still use release-relative wording: macOS is "unsupported in the next release" after v1.8.0 shipped, and AGENTS describes the distributed platform status as v0.9.0. | `README.md:170`; `AGENTS.md:34`; `docs/architecture/user-journey.md:56`; `AGENTS.md:72`; `Cargo.toml:26`; `docs/architecture/README.md:44` | The text implies macOS support exists now and ends next release, and makes the current distributed-platform status read as v0.9.0. | A / B / C | A | No living doc says "unsupported in the next release"; AGENTS names the current release v1.8.0. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-09 | Minor | docs / research contract | AGENTS calls `docs/analytics/` historical in one paragraph and the current research output contract in another. | `AGENTS.md:70`; `AGENTS.md:93`; `docs/analytics/2026-11-05/model-prediction.md` (the only file) | The reader is sent to a historical directory for the current contract; the current research domain is `quantrule-research` with the run contract in `docs/workflows/run-contract.md`. | A / B / C | A | The AGENTS sentence points to the current contract and the two statements agree. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |
| AUD-2026-12-04-10 | Minor | docs / operations | The README command summary and AGENTS call `/operations` the "startup cleanup" snapshot, but the evidence service performs an immediate sweep and then rewrites the snapshot hourly. | `README.md:310`; `contracts/client-surface.json:5697`; `AGENTS.md:76`; `crates/quantrule-evidence-service/src/stage/retention.rs:54,125-167`; `crates/quantrule-evidence-service/src/operations.rs:13`; `docs/architecture/operations.md:168` | The output is the last cleanup, which may be an hourly pass, not necessarily the startup pass; the summary overstates when the snapshot was taken. | A / B / C | A | The summary says "last cleanup", matching the field and the hourly sweep. | Verified | [plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md); [closure](#closure) |

## Closure

| Finding | Status | Fix | PR | Merge | Verification |
|---|---|---|---|---|---|
| `AUD-2026-12-04-01` | In progress | W1 + #1435 | [#1431](https://github.com/quant-rule/quant-rule/pull/1431); [#1436](https://github.com/quant-rule/quant-rule/pull/1436) | `9235871c`; pending | V02 Linux Compose Pass; Windows syntax unexecuted |
| `AUD-2026-12-04-02` | Verified | W1 | [#1431](https://github.com/quant-rule/quant-rule/pull/1431) | `9235871c` | V03 |
| `AUD-2026-12-04-03` | Verified | W1 | [#1431](https://github.com/quant-rule/quant-rule/pull/1431) | `9235871c` | V03 |
| `AUD-2026-12-04-04` | Verified | W2 | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | `cb24947b` | V04 |
| `AUD-2026-12-04-05` | Verified | W2 | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | `cb24947b` | V05 |
| `AUD-2026-12-04-06` | Verified | W2 | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | `cb24947b` | V06 |
| `AUD-2026-12-04-07` | Verified | W3 | [#1430](https://github.com/quant-rule/quant-rule/pull/1430) | `3ae925d0` | V07 |
| `AUD-2026-12-04-08` | Verified | W4 | [#1433](https://github.com/quant-rule/quant-rule/pull/1433) | `1d227d0d` | V09 |
| `AUD-2026-12-04-09` | Verified | W4 | [#1433](https://github.com/quant-rule/quant-rule/pull/1433) | `1d227d0d` | V09 |
| `AUD-2026-12-04-10` | Verified | W2 | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | `cb24947b` | V08 |

The audit and plan records were merged by
[#1429](https://github.com/quant-rule/quant-rule/pull/1429) in `6b313226`.
The merged tree passed `tools/gate.sh` with `gate passed: full` and
`governance check ok`.

The Improvement Verifier pass was performed sequentially by the same AI; it is
not an independent model judgment. It checked the merged diff, the shell help
regression test, the full gate, the board, and the absence of unrelated
changes. Nine findings are `Verified`. `AUD-01` remains `In progress`: the
documentation fix and the residual create-gateway step are merged, and the Linux
Compose live check passed, but the Windows PowerShell/WSL syntax was not
executed. It cannot be `Verified` without a Windows run or a dated human
acceptance. The human remains the final acceptance authority.

Cleanup is complete: only the `main` worktree remains; the local and remote task
branches were deleted; the board items #1425–#1428 and PRs #1429–#1433 remain
`Done` on the board.

### Residual create-gateway fix

The first live check of the corrected Windows sequence ran on this Linux Docker
host (no WSL/PowerShell) with fresh secrets/PKI and isolated volumes. The exact
sequence failed because `docker compose images -q gateway` returned empty before
the gateway container existed; the digest was never set. [#1435](https://github.com/quant-rule/quant-rule/issues/1435) /
[#1436](https://github.com/quant-rule/quant-rule/pull/1436) adds
`docker compose create gateway` and combines the WSL secrets/PKI commands to
keep `deployment.md` at 170 lines.

The clean rerun passed: `create gateway` returned digest
`sha256:e9446c23011ec2294ac84a2ff44ef49b0e1fa2d47a7a72c5afba07eadcecf9db`;
10 long-running containers became healthy; the one-shot jobs exited; `/health`
and `/version` were good; `tools/verify.sh` produced the canonical digest
`sha256:d15bc64f2c36ad324a7ab861b67ded2e38aaa4e7edb9ddfd4415f50c55486697`.
The disposable stack, image, and temporary secrets/PKI were removed; port 8080
is free. The Windows PowerShell/WSL syntax was not executed; that is the
remaining human acceptance decision for `AUD-01`.

## Detail

### AUD-2026-12-04-01 — Windows quick start cannot start the documented stack

- Expected invariant: every documented supported-platform quick start starts a
  healthy stack and records the image identity needed by a submission.
- Observed: `docs/architecture/deployment.md:28-31` gives the Windows path as
  `wsl bash tools/secrets.sh; docker compose --env-file secrets/compose.env up
  -d --build --wait`. `tools/secrets.sh` creates secret files and
  `secrets/compose.env`; it never invokes `tools/pki.sh`. The Compose
  `pki-init` job mounts `${QR_PKI_DIR:-./pki}/postgres`, `rabbitmq`, and `minio`
  and exits with `run 'make pki'` when a certificate is missing
  (`deploy/pki/init.sh:34,51`). PostgreSQL, RabbitMQ, and MinIO wait for
  `pki-init` to complete (`compose.yaml:512-514`), so `up --wait` fails. The
  snippet also omits `QR_IMAGE_DIGEST`; the deployment table states that a
  server without it refuses run and stage submissions
  (`docs/architecture/deployment.md:119`), and the README states that a direct
  Compose start must create the secret files and PKI and set the digest
  (`README.md:69-73`). `make up` does all three (`Makefile:34`).
- Root cause: the Windows example was simplified to the secrets step and was
  not updated when the host PKI and image-digest requirements became mandatory.
- Impact: the documented Windows quick start cannot reach a healthy stack; even
  a stack that starts without the digest cannot accept a run or stage
  submission. Windows is a supported client and server host.
- Affected contracts/docs: `docs/architecture/deployment.md` §1 and §2.1,
  `README.md` Start, `docs/manual/13-client-access.md` §5.
- Dependencies: none; the fix is documentation plus a clean-host test.
- Effort: small.

#### Options

A. Replace the snippet with the full sequence: `wsl bash tools/secrets.sh`,
   `wsl bash tools/pki.sh`, build, set `QR_IMAGE_DIGEST` from the built image,
   then `up -d --wait`; keep the Linux `make up` path as the default.
B. Remove the Windows snippet and point Windows operators to the README's
   direct-Compose sequence, which already states the three prerequisites.
C. Add a single Windows/WSL bootstrap script that runs secrets, PKI, build, and
   digest capture, and call it from the doc.

#### Recommendation

A. It keeps the Windows path self-contained, matches the README, and is
verifiable on a clean Windows/WSL host without adding a new script.

#### Verification

Run the documented sequence on a clean Windows/WSL host with Docker Desktop:
`pki-init` must complete, `docker compose ps` must show the ten long-running
containers healthy, `curl http://localhost:8080/health` must answer, and a
fixture `run submit` must be accepted (not refused for a missing digest). A
documentation test can assert that the snippet contains `pki.sh` and
`QR_IMAGE_DIGEST`.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-02 — Client-access docs place the CLI off the gateway host

- Expected invariant: the supported client topology is the one recorded by the
  programme boundary: browser and CLI on the same host as the gateway; a
  second-machine client is a permanent non-goal.
- Observed: `docs/manual/13-client-access.md:40-41` says the CLI "runs on the
  machine where the agent or operator works, not on the gateway host".
  `docs/manual/agent-runbook.md:66` says "Do not install it on the gateway host
  unless the agent runs there." The same client chapter later says "There is no
  second-machine client; the supported gateway is on the same host"
  (`docs/manual/13-client-access.md:76`). The deployment contract says the
  supported client runs on the same host (`docs/architecture/deployment.md:147`),
  the service catalog records "Split host or second-machine client | Not
  supported" (`docs/architecture/services.md:78`), and ADR-PC-001 states the
  boundary (`docs/adr/2026-11-29/1230-programme-boundary.md:51`).
- Root cause: the CLI section kept a desktop-era or remote-lab instruction after
  the v1.8.0 boundary was recorded.
- Impact: a reader is told to deploy the client on another machine, which the
  programme does not support or claim; it also contradicts the chapter's own
  server section and the browser/CLI platform table.
- Affected contracts/docs: `docs/manual/13-client-access.md` §4 and §5,
  `docs/manual/agent-runbook.md`, `docs/architecture/client.md` §9.
- Dependencies: none; the fix is wording, not a capability change.
- Effort: small.

#### Options

A. Rewrite the CLI section to state the supported client runs on the gateway
   host; keep the remote URL example only in a clearly labelled lab/reference
   note, or remove it.
B. Remove the remote URL example entirely and use the local gateway URL for the
   CLI examples.
C. Add a dated boundary exception for a remote CLI (not recommended; it would
   change a permanent non-goal and needs human approval).

#### Recommendation

A. It preserves the useful generic-URL feature while making the support
boundary explicit, and it aligns the chapter with ADR-PC-001.

#### Verification

Search the living manual for "not on the gateway host", "second machine", and
"remote client"; only the lab/reference note may remain. The client chapter,
deployment contract, services table, and ADR must describe the same topology.
Human review against `ADR-PC-001` closes the finding.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-03 — The CLI storage claim does not match the shell

- Expected invariant: documentation about credential persistence matches what
  the shell writes to disk.
- Observed: `docs/manual/13-client-access.md:61` says "It stores only the API
  URL, token, and default profile." The shell stores one profile id under
  `QUANTRULE_HOME` (`crates/quantrule-shell/src/profile.rs:3`); the token module
  states the token is deployment configuration, never shell state, is never
  written beside the stored profile, and is never printed
  (`crates/quantrule-shell/src/token.rs:1-9`); the session reads the base URL
  and token from the environment or flags (`crates/quantrule-shell/src/session.rs:1-6`).
  The command-surface contract says the shell stores only the local default
  profile and "stores no result, no token, and no data"
  (`docs/architecture/command-surface.md:183-184`).
- Root cause: the manual sentence was not updated when the shell moved to
  environment/flag credentials and a profile-only state directory.
- Impact: the statement is materially wrong about secret persistence. It does
  not create a secret leak, but it misleads a security review and an operator
  looking for a persisted token or URL.
- Affected contracts/docs: `docs/manual/13-client-access.md` §4,
  `docs/architecture/command-surface.md` §4, `docs/architecture/client.md` §9.
- Dependencies: none.
- Effort: small.

#### Options

A. Correct the sentence to "It stores only the default profile; the API URL and
   token come from the environment or flags."
B. Remove the storage sentence and let the `help` environment section be the
   single reference.

#### Recommendation

A. It states the positive contract and the source of the two deployment values
in one line.

#### Verification

The manual sentence matches `profile.rs`, `token.rs`, and `session.rs`; a
reviewer can confirm that `QUANTRULE_HOME` contains only the `profile` file.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-04 — The README repository table omits five workspace crates

- Expected invariant: a repository map that lists the workspace crates covers
  every workspace member, or states the narrower scope it covers.
- Observed: the README table (`README.md:366-384`) lists 14 crates. `Cargo.toml`
  declares 19 members (`Cargo.toml:2-22`). Missing are
  `crates/quantrule-strategy-service` (the seventh service crate),
  `crates/quantrule-research`, `crates/quantrule-simulation`,
  `crates/quantrule-deploy`, and `crates/quantrule-governance`. The README
  itself says the server profile has seven services (`README.md:197-200`).
- Root cause: the table was extended for some product crates but not for the
  research, simulation, strategy, deploy, and governance crates.
- Impact: the README repository map cannot be used to find the seventh service
  crate or the research-plane crates; a reader must fall back to `Cargo.toml` or
  the module map.
- Affected contracts/docs: `README.md` Repository, `docs/architecture/module-map.md`.
- Dependencies: none.
- Effort: small.

#### Options

A. Add the five missing rows with their real roles.
B. Narrow the table to the product runtime crates and say that research,
   simulation, deploy, and governance live in the module map.
C. Link the module map from the table and stop duplicating the crate list.

#### Recommendation

A. It keeps the README self-contained and makes the seven-service statement
consistent with the table.

#### Verification

The table's crate paths equal the workspace members in `Cargo.toml`, or the
table's scope sentence names what it excludes. A governance check can compare
the two lists.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-05 — The HTTP API table omits `GET /runs/{id}/compare`

- Expected invariant: every public route a client contract reaches appears in
  the HTTP API endpoint reference.
- Observed: `docs/architecture/http-api.md:46` lists the run detail, digest,
  artifacts, report, trades, and equity routes, but not the compare route. The
  gateway registers `/runs/{id}/compare` (`crates/quantrule-gateway/src/server/routes.rs:37`),
  the evidence service serves it (`crates/quantrule-evidence-service/src/routes/mod.rs:74`),
  and the client contract's `run.compare` operation is
  `GET /runs/{candidate_run_id}/compare` (`contracts/client-surface.json`). The
  README documents the `run compare` command (`README.md:249`), and the manual
  command reference lists it.
- Root cause: the compare route was added to the run family without adding it to
  the HTTP API table.
- Impact: the HTTP contract reference is incomplete for a documented command;
  a client implementer reading only `http-api.md` would not know the route.
- Affected contracts/docs: `docs/architecture/http-api.md` §2,
  `docs/architecture/command-surface.md`, `docs/manual/09-command-reference.md`.
- Dependencies: none.
- Effort: small.

#### Options

A. Add a `GET /runs/{id}/compare` row to the run endpoint group.
B. Extend the run detail row to name the compare path.
C. Add a route-inventory test that compares the gateway table with the
   documented set, and fix the doc from it.

#### Recommendation

A, with C as the durable guard. The doc should be generated or checked from the
same route list the gateway uses, so the next additive route cannot be missed.

#### Verification

The HTTP API endpoint table contains the compare route; a route inventory from
`routes.rs` matches the documented public set.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-06 — The simulation endpoint count is not reproducible

- Expected invariant: a numeric endpoint count in a living document names its
  counting unit and matches the router and the client contract.
- Observed: `docs/architecture/module-map.md:46` says the simulation service
  owns "eleven endpoints"; the service module doc says "The eleven research
  endpoints live here" (`crates/quantrule-simulation-service/src/routes/mod.rs:3`).
  The router registers ten `/simulation/*` paths
  (`crates/quantrule-simulation-service/src/routes/mod.rs:32-68`), and the
  client contract exposes twelve simulation method-and-path operations
  (`contracts/client-surface.json`; `docs/architecture/http-api.md:177-190`
  lists the same twelve). Eleven matches neither unit.
- Root cause: the count was written for an earlier route set and was not
  updated when the check, series, show, or unmark routes were added.
- Impact: a reader cannot reconcile the count; a missing route is hard to spot
  when the stated total is already wrong.
- Affected contracts/docs: `docs/architecture/module-map.md`,
  `crates/quantrule-simulation-service/src/routes/mod.rs`,
  `docs/architecture/http-api.md` §6.
- Dependencies: none.
- Effort: small.

#### Options

A. Say "ten research routes" (distinct paths) and rely on the HTTP API table for
   the method-and-path list.
B. Say "twelve operations" and define the operation as a method-and-path pair.
C. Remove the count and point to the HTTP API table and the client contract.

#### Recommendation

A. It matches the router, which is the code surface a maintainer edits, and the
HTTP API table remains the operation-level reference.

#### Verification

`grep -c '"/simulation/runs' crates/quantrule-simulation-service/src/routes/mod.rs`
returns ten; the doc's number matches. If option B is chosen, the contract count
must match twelve.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-07 — The shell help omits two supported environment variables

- Expected invariant: the shell `help` environment list names every supported
  operator-facing variable, and the token fallback matches the resolver.
- Observed: `crates/quantrule-shell/src/command/help.rs:74` says the token
  default is `QUANTRULE_TOKEN`; the environment block (`:84-92`) lists
  `QUANTRULE_API_URL`, `QUANTRULE_HOME`, and `QUANTRULE_TOKEN`. The resolver
  also accepts `QUANTRULE_TOKEN_FILE` (`crates/quantrule-shell/src/token.rs:18`)
  and `QUANTRULE_CA_CERT` (`crates/quantrule-shell/src/client.rs:27`). The
  README (`README.md:111`) and deployment contract
  (`docs/architecture/deployment.md:101`) document the token file, and the
  client contract documents the CA variable.
- Root cause: the help text was not extended when the token-file and private-CA
  paths were added.
- Impact: an agent using the stable `help` interface cannot discover the
  supported file-based token or the private-CA trust path, and the token line
  understates the fallback. The operator-facing README is correct, but the
  in-shell contract is incomplete.
- Affected contracts/docs: `crates/quantrule-shell/src/command/help.rs`,
  `docs/manual/09-command-reference.md`, `README.md` Remote.
- Dependencies: none.
- Effort: small.

#### Options

A. Add `QUANTRULE_TOKEN_FILE` and `QUANTRULE_CA_CERT` to the help environment
   list and make the token line name the resolver's precedence.
B. Add a `help remote` topic that carries the remote variables and keep the
   global help short.
C. Only correct the token line (incomplete; the CA path stays undiscoverable).

#### Recommendation

A. The help block is already the single environment reference for agents, and
the two variables are part of the supported client contract.

#### Verification

`quantrule help` output contains both variables; the token line matches
`token.rs` (explicit flag, then `QUANTRULE_TOKEN`, then
`QUANTRULE_TOKEN_FILE`); a shell test asserts the printed text.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-08 — Release-relative wording is stale in living docs

- Expected invariant: a living document states the current release platform
  boundary in the present tense, or names the release it describes.
- Observed: `README.md:170` says macOS is "unsupported in the next release";
  `AGENTS.md:34` repeats it; `docs/architecture/user-journey.md:56` repeats it.
  The current release is v1.8.0 (`Cargo.toml:26`, `README.md:8`), and the
  architecture status says macOS is unsupported in v1.8.0
  (`docs/architecture/README.md:44`). Separately, `AGENTS.md:72` still calls the
  distributed platform's implementation status "(prepared as v1.0.0, released as
  v0.9.0)" although the current distributed release is v1.8.0.
- Root cause: release-relative prose was not updated at the v1.8.0 cut.
- Impact: the text implies macOS support exists now and ends next release, and
  makes the current platform status read as v0.9.0. The support table and the
  release record contradict the prose.
- Affected contracts/docs: `README.md` Clients and platforms, `AGENTS.md`
  section 2, `docs/architecture/user-journey.md` §4.
- Dependencies: none; the status is already recorded in the release index.
- Effort: small.

#### Options

A. Replace "in the next release" with "in v1.8.0" (or "now") and update the
   AGENTS status to name v1.8.0 as current, keeping v0.9.0 as its first release.
B. Remove the release-relative clause and rely on the support table.
C. Introduce a single support-policy reference and link every platform
   statement to it.

#### Recommendation

A. It preserves the historical fact (v0.9.0 was the first distributed release)
without presenting it as current, and it matches the release record.

#### Verification

No living doc contains "unsupported in the next release"; AGENTS names v1.8.0
as the current release and v0.9.0 only as history.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-09 — AGENTS cites a historical analytics path as current

- Expected invariant: the normative instructions point to the current research
  contract and label historical material as history.
- Observed: `AGENTS.md:70` says the analytics research engine was retired and
  that historical research output contracts remain under `docs/analytics/` as
  history, with `quantrule-research` as the current research-domain crate.
  `AGENTS.md:93` says "the research output contract is in `docs/analytics/`."
  The directory contains one historical document,
  `docs/analytics/2026-11-05/model-prediction.md`. The current research record
  is the v3 run contract in `docs/workflows/run-contract.md` and the
  `quantrule-research` crate.
- Root cause: the earlier sentence was updated at the P3 retirement but the
  later summary was not.
- Impact: a reader following the normative instructions is sent to a historical
  directory for the current contract, and the two AGENTS statements contradict
  each other.
- Affected contracts/docs: `AGENTS.md` section 2, `docs/workflows/run-contract.md`,
  `docs/improvement/README.md`.
- Dependencies: none.
- Effort: small.

#### Options

A. Point `AGENTS.md:93` to `docs/workflows/run-contract.md` and the
   `quantrule-research` crate, and keep `docs/analytics/` named only as history.
B. Remove the research-contract clause from that summary sentence.
C. Restore a current research-output document under `docs/analytics/` (not
   recommended; it would mix a historical kind with a current contract).

#### Recommendation

A. It keeps the current authority in one place and preserves the historical
directory without presenting it as current.

#### Verification

The two AGENTS statements agree; the cited current path exists and the
historical path is labelled as history.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

### AUD-2026-12-04-10 — `/operations` is described as a startup snapshot

- Expected invariant: a command summary describes the field the route returns.
- Observed: the README command table says "retention and startup cleanup
  snapshot" (`README.md:310`), the contract summary says the same
  (`contracts/client-surface.json:5697`), and `AGENTS.md:76` says "the last
  startup cleanup". The evidence service's retention sweep runs immediately at
  startup and then every hour (`SWEEP_INTERVAL` is 3600 seconds,
  `crates/quantrule-evidence-service/src/stage/retention.rs:54,125-167`), and
  `/operations` returns the last cleanup (`crates/quantrule-evidence-service/src/operations.rs:13`).
  The architecture operations contract already says "Stage retention sweeps at
  startup and hourly" (`docs/architecture/operations.md:168`).
- Root cause: the command summary was written when the startup pass was the only
  one, and it was not updated when the hourly sweep was added.
- Impact: low. The output field is still recognizable, but the summary can make
  an operator think the reported cleanup happened at startup when it may be an
  hourly pass.
- Affected contracts/docs: `contracts/client-surface.json` (operations summary),
  `README.md`, `docs/manual/09-command-reference.md`, `AGENTS.md`.
- Dependencies: the summary is generated into the README and manual, so a
  contract change regenerates both.
- Effort: small.

#### Options

A. Change the summary to "last cleanup" and keep the retention fields.
B. Say "retention and cleanup snapshot" without a time qualifier.
C. Leave the summary and add a note that the sweep is hourly.

#### Recommendation

A. It names the actual field and matches the architecture operations contract.

#### Verification

The `operations` summary and the generated README/manual rows say "last
cleanup"; `qr-governance contract check` passes after regeneration.

#### Links

`AUDIT-2026-12-04-docs-code-alignment`;
[approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md);
see [Closure](#closure).

## What was checked and found aligned

| Surface | Evidence | Result |
|---|---|---|
| Command count | `jq -r '.commands | length' contracts/client-surface.json`; README and manual generated tables | 82 / 82 / 82 |
| Contract shape | `qr-governance contract check` | `contract ok: 82 commands, 107 views, 37 errors` |
| Governance | `qr-governance check --all` | `governance check ok` |
| Command discovery | `crates/quantrule-shell/src/command/help.rs` test asserts 82; generated table is the README and manual source | aligned |
| Model registry | `jq` over `docs/registry/indicators.json` and `validation.json` | 49 indicators, 150 active events, 199 claims |
| Services and image | `Dockerfile` builds seven `qr-*` binaries; `Cargo.toml` declares 19 members | seven services, 19 crates |
| Compose topology | `compose.yaml` | 10 long-running containers, 1 PKI job, 1 bootstrap, 4 migrations |
| Browser stack | `apps/web/package.json` | Svelte `^5.19.0`, Bun scripts, Vite |
| Data partitions | `data/partitions.json` | matches the AGENTS table, 2023 excluded |
| Shell dependencies | `crates/quantrule-shell/Cargo.toml` | `quantrule-api` only, plus `serde_json` and `ureq` |
| Module map paths | existence check over the named gateway, service, runtime, and shell paths | all present |
| CA and token file support | `client.rs:27`, `token.rs:18`; README and deployment contract | supported, but not in `help` (finding 07) |

## Historical material not treated as a defect

The path scan found deleted paths in `docs/audits/`, `docs/execution-plans/`,
`docs/ai-transparency-log/`, `docs/refactors/`, `docs/releases/`,
`docs/registry/deletion-manifest.*`, and `docs/registry/history.md`. Those
records intentionally name paths that were moved or deleted; the audit rules
forbid rewriting historical evidence. The living-doc scan excluded those kinds
and checked the remaining inline code paths. The only living-doc exceptions
were the historical analytics references in finding 09 and the deliberate
history tables in the registry.

## Limitations

- The audit is a read-only static pass. Docker Compose, Windows, the browser
  suite, the composed tier, the HA lab, the full workspace gate, and the
  model/strategy research contracts were not executed. The Windows quick-start
  finding is proven by the Compose and `pki-init` code paths, not by a live
  Windows run.
- The audit checked the surfaces a machine can enumerate and the living prose
  around them. It did not re-derive every indicator formula, every research
  number, or every browser screen; the governance registry, contract, command,
  manual, and client checks cover those surfaces and passed.
- The audit does not restate the open findings of the prior whole-project
  audits. A finding here is a new alignment defect, not a duplicate of a code
  defect recorded there.
- The audit is `Published`: nine findings are `Verified`; `AUD-01` remains
  `In progress` because the Windows PowerShell/WSL syntax is unexecuted. The
  Linux Compose live check passed after the residual create-gateway fix. The
  Planner re-read each against the baseline and found no stale or duplicate
  finding. The merged tree passed the full gate; the Improvement Verifier pass
  was sequential and is disclosed in the Closure section. The human remains the
  final acceptance authority.
- Cleanup removed the five original task worktrees and their local and remote
  branches; only the `main` worktree remains, plus the residual #1435 worktree
  until this PR merges. The board items remain `Done`.

## Related records

- [Audit Workflow](../../workflows/audit-workflow.md)
- [Audit format](../README.md)
- [AI transparency log](../../ai-transparency-log/2026-12-04/docs-code-alignment-audit.md)
- [Approved remediation plan](../../execution-plans/2026-12-04/docs-code-alignment-audit.md)
- Pull requests: [#1429](https://github.com/quant-rule/quant-rule/pull/1429)
  (records), [#1431](https://github.com/quant-rule/quant-rule/pull/1431)
  (W1), [#1432](https://github.com/quant-rule/quant-rule/pull/1432) (W2),
  [#1430](https://github.com/quant-rule/quant-rule/pull/1430) (W3), and
  [#1433](https://github.com/quant-rule/quant-rule/pull/1433) (W4)
- [`AGENTS.md`](../../../AGENTS.md) sections 2, 4, 5, 6, 8, 11
- Current release: [`v1.8.0`](../../releases/2026-12-02/v1.8.0.md)
- Programme boundary: [`ADR-PC-001`](../../adr/2026-11-29/1230-programme-boundary.md)
