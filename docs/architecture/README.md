# QuantRule System Architecture

- Status: Current in v2.8.0; approved 2026-11-12
- Global index: `docs/README.md`
- Decision: [`ADR-2026-11-12-01`](../adr/2026-11-12/01-adopt-distributed-service-based-architecture.md)
- Client contract: [`ADR-1358`](../adr/2026-12-01/1358-one-contract-two-hosts.md)
- Client boundary: [`ADR-2026-12-07-01`](../adr/2026-12-07/remote-accounts-client-boundary.md)

This folder is the entry point for the living system documentation. It holds the
product kata, the architecture characteristics, the service catalog, and the
runtime contracts. Decisions live in `docs/adr/`; model, configuration, and
report contracts live in their own folders.

## What QuantRule is

QuantRule is a distributed research platform for multiple individual users
studying rule-based trading on OHLCV candles. It is not a prediction engine. It is an evidence
machine: a human can accept or reject a rule-based edge with reproducible,
causal, cost-inclusive evidence, including the answer "no edge."

Each user owns private profiles; tenancy and sharing remain out of scope.

## Pipeline and planes

```text
data plane (synchronous, deterministic)
  data → model → backtest → evidence

control plane (asynchronous)
  submit → queue → worker → finalize → completed

research plane (separate from the two deployment planes; synchronous, interactive, hindsight)
  simulation
```

The gateway is the only client surface. The client is a browser. The shell is the
agent interface. Both speak `quantrule.api/v1`.

## Current status

This section is the single status index. Other documents link here instead of
repeating a status.

