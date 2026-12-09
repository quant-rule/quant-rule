# All-Runs Verification — v1.9.6

- Date: 2026-12-09 (UTC)
- Status: Stopped at phase 9; report recorded
- Scope: the full-run workflow over the v1.9.6 release
- Workflow: [Full-Run Workflow](../../workflows/full-run.md)
- Release: `v1.9.6`, commit `637f3e0199dbe6b15a3b7de32dfc1cab5c2e2c15`
- Evidence: `/home/zantgo/quant-rule-data/evidence/2026-12-09/all-runs/`
- Manifest: `manifest.sha256` sha256:`8d156e0d126123de4736d4d73721ee53c6a1dff9d1bbe25588c8e47dc5374169`
- Claim type: Behaviour Claim

## Summary

The run completed phases 0–8 and the mini portion of phase 9. The four mini
coupled runs and the promoted mini run succeeded and reproduced the expected v4
and v5 canonical digests with 29 artifacts each. The full-year
`btcusd-2024-strategy` coupled run failed with `the retry budget was exhausted`
after the model service restarted once and the backtest worker restarted four
times under host memory pressure.

That is the workflow's stop condition. The later execution phases (composed,
multi-host, HA Docker lab, accounts email) were not run. The read-only research
registry check and `research validate` were recorded after the stop; they did
not execute a run. No pass is claimed for any unexecuted row.

## Release identity

| Item | Observed |
|---|---|
| Product | 1.9.6 |
| Release tag | `v1.9.6` → `637f3e0199dbe6b15a3b7de32dfc1cab5c2e2c15` |
| Published image | `ghcr.io/quant-rule/quantrule-platform:v1.9.6` |
| Published image digest | `sha256:75686be7716792567387e62546d9f7318ee03fb9a61bf719af241154e49cfa7c` |
| Local run image | `local/quantrule-platform:1.9.6`, image id `sha256:89a165e1151290b2d562c658a5c948e78ca873b1440aa3d0c867318c1e693002` |
| Published pull | **UNVERIFIED**: GHCR returned `unauthorized`; the local image was built from the CI `release-binaries-637f3e01…` artifact and reports 1.9.6 |
| Container `/version` | product 1.9.6, local image id `89a165e1…` |

The run therefore verifies the 1.9.6 code and release binaries, not the
published registry manifest by digest. The published-image check remains
`UNVERIFIED`.

## Phase status

| # | Phase | Status | Observed |
|---:|---|---|---|
| 0 | Release freeze | Partial | Product, tag, local image, health, and board captured; published pull `UNVERIFIED` |
| 1 | Static | Pass with one exception | Port parity, governance `check --all`, release/HA/stateful/observability/DR/queue/soak previews pass; `swarm.sh validate` `UNVERIFIED` because `/etc/quantrule/secrets` is not staged on this host |
| 2 | Services | Pass | Ten long-running services healthy; one-shot jobs exited 0; queue isolation, PostgreSQL, quorum/DLQ pass |
| 3 | Data | Pass | verify-mini 1,440 bars and dedup; 7-day BTCUSD 10,080 bars/5 timeframes; full-year 527,040 bars/5 timeframes; zero gaps/missing |
| 4 | Model | Pass | v4 and v3 7-day stages 12 artifacts; events/fetch verified; rerun same stage id and `created:false`; full-year stage 527,040 bars/12 artifacts without OOM |
| 5 | Strategy | Partial | 1,440-bar all-hold: 1,440 holds; 7-day fixed strategy: 77 entries/77 exits; full-year diagnostic strategy cancelled after it was skipped by the stage worker; full-year coupled run failed |
| 6 | Portfolio | Pass | 12 artifacts; 77 trades, 154 fills; `final_equity = initial_cash + net_pnl` within float rounding |
| 7 | Packs and signals | Pass | Three v5 packs frozen; signal-mode pack created/frozen; signal `254bd157…` created, listed, shown, fetched, and idempotent on rerun |
| 8 | Simulation | Unverified | 2024 bundle correctly refused for `strategy_dev`; 2022 model stage failed `model is unreachable` during the service restart; no simulation bundle |
| 9 | Coupled runs | Partial / stopped | v4 and v5 full+replica runs succeed with 29 artifacts and expected digests; promoted v4 run succeeds with the same digest; full-year run failed |
| 10 | Improvement | Read-only partial | 0 research runs; 0 model baselines (expected 3); `research validate` passes four checks; no strategy/portfolio tier |
| 11 | End to end | Not run | Stopped; browser CI on the release commit passed |
| 12 | HA and stateful | Preview only | Previews pass; DIND lab not run after the stop; `Simulated HA` not claimed |
| 13 | Accounts and email | Not run | Stopped; no admin login, `run email`, or `.eml` |
| 14 | Report | This record | Evidence manifest and report written |

