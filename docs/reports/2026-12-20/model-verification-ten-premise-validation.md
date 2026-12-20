# ELPM Verification and Ten-Premise Campaign — Quant Validator Record

- Date: 2026-12-20 (UTC)
- Status: Sequential same-agent Quant Validator pass (not independent review)
- Scope: ELPM production-integration re-verification and `PROGRAM-2026-12-20-01`
- Plan: [`elpm-verification-and-ten-premises.md`](../../execution-plans/2026-12-20/elpm-verification-and-ten-premises.md)
- Campaign evidence: [`model-verification-premise-campaign.md`](model-verification-premise-campaign.md)
- ELPM record: [`elpm-production-reverification.md`](elpm-production-reverification.md)
- Claim type: Behaviour Claim; verification only, no claim or baseline acceptance

## 1. Boundary and non-claims

This record verifies that the approved ELPM production integration remains
correctly implemented in the current worktree, that ten new-typed model
premises were pre-registered and evaluated once on `model_dev`, and that no
claim was accepted, no baseline changed, no validation/confirmation data was
opened, and ELPM remains diagnostic-only with `ELPM-CPR-001` Record B
incomplete. It is a sequential same-agent pass; no independent agent or
external human reviewer was available.

## 2. Reproduction checks

| Check | Command / evidence | Observed |
|---|---|---|
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Focused tests | `cargo test -q -p quantrule-governance registry`; model/app/model-service/gateway/shell suites | all passed; 0 failed (DB/benchmark ignored by design) |
| Full gate | `tools/gate.sh` | `gate passed: full` with local worktree `target/gate`; fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance, web check/test/build passed |
| Browser rendering | `cd apps/web && bunx playwright test --project=chromium e2e/programme.e2e.ts` | 4 passed including ELPM report/unavailable bars |
| Programme manifest | `qr-governance research program --program config/research/PROGRAM-2026-12-20-01/program.json --check` | `ok PROGRAM-2026-12-20-01 cells=10 primary=10 phase=dev retired` |
| Campaign outputs | `docs/reports/2026-12-20/model-verification-results/CELL-01`..`CELL-10` and `cell-results.json` | ten raw `claim.json`/`claim.md` pairs; all ten `campaign_verdict: fail`; all `retired_no_edge`; `CELL-04` nominal `verdict: pass`, campaign `fail` |
| Determinism | rerun `CELL-04` into a second directory; compare `claim.json`/`claim.md` | byte-identical; `claim.json` SHA-256 `035defe7bd50a52a1d001c1de2891a9217217c124b9f51892797dbccc5cae3b2` |
| ELPM artifact | BTCUSDT-2018 production artifact rerun; compare four files | `readings.csv`, `events.csv`, `provenance.json`, `distribution.ndjson` byte-identical; readings SHA-256 `1c8b37638dfbd070cb2911a9999b268baad0e193f8806399584ce1bf4c9c6f87` |
| Boundary | `git status --short` and commit diff; no changes to `docs/improvement/baselines.md`, registry acceptance, or model code | research/charter/report/log/changelog docs, `config/research/PROGRAM-2026-12-20-01/`, and four refreshed Playwright visual baselines for the prior merged ELPM Programme/Help layout only |

## 3. Artifact and invariant verification

- All ten cells have `n >= 200` and clusters >= 20; the cumulative Bonferroni
  correction over 897 opportunities (`alpha = 0.05/897 =
  0.00005574136008918618`) was applied in evaluator bounds and campaign
  verdicts.
- `CELL-04` (`signal.volatility_asymmetry_high`, `abs_return_atr`) has effect
  `+0.2408 ATR`, nominal LCB `+0.0023`, corrected LCB `-0.2496`, and random
  control p `0.005351`; it is a nominal-pass/campaign-fail and is retired. No
  cell is a candidate.
- ELPM real-data artifacts show available rows and 59 unavailable rows per
  instrument-year, zero partial coverage on the five-year cohort, fixed
  95-column readings header, separate canonical distribution, and recorded
  grid hash/scales/lookbacks. Existing 15-line outputs and accepted baseline
  are unchanged per the full test gate and the source diff.
- The ten claims are new-typed against the prior closed programmes and reuse no
  retired claim as a variant; `signal.tsi_cross` tests a magnitude claim
  distinct from its pending direction construct claim.

## 4. Residual risks and limitations

- Independent review was not available; this is a disclosed sequential
  same-agent validation pass, not independent review.
- The campaign reuses `model_dev` evaluation bundles with 0 bps costs, 20-bar
  horizon, two instruments, and five instrument-years; forward windows overlap
  and cluster correction is applied, but the results are exploratory only, not
  a strategy or portfolio claim.
- ELPM raw real-data artifacts remain local under
  `/home/zantgo/quant-rule-data/tmp/elpm-premise-2026-12-20/` and are not
  committed evidence; only hashes and counts are recorded.
- No live gateway/service stack or external network run was performed; service
  and client checks use the deterministic test harness.
