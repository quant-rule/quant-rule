# All-Runs Verification Rerun — v1.9.6

- Date: 2026-12-09 (UTC)
- Status: Completed; two rows and the capacity cell recorded `UNVERIFIED`
- Scope: the second full run after the #1586 remediation, over the patched v1.9.6 image
- Workflow: [Full-Run Workflow](../../workflows/full-run.md)
- Release: `v1.9.6`, commit `637f3e0199dbe6b15a3b7de32dfc1cab5c2e2c15`
- Evidence: `/home/zantgo/quant-rule-data/evidence/2026-12-09/all-runs-rerun/`
- Manifest: `manifest.sha256` sha256:`64c48ab92a61a09bae4310d53dfb7690df0b59291277799fa7eac7465f62a4b0`
- Claim type: Behaviour Claim

## Summary

This is the remediation rerun of the stopped [first report](all-runs-verification.md);
that report is unchanged. The run used a local image built from the same CI
`release-binaries-637f3e01…` artifact with the #1586 streaming fix in
`qr-backtest`; the published registry image was not pulled.

The coupled matrix passed: v4 and v5 full and replica runs, the promoted v4 run,
and a 30-day run all succeeded with 29 artifacts and the expected canonical
digests. The standalone full-year model stage succeeded with 12 artifacts on the
patched image. The full-year coupled run still exceeds the 5.6 GiB host: the
kernel OOM-killed `qr-model` at 01:56:04 and `qr-backtest` at 02:03:28 and
02:11:07, so that cell is `UNVERIFIED` with the measured limit. Composed,
browser, accounts, and email passed. The simulation surface passed except
`check`, which needs a bundle spanning 2018-2022; the multi-host harness and the
HA Docker-in-Docker lab stopped at preflight limits. No `Simulated HA` claim is
made.

## Release identity

| Item | Observed |
|---|---|
| Product | 1.9.6 |
| Release tag | `v1.9.6` → `637f3e0199dbe6b15a3b7de32dfc1cab5c2e2c15` (annotated) |
| Published image | `ghcr.io/quant-rule/quantrule-platform:v1.9.6` |
| Published image digest | `sha256:75686be7716792567387e62546d9f7318ee03fb9a61bf719af241154e49cfa7c` |
| Local run image | `local/quantrule-platform:1.9.6-stream`, image id `sha256:db1e8ade491e25f42436bae9d4dcaf4f23bedb0e218ed08a58831e96bf9e0ff8` |
| Published pull | **UNVERIFIED**: the token lacks `read:packages`; release workflow 48191941366 and the release note are the published-image evidence |
| Container `/version` | product 1.9.6, local image id `db1e8ade…` |

The local image is not the published digest. The streaming fix is in the local
image; publishing it requires a new release, which this run does not create.

## Phase status

| # | Phase | Status | Observed |
|---:|---|---|---|
| 0 | Release freeze | Pass | Product, tag, release workflow, CVE report, local image, health, and board captured; published pull `UNVERIFIED` |
| 1 | Static | Pass | Full gate, port parity, governance `check --all`, and every preview pass; local static `swarm.sh validate`/`render` pass |
| 2 | Services | Pass | Ten long-running services healthy; one-shot jobs exited 0; queue isolation, PostgreSQL, and quorum/DLQ pass |
| 3 | Data | Pass | verify-mini 1,440 bars and dedup; 7-day 10,080 bars/5 timeframes; full-year 527,040 bars/5 timeframes; 2018 90-day simulation slice covered by `strategy_dev` |
| 4 | Model | Pass | v4, v5, and v3 stages 12 artifacts each, `evidence:false`; events/fetch verified; rerun same stage id; full-year model stage 12 artifacts, no restart |
| 5 | Strategy | Pass | 1,440-bar all-hold; 7-day fixed strategy 77 entries/77 exits; explain and fetch verified |
| 6 | Portfolio | Pass | 77 trades; ledger invariant holds within float rounding |
| 7 | Packs and signals | Pass | New pack draft→validated→frozen→retired; fetch verified; signal listed/shown/fetched; v5 lineage has three references |
| 8 | Simulation | Partial / `UNVERIFIED` | 48 deterministic windows, series, chart, oracle, exit lab, meta, mark/unmark pass; `check` is `check_incomplete` because the 2018 bundle does not cover the 2020-2022 check window; 2024 bundle correctly refused |
| 9 | Coupled runs | Pass / capacity `UNVERIFIED` | Five fresh configs, v4/v5 full+replica, promoted, and 30-day runs succeed with 29 artifacts and expected digests; full-year coupled run OOM-killed `qr-model` and `qr-backtest`, then was cancelled |
| 10 | Improvement | Partial | `default` has 3 baselines, active profile 0; `research validate` passes four checks; `MODEL-2026-12-09-01` created; no pipeline run linked because the 2018-2020 coupled cell exceeds the host |
| 11 | End to end | Pass / multi-host `UNVERIFIED` | v4/v5 verify and composed parity pass; browser unit 301 pass and browser E2E 167 pass/1 skipped; multi-host harness stopped at its `curl` probe |
| 12 | HA and stateful | `UNVERIFIED` | Previews pass; three-node DIND lab starts, then `dind.sh --images` stops at the missing `patroni:lab` source image |
| 13 | Accounts and email | Pass | Accounts stack, 17 isolation checks, five sign-in messages, admin sign-in, admin run, `run email` `sent:true`, 9 MB `.eml`; Mailpit restart preserved the inbox |
| 14 | Report | This record | Report written; evidence manifest generated and verified |

