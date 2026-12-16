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
| CLI/evidence | `improvement model-characterization` validates protocol, gates count/power before outcomes, writes deterministic `characterization.json`; 16 module tests pass including repeat-run byte equality |

## Learning

- The charter's block randomization resamples whole blocks, so a perfectly paired
  event/control block contrast can be invariant (p = 1); the test records that
  behavior rather than assuming a label-permutation null.
- Raw model-bundle extraction and the frozen 26-cell claims addendum remain open;
  the CLI runs only on prepared observations and makes no family execution claim.
- The runner stops at count/power gates before computing outcome fields, which
  keeps the preflight and statistical-power separation explicit.