| Area | Status |
|---|---|
| Pipeline | Every current stage is implemented: data, model, strategy, execution, portfolio, and backtest orchestration. Derived analysis (`/runs/{id}/analysis`) and report (`/runs/{id}/report`) are on-demand read models; the qualification and analytics run stages are retired. |
| Surfaces | Product 2.8.0 is the current release, the course-teachings integration and verification closure release; `v2.7.0` is the audit-remediation and CM0639 course-compliance release; `v2.6.0` is the liquidity and ELPM unification release; `v2.5.1` is withdrawn (release workflow failed CVE gate); `v2.5.0` is withdrawn (release workflow failed GLIBC compatibility); `v2.4.1` is the release-workflow fix for the frontend UX evolution, whole-project audit remediation, and structural refactor release; `v2.4.0` is withdrawn (release workflow failed Windows CLI and composed tier); `v2.3.0` is the ELPM production integration and ten-premise research release; `v2.2.1` is the release CVE gate closure for the multi-model domain portfolio release; `v2.2.0` is withdrawn (release CVE gate); `v2.1.1` is the ECDSA CVE closure for the expert assessment workflow release; `v2.1.0` is withdrawn (release CVE gate); `v2.0.7` is the CLI and checklist patch; `v2.0.3` is the first release CVE-closure patch, `v2.0.2` is the research workstation gap-closure patch, `v2.0.1` is the research workstation completion patch, `v2.0.0` is the research workstation release, and `v1.9.7` is the streaming model materialisation patch; `v1.9.6`–`v1.9.2` are the preview, libc, development-stack, accounts-records, and accounts releases. It is a distributed platform with two clients: a Svelte browser client and a command shell, both on `quantrule.api/v1`. The command shell is a thin gateway client with no engine dependency; seven services are packaged in one image and the single-host Compose stack runs ten containers. Windows and Linux are supported browser and CLI platforms; macOS is unsupported in v2.8.0. Accounts mode supports clients on another machine over HTTPS; open and token mode stay same-host or lab/reference. |
| Command surface | 111 implemented commands in the current tree on the gateway-client surface in [command-surface.md](command-surface.md), generated from `contracts/client-surface.json`; the v1.9.3 tag shipped 92. The previous 27-command surface was released as v0.9.0 (prepared as v1.0.0). The discovery and conformance gates pass for the implemented set. |
| Stage surface | The stage contract, schema, worker, gateway, and the model, strategy, and portfolio slices are implemented (#850–#854); promotion is implemented (#855), the research ledger and manifest v3 are implemented (#856), the research commands and Research screen are implemented (#857), the operations surface and end-to-end verification are implemented (#858), and the 22-chapter user manual and checker are implemented (#859, #965, #970, #1110, #1438). [stage-surface.md](stage-surface.md). |
| Model | `model:price-core@2027-01-07` is the current frozen production model, superseding `model:price-core@2027-01-06` (which checks retest boundary invalidation before the missing/zero-ATR guard, computes ELPM pressure shares with side-specific totals, and preserves distinct primary values and availability in event deduplication), `model:price-core@2027-01-05` (which corrected value-area re-entry close membership and Ichimoku/Bollinger primary/reference values), `model:price-core@2027-01-04` (which corrected CMF cross direction and numeric-target measured-move identity), `model:price-core@2027-01-03` (which corrected VWAP/OBV/profile-sign event boundaries), `model:price-core@2027-01-02` (which makes session value-area acceptance one event per streak and clarifies Fibonacci reaction episode wording), `model:price-core@2027-01-01` (which evaluates previous-bar band occupancy with the previous bar's ATR and expires reaction/break episodes through missing or non-positive ATR), `model:price-core@2026-12-31` (which corrected Fibonacci leg-identity event state, session-boundary profile event semantics, and indicator claims `CLM-0463`..`CLM-0464`), and `model:price-core@2026-12-30` (which added range-aware volume-profile scopes and multi-leg Fibonacci retracements/extensions/confluence with 12 new events and claims `CLM-0451`..`CLM-0462`). The 2027-01-07 edition makes `chaikin_oscillator` null at and after the first zero-range or missing-volume bar through the shared AD line and evaluates `confirmed_pivot_rejection` against the latest confirmed major high and low independently with high rejection precedence on a same-bar tie. The 2027-01-06 edition checks retest boundary invalidation before the missing/zero-ATR guard, computes ELPM pressure shares with side-specific totals, and preserves distinct primary values and availability in event deduplication. The 2027-01-05 edition requires value-area re-entry close inside `[VAL, VAH]` and publishes crossed boundary/band primary with close reference for Ichimoku and Bollinger events. The 2027-01-04 edition fixes signal.cmf_cross direction to follow the cross and keys measured-move state and once-per-target hit emission by numeric target price; the 2027-01-03 edition made level.vwap_cross strict on equality and published neutral direction 0 for zero transitions of signal.vwap_slope, signal.obv_slope, and signal.profile_skew; all new claims remain pending with no strategy eligibility or accepted baseline. Registry `2027-01-07.1` has 88 indicators, 188 active events, and 466 immutable validation claims across 15 executable domain-model lines (14 single-series including the unified ELPM `liquidity` line, plus the point-in-time panel `cross-asset` line); `liquidity` owns ELPM with pending claims `CLM-0465`/`CLM-0466` and no accepted claim or baseline. The accepted model baseline `MODEL-2026-12-25-01` revalidated the magnitude claim set `CLM-0038` (`rvol_fast` → `abs_return_atr`) and `CLM-0172` (`signal.rvol_expansion` → `range_atr`) on `model_validation` 2021–2022 for `model:price-core@2026-12-25` and remains historical for that edition; no baseline is accepted for the current edition. `PROGRAM-2026-12-17-01` closed all 150 premises with 113 development-resolved and 37 human-approved retired outcomes and no accepted multi-model claim or baseline; strategy research is closed `no_eligible_baseline/no_edge`; no strategy or portfolio baseline is accepted. `v2.5.2` carries the deterministic document/PDF engine, PDF export and email-sharing surfaces and UX refinement, and the evaluator statistical-validity remediation with assessment/audit closure, pinning release binaries to `ubuntu-24.04` and purging unused apt/OpenSSL runtime packages to close `CVE-2026-120664`; withdrawn `v2.5.1` passed the GLIBC fix and composed suite but failed the CVE gate; withdrawn `v2.5.0` failed on GLIBC compatibility; `v2.4.1` supersedes withdrawn `v2.4.0` with the release-workflow fixes for the frontend UX evolution, whole-project audit remediation (including the choppiness availability/formula restoration and forward-only migrations `0043`–`0044`), and five behavior-neutral structural refactor campaigns; `v2.3.0` released the ELPM production integration as the 16th executable diagnostic line (`liquidation-pressure`) plus the ten-premise exploratory campaign evidence (all ten retired `no_edge`; no claim accepted); `v2.2.1` was the release CVE gate closure before that; `price-core` remains frozen at the 2027-01-07 edition, and no strategy or portfolio baseline is accepted. |
| Strategy | No accepted strategy baseline; the tier is gated by an accepted model baseline. |
| Portfolio | No accepted portfolio baseline; the tier is gated by an accepted strategy baseline. |
| Data partitions | `model_dev` 2018–2020, `model_validation` 2021–2022, `model_confirmation` 2023 (eight approved instruments), `strategy_dev` 2018–2022, `strategy_validation` 2024, `portfolio_dev` 2024, `portfolio_holdout` 2025. 2023 belongs only to `model_confirmation`. The model-tier development and validation partitions use the dense BTCUSDT series; BTCUSD, XAUUSD, and ESANDP500 remain in the later partitions pending their coverage decisions. |
| Improvement workflow | Current; the v3 research-ledger store, research commands, and Research screen are implemented. The 2026-12-12 reset retired the pre-`price-core` model and strategy records; model baseline `MODEL-2026-12-25-01` is historical for `model:price-core@2026-12-25` (superseding `MODEL-2026-12-24-01`, which superseded `MODEL-2026-12-15-01`), while strategy and portfolio baselines remain none. |
| Run contract | Current; `quantrule.improvement-run/v3` is current, v2 is historical. |
| Cross-DB consistency | Current for the run-notification outbox, lease/term fence, dataset-reference release tombstones, artifact references and run lineage, and reconcilers (HA-004, RA-002–RA-006); quorum queues are current (HA-005), the evidence leader is current (HA-006), data active/active is current (HA-007), and simulation concurrency is current (HA-008). [cross-database-consistency.md](cross-database-consistency.md), [data-active-active.md](data-active-active.md), [simulation-concurrency.md](simulation-concurrency.md). |
| Research swarm | Current contract; no active campaign. |
| Release tags | `v2.8.0` is the current release (2027-01-02), the course-teachings integration and verification closure release; `v2.7.0` is the audit-remediation and CM0639 course-compliance release (2027-01-02); `v2.6.0` is the liquidity and ELPM unification release (2026-12-31); `v2.5.2` is the release CVE-gate closure for the document export/email sharing and evaluator statistical-validity remediation release (2026-12-23); `v2.5.1` is withdrawn (release workflow failed CVE gate); `v2.5.0` is withdrawn (release workflow failed GLIBC compatibility); `v2.4.1` is the release-workflow fix for the frontend UX evolution, whole-project audit remediation, and structural refactor release (2026-12-22); `v2.4.0` is withdrawn (release workflow failed Windows CLI and composed tier); `v2.3.0` is the ELPM production integration and ten-premise research release (2026-12-21); `v2.2.1` is the release CVE gate closure for the multi-model domain portfolio release (2026-12-19); `v2.2.0` is withdrawn (release CVE gate); `v2.1.1` is the ECDSA CVE closure for the expert assessment workflow release (2026-12-14); `v2.1.0` is withdrawn (release CVE gate; no image published); `v2.0.7` is the CLI and checklist patch (2026-12-11); `v2.0.6` is the workstation verification patch (2026-12-11); `v2.0.5` is the research workstation gap closure (2026-12-11); `v2.0.4` is the release CVE closure (2026-12-11); `v2.0.3` is the first release CVE-closure patch (2026-12-11); `v2.0.2` is the research workstation gap-closure patch (2026-12-11); `v2.0.1` is the research workstation completion patch (2026-12-11); `v2.0.0` is the research workstation release (2026-12-11); `v1.9.7` is the streaming model materialisation patch (2026-12-09); `v1.9.6` is the preview terminology and full-run workflow patch (2026-12-09); `v1.9.5` is the libc allowlist and GHCR recovery patch (2026-12-08); `v1.9.4` is the repository and development-stack patch (2026-12-08); `v1.9.3` is the accounts records patch (2026-12-05); `v1.9.2` is the accounts release (2026-12-05); `v1.9.0` and `v1.9.1` are superseded tags with no image or GitHub release; `v1.8.0` is the previous shipped release before the accounts line (2026-12-02), the audit closure; `v1.7.0` is strict client parity (2026-12-01); `v1.6.3` is the programme closure (2026-11-29); `v1.6.2` is the signal replay and portfolio policy patch (2026-11-29); `v1.6.1` is the remediation and evidence closure (2026-11-28); `v1.6.0` is the RA + HA edge research platform (2026-11-26). `v1.5.2` is the release before that (2026-11-21), the Windows fixture recovery; `v1.5.0` and `v1.5.1` are withdrawn because their Windows CLI gate failed. `v1.4.2` is the second release recovery for the multi-host deployment; `v1.4.1` and `v1.4.0` are withdrawn because their workflows failed. `v1.3.0` is the stage execution surface (`sha256:d9b8daa1…`). `v1.2.0` is the version-alignment release (`sha256:26350916…`); `v1.1.0` is the 1.1.0 alignment release (`sha256:d5ce83da…`); `v1.0.0` is the desktop release, prepared as `v1.1.0` (`sha256:a133ff14…`); `v0.9.0` is the distributed platform (`sha256:1250438f…`). The tag mapping is in `docs/releases/README.md`. |
| Changelog | Grouped release history; `2.8.0` is the current released section, and the historical headings are normalized to the current tags. |
| Tooling | The shell is the agent command path; it usually makes one gateway call per command, and fetch/explain/events, `simulation chart`, and `auth whoami` read more than one operation. The improvement run store records evidence; the gateway `run submit` is the current execution path. `tools/gate.sh` runs the workspace gate. The distributed stack adds `make` targets and seven services, specified in [deployment.md](deployment.md). The `simulation` service and the browser client own chart-first research; the Python simulation, chart, oracle, and trade tools are retired by DIST-105. The repository and the product image carry no Python ([zero-Python ADR](../adr/2026-11-21/992-zero-python-governance.md)). |
| Observability | Current for HA-009 slices 1–3, PLAT-006 phases 1–2, and HA-013 phases 1a–2: the in-house metric registry, JSON logs, request/trace ids, drain/readiness/retries, the seven-service and stateful scrape, 38 rules over F01..F17, `BackupAgeHigh` with the absent clause, Loki/promtail, four dashboards including Backup & DR, the operator tool, `check/observability.rs`, and the lab assertions. [observability.md](observability.md). |
| Backup and restore | Current for HA-013 phases 1a, 2, and 3: one `quantrule` pgBackRest stanza, the derived Patroni image, per-node configs and the backup-host script, the four-database Compose archive, 13 check rows, the backup-age textfile, the off-host S3 reference, the stage lease/outbox, `tools/queue-rebuild.sh`, the one-way `tools/object-archive.sh`, and the `deploy/v3/dr.sh` digest/RPO/RTO drill; the 2026-11-25 Compose backup/restore and in-place lab DR are `Measured`; the v3 empty-broker drill remains not executed. [backup contract](../config/2026-11-24/backup-restore.md). |
| Manual | Current in v2.8.0; 22 chapters, the command and GUI references, the glossary, troubleshooting, client access, multi-host, HA deployment, observability, accounts, simulation, and records (#859, #965, #970, #1110, #1119, #1438). [docs/manual/README.md](../manual/README.md) |

## Status of each document

| Document | Status | Answers |
|---|---|---|
| [`kata.md`](kata.md) | Current | Why the product exists |
| [`characteristics.md`](characteristics.md) | Current | Which qualities are measurable and how |
| [`decision-layers.md`](decision-layers.md) | Current; approved 2026-12-14 | What each layer publishes, what it must not publish, EV versus model information, Phase 0 diagnosis, and the autonomous campaign |
| [`model-portfolio.md`](model-portfolio.md) | Current for Phase 0/1 contracts and the 15 executable domain-model artifacts (14 single-series including the unified ELPM `liquidity` line, plus the panel `cross-asset` line) | How domain models own artifacts/claims, share registry indicator definitions, resolve dependencies, and are selected by strategy v12 |
| [`identity-and-naming.md`](identity-and-naming.md) | Current | The model, strategy, execution, portfolio, and policy identity contract |
| [`services.md`](services.md) | Current; released as v0.9.0 (prepared as v1.0.0); current in v2.8.0 | Who does what, and what each service owns |
| [`research-artifacts.md`](research-artifacts.md) | Strategy, portfolio policy and execution-simulation packs current (RA-002–RA-004); run-v5 reference, identity and catalog/worker reachability current (RA-004/RA-005); persistent registry, run lineage and artifact retention current (RA-006); signal artifact, seventh strategy service and the additive client surface current (RA-007–RA-009); current in v2.8.0; accepted by ADR-RA | The model artifact, packs, signal artifacts, run v5 and lineage |
| [`ha.md`](ha.md) | Current for v2.8.0; data active/active, the evidence leader, v3 render/check, pgBackRest, stage lease/outbox, queue rebuild, and the 23-row failure matrix are current; the 2026-11-25 single-host lab records 13 `Simulated HA` rows and a `Measured` in-place DR; the 2026-11-28 single-host 48-hour soak passed with 96 cycles; `Simulated HA` is the maximum; HA-22/HA-23 are `Permanent non-goal`; no Real HA, second-machine client in open/token mode, v3 production deployment, or v3 rolling update is claimed; accepted by ADR-HA, ADR-HA-013, and [ADR-PC-001](../adr/2026-11-29/1230-programme-boundary.md) | Swarm HA, four databases, replication, backup, failure and evidence boundary |
| [`data-plane.md`](data-plane.md) | Current; released as v0.9.0 (prepared as v1.0.0); current in v2.8.0 | How one run stays deterministic |
| [`control-plane.md`](control-plane.md) | Current; released as v0.9.0 (prepared as v1.0.0); current in v2.8.0 | How a run is submitted, retried, and cancelled |
| [`http-api.md`](http-api.md) | Current; released as v0.9.0 (prepared as v1.0.0); current in v2.8.0 | The client contract |
| [`http-api-extensions.md`](http-api-extensions.md) | Current in v2.8.0 | Simulation, profiles, prohibitions, and accounts and sessions |
| [`deployment.md`](deployment.md) | Current; released as v1.0.0 (prepared as v1.1.0); current in v2.8.0 | How to run it with one command |
| [`portability.md`](portability.md) | Current in v2.8.0 | Why single-host and multi-host are the same binaries, and what changes is configuration |
| [`migrations.md`](migrations.md) | Current; accepted 2026-11-22 as HA-003 | Forward-only ledgers, expand/contract, job order, rollback |
| [`cross-database-consistency.md`](cross-database-consistency.md) | Current for the outbox, reference and evidence-leader slice (HA-004, HA-006); quorum queues and simulation concurrency are current | How four databases stay consistent without a distributed transaction |
| [`multi-host.md`](multi-host.md) | Current in v2.8.0; lab/reference only; released as v1.4.2; hardening #980; the v2 profile places six services and leaves `strategy` to v3 | How the six services run in the lab/reference shape |
| [`client.md`](client.md) | Current; product 2.8.0, current tag v2.8.0 | The browser client |
| [`client-conformance.md`](client-conformance.md) | Current | The generated contract and the evidence that both clients cover it |
| [`user-journey.md`](user-journey.md) | Current; released as v1.0.0 (prepared as v1.1.0); current in v2.8.0 | How it is used and what it returns |
| [`security.md`](security.md) | Current; email accounts and user-owned profiles current in v2.8.0 | The trust boundary |
| [`operations.md`](operations.md) | Current; released as v0.9.0 (prepared as v1.0.0); current in v2.8.0 | Running, backing up, recovering |
| [`observability.md`](observability.md) | Current for HA-009 slices 1–3 and PLAT-006 phases 1–2 | Metrics, logs, request/trace ids, the scrape/alert/log/dashboard tier, the static check rows, and non-goals |
| [`module-map.md`](module-map.md) | Current in v2.8.0; desktop distribution retired | Where code lives |
| [`command-surface.md`](command-surface.md) | Current in the working tree; 111 commands (v1.9.3 shipped 92, plus the RA-009, accounts, and simulation slices, and client parity) | Implemented commands and the command registry |
| [`command-surface-reference.md`](command-surface-reference.md) | Current in the working tree | Command-first rules, stage contract, output identity, discovery, evidence acceptance, additions, sequence, and retirement record |
| [`stage-surface.md`](stage-surface.md) | Current; released as v1.3.0; current in v2.8.0 | The stage, research, and operations API, commands, services, and client screens |
| [`history-retention.md`](history-retention.md) | Current; implemented for #937; pack and signal-artifact retention added by RA-006 | Runtime history ownership, states, and safety |
| [`data-active-active.md`](data-active-active.md) | Current for HA-007; two data replicas are supported only with this contract | Content-addressed upload, object guards, unique catalog writes, and reference/erase locks |
| [`simulation-concurrency.md`](simulation-concurrency.md) | Current for HA-008; two simulation replicas are supported only with this contract | Row locks, terminal decisions, idempotent marks, and read isolation |
| [`formal-models.md`](formal-models.md) | Current | Exhaustive lifecycle and auth abstractions and invariants |
| [`performance-model.md`](performance-model.md) | Current | Control-plane queue/CTMC model, Little's Law and equivalence limits |
| [`threat-model.md`](threat-model.md) | Current | Living boundaries, threats, controls, tests, residual owners and OWASP mapping |
| [`security-hardening.md`](security-hardening.md) | Current | DoS/input/supply-chain/hardening/audit-gap record |
| [`style-decisions.md`](style-decisions.md) | Current | Hybrid style, rejected alternatives and trade-off laws |
| [`data-authority.md`](data-authority.md) | Current | Source-of-truth, freshness, cache contract, and Q2/Q3 authority/retry answers |
| [`failure-matrix.md`](failure-matrix.md) | Current | Control-plane failure/recovery matrix and broker trade-offs |
| [`offline-operations.md`](offline-operations.md) | Current | Disconnected-first install, upgrade and rollback runbook |
| [`development-method.md`](development-method.md) | Current | Lifecycle, flow, claims, quality, review, docs and data governance |
| [`release-readiness.md`](release-readiness.md) | Current | Readiness evidence, SLI/SLO release signal and recovery |
| [`ai-assisted-development.md`](ai-assisted-development.md) | Current | Task contracts, permissions, oracle independence and repair closure |
| [`evidence-spine.md`](evidence-spine.md) | Current | Claim-to-delivery evidence chain and checkpoints |
| [`evaluation-methods.md`](evaluation-methods.md) | Current | Evaluation-only probability/statistics boundary, diagnostics and fixtures |
| [`tamarin-auth-model.md`](tamarin-auth-model.md) | Current | Optional symbolic auth protocol artifact and limits |
| [`key-management.md`](key-management.md) | Current | Credential/key storage contract, file safety and legacy-key lessons |
| [`security-audit-events.md`](security-audit-events.md) | Current | Security event-to-row evidence map and D5 residual gap |
| [`schema-evolution.md`](schema-evolution.md) | Current | Additive contract compatibility policy and fixtures |
| [`data-governance.md`](data-governance.md) | Current | Data inventory, lineage, PII and retention map |
| [`course-integration.md`](course-integration.md) | Current | CM0474/0546/0631/0639 course-to-contract map, executable evidence, guardrails and limits |
| [S3 command-surface plan](../execution-plans/2026-11-06/s3-command-surface.md) | Approved 2026-11-06; all phases merged; human acceptance pending | The command-surface phases |

## Glossary

One term per concept. A synonym is a defect.

| Term | Meaning |
|---|---|
| `dataset` | An uploaded candle series with one `data_version` |
| `data version` | `sha256` of the normalized candle bytes |
| `config` | A run configuration document |
| `config hash` | `sha256` of the canonical config bytes |
| `run` | One execution of the full pipeline. An improvement run is the governed record around a coupled run |
| `research` | The client surface and activity: `research ...` commands, `/research` routes, and the Research screen |
| `improvement run` | The governed, pre-registered record created through the research surface; `quantrule.improvement-run/v3` |
| `submission` | The client request that creates or finds a run |
| `artifact` | One immutable output file of a run |
| `bundle` | The complete artifact set of one run |
| `canonical digest` | `sha256` over the sorted artifact hashes, excluding provenance |
| `service` | One of the seven deployable responsibilities |
| `data plane` | The synchronous deterministic run path |
| `control plane` | The asynchronous lifecycle |
| `user` | A verified email identity; the security boundary |
| `operator` | The human who runs the deployment |
| `worker` | A `model` or `backtest` container instance |
| `stage` | One step of the data plane |
| `simulation run` | One chart-first research record, with an inputs digest and no output digest |
| `mark` | A timestamped good or bad entry or exit on a chart window |
| `oracle` | The deterministic hindsight labeler that marks the same window |
| `research plane` | The interactive, hindsight, isolated plane owned by `simulation` |
| `pack` | An immutable, versioned, content-addressed definition: strategy, portfolio policy or execution simulation |
| `signal artifact` | The computed alpha output of one frozen model artifact and one signal-mode strategy pack; not fills or P&L |
| `lineage` | The immutable set of model, strategy, signal, portfolio and execution references a run cited |
| `profile` | A user-owned organisational scope over records; never a tenant |

## History

Retired documents keep their path and carry a status line. They are never
forked.

| Document | Status |
|---|---|
| `adr/2026-11-11/adopt-local-first-tauri-platform.md` | Superseded by ADR-2026-11-12-01 |
| `adr/2026-10-31/adopt-architecture-baseline.md` | Amended by ADR-2026-11-12-01 |
| `execution-plans/2026-11-11/588-tauri-platform.md` | Superseded by the distributed plan |
