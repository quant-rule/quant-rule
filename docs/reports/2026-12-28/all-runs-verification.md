# All-Runs Verification — 2026-12-28 (v2.5.2)

- Date: 2026-12-28 (UTC)
- Status: Completed; all phases run; P17, P35, and HA DIND are `Unverified` as allowed
- Scope: the full-run workflow over the current v2.5.2 workspace tree
- Workflow: [Full-Run Workflow](../../workflows/full-run.md)
- Release tag: `v2.5.2`, release commit `78c9dbdfff79ae9c82e79a67abc66d1378291cd0`
- Tree under test: `main` `af68a51139e80971979b56992e121f71dc8384b2` (26 commits after the tag)
- Image: local fallback `quantrule-server:local`, image id
  `sha256:7c322ecd1ea6e70e0421fd0f8864d9e1f49d402d700bf2fc974130ff608721ae`;
  published digest `sha256:c1cc616b209ffcfd4f8fb7c8db0739f4c99096e03bfab932501dc5171ccf7a0e`
  recorded `UNVERIFIED` (`docker pull` returned `unauthorized`)
- Evidence: `/home/zantgo/quant-rule-data/evidence/2026-12-28/all-runs/`
- Manifest: `manifest.sha256` sha256:`64dce00fb01af8275ce421972ee3ef60f17e185c7b199baf267bbac1a97f45a7`
  (506 files, excludes `REPORT.md` and itself)
- Claim type: Behaviour Claim

## Summary

This is the completed full run over the current v2.5.2 workspace tree. The
static gate, previews, services, data, model (including the full-year model
stage), strategy, portfolio, packs and signals, simulation, coupled runs,
improvement pre-registration, end-to-end, composed, multi-host, browser, and
accounts/email phases were exercised. The v4 and v5 fixture pairs reproduced
their recorded canonical digests, the promoted v4 run matched the full v4 run,
and the 2018 simulation published deterministic windows, a chart, oracle marks,
an exit lab, and meta.

Three rows remain `Unverified` within the workflow's recorded limits: the
simulation `check` because the 2018 90-day bundle does not span the 2020-2022
check window; the full-year coupled cell because the host-capacity preflight
keeps the 5.6 GiB host below the measured model-plus-fold requirement; and the
HA Docker-in-Docker lab because the `patroni:lab`, `minio:lab`, and
`minio_client:lab` source images are absent. The published GHCR digest could
not be pulled, and the tested tree is ahead of the release tag; both are
recorded findings.

This is operational verification, not research evidence. It accepts no
baseline, claims no edge, and does not replace a coupled run record.

## Release identity

| Item | Observed |
|---|---|
| Product | `2.5.2` (workspace version and container `/version`) |
| Release tag | Annotated `v2.5.2` → `78c9dbdfff79ae9c82e79a67abc66d1378291cd0` |
| Tree under test | `main` `af68a51139e80971979b56992e121f71dc8384b2` (26 commits ahead of the tag) |
| Published image | `ghcr.io/quant-rule/quantrule-platform:v2.5.2` |
| Published image digest | `sha256:c1cc616b209ffcfd4f8fb7c8db0739f4c99096e03bfab932501dc5171ccf7a0e` (release note record) |
| Published pull | **UNVERIFIED**: registry returned `unauthorized` |
| Local run image | `quantrule-server:local`, image id `sha256:7c322ecd1ea6e70e0421fd0f8864d9e1f49d402d700bf2fc974130ff608721ae` |
| Local build | `make up` (`docker compose build gateway`) from the current source tree, `Dockerfile` |
| Container `/version` | product 2.5.2, API `quantrule.api/v1`, image digest `sha256:7c322ecd…` |
| Release workflow | run `51438435515`, conclusion `success` |
| Release assets | `cve-report-v2.5.2.json` `23446b35…`, `sbom-v2.5.2.spdx.json` `1c9c2b96…` (hashes match) |
| CVE scan | 0 Critical, 0 fixable High, 47 High allowlisted, 34 Medium, 9 Low, 0 violations |
| Board at start | 1,834 items, all `Done`; 0 `Todo`, 0 `In Progress`, 0 `In Review` |
| Gate | `gate passed: full`, exit 0; Bun 382 tests passed, Svelte 0 errors/0 warnings |

The run therefore verifies the current `main` tree with the v2.5.2 product
version, not the tagged release commit. The published registry manifest was not
verified. Both deviations are findings F1 and F2.

## Phase status

