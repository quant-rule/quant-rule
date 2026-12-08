# Full-Run Workflow

- Date: 2026-12-09 (UTC)
- Status: Current
- Scope: one ordered verification of every current product surface on one release
- Owner: Release / Operations Verifier; Human accepts the report
- Contract: [Release & Operations](release-operations.md), [End-to-End Verification](end-to-end-verification.md), [Run Contract](run-contract.md)
- Claim type: Behaviour Claim

## 1. Purpose

A **full run** is one release image, one evidence root, every current phase in
the fixed order below, and one committed report. It answers one question: **does
this release exercise every supported surface, and does every observed value
match the recorded expectation?**

A full run is operational verification, not research evidence. It does not
accept a baseline, claim an edge, or replace a coupled run record. The canonical
evidence remains the evidence-service database and object store. The committed
report is a reviewable summary of that evidence, not a copy of the bytes.

## 2. When to use

Use it when:

- a release must be verified across every current surface, not only the fast gate;
- a reviewer needs one record of the product, data, model, strategy, portfolio,
  research, simulation, HA, and accounts paths;
- a release changes packaging, tooling, or a shared contract and the blast radius
  is not obvious from one tier.

Do not use it when:

- the task is one engine diagnosis: use [Engine Execution](engine-execution.md);
- the task is a single coupled result: use [Backtest](backtest.md);
- the task is a clean-deployment check only: use
  [End-to-End Verification](end-to-end-verification.md);
- the task is a hypothesis or a baseline: use
  [Improvement Workflow](improvement-workflow.md).

## 3. Preconditions

| Check | Requirement |
|---|---|
| Release identity | An annotated `vMAJOR.MINOR.PATCH` tag and its published image digest are recorded |
| Gate | The full gate passed on the release commit |
| Board | No `Todo`, `In Progress`, or `In Review` item before the run starts |
| Tree | A clean worktree on the released commit; no unrelated local change |
| Data root | `$QUANTRULE_DATA_ROOT` is writable and holds the admitted datasets |
| Services | Docker, Compose, the queue, PostgreSQL, and the object store are available |
| Accounts | The accounts overlay and Mailpit can start; `admin@quantrule.test` is available |
| Evidence root | The dated directory below exists and is writable |

If a precondition fails, stop before phase 0 and record the blocker. Do not
substitute a weaker check for a missing precondition.

## 4. Evidence layout

`$QUANTRULE_DATA_ROOT` defaults to `/home/zantgo/quant-rule-data`.

| Copy | Location | Authority |
|---|---|---|
| Raw evidence | `$QUANTRULE_DATA_ROOT/evidence/2026-12-09/all-runs/` | Working evidence for this run |
| Committed report | `docs/reports/2026-12-09/all-runs-verification.md` | Reviewable summary |
| Manifest | `…/all-runs/manifest.sha256` | Integrity of the raw files |
| Email inbox | `http://127.0.0.1:8025` → `admin@quantrule.test` | Delivery receipt |
| Durable inbox | Docker volume `quantrule-accounts_mailpit` | Survives `make accounts-down` |
| Email archive | `…/13-accounts-email/*.eml` | Raw delivered message |
| Canonical evidence | Evidence-service database and object store | Authoritative result record |

`make accounts-down` preserves the inbox. `make accounts-reset` deletes it. The
run record remains authoritative even when the email is gone.

## 5. Phases

Phases run in order. Each phase writes into its own subdirectory; the report
links the subdirectory, not a transient console line.

