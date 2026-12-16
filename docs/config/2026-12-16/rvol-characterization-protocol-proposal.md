# RVOL Characterization Protocol Proposal

- Date: 2026-12-16 (UTC)
- Status: Proposed; awaits human approval, candidate model edition assignment, and stable claim registration
- Program: `PROGRAM-2026-12-16-01` (charter Revision 2 approved as research specification)
- Protocol: [`protocol.proposed.json`](../../../config/research/PROGRAM-2026-12-16-01/protocol.proposed.json)
- Claims: [`claims.proposed.json`](../../../config/research/PROGRAM-2026-12-16-01/claims.proposed.json)
- Tooling: [`inference-evidence-tooling.md`](inference-evidence-tooling.md)
- Claim type: pre-registration proposal; no outcome or edge claim

## 1. Boundary

This proposal freezes the 26-cell protocol parameters that may be derived from
the 2018–2020 development reading distribution **before any RVOL outcome is
read**. It computes `rvol_fast = V_t / mean(V_{t-4..t})` on complete 15m and 1h
bars built from the existing M1 sources with the data engine ladder; it does not
compute forward returns, event outcomes, or any cell result.

The candidate model edition `model:price-core@<freeze-date>` is **not assigned**
by this document. The human assigns that identity and stable `CLM-` claim ids
before any run; the JSON files use explicit `PENDING-` claim ids and status
`proposed_pending_human_approval`.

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
| C | `RVOL-CHAR-C-ABS`, `RVOL-CHAR-C-RANGE` | same, interaction with conditional pair contrasts |
| D | 16 cells `RVOL-CHAR-D-{A,B}-{ABS,RANGE}-{1-5,6-10,11-20,21-40}` | `segment_return_atr` / 0.02; `segment_range_atr` / 0.05 |
| E | 4 cells `RVOL-CHAR-E-{A,B}-{ABS,RANGE}` | 15m native 80-bar (20h) horizon; same A/B minimum effects |

## 5. Validation and limitations

- `qr-governance improvement model-characterization --protocol protocol.proposed.json --observations <empty>` validates the 26 cells and reports every cell `underpowered` without computing an outcome effect. This is a schema smoke check, not a run.
- The development cut points use complete ladder bars from the existing raw M1 sources; the raw files are external and not admitted into the catalog for 2018–2020 by this proposal.
- The conservative variance bound is not an empirical development variance; the human may replace it with a recorded development variance source before freezing.
- No claim is registered in `docs/registry/validation.json` yet. Stable claim ids and the candidate model edition require separate human approval; the current proposed `PENDING-` ids are placeholders and are not executable evidence.

## 6. Human gates before execution

1. Assign the candidate model edition identity `model:price-core@<freeze-date>`.
2. Approve or amend the development-derived cut points, tolerance, threshold, and variance bound.
3. Register the 26 claims with stable `CLM-` ids and pending/accepted policy.
4. Approve a model-tier execution protocol on development or confirmation data; no validation access is granted here.
