# RVOL Characterization Protocol

- Date: 2026-12-16 (UTC)
- Status: Amended protocol approved 2026-12-16; development run completed with no candidate and closed `no_edge` on human review; candidate edition `model:price-core@2026-12-16`; 12 claims retired and 14 remain pending as underpowered
- Program: `PROGRAM-2026-12-16-01` (charter Revision 2 approved as research specification)
- Protocol: [`protocol.json`](../../../config/research/PROGRAM-2026-12-16-01/protocol.json)
- Claims: [`claims.json`](../../../config/research/PROGRAM-2026-12-16-01/claims.json)
- Tooling: [`inference-evidence-tooling.md`](inference-evidence-tooling.md)
- Claim type: pre-registration proposal; no outcome or edge claim

## 1. Boundary

This proposal freezes the 26-cell protocol parameters that may be derived from
the 2018–2020 development reading distribution **before any RVOL outcome is
read**. It computes `rvol_fast = V_t / mean(V_{t-4..t})` on complete 15m and 1h
bars built from the existing M1 sources with the data engine ladder; it does not
compute forward returns, event outcomes, or any cell result.

On 2026-12-16 the human approved the protocol with instruction
`aproved proceed`; the candidate edition is assigned as
`model:price-core@2026-12-16` for this characterization only, and the 26 claims
are registered as `CLM-0209`..`CLM-0234` in `docs/registry/validation.json`
with pending evaluation and no acceptance or trust grade. The accepted baseline
`model:price-core@2026-12-13` and `MODEL-2026-12-15-01` are unchanged.

## 2. Development sources

The development window is 2018-01-01..2020-12-31 UTC. The existing raw files are
the same sources screened for 2023 admission; full-file SHA-256 values are in
[`rvol-data-lifecycle-screening.md`](../../reports/2026-12-16/rvol-data-lifecycle-screening.md).
Bars were built with `quantrule-data` `LadderWriter` (complete M15/H1 bars only)
from the approved eight-instrument universe: `EURUSD`, `XAUUSD`, `XAGUSD`,
`ESANDP500`, `AAPLUSUSD`, `GOOGLUSUSD`, `NVDAUSUSD`, `TSLAUSUSD`.

No 2023+ data and no forward outcome was used.

## 3. Frozen development parameter rules

| Parameter | Rule | Applies to |
|---|---|---|
| Value-group cut points | 20th, 40th, 60th, 80th percentiles of valid `rvol_fast` per instrument and timeframe | A, D-A, E-A |
| Matching tolerance `δ` | `0.1 × (q80 − q20)` of valid `rvol_fast` per instrument and timeframe | B, C, D-B, E-B |
| C high/low threshold | Median of valid `rvol_fast ≥ 1.5` readings per instrument on 1h | C |
| Variance assumption | Conservative pre-outcome bound `sigma = 1.0 ATR`, `design_effect = 1.0` (no outcome variance read) | Power/MDE gate |
| Draws / seed | 100,000 draws; seed `20261216`; domain seeds +1 and +2 | All controls |
| Correction | Bonferroni over 26 cells, alpha `0.05/26` | Family |

The `rvol_fast` distributions are available per instrument/timeframe; the
protocol records them in `cutpoints_by_instrument`, `tolerance_by_instrument`,
and `threshold_by_instrument` so extraction never substitutes a bundle label or
a global value for an instrument.

## 4. Proposed 26 cells

| Group | Cells | Metric / minimum effect |
|---|---|---|
| A | `RVOL-CHAR-A-ABS`, `RVOL-CHAR-A-RANGE` | `abs_return_atr` / 0.05; `range_atr` / 0.10 |
| B | `RVOL-CHAR-B-ABS`, `RVOL-CHAR-B-RANGE` | same, matched non-event |
| C | `RVOL-CHAR-C-ABS`, `RVOL-CHAR-C-RANGE` | `interaction_delta` on `rvol`, interaction with conditional pair contrasts |
| D | 16 cells `RVOL-CHAR-D-{A,B}-{ABS,RANGE}-{1-5,6-10,11-20,21-40}` | `segment_return_atr` / 0.02; `segment_range_atr` / 0.05 |
| E | 4 cells `RVOL-CHAR-E-{A,B}-{ABS,RANGE}` | 15m native 80-bar (20h) horizon; same A/B minimum effects |

## 5. Validation and limitations

- `qr-governance improvement model-characterization --protocol protocol.json --observations <empty>` validates the 26 cells and reports every cell `underpowered` without computing an outcome effect. This is a schema smoke check, not a run.
- The development cut points use complete ladder bars from the existing raw M1 sources; the raw files are external and not admitted into the catalog for 2018–2020 by this proposal.
- The conservative variance bound is not an empirical development variance; the human may replace it with a recorded development variance source before freezing.
- The 26 claims are registered as pending (`not_accepted`, no trust grade) and are not accepted evidence. Registration does not create an outcome or an edge claim.

## 6. Development quality blocker

The pre-run 2018–2020 quality check found instrument-year exclusions under the
frozen volume/flat gate, including no admissible development year for
`GOOGLUSUSD`. The human approved the admissible-year amendment on 2026-12-16; the amended
parameters and `GOOGLUSUSD` exclusion are now in
[`protocol.json`](../../../config/research/PROGRAM-2026-12-16-01/protocol.json).
The evidence is in
[`rvol-development-data-quality.md`](../../reports/2026-12-16/rvol-development-data-quality.md).
No development outcome has been read yet.

## 7. Human gates before execution

1. Approve a model-tier execution protocol and development cell run; no research execution is authorized by this protocol alone.
2. Do not open `model_confirmation` or any validation access without a separate one-shot human approval after a development candidate passes the development gate.
3. Any change to cut points, tolerance, threshold, variance bound, cells, or candidate edition requires a new protocol approval; a failed claim is retired, not re-registered as a variant.


## 8. Development result

The development run completed on 2026-12-16 using the approved protocol and 14
admissible 2018–2020 year-slice model bundles. No cell passed: 12 cells failed
the outcome gate and 14 cells stopped as underpowered before outcome evaluation.
The result is recorded in
[`rvol-characterization-development.md`](../../reports/2026-12-16/rvol-characterization-development.md)
and the machine evidence is
[`rvol-characterization-development.json`](../../reports/2026-12-16/rvol-characterization-development.json).
No `model_confirmation` validation access was opened and no baseline changed.


## 9. Closeout

On 2026-12-16 the human reviewed the development result and approved the
`no_edge` closeout of `PROGRAM-2026-12-16-01`: the 12 failed development claims
are retired in `docs/registry/validation.json`, and the 14 underpowered claims
remain unvalidated and pending without outcome evaluation. No
`model_confirmation` validation access is opened and no baseline changes. See
[`rvol-characterization-closeout.md`](../../reports/2026-12-16/rvol-characterization-closeout.md).
