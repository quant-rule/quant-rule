# Residual Model-Feature Phase 0 Diagnosis — 2026-12-31

- Date: 2026-12-31 (UTC)
- Status: Complete; no candidate; stop at `no_edge` for these premises
- Owner: Quant Researcher / Quant Developer / sequential same-agent Quant Validator pass (not independent)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md)
- Contract: [`decision-layers.md`](../../architecture/decision-layers.md), [`run-contract.md`](../../workflows/run-contract.md)
- Evidence location: `/home/zantgo/quant-rule-data/tmp/phase0-2027-01-05/` (local research artifacts)
- Claim type: Behaviour Claim; exploratory model-information diagnosis, no edge claim

## 1. Purpose and boundary

Screen the remaining untested model features on `model_dev` after the
`model:price-core@2027-01-05` / registry `2027-01-04.1` audit remediation and
the prior balance-price and phase-0 campaigns closed with no candidate. The
screen covers the new volume-profile/Fibonacci event families and the new
volume-profile/Fibonacci state readings. It is read-only with respect to the
model, reads only `model_dev`, opens no validation, confirmation, strategy, or
portfolio partition, accepts no claim, and changes no baseline.

## 2. Inputs and method

| Field | Value |
|---|---|
| Model / registry | `model:price-core@2027-01-05` / `2027-01-04.1` |
| Model config SHA-256 | `95cbd5139903c42eb382bac34467d1a7e0780076f4db8cd25a7f13054b83298a` |
| Partition / timeframe | `model_dev` 2018-01-01..2020-12-31 / 1h |
| Cohort | BTCUSDT 2018–2020; EURUSD 2018–2019 (five fresh evaluation bundles) |
| Bundle readings / events rows | 8,690/102,010; 8,728/104,296; 8,760/102,337; 6,142/70,087; 6,074/69,784 |
| Source SHA-256 | BTCUSDT `46af1a54…c1b1`; EURUSD `52dd8d16…fd50` |
| Outcome | 20-bar barrier 1 ATR target / 1 ATR stop; forward `range_atr` for magnitude screens |
| Costs / seed | 0 bps / 0 |
| Cumulative search ledger | 907 prior opportunities + 43 new exploratory tests = 950; alpha `0.05 / 950 = 0.000052631578947368424` |
| Directories | `phase0-2027-01-05/eval/`, `phase0-2027-01-05/diag-readings/`, `phase0-current/diag/` |

The event screen evaluated the 12 new event codes `180..191` as directional
event predictions and as event-vs-non-event `range_atr` magnitude claims, plus
the 14 existing pending claim definitions `CLM-0451`..`CLM-0464` under the
cumulative ledger. The reading screen evaluated seven new reading states as
`range_atr` magnitude claims (`profile_concentration`, `naked_poc_count`,
`fib_position`, `fib_confluence_distance_atr`, `fib_leg_age_bars`,
`fib_nearest_atr`, `fib_confluence_count`) and two volume-profile states as
direction claims (`composite_poc_distance_atr`, `session_profile_poc_distance_atr`).

## 3. Event-screen result

All 12 new event direction/magnitude screens and all 14 existing pending claim
definitions failed. No event shows event-timed information after the declared
correction.

| Screen | Cell count | Result |
|---|---:|---|
| New event directional predictions (`180..191`, 8 nonzero-direction events plus `fib_direction`) | 8 | 0 pass; all grade C/D; every nominal LCB negative or controls fail; back-lag lift runs against event timing (e.g. `signal.fib_reaction` +0.39% lift / -1.81% LCB / +4.27% back-lag) |
| New event magnitude `range_atr` vs matched non-event | 12 | 0 pass; all `campaign_verdict=fail` after correction; best nominal `level.profile_lvn_test` +0.102 ATR with LCB -0.064 / corrected LCB -0.241 |
| Existing pending claims `CLM-0451`..`CLM-0464` | 14 | 0 pass; 10 evaluated fail; 4 (`CLM-0458`, `CLM-0460`..`-0462`) fail validation because target `CLM-0189` is legacy, not direction |
| Event claims with event-subject context definitions | 5 | `CLM-0452`..`-0455`, `-0457` produce one identical `poc_distance_atr >= 1` result (`n=114`, effect -0.0717), not an event-specific test; no pass |

