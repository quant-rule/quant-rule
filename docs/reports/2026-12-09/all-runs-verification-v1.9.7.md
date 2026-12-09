# All-Runs Verification — v1.9.7

- Date: 2026-12-09 (UTC)
- Status: Completed; five rows `UNVERIFIED`; push and PR pending
- Scope: the full run over the v1.9.7 release image on the 5.6 GiB host
- Workflow: [Full-Run Workflow](../../workflows/full-run.md)
- Release: `v1.9.7`, commit `a3b1465cc79dd5d7c007821e2a3efd48452a58c0`
- Image: local fallback `local/quantrule-platform:1.9.7`, image id
  `sha256:4a1a95986b1bd4bc24fcb794211c90d2602c721860d4abf154bb19d0d9a38264`;
  published digest `sha256:4706e27c…` recorded `UNVERIFIED`
- Evidence: `/home/zantgo/quant-rule-data/evidence/2026-12-09/all-runs-v1.9.7/`
- Manifest: `manifest.sha256` sha256:`77316779dab446dc9fa8e135ec30d039a28b5a11d3408e56d1af5526e451fd9a`
  (390 files)
- Claim type: Behaviour Claim

## Summary

This is one full run of the current release. The image was assembled locally from
the verified CI `release-binaries-a3b1465c…` artifact because the registry
refused the published pull; the published digest is recorded `UNVERIFIED` and is
not presented as the local id. The full gate, port parity, governance, previews,
ten services, data, model, strategy, portfolio, packs and signals, simulation,
the coupled matrix, the research pre-registration, composed and browser
verification, and the accounts/email flow were exercised.

The v4, v5, and 30-day coupled cells succeeded with 29 artifacts each and the
expected canonical digests. The promoted v4 run produced the same digest and the
same artifact hashes as the full v4 run. The standalone full-year model stage
succeeded with 12 artifacts and no model restart. The full-year coupled cell is
capacity-gated on this 5.6 GiB host and is `UNVERIFIED`; the simulation `check`
is `UNVERIFIED` because the 2018 bundle does not span the 2020-2022 check
window; the multi-host harness stops at its in-container `curl` probe; and the
HA DIND lab preflight lacks its `patroni:lab` and `minio:lab` source images.

This is operational verification, not research evidence. It accepts no
baseline, claims no edge, and does not replace a coupled run record.

## Release identity

| Item | Observed |
|---|---|
| Product | 1.9.7 |
| Release tag | `v1.9.7` → `a3b1465cc79dd5d7c007821e2a3efd48452a58c0` (annotated) |
| Published image | `ghcr.io/quant-rule/quantrule-platform:v1.9.7` |
| Published image digest | `sha256:4706e27cc6a4a1593d77f71e955637acfc81e4178190128fe10641536bc88b65` |
| Published pull | **UNVERIFIED**: `docker pull` returned `unauthorized`; release workflow 48226009175 and the release note are the published-image evidence |
| Local run image | `local/quantrule-platform:1.9.7`, image id `sha256:4a1a95986b1bd4bc24fcb794211c90d2602c721860d4abf154bb19d0d9a38264` |
| Local build | `release-binaries-a3b1465c…` from CI run 48224910515, manifest verified; `Dockerfile.release` |
| Container `/version` | product 1.9.7, local image id, client contract `sha256:bd083827…` |
| Release workflow | 48226009175, conclusion `success`; release published 2026-12-09T04:18:31Z |
| Board at start | 0 `Todo`, 0 `In Progress`, 0 `In Review` |
| Full gate | `gate passed: full`, exit 0 |

## Phase status

| # | Phase | Status | Observed |
|---:|---|---|---|
| 0 | Release freeze | Pass | Tag, commit, release workflow, CVE report, local image, health, and board captured; published pull `UNVERIFIED` |
| 1 | Static | Pass | Full gate, port parity, governance `check --all`, every preview, and local descriptor `swarm.sh validate`/`render` pass |
| 2 | Services | Pass | Ten long-running services healthy; one-shot jobs exited 0; queue isolation, PostgreSQL, and quorum/DLQ pass |
| 3 | Data | Pass | verify-mini 1,440 bars and dedup; 7-day 10,080 bars/5 timeframes; full-year 527,040 bars/5; 2018 90-day slice 127,416 bars/5 |
| 4 | Model | Pass | v4, v5, and v3 diagnostic stages 12 artifacts each, `evidence:false`; events/fetch verified; rerun same stage id; full-year stage 12 artifacts, no restart |
| 5 | Strategy | Pass | 1,440-bar all-hold; 7-day fixed strategy 77 entries/77 exits; explain and fetch verified |
| 6 | Portfolio | Pass | 77 trades; ledger invariant holds within float rounding |
| 7 | Packs and signals | Pass | Three frozen v5 packs; lifecycle draft→validated→frozen→retired; signal created/listed/shown/fetched and idempotent |
| 8 | Simulation | Partial / `UNVERIFIED` | 48 deterministic windows, series, chart, oracle, exit lab, meta, mark/unmark pass; `check` is `check_incomplete` because the 2018 bundle does not cover 2020-2022; the 2024 bundle is refused |
| 9 | Coupled runs | Pass / capacity `UNVERIFIED` | v4/v5 full+replica, promoted, and 30-day runs succeed with 29 artifacts and expected digests; full-year coupled cell capacity-gated |
| 10 | Improvement | Pass | Active profile 0 baselines, `default` 3; `research validate` four checks; `MODEL-2026-12-09-01` created; no pipeline run linked |
| 11 | End to end | Pass / multi-host `UNVERIFIED` | v4/v5 verify and composed parity pass; browser unit 301 pass, browser E2E 167 pass/1 skipped; multi-host harness stops at its `curl` probe |
| 12 | HA and stateful | `UNVERIFIED` | Previews pass; DIND lab preflight lacks `patroni:lab` and `minio:lab`; no HA pass and no `Simulated HA` claim |
| 13 | Accounts and email | Pass | Accounts stack, 17 isolation checks, admin sign-in, admin run, `run email` `sent:true`, 9 MB `.eml`; Mailpit restart preserved the inbox |
| 14 | Report | This record | Manifest generated and verified; report committed; push and PR pending human authorization |

