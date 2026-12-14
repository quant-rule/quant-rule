# Phase 0 Model-Information Diagnosis — AI Transparency Log

- Date: 2026-12-14 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/reports/2026-12-14/model-information-diagnosis.md`
- Claim type: Behaviour Claim; model-information diagnosis, no edge claim

## Intent and boundary

The human approved the Phase 0 scope: a read-only diagnosis of whether the
current `price-core` model families contain forward information on `model_dev`.
The diagnosis used 1h bars for BTCUSD, XAUUSD, EURUSD, and ESANDP500 over
2018-01-01..2020-12-31, with a 20-bar barrier, 2 ATR target, 1 ATR stop, zero
cost, and no strategy P&L.

It did not open `model_validation`, submit a pipeline run, change the model,
change an event definition, accept a baseline, or claim an edge. The proposed
model-amplification charter remains `Proposed` and is now explicitly blocked
by the data gate.

## Method and evidence

- The retired shell `report model` command is unavailable. A temporary untracked
  example called the existing, tested `AppService::run_model_report` use case to
  write 12 model bundles (4 instruments × 3 years), one per instrument-year.
- The bundles contain 63,614 hourly bars and 347,549 signal-event records
  (334,502 directional). The registry has 154 active events; 69 are signal-role
  and were tested. The remaining 85 context/diagnostic events were not treated
  as directional entries.
- The existing `qr-governance improvement model-prediction` evaluator scored 22
  taxonomies and six broad families with direction-matched bases, 1,000 random
  draws, 1,000 shuffle draws, a 20-bar back-lag, and a Bonferroni correction.
  Seven registered context gates and a no-BTC sensitivity run were added.
- XAUUSD 2018 was rerun to a separate output; `readings.csv`, `events.csv`,
  `prediction.csv`, `levels.csv`, and `legs.csv` were byte-identical. The
  readings SHA-256 is recorded in the report.
- The source SHA-256 values, model config SHA-256, config hash, and command shape
  are in the report.

## Result

- **Data gate failed.** BTCUSD 1h coverage is 60.7%, 78.3%, and 88.8% of the
  24×7 hours for 2018–2020; the documented Dukascopy full 15m coverage is
  64.5%, 85.8%, and 92.3%, below the 95% dense-source gate. ESANDP500 has no
  declared session calendar and its 1h bar count is 2,105, 2,081, and 4,327, a
  2.1× jump in 2020.
- **Available-data lift is flat.** No family passes the information gate.
  `trend` and `volume` have small positive lower bounds but 12/13 overlap
  clusters. `volume_profile` is the only taxonomy with a positive LCB and both
  controls below the corrected alpha, but its back-lag lift (+7.07%) is larger
  than its own lift (+2.14%), so the event timing adds no information beyond a
  persistent state.
- **No context rescue.** The largest context-gate increment is +0.49%, below the
  1% minimum; every gate has a negative LCB.
- **No-BTC sensitivity.** Removing BTCUSD leaves the family lifts flat
  (+0.03% to +0.70%), so the result is not only the BTC gap; ESANDP500 and the
  XAUUSD/EURUSD years still limit the conclusion.

## Learning

- Data admissibility is the first Phase 0 result. A flat lift on incomplete data
  is not evidence that the model has no information; it is evidence that the
  question cannot be answered yet.
- Dense signal events collapse into one overlap cluster per instrument-year. The
  event families are state-like, not sparse entry rules; the all-signal aggregate
  fires on 85.3% of bars. A strategy cannot treat the event set as an entry rule.
- A positive lift and controls are not enough. `volume_profile` passes the
  nominal lift and both controls but fails the back-lag control; the timing
  claim is not supported.
- The model-report use case is still reachable after the shell command was
  retired, but only through Rust. The temporary harness was necessary and was
  removed before the commit; no product code changed.
- The review is a sequential same-agent pass, not an independent Quant Validator
  record. No baseline or edge is claimed.