## Expected values

| Evidence | Expected | Observed | Status |
|---|---|---|---|
| Product | 1.9.6 | 1.9.6 | Pass |
| Published image digest | `sha256:75686be7…` | Registry pull unauthorized; local image `89a165e1…` | Unverified |
| v4 canonical digest | `sha256:7b52e4c9…` | `sha256:7b52e4c91c12fac8a80c08bc7aa2ed89fc9de74ce02ed2ddcda62c2baafa45cd` | Pass |
| v5 canonical digest | `sha256:f018e7df…` | `sha256:f018e7df0d1603f6bac26bc419a51c15baa81e2befda581768102e1985ac8b80` | Pass |
| verify-mini data version | `sha256:83640c89…` | `sha256:83640c89e8098bafb4ce2b291bf4b06edb6149aed3ef585376869ad4e3846e8a` | Pass |
| Full versus promoted | Same 29 artifacts and digest | v4 full `930de5e1…`, replica `b6093ee4…`, promoted `0344f664…`: same digest and 29 artifacts | Pass |
| Composed | Exact composed line | Not run after the stop | Not run |
| Multi-host | Same digest as single-host | Not run after the stop | Not run |
| Simulation | New deterministic sim_ids from seed 7 | No strategy_dev bundle; 2022 model failed | Unverified |
| Improvement | 0 current runs, 3 model baselines | 0 research runs, 0 model baselines | Fail |
| Email | `admin@quantrule.test` receipt and `.eml` | Not run after the stop | Not run |

## Checklist

| ID | Check | Status | Evidence |
|---|---|---|---|
| R01 | Board clean before the run | Pass | 0 Todo / 0 In Progress / 0 In Review |
| R02 | Tag | Pass | `v1.9.6` → `637f3e01…` |
| R03 | GHCR release | Pass | https://github.com/quant-rule/quant-rule/releases/tag/v1.9.6 |
| R04 | Image scan | Pass | 0 Critical, 0 fixable High, 0 violations |
| R05 | Release record | Pass | `docs/releases/2026-12-09/v1.9.6.md` |
| R06 | Mailpit persistence | Unverified | Not re-tested in this run |
| P01 | Release image | Unverified | Product 1.9.6; published digest not pulled |
| P02 | Services healthy | Pass | Ten services healthy |
| P03 | Port parity | Pass | `01-static/port_parity.log` |
| P04 | Queue, PostgreSQL, quorum/DLQ | Pass | `02-services/*.log` |
| P05 | verify-mini identity | Pass | 1,440 bars, `83640c89…` |
| P06 | Dedup | Pass | Second upload `created:false` |
| P07 | 7-day ladder | Pass | 10,080 bars, 5 timeframes, zero gaps |
| P08 | Current model stages | Pass | 12 artifacts, `evidence:false` |
| P09 | Model rerun | Pass | Same stage id, `created:false` |
| P10 | Full-year model | Pass | 527,040 bars, 12 artifacts, no OOM |
| P11 | Mini strategy | Pass | 1,440 holds |
| P12 | 7-day strategy | Pass | 77 entries, 77 exits, 9,926 holds |
| P13 | Portfolio ledger | Pass | `final_equity = 10000 + (-1776.1201969…)` within float rounding |
| P14 | Pack lifecycle | Pass | Three packs frozen; show/fetch verified |
| P15 | Signal compute | Pass | `254bd157…`; rerun `created:false` |
| P16 | Simulation windows | Unverified | No strategy_dev bundle |
| P17 | Oracle, check, exit lab | Unverified | No simulation |
| P18 | Chart | Unverified | No simulation |
| P19 | Full run | Pass for v4/v5 mini; full-year failed | `09-runs/summary.tsv`; failure `f7f40ab8…` |
| P20 | Promoted run | Pass | `0344f664…` → `7b52e4c9…`, 29 artifacts |
| P21 | Artifact hashes | Pass | 29-file fetch verified |
| P22 | 18 MB fetch | Unverified | Mini fetch 8.3 MB, 29 files; large full-year set not produced |
| P23 | Improvement registry | Fail | 0 runs, 0 model baselines (expected 3) |
| P24 | One-cell control | Pass | `research validate` four checks passed |
| P25 | v4 verify | Pass | Two mini configs same `7b52e4c9…` |
| P26 | v5 verify | Pass | Two mini configs same `f018e7df…` |
| P27 | Composed rerun | Not run | Stop condition |
| P28 | Multi-host | Not run | Stop condition |
| P29 | Browser E2E | Pass (CI) | Release CI web, web-e2e, web-cross-browser passed |
| P30 | Admin login | Not run | Stop condition |
| P31 | Email receipt | Not run | Stop condition |
| P32 | `.eml` archive | Not run | Stop condition |
| P33 | Report committed | Pending | This report |
| P34 | Manifest | Pass | `manifest.sha256` sha256:`8d156e0d…`, 201 files |

