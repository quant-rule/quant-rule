# RVOL Characterization Programme Closeout

- Date: 2026-12-16 (UTC)
- Program: `PROGRAM-2026-12-16-01`
- Status: Closed `no_edge` on human review 2026-12-16 (instruction `aproved proceed`)
- Protocol: [`protocol.json`](../../../config/research/PROGRAM-2026-12-16-01/protocol.json)
- Evidence: [`rvol-characterization-development.md`](rvol-characterization-development.md), [`rvol-characterization-development.json`](rvol-characterization-development.json)
- Claim type: programme closeout; no edge claim

## Outcome

The frozen 26-cell RVOL characterization family did not produce a passing
development cell. Twelve outcome-evaluated cells failed the gate and are
retired; fourteen cells stopped at the pre-outcome count/power gate as
`underpowered` and remain unvalidated/pending. No cell is promoted to
`model_confirmation`, no validation partition was opened, and no model or
strategy baseline changed.

## Decisions recorded

- `model:price-core@2026-12-16` remains a candidate edition; the accepted
  baseline `MODEL-2026-12-15-01` and `model:price-core@2026-12-13` are unchanged.
- Retired claims: `RVOL-CHAR-A-ABS`, `RVOL-CHAR-A-RANGE`,
  `RVOL-CHAR-B-RANGE`, `RVOL-CHAR-C-RANGE`, `RVOL-CHAR-D-A-RANGE-1-5`,
  `RVOL-CHAR-D-A-RANGE-6-10`, `RVOL-CHAR-D-A-RANGE-11-20`,
  `RVOL-CHAR-D-A-RANGE-21-40`, `RVOL-CHAR-E-A-ABS`, `RVOL-CHAR-E-B-ABS`,
  `RVOL-CHAR-E-A-RANGE`, `RVOL-CHAR-E-B-RANGE`.
- Underpowered pending claims: the remaining fourteen `CLM-0209`..`CLM-0234`
  cells; they have a recorded no-outcome decision and are not re-registered as
  variants.
- Protocol limitation: the frozen block-resampling controls returned near-0.5
  p-values for evaluated cells; this is recorded with the result and was not
  changed post hoc.
- No validation access, strategy run, portfolio run, or baseline acceptance is
  granted by this closeout.
