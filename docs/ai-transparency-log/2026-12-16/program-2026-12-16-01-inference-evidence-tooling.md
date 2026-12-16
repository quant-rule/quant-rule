# RVOL Inference and Evidence Tooling — AI Transparency Log

- Date: 2026-12-16 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `PROGRAM-2026-12-16-01` inference/evidence tooling plan
- Claim type: governance tooling; no RVOL outcome or edge claim

## Intent and boundary

Implement the charter's frozen deterministic metrics and inference procedures
without reading candidate outcomes or running the RVOL programme. The pure
module, prepared-observation CLI, deterministic result schema, contract, and
tests are implemented; raw bundle extraction and the frozen 26-cell protocol
artifact remain pending.

## Implemented and verified

| Item | Observed |
|---|---|
| Protocol | 26-cell parser validates Bonferroni correction, 100,000-draw minimum, 15m/1h scope, 4h rejection, horizon/timeframe mapping, and exact corrected z |
| Metrics | Exact `SegmentReturn_{a,b}`, `SegmentRange_{a,b}`, whole-horizon return/range, and zero-ATR/missing-index behavior |
| Inference | Cluster influence SE with `J/(J-1)`, block bootstrap, stratified block randomization, deterministic chunk shuffle, `(1+extreme)/(1+draws)` p-value and `1/100,001` floor |
| Sensitivity/preflight | Non-overlap stride selection, purge boundary/gap test, deterministic one-to-one matching with earliest tie-break, count-only preflight, power/MDE gate |
| CLI/evidence | `improvement model-characterization` validates protocol, accepts prepared observations or `--bundle INSTRUMENT=DIR` published model bundles, gates count/power before outcomes, writes deterministic `characterization.json`; 23 module tests pass |
| Bundle extractor | A/B/C/D/E metrics and matching read only published `readings.csv`; C emits interaction pair observations plus conditional pair contrasts; incomplete/year-crossing windows are purged |
| Development protocol | 2018–2020 complete-ladder `rvol_fast` distribution computed from existing M1 sources (no outcome read); per-instrument cutpoints/tolerance/threshold written to approved `protocol.json` |
| Protocol approval and claims | Human approved protocol 2026-12-16; candidate edition assigned `model:price-core@2026-12-16`; 26 claims `CLM-0209`..`CLM-0234` registered pending in `docs/registry/validation.json` |
| Development quality preflight | Frozen 2018–2020 quality gate found inadmissible instrument-years and no admissible development year for `GOOGLUSUSD`; development run stopped before start; admissible-year amended protocol proposed |

## Learning

- The charter's block randomization resamples whole blocks, so a perfectly paired
  event/control block contrast can be invariant (p = 1); the test records that
  behavior rather than assuming a label-permutation null.
- The frozen 26-cell protocol/claims addendum with per-instrument cutpoints,
  tolerance, and threshold from 2018-2020 development data remains a human-owned
  pre-registration step; the CLI can now consume published model bundles once
  that protocol is frozen, but no real family run is authorized or performed.
- E has an independent 15m fixture test covering the 80-bar horizon and native
  stride; the 4h timeframe is rejected.
- The runner stops at count/power gates before computing outcome fields, which
  keeps the preflight and statistical-power separation explicit.