## Expected values

| Evidence | Expected | Observed | Status |
|---|---|---|---|
| Product | 1.9.6 | 1.9.6 | Pass |
| Published image digest | `sha256:75686be7…` | Registry pull unauthorized; local image `db1e8ade…` | Unverified |
| v4 canonical digest | `sha256:7b52e4c9…` | `sha256:7b52e4c91c12fac8a80c08bc7aa2ed89fc9de74ce02ed2ddcda62c2baafa45cd` | Pass |
| v5 canonical digest | `sha256:f018e7df…` | `sha256:f018e7df0d1603f6bac26bc419a51c15baa81e2befda581768102e1985ac8b80` | Pass |
| verify-mini data version | `sha256:83640c89…` | `sha256:83640c89e8098bafb4ce2b291bf4b06edb6149aed3ef585376869ad4e3846e8a` | Pass |
| Full versus promoted | Same 29 artifacts and digest | v4 full and promoted both `7b52e4c9…`, 29 artifacts, identical `decisions.ndjson` | Pass |
| Composed | Exact composed line | `composed: gateway healthy, product 1.9.6, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified` | Pass |
| Multi-host | Same digest as single-host | Harness stopped before the run; no digest | Unverified |
| Simulation | New deterministic sim_ids from seed 7 | `sim_8bd4a6d31bb3e014d712c596`, 48 windows, replay file byte-identical; `check` 0 events | Partial |
| Improvement | 0 current runs, 3 model baselines | Active profile 0, `default` 3; `MODEL-2026-12-09-01` created | Pass |
| Email | `admin@quantrule.test` receipt and `.eml` | `sent:true`, 9,055,362-byte `.eml` | Pass |

## Checklist

| ID | Check | Status | Evidence |
|---|---|---|---|
| R01 | Board clean before the run | Pass | 0 non-Done items on the board; #1586 is added `Done` at closeout |
| R02 | Tag | Pass | Annotated `v1.9.6` → `637f3e01…` |
| R03 | GHCR release | Pass | Release `v1.9.6` published; workflow 48191941366 conclusion `success` |
| R04 | Image scan | Pass | 0 Critical, 0 fixable High, 0 violations; 54 High allowlisted |
| R05 | Release record | Pass | `docs/releases/2026-12-09/v1.9.6.md`; SBOM and CVE assets present |
| R06 | Mailpit persistence | Pass | 7 messages before and after a Mailpit restart |
| P01 | Release image | Pass | Product 1.9.6; published digest recorded `UNVERIFIED` with local id `db1e8ade…` |
| P02 | Services healthy | Pass | `02-services/final-ps.tsv`: 10 healthy |
| P03 | Port parity | Pass | `01-static/port_parity.log` |
| P04 | Queue, PostgreSQL, quorum/DLQ | Pass | `02-services/check_queue_isolation.log`, `postgres_composed.log`, `quorum_composed.log` |
| P05 | verify-mini identity | Pass | 1,440 bars, `83640c89…` |
| P06 | Dedup | Pass | Two uploads returned `created:false` |
| P07 | 7-day ladder | Pass | 10,080 bars, 5 timeframes, zero gaps/missing |
| P08 | Current model stages | Pass | v4/v5/v3 12 artifacts, `evidence:false` |
| P09 | Model rerun | Pass | Same stage id, `created:false` |
| P10 | Full-year model | Pass | `27587266…` succeeded, 12 artifacts, no model restart |
| P11 | Mini strategy | Pass | 1,440 holds |
| P12 | 7-day strategy | Pass | 77 entries, 77 exits, 9,926 holds |
| P13 | Portfolio ledger | Pass | `final_equity - (initial_cash + net_pnl) = -3.64e-12` |
| P14 | Pack lifecycle | Pass | draft→validated→frozen→retired; fetch hash verified |
| P15 | Signal compute | Pass | `254bd157…` listed, shown, fetched; rerun `created:false` |
| P16 | Simulation windows | Pass | 48 windows; replay byte-identical `975df80d…` |
| P17 | Oracle, check, exit lab | Unverified | Oracle and exit lab pass; `check_incomplete: 0 events; at least 30 required` |
| P18 | Chart | Pass | `chart-2018.svg`, 831,331 bytes |
| P19 | Full run | Pass | v4/v5 full+replica and 30-day: 4 stages, 29 artifacts, expected digests |
| P20 | Promoted run | Pass | `0975d25c…` → `7b52e4c9…`, 29 artifacts, identical decisions |
| P21 | Artifact hashes | Pass | `run fetch` verified 29 files for v4, promoted, and 30-day |
| P22 | Large fetch | Pass | 30-day fetch 303 MB, 29 files; decisions 12.6 MB |
| P23 | Improvement registry | Pass | `default` 3 model baselines; active profile 0, not a failure |
| P24 | One-cell control | Pass | `research validate` four checks; `MODEL-2026-12-09-01` created |
| P25 | v4 verify | Pass | Two configs → `7b52e4c9…`, 13 artifacts each |
| P26 | v5 verify | Pass | Two configs → `f018e7df…`, 13 artifacts each |
| P27 | Composed rerun | Pass | Exact composed line; v4/v5 parity |
| P28 | Multi-host | Unverified | Harness `docker exec … curl` probe; product image has no `curl` |
| P29 | Browser E2E | Pass | 301 unit tests; 167 browser E2E passed, 1 skipped |
| P30 | Admin login | Pass | `admin@quantrule.test` signed in; verified email |
| P31 | Email receipt | Pass | `sent:true`, `admin@quantrule.test`, `2026-12-09T02:30:44Z` |
| P32 | `.eml` archive | Pass | `13-accounts-email/admin-run-report.eml`, 9,055,362 bytes |
| P33 | Report committed | Pass | This record is committed with the change |
| P34 | Manifest | Pass | `manifest.sha256` sha256:`64c48ab92a61a09bae4310d53dfb7690df0b59291277799fa7eac7465f62a4b0` |
| P35 | Full-year coupled cell | Unverified | Kernel OOM-killed `qr-model` (2.2 GiB) and `qr-backtest` (2.4 GiB); run cancelled; no digest at 5.6 GiB |
| P36 | Streaming | Unverified | Regression test proves no whole-file `get`; the full-year coupled run still OOM-killed the model and the worker |

