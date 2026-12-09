# #1584 — Full-Run Verification for v1.9.6

- Date: 2026-12-09 (UTC)
- Status: Verified
- Issue: [#1584](https://github.com/quant-rule/quant-rule/issues/1584)
- Branch: `docs/1584-full-run`
- Claim type: Behaviour Claim
- Owner: Release / Operations Verifier; Human accepts the residual findings

## 1. Intent

Execute the full-run workflow over the v1.9.6 release and record every phase,
observed value, limitation, and stop condition in one committed report. The run
is operational verification; it does not accept a baseline or claim an edge.

## 2. Scope

Included:

- phases 0–14 of `docs/workflows/full-run.md` in order;
- raw evidence under `$QUANTRULE_DATA_ROOT/evidence/2026-12-09/all-runs/`;
- the committed report `docs/reports/2026-12-09/all-runs-verification.md`;
- a SHA-256 manifest over the raw evidence;
- the stop condition and the unexecuted rows.

Explicit non-goals:

- no model, strategy, execution, portfolio, or browser behavior change;
- no tag, release, or deployment change;
- no claim of a pass for an unexecuted or failed row;
- no rewriting of historical records.

## 3. Decisions

| Decision | Consequence |
|---|---|
| Use the CI release-binaries artifact to build the local image | The 1.9.6 code is exercised; the published registry digest remains `UNVERIFIED` because GHCR refused the pull |
| Use the `full-run-2026-12-09` profile | Runs and stages are isolated from prior profiles |
| Stop at the full-year coupled-run failure | The workflow's stop condition applies; later execution phases are not run |
| Record the baseline mismatch | The expected 3 model baselines are absent; the report records the difference rather than inventing a pass |

## 4. Work breakdown

| Step | Work | Owner |
|---:|---|---|
| 1 | Rebuild the v1.9.6 image from the release artifact and start a healthy stack | Release |
| 2 | Run phases 1–8: static, services, data, model, strategy, portfolio, packs/signals, simulation attempt | Release |
| 3 | Run phase 9: four mini coupled runs, promoted run, full-year run | Release |
| 4 | Record the full-year failure and stop condition | Release |
| 5 | Run the read-only research registry/validate check | Release |
| 6 | Write the report and evidence manifest | Release |
| 7 | Commit, PR, merge, board Done, cleanup | Release |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Phase 0 release identity | The product is 1.9.6 and the published-image limitation is recorded | `$QR_BIN version`; `00-preflight/identity.txt` | Product 1.9.6; published digest verified or recorded unverified | 1.9.6; local image `89a165e1…`; published pull unauthorized, recorded `UNVERIFIED` | Pass | Release Verifier | 2026-12-09 | Local image built from CI release binaries |
| V02 | Phase 1 static | Port parity, previews, and governance checks pass; limitations recorded | `01-static/status.tsv` | Pass except recorded limitations | Port parity, previews, governance pass; `swarm.sh validate` unverified by missing host secrets | Pass | Release Verifier | 2026-12-09 | The validate exception is a host precondition |
| V03 | Phase 2 services | Ten services healthy; one-shot jobs 0; queue/PostgreSQL/quorum pass | `02-services/status.tsv` | All pass | All pass | Pass | Release Verifier | 2026-12-09 | — |
| V04 | Phase 3 data | verify-mini, dedup, 7-day, full-year with five timeframes | `03-data/*` | Expected identities and coverage | 1,440 bars; dedup false; 10,080 bars/5; 527,040 bars/5; zero gaps | Pass | Release Verifier | 2026-12-09 | — |
| V05 | Phase 4 model | v4/v3 stages, fetch, rerun, full-year | `04-model/*` | Succeeded; same rerun; full-year completes | 12 artifacts; rerun `created:false`; full-year 527,040 bars/12 artifacts | Pass | Release Verifier | 2026-12-09 | Full-year diagnostic stage did not OOM |
| V06 | Phase 5 strategy and phase 6 portfolio | 1,440 hold, 7-day entries/exits, ledger invariant | `05-strategy/*`; `06-portfolio/*` | Expected decisions and ledger | 1,440 holds; 77 entries/77 exits; ledger holds within float | Pass | Release Verifier | 2026-12-09 | — |
| V07 | Phase 7 packs and signals | Packs frozen; signal created/fetched/idempotent | `07-packs-signals/*` | Lifecycle completes | Three packs frozen; signal `254bd157…`; rerun `created:false` | Pass | Release Verifier | 2026-12-09 | Signal-mode pack created for the lifecycle |
| V08 | Phase 8 simulation | Partition rule respected; failure recorded | `08-simulation/*` | Simulation created and exercised | 2024 refused correctly; 2022 model failed `model is unreachable`; no simulation | Pass | Release Verifier | 2026-12-09 | Recorded as F3, not a pass |
| V09 | Phase 9 coupled runs | Four mini + promoted pass; full-year outcome recorded; stop applied | `09-runs/summary.tsv` | Expected v4/v5 digests; 29 artifacts; full-year outcome | v4 `7b52e4c9…`, v5 `f018e7df…`, promoted same, 29 artifacts; full-year failed retry budget | Pass | Release Verifier | 2026-12-09 | Failure recorded as F2; later execution stopped |
| V10 | Phase 10 research | Registry read; validate; mismatch recorded | `10-research/*` | 0 runs, 3 baselines; validate pass | 0 runs, 0 baselines; validate four checks pass | Pass | Release Verifier | 2026-12-09 | Baseline mismatch recorded as F4 |
| V11 | Phase 14 report | Report committed; manifest verifies | `docs/reports/2026-12-09/all-runs-verification.md`; `manifest.sha256` | Committed and verify | Report written; manifest 201 files, sha256:`8d156e0d…` | Pass | Release Verifier | 2026-12-09 | Evidence is 152 MB |
| V12 | Stop condition | The report names the failed phase and the unexecuted phases | Report phase table | Explicit stop | Phase 9 stopped; phases 11–13 not run | Pass | Release Verifier | 2026-12-09 | No pass claimed for unexecuted rows |

## Risks and recovery

- The published image digest remains unverified because the registry rejected the
  pull. A reviewer with `read:packages` can repeat phase 0 against
  `sha256:75686be7…`.
- The full-year coupled run is a capacity finding on this 5.6 GiB host; it does
  not invalidate the smaller v4/v5 runs. A larger host can re-run the full-year
  cell.
- The 2022 simulation remains unverified until the model service is stable under
  the same memory pressure.
- The baseline registry expectation (3 model baselines) does not match this
  stack; the report records 0 rather than altering the registry.

## Stop conditions

The run stopped at the full-year coupled-run failure. No later execution phase
was allowed to turn that failure into a pass. Any future run starts from phase 0
with the same evidence layout and a larger host budget if the full-year cell is
required.