| # | Phase | What runs | Evidence |
|---:|---|---|---|
| 0 | Release freeze | Pull and run `ghcr.io/quant-rule/quantrule-platform:v1.9.6` at its published digest; record `/version`, health, board state, tag, and digest | `00-preflight/` |
| 1 | Static | Confirm the full gate; port parity; release, HA, stateful, observability, DR, queue, and soak previews | `01-static/` |
| 2 | Services | Ten long-running service health checks; one-shot jobs; queue, PostgreSQL, quorum, and DLQ checks | `02-services/` |
| 3 | Data | `verify-mini`, duplicate upload, 7-day BTCUSD ladder, full-year 2024; candles, timeframes, coverage, and quality | `03-data/` |
| 4 | Model | Current v4/v5 configs and the v3 diagnostic config; stage, events, fetch, rerun equality; full year separately | `04-model/` |
| 5 | Strategy | `verify-mini` all-hold, v5, and the fixed `btcusd-2024-strategy` 7-day and full-year cases; explain and fetch | `05-strategy/` |
| 6 | Portfolio | Portfolio stage from the decisions artifact; ledger invariant, fills, trades, and equity | `06-portfolio/` |
| 7 | Packs and signals | v5 pack lifecycle; `signal create/list/show/fetch`; `run lineage` | `07-packs-signals/` |
| 8 | Simulation | One simulation per model bundle with seed 7; windows, series, chart, oracle, check, exit lab, meta; one mark and unmark | `08-simulation/` |
| 9 | Coupled runs | Five current v4/v5 configs with fresh names; full and promoted runs; 29 artifacts; 18 MB fetch | `09-runs/` |
| 10 | Improvement | Registry read; one-cell model control only after `research validate`; no strategy or portfolio tier | `10-research/` |
| 11 | End to end | v4 verify, v5 verify, composed tier, local multi-host, browser unit and E2E | `11-e2e/` |
| 12 | HA and stateful | Preview-only checks plus the single-host Docker-in-Docker lab when its preflight passes; otherwise `UNVERIFIED` | `12-ha-preview/` |
| 13 | Accounts and admin email | Start the accounts stack; create and verify `admin@quantrule.test`; opt in; submit the final runs as admin; `run email`; save the `.eml` | `13-accounts-email/` |
| 14 | Report | Write and commit `docs/reports/2026-12-09/all-runs-verification.md`; hash the evidence; email the admin | `REPORT.md`, `manifest.sha256` |

## 6. Phase rules

- **One release.** Every phase uses the image digest recorded in phase 0. A
  rebuilt local image is not a substitute.
- **One evidence root.** A value that is not under the dated evidence root is not
  cited as this run's evidence.
- **Preview is not execution.** `--preview` prints or validates the intended
  sequence, contacts no host, starts no service, and is never evidence.
  `--confirm` is the execution gate. Preview output may support a static phase,
  but it never turns an unexecuted lab row into a pass.
- **HA is simulated at most.** No separate VMs are required. Use the preview
  commands, then the single-host Docker-in-Docker lab
  (`deploy/v3/lab/dind.sh --up`, then
  `deploy/v3/lab.sh --reference lab --confirm`) when the preflight passes. If the
  preflight fails, keep the preview and record `UNVERIFIED`; never record a pass.
  `Simulated HA` is the maximum claim. Real HA remains a permanent non-goal.
- **Research rules are frozen.** No phase may change a threshold, window, cost,
  partition, or green criterion after seeing a result. A change stops the run.
- **No retired path.** A v2 or retired lab path is not run. Historical records
  may be cited only as history.
- **Stop on the first failed gate.** Do not continue to collect a larger report
  after a failed gate, rejected data or config, failed run, or digest mismatch.

## 7. Expected values

The report expands every prefix to the full value and records the actual digest
of the release under test.

| Evidence | Expected |
|---|---|
| Product | The release under test; `1.9.6` for the 2026-12-09 run |
| Image digest | The published digest for that annotated tag, never inferred from a local build |
| v4 canonical digest | `sha256:7b52e4c9…`, unchanged when the release changes only tooling or docs |
| v5 canonical digest | `sha256:f018e7df…`, under the same condition |
| `verify-mini` data version | `sha256:83640c89…` |
| Full versus promoted | The same 29 artifact names and hashes, and the same canonical digest |
| Composed | `composed: gateway healthy, product <version>, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified` |
| Multi-host | The same canonical digest as the single-host run |
| Simulation | New deterministic `sim_id`s from seed 7 |
| Improvement | 0 current runs, 3 model baselines, no strategy or portfolio baseline |
| Email | A receipt for `admin@quantrule.test` and a saved `.eml` |

A value that differs is a finding, not a new expectation. The report names the
phase, the expected value, the observed value, and the disposition.

## 8. Verification checklist

The report records one row per check as `Pass`, `Fail`, or `Unverified`. A row
without evidence is not a pass.