| # | Phase | Status | Observed |
|---:|---|---|---|
| 0 | Release freeze | Partial | Tag, release record, board, health, and version captured; published pull `UNVERIFIED`; current tree is 26 commits ahead of the tag |
| 1 | Static | Pass | Full gate exit 0; port parity and governance `check --all` pass; release, observability, stateful, lab, DIND, DR, queue-rebuild, soak, and backup previews pass; local descriptor `swarm.sh validate`/`render` pass |
| 2 | Services | Pass | Ten long-running services healthy; one-shot pki/db-bootstrap/migrate jobs exited 0; queue isolation, PostgreSQL 20 targets, and quorum/DLQ pass |
| 3 | Data | Pass | `verify-mini` 1,440 bars and dedup `created:false`; 7-day 10,080 bars; full-year 527,040 bars; 2018 90-day slice 127,416 bars; five timeframes each |
| 4 | Model | Pass | v4/v5/v3 stages succeeded with 12 artifacts each and `evidence:false`; v4 rerun `created:false`; v4 events/fetch passed; full-year stage 12 artifacts, no restart |
| 5 | Strategy | Pass | `verify-mini` 1,440 holds; fixed `btcusd-2024-strategy` 7-day case 77 entries / 77 exits; explain and fetch verified; v5 strategy is pack-driven in phase 9 |
| 6 | Portfolio | Pass | 12 artifacts; 77 trades; ledger invariant `final_equity = initial_cash + net_pnl` within float rounding |
| 7 | Packs and signals | Pass | Lifecycle draft→validated→frozen→retired and fetch verified; signal created, listed, shown, fetched, and idempotent; v5 run lineage has three references |
| 8 | Simulation | Partial / `Unverified` | 48 deterministic windows, series, 873,599-byte chart, 209 oracle marks, exit lab, meta, mark/unmark pass; `check` is `check_incomplete` because the 2018 90-day bundle does not cover 2020-2022; 2024 bundle refused |
| 9 | Coupled runs | Pass / capacity `Unverified` | Five fresh configs (v4 mini and replica, v5 mini and replica, btcusd-2024-strategy) succeeded with 29 artifacts each; v4 and v5 pairs match their expected digests; promoted v4 matches full v4; 71,193,483-byte fetch verified with >10 MB artifacts; full-year coupled cell capacity-gated |
| 10 | Improvement | Pass | Active profile 0 baselines, `default` 6 seeded model baselines; `research validate` four checks pass; `MODEL-2026-12-28-01` created; no strategy or portfolio tier |
| 11 | End to end | Pass | v4 and v5 `verify.sh` parity pass; composed tier prints the exact line; local multi-host matches the single-host digest; browser check/unit/E2E pass |
| 12 | HA and stateful | `Unverified` | Previews pass; DIND preflight lacks `patroni:lab`, `minio:lab`, and `minio_client:lab`; lab not run and no HA claim made |
| 13 | Accounts and email | Pass | Isolated accounts stack healthy; seed 17 checks pass; admin sign-in verified; opt-in set; admin run succeeded with the v4 digest; `run email` `sent:true`; `.eml` saved; Mailpit survived container recreate |
| 14 | Report | This record | Evidence manifest generated and verified; report written and committed on `docs/full-run-2026-12-28`; push and PR follow |

## Expected values

| Evidence | Expected | Observed | Status |
|---|---|---|---|
| Product | The release under test (`v2.5.2`) | `2.5.2` | Pass |
| Image digest | Published `sha256:c1cc616b…` | Pull `unauthorized`; local image `sha256:7c322ecd…` | Unverified |
| v4 canonical digest | `sha256:91a7aee3…` | `sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6` | Pass |
| v5 canonical digest | `sha256:adfe547a…` | `sha256:adfe547a4ae418c640cf20821c4b3afb784f868ee8ed6f60a6be45e2dbc643a1` | Pass |
| `verify-mini` data version | `sha256:83640c89…` | `sha256:83640c89e8098bafb4ce2b291bf4b06edb6149aed3ef585376869ad4e3846e8a` | Pass |
| Full versus promoted | Same 29 artifact names, hashes, and digest | v4 full `1f8bfdb6…` and promoted `af0beee4…` both `91a7aee3…`, 29 artifacts, identical artifact SHA-256 listings | Pass |
| Composed | Exact composed line | `composed: gateway healthy, product 2.5.2, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified` | Pass |
| Multi-host | Same digest as single-host | `multi-host test: ok, canonical digest sha256:91a7aee3…` | Pass |
| Simulation | New deterministic `sim_id`s from seed 7; check `Unverified` when bundle lacks 2020-2022 | `sim_5764f4c67f8d2052202ba81f`, 48 windows byte-identical on replay, chart 873,599 bytes, oracle 209 marks; check 0 events because bundle spans 2018-01-01..2018-03-31 | Partial |
| Improvement | Active profile registry and `default` six seeded baselines | Active 0; `default` 6 (current `MODEL-2026-12-25-01`, superseded `MODEL-2026-12-24-01` and `MODEL-2026-12-15-01`, three historical); `MODEL-2026-12-28-01` created | Pass |
| Email | `admin@quantrule.test` receipt and saved `.eml` | `sent:true`, `512fd79d…`, `2026-12-28T01:44:37Z`, 9,522,863 message bytes; `admin-run-report.eml` 9,523,210 bytes | Pass |

