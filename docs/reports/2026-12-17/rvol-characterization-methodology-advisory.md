# RVOL Characterization — Methodological Advisory

- Date: 2026-12-17 (UTC)
- Status: Append-only methodology advisory; historical evidence and claims are not rewritten
- Claim type: evidence qualification; no change to any model, strategy, or edge claim
- Programme: `PROGRAM-2026-12-16-01` (`model:price-core@2026-12-16`, closed `no_edge` on 2026-12-16)
- Source diagnosis: `ASSESS-2026-12-16-01` (`docs/assessments/2026-12-16/diagnosis/ASSESS-2026-12-16-01.md`)
- Audit: [`AUD-2026-12-16-01..09`](../../audits/2026-12-16/rvol-evaluator-audit.md)
- Remediation plan: [`rvol-evaluator-remediation.md`](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md)
- V2 evaluator validation: [`rvol-evaluator-v2-validation.md`](../2026-12-16/rvol-evaluator-v2-validation.md)

## 1. Purpose and status

This advisory preserves the 26-cell RVOL development artifacts and the
2026-12-16 `no_edge` closeout as historical records, while recording the
methodological qualification identified by `ASSESS-2026-12-16-01` and confirmed
by the evaluator audit. It does not edit the frozen reports/JSON, reopen claim
decisions, or turn any failed or underpowered cell into a passing claim.

The `no_edge` closeout remains the recorded programme decision under the
protocol that was run. It is not evidence that relative volume contains no
useful information, because the frozen evaluator's acceptance gate was not a
sound implementation of the charter.

## 2. What the development evidence does and does not establish

The 2026-12-16 development run recorded 12 failed cells, 14 underpowered cells,
and 0 passing cells. The audit confirmed that:

- the randomization test resampled blocks with their positive/negative labels
  and sums intact, so it reproduced the observed effect rather than constructing
  a null distribution; p-values near 0.5 are a property of that procedure;
- horizon-length blocks were treated as independent although adjacent forward
  windows overlap, and only one non-overlap offset was examined;
- preflight and MDE used pooled counts across strata and fixed variance/design
  assumptions, not the charter's per-instrument-year minima and design-specific
  power; for example B-RANGE reported 2,549 matched pairs across 14 admissible
  year-slices while the charter's 200-per-cell minimum requires at least 2,800;
- Experiment A discarded groups 1–3 and had no five-group monotonicity gate;
- matched-pair extraction copied the event's bar and block to the control;
- timestamp cadence/gaps were not checked, and additional defects affected
  singleton-stratum variance, cohort enforcement, and non-overlap counting.

Therefore the 12 reported `fail` cells are **not confirmatory negative
evidence** that no effect exists under a sound protocol; some were evaluated
despite failing required per-cell gates. The 14 `underpowered` cells were never
evaluated on outcomes and remain unevaluated. The 12 retired and 14 pending
registry dispositions remain the historical programme record and are not
changed by this advisory; any later disposition change belongs to the owning
model-research workflow with human approval.

## 3. Hypothesis-generating 15-minute association

The 15-minute Experiment E extreme-group result remains the most interesting
development observation, but it is hypothesis-generating only:

| Measurement | Observed effect | Corrected LCB | Non-overlap LCB |
|---|---:|---:|---:|
| Absolute return ATR (`abs_return_atr`) | +0.7691 | +0.6478 | +0.0773 |
| Forward range ATR (`range_atr`) | +1.4728 | +1.3319 | +0.5255 |

Its associated randomization p-values (approximately 0.496–0.498) are not valid
evidence under the defective null; the experiment also lacked the required
five-group monotonicity and per-instrument/year replication, and a plausible
intraday-seasonality/volatility context confound was not controlled. These
numbers do not establish a baseline, a directional rule, or a tradable edge.

The accepted baseline `MODEL-2026-12-15-01` and
`model:price-core@2026-12-13` are unchanged. The two accepted magnitude claims
remain limited grade-B magnitude evidence under their existing validation
limitations, not directional claims or proof of an edge. This advisory does not
invalidate the accepted baseline (which was not produced by this RVOL
evaluator), and it does not upgrade any RVOL claim.

## 4. Remediation and boundary

The separate v2 evaluator implements corrected null/dependence/gate/extraction
logic with synthetic calibration and is recorded in
[`rvol-evaluator-v2-validation.md`](../2026-12-16/rvol-evaluator-v2-validation.md).
V2 does not retroactively evaluate or normalize the old 26-cell results; a new
protocol, variance/power assumptions, and research charter require separate
human approval.

No new indicator, formula change, re-run of the failed RVOL event-follow rule,
POC/context re-run, or opening of the 2023 `model_confirmation` partition is
authorized by this advisory. The next research step is a separately approved,
narrowly scoped hypothesis after the v2 evaluator is verified; any decision to
revisit RVOL or pursue absorption remains with the human.