## Expected values

| Evidence | Expected | Observed | Status |
|---|---|---|---|
| Product | 1.9.7 (the release under test) | 1.9.7 | Pass |
| Published image digest | `sha256:4706e27c…` | Registry pull unauthorized; local image `4a1a9598…` | Unverified |
| v4 canonical digest | `sha256:7b52e4c9…` | `sha256:7b52e4c91c12fac8a80c08bc7aa2ed89fc9de74ce02ed2ddcda62c2baafa45cd` | Pass |
| v5 canonical digest | `sha256:f018e7df…` | `sha256:f018e7df0d1603f6bac26bc419a51c15baa81e2befda581768102e1985ac8b80` | Pass |
| `verify-mini` data version | `sha256:83640c89…` | `sha256:83640c89e8098bafb4ce2b291bf4b06edb6149aed3ef585376869ad4e3846e8a` | Pass |
| Full versus promoted | Same 29 artifacts and digest | v4 full and promoted both `7b52e4c9…`, 29 artifacts, identical fetched hashes | Pass |
| Composed | Exact composed line | `composed: gateway healthy, product 1.9.7, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified` | Pass |
| Multi-host | Same digest as single-host | Harness stopped before the run; no digest | Unverified |
| Simulation | New deterministic `sim_id`s from seed 7 | `sim_8f5dc88b31f64b48c3de9f45`, 48 windows, replay windows identical; `check` 0 events | Partial |
| Improvement | Active profile registry and default reference | Active 0, `default` 3; `MODEL-2026-12-09-01` created | Pass |
| Email | Admin receipt and saved `.eml` | `sent:true`, 9,055,362-byte `.eml` | Pass |

The workflow's expected table still names `1.9.6` for the 2026-12-09 run. This run
tests the current release, `1.9.7`; the dated row is recorded as finding F6, not
as a product failure.

## Checklist

