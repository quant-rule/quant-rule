# Remaining Fourteen Model Research Waves — Contract and Development Closeout

- Date: 2026-12-18 (UTC)
- Status: Closed for development; all 150 premises have final dispositions (103 remaining development-resolved + 37 human-approved retired outcomes, plus closed trend wave); no accepted claim or baseline
- Program: `PROGRAM-2026-12-17-01` (remaining 14 waves)
- Claims: `docs/registry/validation.json` `CLM-0301`..`CLM-0447` plus 21 blocked pre-outcome premises in `config/research/PROGRAM-2026-12-17-01/claims.json`
- Protocols: `config/research/PROGRAM-2026-12-17-01/<wave>-protocol.json`
- Evidence: [`docs/reports/2026-12-18/model-premise-remaining-waves.md`](../../reports/2026-12-18/model-premise-remaining-waves.md)
- Claim type: Behaviour Claim; development evidence, not an edge claim

## 1. Scope and boundary

The fourteen remaining ten-cell model families were frozen and evaluated once
on the `model_dev` cohort (BTCUSDT 2018–2020 and EURUSD 2018–2019 for
single-series waves; the aligned four instrument-years 2018–2019 for
`cross-asset`). The evaluation used the deterministic composed evaluation
bundles, seed 0, 20-bar horizon, 0 bps cost, 2,000 random/shuffle draws, and the
declared 150-cell two-level Bonferroni correction. No `model_validation`,
`model_confirmation`, strategy, or portfolio partition was accessed.

## 2. Evaluator semantics added

- `interaction_delta` with an event target uses the target event's
  `direction_code` for `state_all` prediction-sign clauses (including
  `match_prediction`); indicator targets keep sign prediction from the reading.
- The registry now declares the already-published progression state readings
  `leg_direction`, `progression_leg_direction`, and
  `progression_lifecycle_code` in the `progression` output list so context
  state clauses validate.
- Event magnitude/risk reading-state filters evaluate at the event's
  `available_bar_index`; event risk uses the directional effect,
  campaign-corrected bound, randomization control, and declared coverage.

## 3. Disposition

- Registered/evaluated claims: 147 (primary and support targets).
- Mechanical outcomes: 0 development pass; 138 fail; 5 insufficient/inconclusive; 4 evaluator stops.
- Final closure: 103 of 140 remaining premises development-resolved and 37 human-approved retired outcomes without new evidence (21 pre-outcome, 12 claim-mismatch/overlap, 4 evaluator stop); all 150 premises across the programme have final dispositions (113 development-resolved including trend).
- Immutable retired claim histories are preserved; final closure is recorded in `docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md`; strategy research is formally closed with no eligible baseline.
- No claim was accepted, no model baseline changed, and no confirmation data
  was accessed. Failed and underpowered claims are retired under the human
  2026-12-18 instruction; development passes, if any, remain pending independent
  validation and human acceptance.
- Verification is sequential same-agent, not independent Quant Validator review.

## Addendum — 2026-12-19 full-search correction reconciliation

The final evaluation used the historical 150-cell alpha recorded in the raw
claim result files. Programme version 4 (migration
`0042_programme_search_space_v4`) reconciles the applied full recorded search
ledger correction to `0.05/887 = 0.000056369785794813985` across the 15
protocols, `claims.json`, `cell-results.json`, and the reports, including all
three prior `PROGRAM-2026-12-14-01` cells; all 147 registered claims remain
fail/insufficient/inconclusive, so no disposition changes. The raw claim
result files and evaluation manifests are committed under
`docs/reports/2026-12-18/model-premise-results/`.