| ID | Phase | Check | Acceptance |
|---|---|---|---|
| R01 | Release | Board clean | 0 Todo / 0 In Progress / 0 In Review |
| R02 | Release | Tag | The annotated tag points to the release commit |
| R03 | Release | GHCR release | The release is published with its note |
| R04 | Release | Image scan | 0 Critical and 0 fixable High |
| R05 | Release | Release record | The note records the digest, SBOM, and CVE result |
| R06 | Release | Mailpit persistence | The message survives container recreate |
| P01 | Preflight | Release image | `/version` names the expected product and digest |
| P02 | Preflight | Services healthy | All ten long-running services are healthy |
| P03 | Static | Port parity | The registry check passes |
| P04 | Services | Queue, PostgreSQL, quorum | Every composed check passes |
| P05 | Data | `verify-mini` identity | Expected data version and 1,440 bars |
| P06 | Data | Dedup | A second upload returns `created:false` |
| P07 | Data | 7-day ladder | 10,080 bars across five timeframes |
| P08 | Model | Current stages | Succeeded, 12 files, `evidence:false` |
| P09 | Model | Model rerun | Same stage and artifact hashes |
| P10 | Model | Full-year model | Completes without out-of-memory failure |
| P11 | Strategy | Mini strategy | The 1,440-bar all-hold fixture is published |
| P12 | Strategy | 7-day strategy | Entries and exits are published |
| P13 | Portfolio | Ledger invariant | `final_equity = initial_cash + net_pnl` |
| P14 | Packs and signals | Pack lifecycle | Frozen pack and verified bytes |
| P15 | Packs and signals | Signal compute | Created, listed, shown, and fetched |
| P16 | Simulation | Windows deterministic | The same seed produces the same windows |
| P17 | Simulation | Oracle, check, exit lab | Published and readable |
| P18 | Simulation | Chart | A non-empty SVG is written |
| P19 | Coupled | Full run | Succeeded with four stages done |
| P20 | Coupled | Promoted run | Succeeded with the same canonical digest |
| P21 | Coupled | Artifact hashes | Every artifact verifies |
| P22 | Coupled | Large fetch | The 18 MB artifact downloads and verifies |
| P23 | Improvement | Registry snapshot | 0 runs and 3 model baselines |
| P24 | Improvement | One-cell control | `research validate` passes before create |
| P25 | End to end | v4 verify | Two configs produce the expected digest |
| P26 | End to end | v5 verify | Two configs produce the expected digest |
| P27 | End to end | Composed rerun | The exact composed line is printed |
| P28 | End to end | Multi-host | The same digest as single-host |
| P29 | Clients | Browser E2E | Unit and browser E2E pass |
| P30 | Accounts | Admin login | `admin@quantrule.test` is verified |
| P31 | Accounts | Email receipt | `run email` reports `sent:true` |
| P32 | Accounts | `.eml` archive | The raw message is saved in the evidence root |
| P33 | Report | Committed record | The report is committed and pushed |
| P34 | Report | Manifest | The SHA-256 manifest verifies |

## 9. Stop conditions

Stop and record the blocker when:

- a service is unhealthy;
- the gate or a required static check fails;
- the data or config is rejected;
- a run fails or a stage does not reach `succeeded`;
- a canonical digest, artifact hash, or data version differs from the recorded
  expectation;
- a research criterion is changed after a result is seen;
- a phase attempts a retired v2 or lab path;
- the evidence root is unwritable or a required file is missing.

A stopped run is not a failed hypothesis. It is an incomplete verification, and
the report says which phases ran and which did not.

## 10. Report and closeout

The report contains:

- the release tag, commit, image digest, and `/version`;
- the phase table with the evidence directory for each phase;
- the checklist with `Pass`, `Fail`, or `Unverified` and a short evidence link;
- every observed value that differs from the expected table;
- the limitations, including any `UNVERIFIED` HA or stateful row;
- the manifest hash and the email receipt.

Closeout is complete only when the report is committed, the manifest verifies,
the board has no open item for the run, and the task worktree and branches are
removed. A full run does not create a release tag; the release workflow owns the
tag.

## 11. Related documents

- [Release & Operations](release-operations.md)
- [End-to-End Verification](end-to-end-verification.md)
- [Backtest](backtest.md)
- [Run Contract](run-contract.md)
- [Improvement Workflow](improvement-workflow.md)
- [Records](../manual/19-records.md)
