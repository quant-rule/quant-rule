# All-Runs Verification — 2026-12-25 (v2.5.2)

- Date: 2026-12-25 (UTC)
- Status: Stopped at phase 4; report recorded and committed; push and PR pending human authorization
- Scope: the full-run workflow over the current v2.5.2 workspace tree
- Workflow: [Full-Run Workflow](../../workflows/full-run.md)
- Release tag: `v2.5.2`, release commit `78c9dbdfff79ae9c82e79a67abc66d1378291cd0`
- Tree under test: `main` `f7cbd0418681ead853024d4533598e87bf8ce0dc` (24 commits after the tag)
- Image: local fallback `quantrule-server:local`, image id
  `sha256:f9dbf950943a3e23a684b5f584fb1b15701219dc8f0852cfa1a8b9a0eabd23f0`;
  published digest `sha256:c1cc616b209ffcfd4f8fb7c8db0739f4c99096e03bfab932501dc5171ccf7a0e`
  recorded `UNVERIFIED` (`docker pull` returned `unauthorized`)
- Evidence: `/home/zantgo/quant-rule-data/evidence/2026-12-25/all-runs/`
- Manifest: `manifest.sha256` sha256:`4181058e6a1bbf0b8457c1667823e1e820ef66459f6b5624da84a4975a08aba8`
  (103 files, excludes `REPORT.md` and itself)
- Claim type: Behaviour Claim

## Summary

The run completed phases 0–3 and the mini portion of phase 4. The v4, v5, and
v3 diagnostic model stages succeeded with 12 artifacts each and
`evidence:false`; the v4 rerun was idempotent; the v4 events and fetch checks
passed. All four data uploads matched their expected versions and counts.

