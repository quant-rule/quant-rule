# RVOL Characterization Development Run — AI Transparency Log

- Date: 2026-12-16 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `PROGRAM-2026-12-16-01` development execution after approved amended protocol
- Claim type: development result; no edge, baseline, or validation claim

## Intent and boundary

The human approved the amended admissible-year protocol and development run.
The agent uploaded 14 admissible 2018–2020 year-slice datasets into profile
`rvol-development-2026-12-16`, ran the model stage service with a 15m/1h model
ladder config, extracted observations from published `readings.csv` files, and
executed the frozen 26-cell protocol at 100,000 draws. No `model_confirmation`
data or validation partition was read; no baseline was changed.

## Implemented and verified

| Item | Observed |
|---|---|
| Dataset admission | 14 year-slice datasets uploaded; data versions, candle counts, and coverage recorded |
| Model stage | 14 stage model runs with config `cfg_1906f4bbf50a`; readings hashes matched copied blobs; model service image `917b9a34…` |
| Tooling fix | Extractor treats unavailable ATR/rvol readings as missing rather than crashing; per-instrument tolerance maps used; block bootstrap/randomization/shuffle optimized to run the real family |
| Result | No cell passes: 12 outcome-evaluated cells fail, 14 cells stop as `underpowered` at count/power gate; no effect fields are emitted for underpowered cells |
| Evidence | `docs/reports/2026-12-16/rvol-characterization-development.{md,json}` and `config/research/PROGRAM-2026-12-16-01/development-run.json` |
| Closeout | Human review 2026-12-16 approved `no_edge` closeout; 12 failed claims retired, 14 underpowered claims remain pending; registry histories updated |
| Gate | `tools/gate.sh` and `qr-governance check --all` passed after docs/evidence updates |

## Learning and limitations

- The frozen block-resampling randomization/shuffle controls returned p-values
  near 0.5 for outcome-evaluated cells; the result records this as a limitation
  and does not change the approved protocol after seeing outcomes.
- The conservative pre-outcome variance bound made 14 cells underpowered before
  outcome evaluation; those cells remain unvalidated.
- No post-result threshold, cell, variant, or validation access was added.