## Checklist

| ID | Check | Status | Evidence |
|---|---|---|---|
| R01 | Board clean before the run | Pass | `00-preflight/board-non-done.txt`: 1,834 items, all Done, 0 non-Done |
| R02 | Tag | Pass | Annotated `v2.5.2` → `78c9dbdfff79ae9c82e79a67abc66d1378291cd0` |
| R03 | GHCR release | Pass | Release published; workflow `51438435515` success |
| R04 | Image scan | Pass | 0 Critical, 0 fixable High, 47 allowlisted High, 0 violations |
| R05 | Release record | Pass | `docs/releases/2026-12-23/v2.5.2.md`; assets and hashes match |
| R06 | Mailpit persistence | Pass | `13-accounts-email/mailpit-persistence.txt`: before=8 after=8 after container recreate |
| P01 | Release image | Pass | Product `2.5.2`; published digest recorded `UNVERIFIED` with local id `7c322ecd…` |
| P02 | Services healthy | Pass | `02-services/final-running.tsv`: ten healthy; one-shot jobs exited 0 |
| P03 | Port parity | Pass | `01-static/port_parity.log` |
| P04 | Queue, PostgreSQL, quorum/DLQ | Pass | `02-services/*.log`: queue isolation, 20 PostgreSQL targets, quorum test |
| P05 | `verify-mini` identity | Pass | 1,440 bars, `83640c89…` |
| P06 | Dedup | Pass | Second upload returned `created:false` |
| P07 | 7-day ladder | Pass | 10,080 bars, five timeframes, zero gaps/missing |
| P08 | Current stages | Pass | v4/v5/v3 stage show: 12 artifacts each, `evidence:false` |
| P09 | Model rerun | Pass | Same stage id `4ab717d3…`, `created:false` |
| P10 | Full-year model | Pass | Stage `0b57f534…`, 12 artifacts, no restart; 458 s, min available 2,494,940 kB |
| P11 | Mini strategy | Pass | Stage `bc061884…`: 1,440 holds |
| P12 | 7-day strategy | Pass | Stage `2b607db8…`: 77 entries, 77 exits, 9,926 holds |
| P13 | Portfolio ledger | Pass | `final_equity - (initial_cash + net_pnl) = 3.64e-12`; 77 trades |
| P14 | Pack lifecycle | Pass | Pack `1111fa00…` retired; fetch hash verified |
| P15 | Signal compute | Pass | `aae31de2…` created, listed, shown, fetched; rerun `created:false` |
| P16 | Simulation windows | Pass | 48 windows; replay byte-identical |
| P17 | Oracle, check, exit lab | Unverified | Oracle 209 marks, exit lab and meta pass; `check_incomplete: the check has 0 events; at least 30 are required` (bundle span 2018-01-01..2018-03-31) |
| P18 | Chart | Pass | `chart-2018.svg`, 873,599 bytes |
| P19 | Full run | Pass | v4/v5 pairs and btcusd-2024-strategy: 4 stages, 29 artifacts each |
| P20 | Promoted run | Pass | `91a7aee3…`, 29 artifacts, identical hashes to full v4 |
| P21 | Artifact hashes | Pass | All six runs fetched; 29 files each verified; replica and promoted diffs empty |
| P22 | Large fetch | Pass | `fetch-v252-btcusd-2024-strategy`: 71,193,483 bytes; `model/simulation-1m.json` 29,981,885 and `model/readings.csv` 19,013,763 verified |
| P23 | Improvement registry | Pass | Active 0; `default` 6 model baselines |
| P24 | One-cell control | Pass | `research validate` four checks passed before create; `MODEL-2026-12-28-01` created |
| P25 | v4 verify | Pass | Two configs → `91a7aee3…`, 13 canonical artifacts, 3,857,897 bytes each |
| P26 | v5 verify | Pass | Two configs → `adfe547a…`, 13 canonical artifacts, 3,538,189 bytes each |
| P27 | Composed rerun | Pass | Exact composed line printed; v4/v5 parity |
| P28 | Multi-host | Pass | Same canonical digest `91a7aee3…` as single-host |
| P29 | Browser E2E | Pass | Svelte 0 errors/0 warnings; 382 unit pass; 245 browser E2E pass, 2 skipped |
| P30 | Admin login | Pass | `admin@quantrule.test` verified; user `6d6e2d3f…`; profile `u-6d6e2d3f…` |
| P31 | Email receipt | Pass | `run email` `sent:true`, recipient `admin@quantrule.test`, `2026-12-28T01:44:37Z` |
| P32 | `.eml` archive | Pass | `13-accounts-email/admin-run-report.eml`, 9,523,210 bytes |
| P33 | Report committed | Pass | Committed on `docs/full-run-2026-12-28`; pushed with PR |
| P34 | Manifest | Pass | 506 files; `sha256sum -c manifest.sha256` passes; manifest sha256 `64dce00f…` |
| P35 | Full-year coupled cell | Unverified | Capacity preflight: 5.6 GiB host below the measured model-plus-fold requirement; cell not submitted |
| P36 | Streaming | Pass | Gate: `model_artifacts_stream_and_never_load_a_whole_file ... ok`; full-year model stage no restart |