The standalone full-year 2024 model stage failed. The model container was
OOM-killed (Docker `oom` event, exit 137, restart count 0 to 1) under the
host's 5.6 GiB memory and the gateway reported `model is unreachable: client
error (SendRequest)`; the stage ended `failed` with 0 artifacts. That is the
workflow's stop condition (section 9). Phases 5–14 were not run, except the
static previews, the early v5 pack registration needed for the model config,
and this report. No pass is claimed for any unexecuted row.

This is operational verification, not research evidence. It accepts no
baseline, claims no edge, and does not replace a coupled run record.

## Release identity

| Item | Observed |
|---|---|
| Product | `2.5.2` (workspace version and container `/version`) |
| Release tag | Annotated `v2.5.2` → `78c9dbdfff79ae9c82e79a67abc66d1378291cd0` |
| Tree under test | `main` `f7cbd0418681ead853024d4533598e87bf8ce0dc` (24 commits ahead of the tag) |
| Published image | `ghcr.io/quant-rule/quantrule-platform:v2.5.2` |
| Published image digest | `sha256:c1cc616b209ffcfd4f8fb7c8db0739f4c99096e03bfab932501dc5171ccf7a0e` (release note record) |
| Published pull | **UNVERIFIED**: registry returned `unauthorized` |
| Local run image | `quantrule-server:local`, image id `sha256:f9dbf950943a3e23a684b5f584fb1b15701219dc8f0852cfa1a8b9a0eabd23f0` |
| Local build | `docker compose build gateway` from the current source tree, `Dockerfile` |
| Container `/version` | product 2.5.2, API `quantrule.api/v1`, image digest `sha256:f9dbf950…` |
| Release workflow | run `51438435515`, conclusion `success` |
| Release assets | `cve-report-v2.5.2.json` `23446b35…`, `sbom-v2.5.2.spdx.json` `1c9c2b96…` (hashes match) |
| CVE scan | 0 Critical, 0 fixable High, 47 High allowlisted, 34 Medium, 9 Low, 0 violations |
| Board at start | 1,833 items, all `Done`; 0 `Todo`, 0 `In Progress`, 0 `In Review` |
| Gate | `gate passed: full`, exit 0; Bun 382 tests passed, Svelte 0 errors/0 warnings |

The run therefore verifies the current `main` tree with the v2.5.2 product
version, not the tagged release commit. The published registry manifest was not
verified. Both deviations are findings F1 and F2.

## Phase status

| # | Phase | Status | Observed |
|---:|---|---|---|
| 0 | Release freeze | Partial | Tag, release record, board, health, and version captured; published pull `UNVERIFIED`; current tree is 24 commits ahead of the tag |
| 1 | Static | Pass | Full gate exit 0; port parity and governance `check --all` pass; release, observability, stateful, lab, DIND, DR, queue-rebuild, soak, and backup previews pass; local descriptor `swarm.sh validate`/`render` pass |
| 2 | Services | Pass | Ten long-running services healthy; one-shot pki/db-bootstrap/migrate jobs exited 0; queue isolation, PostgreSQL 20 targets, and quorum/DLQ pass |
| 3 | Data | Pass | `verify-mini` 1,440 bars and dedup `created:false`; 7-day 10,080 bars; full-year 527,040 bars; 2018 90-day slice 127,416 bars; five timeframes each |
| 4 | Model | Fail / stopped | v4/v5/v3 stages succeeded with 12 artifacts each and `evidence:false`; v4 rerun `created:false`; v4 events/fetch passed; full-year stage failed after model OOM restart |
| 5 | Strategy | Not run | Stopped at phase 4 |
| 6 | Portfolio | Not run | Stopped at phase 4 |
| 7 | Packs and signals | Not run | Only the three v5 fixture packs were registered and frozen early to prepare the v5 model config; lifecycle and signal checks were not run |
| 8 | Simulation | Not run | Stopped at phase 4 |
| 9 | Coupled runs | Not run | Stopped at phase 4 |
| 10 | Improvement | Not run | Stopped at phase 4 |
| 11 | End to end | Not run | Stopped at phase 4; fast-gate web unit checks passed inside the gate |
| 12 | HA and stateful | Not run | Previews passed in phase 1; DIND lab not run; no HA claim |
| 13 | Accounts and email | Not run | Stopped at phase 4; no admin login, `run email`, or `.eml` |
| 14 | Report | This record | Evidence manifest generated and verified; report recorded and committed on `docs/full-run-2026-12-25`; push and PR pending human authorization |

## Expected values

| Evidence | Expected | Observed | Status |
|---|---|---|---|
| Product | The release under test (`v2.5.2`) | `2.5.2` | Pass |
| Image digest | Published `sha256:c1cc616b…` | Pull `unauthorized`; local image `sha256:f9dbf950…` | Unverified |
| v4 canonical digest | `sha256:91a7aee3…` | Phase 9 not run | Unverified |
| v5 canonical digest | `sha256:adfe547a…` | Phase 9 not run | Unverified |
| `verify-mini` data version | `sha256:83640c89…` | `sha256:83640c89e8098bafb4ce2b291bf4b06edb6149aed3ef585376869ad4e3846e8a` | Pass |
| Full versus promoted | Same 29 artifact names, hashes, and digest | Phase 9 not run | Unverified |
| Composed | Exact composed line | Phase 11 not run | Unverified |
| Multi-host | Same digest as single-host | Phase 11 not run | Unverified |
| Simulation | New deterministic `sim_id`s from seed 7 | Phase 8 not run | Unverified |
| Improvement | Active and default profile registries recorded | Phase 10 not run | Unverified |
| Email | `admin@quantrule.test` receipt and saved `.eml` | Phase 13 not run | Unverified |

The 2026-12-25 reference update on v4/v5 digests and six default model
baselines was not exercised because phases 9 and 10 were not reached.

## Checklist

| ID | Check | Status | Evidence |
|---|---|---|---|
| R01 | Board clean before the run | Pass | `00-preflight/board-non-done.txt`: 1,833 items, all Done, 0 non-Done |
| R02 | Tag | Pass | Annotated `v2.5.2` → `78c9dbdfff79ae9c82e79a67abc66d1378291cd0` |
| R03 | GHCR release | Pass | Release published; workflow `51438435515` success |
| R04 | Image scan | Pass | 0 Critical, 0 fixable High, 47 allowlisted High, 0 violations |
| R05 | Release record | Pass | `docs/releases/2026-12-23/v2.5.2.md`; assets and hashes match |
| R06 | Mailpit persistence | Unverified | Phase 13 not run after the stop |
| P01 | Release image | Pass | Product `2.5.2`; published digest recorded `UNVERIFIED` with local id `f9dbf950…` |
| P02 | Services healthy | Pass | `02-services/final-running.tsv`: ten healthy; one-shot jobs exited 0 |
| P03 | Port parity | Pass | `01-static/port_parity.log` |
| P04 | Queue, PostgreSQL, quorum/DLQ | Pass | `02-services/*.log`: queue isolation, 20 PostgreSQL targets, quorum test |
| P05 | `verify-mini` identity | Pass | 1,440 bars, `83640c89…` |
| P06 | Dedup | Pass | Second upload returned `created:false` |
| P07 | 7-day ladder | Pass | 10,080 bars, five timeframes, zero gaps/missing |
| P08 | Current stages | Pass | v4/v5/v3 stage show: 12 artifacts each, `evidence:false` |
| P09 | Model rerun | Pass | Same stage id `95b9b99f…`, `created:false` |
| P10 | Full-year model | Fail | Stage `5ad4600e…` failed; model OOM, exit 137, restart 0 → 1 |
| P11 | Mini strategy | Unverified | Phase 5 not run after the stop |
| P12 | 7-day strategy | Unverified | Phase 5 not run after the stop |
| P13 | Portfolio ledger | Unverified | Phase 6 not run after the stop |
| P14 | Pack lifecycle | Unverified | Phase 7 not run after the stop |
| P15 | Signal compute | Unverified | Phase 7 not run after the stop |
| P16 | Simulation windows | Unverified | Phase 8 not run after the stop |
| P17 | Oracle, check, exit lab | Unverified | Phase 8 not run after the stop |
| P18 | Chart | Unverified | Phase 8 not run after the stop |
| P19 | Full run | Unverified | Phase 9 not run after the stop |
| P20 | Promoted run | Unverified | Phase 9 not run after the stop |
| P21 | Artifact hashes | Unverified | Phase 9 not run after the stop |
| P22 | Large fetch | Unverified | Phase 9 not run after the stop |
| P23 | Improvement registry | Unverified | Phase 10 not run after the stop |
| P24 | One-cell control | Unverified | Phase 10 not run after the stop |
| P25 | v4 verify | Unverified | Phase 11 not run after the stop |
| P26 | v5 verify | Unverified | Phase 11 not run after the stop |
| P27 | Composed rerun | Unverified | Phase 11 not run after the stop |
| P28 | Multi-host | Unverified | Phase 11 not run after the stop |
| P29 | Browser E2E | Unverified | Unit suite passed in the gate; browser E2E phase not run |
| P30 | Admin login | Unverified | Phase 13 not run after the stop |
| P31 | Email receipt | Unverified | Phase 13 not run after the stop |
| P32 | `.eml` archive | Unverified | Phase 13 not run after the stop |
| P33 | Report committed | Pass | Committed on `docs/full-run-2026-12-25`; push and PR pending human authorization |
| P34 | Manifest | Pass | 103 files; `sha256sum -c manifest.sha256` passes; manifest sha256 `4181058e…` |
| P35 | Full-year coupled cell | Unverified | Phase 9 not reached; standalone full-year model already failed capacity |
| P36 | Streaming | Unverified | Mini stages succeeded; full-year streaming and restart path not completed |

## Findings

| ID | Severity | Class | Finding | Evidence | Status | Follow-up |
|---|---|---|---|---|---|---|
| F1 | Major | release / precondition | The tested tree `f7cbd041…` is 24 commits ahead of the `v2.5.2` tag commit `78c9dbd…`; the clean-worktree-on-released-commit precondition was not met | `00-preflight/tag-commit.txt`; `00-preflight/head-commit.txt`; `00-preflight/head-ahead-of-tag.txt` | Open | Human decision: rerun on the tag commit or tag the current tree |
| F2 | Major | environment / registry | The published `v2.5.2` image could not be pulled from GHCR (`unauthorized`); the run used a local image built from the current source tree | `00-preflight/published-pull.txt`; `00-preflight/identity.txt`; `00-preflight/image-build.log` | Unverified | A reader with `read:packages` repeats the published pull |
| F3 | Major | capacity / model stage | The full-year 2024 model stage `5ad4600e…` failed after the model container was OOM-killed (exit 137, restart count 0 → 1) with `model is unreachable: client error (SendRequest)`; 0 artifacts published | `04-model/full-year-failure.txt`; `04-model/full-year-show.txt`; `04-model/restarts-before.txt`; `04-model/restarts-after.txt` | Open | Rerun on a host above 5.6 GiB or record a capacity decision |

## Limitations

- The run stopped at phase 4 per the workflow stop rule. Phases 5–14 and every
  dependent checklist row remain `Unverified`; no execution result is claimed.
- The tree under test is current `main`, not the tagged release commit, and the
  image is a local build rather than the published registry digest. The report
  cannot be cited as verification of the tagged release image.
- The full-year model failure occurred on a 5.6 GiB host after the static build
  and stack services used memory (approximately 1.6 GiB available when sampled,
  with swap in use). It is recorded as a capacity finding, not an accepted pass.
- The phase 1 `swarm.sh validate`/`render` used a local descriptor with
  staged validation only secrets and PKI under `/tmp/opencode/qr-fullrun-v3`;
  it is file validation evidence, not a real deployment.
- The stack was stopped after the failure with volumes retained. The evidence
  manifest excludes `REPORT.md` and itself; raw evidence is 11,543,396 bytes
  across 103 files.
- This is a sequential same-agent operational pass, not independent human
  acceptance; the branch push, PR, and merge remain gated on human
  authorization.

## Reproduction

The run used the `full-run-v252-2026-12-25` profile and the data versions under
`03-data/`. The exact commands and outputs are in the dated evidence directory:

```bash
cd /home/zantgo/quant-rule-data/evidence/2026-12-25/all-runs
sha256sum -c manifest.sha256
```

No model, strategy, execution, portfolio, or browser behavior was changed by
this run. The report commit is recorded in
`docs/ai-transparency-log/2026-12-25/full-run-2026-12-25.md`.