| ID | Check | Status | Evidence |
|---|---|---|---|
| R01 | Board clean before the run | Pass | `00-preflight/board-non-done.txt`: 0 non-Done items |
| R02 | Tag | Pass | Annotated `v1.9.7` → `a3b1465c…` |
| R03 | GHCR release | Pass | Release published; workflow 48226009175 `success` |
| R04 | Image scan | Pass | 0 Critical, 54 High allowlisted, 0 fixable High, 0 violations |
| R05 | Release record | Pass | Released note on `main` records digest, SBOM, and CVE; the tag note is the prepared version |
| R06 | Mailpit persistence | Pass | 8 messages before and after a Mailpit restart |
| P01 | Release image | Pass | Product 1.9.7; published digest `UNVERIFIED` with local id `4a1a9598…` |
| P02 | Services healthy | Pass | `02-services/final-running.tsv`: 10 healthy |
| P03 | Port parity | Pass | `01-static/port_parity.log` |
| P04 | Queue, PostgreSQL, quorum/DLQ | Pass | `02-services/*.log` |
| P05 | `verify-mini` identity | Pass | 1,440 bars, `83640c89…` |
| P06 | Dedup | Pass | Second upload returned `created:false` |
| P07 | 7-day ladder | Pass | 10,080 bars, 5 timeframes, zero gaps/missing |
| P08 | Current stages | Pass | v4/v5/v3 12 artifacts each, `evidence:false` |
| P09 | Model rerun | Pass | Same stage id, `created:false` |
| P10 | Full-year model | Pass | 12 artifacts, no model restart |
| P11 | Mini strategy | Pass | 1,440 holds |
| P12 | 7-day strategy | Pass | 77 entries, 77 exits, 9,926 holds |
| P13 | Portfolio ledger | Pass | `final_equity - (initial_cash + net_pnl) = 3.64e-12` |
| P14 | Pack lifecycle | Pass | draft→validated→frozen→retired; fetch hash verified |
| P15 | Signal compute | Pass | `19bf1348…` created, listed, shown, fetched; rerun `created:false` |
| P16 | Simulation windows | Pass | 48 windows; replay windows byte-identical |
| P17 | Oracle, check, exit lab | Unverified | Oracle 204 marks and exit lab pass; `check_incomplete: 0 events; at least 30 required` |
| P18 | Chart | Pass | `chart-2018.svg`, 831,331 bytes |
| P19 | Full run | Pass | v4/v5 full+replica and 30-day: 4 stages, 29 artifacts, expected digests |
| P20 | Promoted run | Pass | `7b52e4c9…`, 29 artifacts, identical hashes to full |
| P21 | Artifact hashes | Pass | `run fetch` verified 29 files; v4 and promoted lists identical |
| P22 | Large fetch | Pass | 30-day fetch 303 MB, 29 files; decisions 12,644,701 bytes |
| P23 | Improvement registry | Pass | `default` 3 model baselines; active profile 0, not a failure |
| P24 | One-cell control | Pass | `research validate` four checks; `MODEL-2026-12-09-01` created |
| P25 | v4 verify | Pass | Two configs → `7b52e4c9…`, 13 artifacts each |
| P26 | v5 verify | Pass | Two configs → `f018e7df…`, 13 artifacts each |
| P27 | Composed rerun | Pass | Exact composed line; v4/v5 parity |
| P28 | Multi-host | Unverified | Harness `docker exec … curl` probe; product image has no `curl` |
| P29 | Browser E2E | Pass | 301 unit tests; 167 browser E2E passed, 1 skipped; svelte-check 0 |
| P30 | Admin login | Pass | `admin@quantrule.test` signed in; owned profile `u-0a81e2cd…` |
| P31 | Email receipt | Pass | `sent:true`, `admin@quantrule.test`, 2026-12-09T09:38:31Z |
| P32 | `.eml` archive | Pass | `13-accounts-email/admin-run-report.eml`, 9,055,362 bytes |
| P33 | Report committed | Pending | Committed on `docs/full-run-v1.9.7`; push and PR need human authorization |
| P34 | Manifest | Pass | 390 files; `sha256sum -c` passes |
| P35 | Full-year coupled cell | Unverified | Capacity-gated at 5.6 GiB; measured peak 2.2 GiB model + 2.4 GiB backtest |
| P36 | Streaming | Pass | `model_artifacts_stream_and_never_load_a_whole_file ... ok`; no restart in v4/v5/30-day or full-year model stages |

## Findings

| ID | Severity | Finding | Evidence | Status |
|---|---|---|---|---|
| F1 | Major | The published v1.9.7 image still cannot be pulled with the current token (`read:packages` absent) | `00-preflight/published-pull.txt`; `00-preflight/identity.txt` | Unverified |
| F2 | Major | The full-year coupled cell exceeds 5.6 GiB; the standalone model stage succeeds, but the combined model-plus-fold was not run | `09-runs/capacity-preflight.txt`; `09-runs/full-year-coupled.txt` | Unverified |
| F3 | Major | The simulation `check` needs a bundle spanning 2020-2022; the 2018 slice has no check events | `08-simulation/check-2018.txt` | Unverified |
| F4 | Minor | The multi-host harness probes with `docker exec <service> curl`, but the product image has no `curl` | `11-e2e/multi-host.log` | Open (harness) |
| F5 | Minor | The HA DIND lab preflight lacks `127.0.0.1:5000/quantrule/patroni:lab` and `minio:lab` | `12-ha-preview/dind-preflight.txt` | Unverified |
| F6 | Minor | The full-run workflow's expected table still names product 1.9.6 for the 2026-12-09 run; this run tests 1.9.7 | `docs/workflows/full-run.md`; `00-preflight/identity.txt` | Open (workflow record) |

## Limitations

- The published registry manifest was not pulled. The local image is built from
  the release binaries and `Dockerfile.release`, not the published digest.
- The full-year coupled cell is capacity-gated. The standalone model stage
  succeeds with no restart; the combined model and backtest fold needs a host
  above 5.6 GiB.
- The simulation check needs a bundle spanning 2018-2022. The 2018 slice proves
  windows, chart, oracle, exit lab, marks, and meta; it cannot prove `check`.
- The multi-host result is a harness limitation, not a product pass: the product
  image has no `curl` for the in-container probe.
- HA is `UNVERIFIED`. The maximum HA claim remains `Simulated HA`; this run makes
  no HA claim.
- The release note at the tag is the prepared version; the released note on
  `main` (commit `a2a780f9`) records the digest, SBOM, and CVE result.
- The report is committed on the task branch; push, PR, and merge are pending
  human authorization. The evidence manifest excludes `REPORT.md` and itself.

## Reproduction

The run used the `full-run-v197-2026-12-09` profile, the local release image, and
the data versions under `03-data/`. The exact commands and outputs are in the
dated evidence directory. The manifest verifies with:

```bash
cd /home/zantgo/quant-rule-data/evidence/2026-12-09/all-runs-v1.9.7
sha256sum -c manifest.sha256
```

Email receipt: `sent:true`, recipient `admin@quantrule.test`, email id
`75f21ff317db592fe7af6189ec2f2c1c`, sent at 2026-12-09T09:38:31Z; the raw
message is `13-accounts-email/admin-run-report.eml`.