## Findings

| ID | Severity | Finding | Evidence | Status |
|---|---|---|---|---|
| F1 | Major | The published v1.9.6 image could not be pulled from GHCR (`unauthorized`); the run used a local image built from the CI release-binaries artifact | `00-preflight/identity.txt` | Open |
| F2 | Major | The full-year `btcusd-2024-strategy` coupled run failed with `the retry budget was exhausted`; the model service restarted once and the backtest worker restarted four times under 5.6 GiB host memory pressure | `09-runs/full-run-btcusd-2024-strategy-status.txt`; container restart counts | Open |
| F3 | Major | The simulation phase is unverified: the 2024 bundle is outside `strategy_dev`, and the 2022 model stage failed `model is unreachable` during the service restart | `08-simulation/strategy-dev-model-show.txt` | Open |
| F4 | Major | The baseline registry has 0 model baselines, not the expected 3 | `10-research/baseline-list.txt` | Open |
| F5 | Minor | The 18 MB fetch was not observed; the mini fetch was 8.3 MB/29 files, and the larger full-year set was not produced | `09-runs/fetch-v4-promoted.txt` | Open |
| F6 | Minor | `swarm.sh validate` is unverified because `/etc/quantrule/secrets` is not staged on this host | `01-static/swarm_validate.log` | Open |
| F7 | Minor | Mailpit persistence, HA DIND, multi-host, composed, and accounts email were not re-run after the stop | Phase table | Open |

## Limitations

- The published registry manifest was not verified; the local image is built from
  the same release binaries, but its image id `89a165e1…` is not the published
  digest `75686be7…`.
- The full-year coupled run exceeded this host's memory and restart budget; the
  diagnostic full-year model stage itself completed. The failure is a capacity
  finding, not an accepted pass.
- The evidence is 152 MB across 201 files. The manifest excludes `REPORT.md` and
  itself; both are review records, not raw evidence.
- No HA, multi-host, composed, or accounts result is claimed. The maximum HA
  claim remains `Simulated HA`, and this run makes no HA claim.

## Reproduction

The run used the local v1.9.6 image, the `full-run-2026-12-09` profile, and the
data versions under `03-data/`. The exact commands and outputs are in the dated
evidence directory. The manifest verifies with:

```bash
cd /home/zantgo/quant-rule-data/evidence/2026-12-09/all-runs
sha256sum -c manifest.sha256
```
