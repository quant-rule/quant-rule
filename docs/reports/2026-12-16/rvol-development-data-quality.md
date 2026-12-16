# RVOL Development Data Quality Blocker — 2018–2020

- Date: 2026-12-16 (UTC)
- Status: Blocked pre-run finding; development execution did not start
- Owner: Data Steward / Quant Researcher (sequential pass)
- Scope: `PROGRAM-2026-12-16-01` development partition 2018-01-01..2020-12-31
- Protocol: [`protocol.json`](../../../config/research/PROGRAM-2026-12-16-01/protocol.json)
- Proposed amendment: [`protocol.amended.proposed.json`](../../../config/research/PROGRAM-2026-12-16-01/protocol.amended.proposed.json)
- Claim type: data-quality record; no outcome or edge claim

## 1. Finding

Before starting the approved development run, the frozen Data Lifecycle volume
and flat-candle gate was applied to the eight-instrument 2018–2020 development
sources. Several instrument-years fail the gate:

| Instrument | 2018 | 2019 | 2020 | Admissible development years |
|---|---:|---:|---:|---|
| `EURUSD` | pass | pass | pass (ratio 9.08) | 2018, 2019, 2020 |
| `XAUUSD` | pass | pass | pass | 2018, 2019, 2020 |
| `XAGUSD` | fail: flat 12.04% | fail: flat 7.12% | pass | 2020 |
| `ESANDP500` | pass (flat 4.81%) | fail: flat 5.51% | fail: median ratio 11.71 | 2018 |
| `AAPLUSUSD` | fail: median ratio 16.00 | pass | pass | 2019, 2020 |
| `GOOGLUSUSD` | fail: ratio 17.76 | fail: ratio 10.78 | fail: ratio 11,355.93 | none |
| `NVDAUSUSD` | pass | pass | fail: ratio 10,369.58 | 2018, 2019 |
| `TSLAUSUSD` | pass | pass | fail: ratio 11,975.37 | 2018, 2019 |

All zero-volume counts in these cells are zero; failures are flat-candle
fraction (>5%) or monthly median volume range (>10x). The gate is the same
frozen rule used for the 2023 confirmation screen; it was not changed after
seeing a result.

## 2. Impact

The approved protocol's cut points, matching tolerance, and C threshold were
computed from all 2018–2020 bars without first excluding instrument-years that
fail the frozen data-quality gate. Under the project's Data Lifecycle rule, an
instrument-year failing volume stability is excluded before outcomes, and its
readings should not define frozen parameters.

`GOOGLUSUSD` has no admissible 2018–2020 development year under the frozen gate.
The remaining seven instruments have at least one admissible development year;
the target range 5–10 remains met without `GOOGLUSUSD` only if the human
approves that exclusion for the RVOL family.

No RVOL outcome was read and no development run started.

## 3. Proposed amended development parameters

Recomputed on admissible instrument-years only (complete 15m/1h ladder bars;
`rvol_fast = V_t / mean(V_{t-4..t})`):

| Instrument | TF | q20 | q40 | q60 | q80 | δ = 0.1(q80−q20) | C threshold (1h) |
|---|---|---:|---:|---:|---:|---:|---:|
| `EURUSD` | 15m | 0.785054 | 0.918371 | 1.035486 | 1.202942 | 0.041789 | — |
| `EURUSD` | 1h | 0.661268 | 0.880690 | 1.073868 | 1.349347 | 0.068808 | 1.765473 |
| `XAUUSD` | 15m | 0.726172 | 0.893386 | 1.053142 | 1.272792 | 0.054662 | — |
| `XAUUSD` | 1h | 0.635305 | 0.853102 | 1.081799 | 1.400672 | 0.076537 | 1.738268 |
| `XAGUSD` | 15m | 0.625770 | 0.837889 | 1.036555 | 1.346892 | 0.072112 | — |
| `XAGUSD` | 1h | 0.527253 | 0.791170 | 1.061332 | 1.495180 | 0.096793 | 1.855075 |
| `ESANDP500` | 15m | 0.725290 | 0.878471 | 1.028186 | 1.231844 | 0.050655 | — |
| `ESANDP500` | 1h | 0.612453 | 0.839244 | 1.050089 | 1.372049 | 0.075960 | 1.885266 |
| `AAPLUSUSD` | 15m | 0.853639 | 0.935077 | 1.014930 | 1.135870 | 0.028223 | — |
| `AAPLUSUSD` | 1h | 0.775586 | 0.903765 | 1.055983 | 1.218876 | 0.044329 | 1.672939 |
| `NVDAUSUSD` | 15m | 0.849127 | 0.935675 | 1.016269 | 1.134745 | 0.028562 | — |
| `NVDAUSUSD` | 1h | 0.786017 | 0.901397 | 1.036018 | 1.231697 | 0.044568 | 1.679390 |
| `TSLAUSUSD` | 15m | 0.776875 | 0.898780 | 1.021976 | 1.209505 | 0.043263 | — |
| `TSLAUSUSD` | 1h | 0.714377 | 0.860846 | 1.044340 | 1.273707 | 0.055933 | 1.744841 |

`GOOGLUSUSD` has no admissible development parameters and is proposed excluded
from the RVOL characterization family. A different exclusion or pooled rule
requires a separate human decision and is not invented here.

## 4. Required decision

1. Approve the amended development-derived parameters and `GOOGLUSUSD` exclusion,
   or direct a different pre-registered rule (for example a different development
   year set or a new quality-threshold decision).
2. Approve the development execution protocol after the amended parameters are
   frozen; no development or confirmation run starts before that approval.

The approved `protocol.json` and the 26 registered pending claims are not
silently edited by this report; the amended values are proposed separately in
[`protocol.amended.proposed.json`](../../../config/research/PROGRAM-2026-12-16-01/protocol.amended.proposed.json).