## Findings

| ID | Severity | Finding | Evidence | Status |
|---|---|---|---|---|
| F1 | Major | The published v1.9.6 image still cannot be pulled with the current token (`read:packages` absent) | `00-preflight/release-workflow.json`; `00-preflight/identity.txt` | Unverified |
| F2 | Major | The full-year coupled run still exceeds 5.6 GiB: the kernel OOM-killed `qr-model` at 01:56:04 and `qr-backtest` at 02:03/02:11; the standalone model stage succeeds | `09-runs/kernel-oom.txt`; `09-runs/full-year-stream-cancel.txt`; `04-model/full-year-show.txt` | Unverified |
| F3 | Major | The simulation `check` needs a 2018-2022 bundle; the 2018 slice has no 2020-2022 events | `08-simulation/check-2018.txt` | Unverified |
| F4 | Minor | The multi-host harness probes with `docker exec <service> curl`, but the product image has no `curl`; the data service started and binds its address | `11-e2e/multi-host-free.log` | Open (harness) |
| F5 | Minor | The HA DIND lab needs a `patroni:lab` source image that is not present; the three-node lab itself starts | `12-ha-preview/dind-images.txt` | Unverified |
| F6 | Minor | The 2018-2020 model-dev coupled cell exceeds the host, so the improvement pre-registration has no linked pipeline run | `10-research/research-create.txt`; `10-research/research-show.txt` | Unverified |
| F7 | Minor | #1586 was not on the board at run start; it is added `Done` at closeout | Board snapshot | Fixed at closeout |

The audit keeps the remediation status: F1-F7 of
[`docs/audits/2026-12-09/full-run-findings.md`](../../audits/2026-12-09/full-run-findings.md)
are `Fixed` where the surface passed and `Fixed (partial)` where the row is
`UNVERIFIED`.

## Limitations

- The published registry manifest was not pulled. The local image is built from
  the release binaries and the streaming fix, not the published digest.
- The full-year coupled cell is capacity-gated. The standalone model stage
  succeeds with the streaming fix; the combined model and backtest fold needs a
  host above 5.6 GiB. The kernel killed both processes (model at 2.2 GiB,
  backtest at 2.4 GiB).
- The simulation check needs a bundle spanning 2018-2022. The 2018 slice proves
  windows, chart, oracle, exit lab, marks, and meta; it cannot prove `check`.
- The multi-host result is a harness limitation, not a product pass: the host
  `curl` to the same container address works, but the product image has no
  `curl` for the harness's in-container probe.
- HA is `UNVERIFIED`. The maximum HA claim remains `Simulated HA`; this run makes
  no HA claim.
- The improvement record is a pre-registration only; no pipeline run is linked.
- The manifest excludes `REPORT.md` and itself. Every other file under the
  evidence root is covered.

## Reproduction

The run used the `full-run-2026-12-09` profile, the local patched image, and the
data versions under `03-data/`. The exact commands and outputs are in the dated
evidence directory. The manifest verifies with:

```bash
cd /home/zantgo/quant-rule-data/evidence/2026-12-09/all-runs-rerun
sha256sum -c manifest.sha256
```