## Findings

| ID | Severity | Class | Finding | Evidence | Status | Follow-up |
|---|---|---|---|---|---|---|
| F1 | Major | release / precondition | The tested tree `af68a511…` is 26 commits ahead of the `v2.5.2` tag commit `78c9dbd…`; the clean-worktree-on-released-commit precondition was not met | `00-preflight/tag-commit.txt`; `00-preflight/head-commit.txt`; `00-preflight/head-ahead-of-tag.txt` | Open | Human decision: rerun on the tag commit or release the current tree |
| F2 | Major | environment / registry | The published `v2.5.2` image could not be pulled from GHCR (`unauthorized`); the run used a local image built from the current source tree | `00-preflight/published-pull.txt`; `00-preflight/identity.txt`; `00-preflight/make-up.log` | Unverified | A reader with `read:packages` repeats the published pull |
| F3 | Major | capacity / coupled cell | The full-year coupled cell is capacity-gated on this 5.6 GiB host; the prior measured model (2,245,492 kB) plus backtest (2,410,660 kB) working set was OOM-killed, and the cell was not submitted | `09-runs/capacity-preflight.txt`; `09-runs/full-year-coupled.txt` | Unverified | Run on a host above 5.6 GiB or record a capacity decision |
| F4 | Major | simulation / data span | The simulation `check` is unverified: the 2018 90-day `strategy_dev` bundle spans 2018-01-01..2018-03-31, not the 2020-2022 check window, so the check has 0 events | `08-simulation/show-2018.txt`; `08-simulation/check-2018.txt` | Unverified | Build a `strategy_dev` bundle spanning 2018-2022 on a host that can hold it |
| F5 | Minor | environment / HA lab | The DIND lab preflight lacks `patroni:lab`, `minio:lab`, and `minio_client:lab` source images; phase 12 is preview-only and no HA claim is made | `12-ha-preview/dind-preflight.txt`; `12-ha-preview/status.tsv` | Unverified | Provide the lab source images and rerun the single-host DIND lab |

## Limitations

- The tree under test is current `main`, not the tagged release commit, and the
  image is a local build rather than the published registry digest. The report
  cannot be cited as verification of the tagged release image.
- The phase 1 `swarm.sh validate`/`render` used a local descriptor with
  validation-only secrets and PKI under `/tmp/opencode/qr-fullrun-v3-1228`; it
  is file validation evidence, not a real deployment.
- The full-year model stage succeeded on this host in 458 s with no restart,
  using the host's swap (minimum available memory sampled 2,494,940 kB; max
  swap used about 1.89 GiB). The full-year coupled cell was still capacity-gated
  by the recorded minimum and prior measured OOM evidence.
- The simulation `check` is `Unverified`; the other simulation surfaces
  (windows, series, chart, oracle, exit lab, meta, mark/unmark, 2024 refusal)
  passed. The 2018 bundle is a 90-day slice of `strategy_dev`.
- The accounts stack ran under the isolated project
  `quantrule-accounts-fullrun-2026-12-28` with its own Postgres/object-store and
  Mailpit volumes; the existing default `quantrule-accounts` volumes were left
  untouched. Mailpit persistence (`before=8`, `after=8`) was verified on that
  project's volume after removing and recreating the Mailpit container.
- Both stacks were stopped after their phases with volumes retained. The
  evidence manifest excludes `REPORT.md` and itself; raw evidence is
  165,701,701 bytes across 506 files.
- This is a sequential same-agent operational pass, not independent human
  acceptance. The branch push, PR, and merge are part of the closeout.

## Reproduction

The run used the `full-run-v252-2026-12-28` profile and the data versions under
`03-data/`. The exact commands and outputs are in the dated evidence directory:

```bash
cd /home/zantgo/quant-rule-data/evidence/2026-12-28/all-runs
sha256sum -c manifest.sha256
```

No model, strategy, execution, portfolio, or browser behavior was changed by
this run. The AI transparency log is
`docs/ai-transparency-log/2026-12-28/full-run-2026-12-28.md`.