## 4. Reading-screen result

All nine new reading-state cells failed the corrected screen.

| Cell | Reading / claim | n | Clusters | Effect | 95% LCB | Corrected LCB | Random p | Verdict |
|---|---|---:|---:|---:|---:|---:|---:|---|
| `R-01-concentration-range` | `profile_concentration` / magnitude `range_atr` decrease | 33,006 | 214 | +0.188 ATR | -0.079 | -0.363 | 0.930 | fail; retired |
| `R-02-naked-poc-range` | `naked_poc_count` / magnitude `range_atr` increase | 33,337 | 217 | -0.093 ATR | -0.372 | -0.668 | 0.755 | fail; retired |
| `R-03-fib-position-range` | `fib_position` / magnitude `range_atr` increase | 25,190 | 239 | +0.057 ATR | -0.136 | -0.341 | 0.267 | fail; retired |
| `R-04-fib-confluence-distance-range` | `fib_confluence_distance_atr` / magnitude `range_atr` increase | 20,553 | 257 | -0.106 ATR | -0.250 | -0.402 | 0.948 | fail; retired |
| `R-05-fib-leg-age-range` | `fib_leg_age_bars` / magnitude `range_atr` decrease | 33,142 | 217 | +0.017 ATR | -0.108 | -0.242 | 0.615 | fail; retired |
| `R-06-fib-nearest-range` | `fib_nearest_atr` / magnitude `range_atr` increase | 25,190 | 239 | -0.084 ATR | -0.245 | -0.415 | 0.863 | fail; retired |
| `R-07-fib-confluence-count-range` | `fib_confluence_count` / magnitude `range_atr` increase | 20,553 | 257 | +0.139 ATR | -0.087 | -0.328 | 0.091 | fail; retired |
| `R-08-composite-poc-direction` | `composite_poc_distance_atr` / direction `barrier_net` | 10,873 | 153 | +1.48% lift | -1.96% | — | nominal 0.069; shuffle 0.0089; back-lag +10.95% | fail (grade C); retired |
| `R-09-session-poc-direction` | `session_profile_poc_distance_atr` / direction `barrier_net` | 10,922 | 155 | -0.21% lift | -3.73% | — | fail (grade D) | fail; retired |

`R-01` is the only cell with a positive nominal effect, but its random
control p-value is 0.930, its corrected lower bound is negative, and only one
instrument is positive. `R-07` has two positive instruments but a negative
nominal lower bound. Neither is a candidate. `R-08` is another persistent
state: its back-lag lift (+10.95%) is far larger than its event-timed lift.

## 5. Disposition and route

| Field | Value |
|---|---|
| Phase 0 outcome | `information_missing` for the tested residual features |
| Candidate | none |
| Validation / confirmation access | none |
| Baseline / claim acceptance | none |
| Stop reason | No cell passed; iteration cap was one evaluator pass; no post-hoc retuning |
| Next route | Stop the residual-feature search; a new premise requires a new Model Change / Model Research charter and new measurements, not a variant of these cells |

The volume-profile and Fibonacci event families and the tested state readings
do not provide an event-timed or monotone forward-information candidate on the
five `model_dev` instrument-years. The remaining candidate paths in
[`model-research.md`](../../workflows/model-research.md) §4.5 (for example a new
candle-based order-flow imbalance/illiquidity measurement or a larger
cross-asset panel premise) require a new charter and, for a new measurement, a
new [Model Change](../../workflows/model-change.md) edition before any run.

## 6. Limitations

- Two instruments, five instrument-years, one timeframe, one horizon, and zero
  cost; no execution, position sizing, or P&L; this is an exploratory
  model-information screen, not a strategy or edge claim.
- Forward windows overlap; the evaluator clusters entries by horizon-gapped
  bars and applies the cumulative 950-opportunity correction.
- The registered context definitions `CLM-0452`..`-0455`, `-0457` are not valid
  event-context tests as registered; they were recorded as failed and are not
  reused.
- The review is a sequential same-agent pass, not independent Quant Validator
  review; no validation, confirmation, strategy, or portfolio partition was
  opened.
