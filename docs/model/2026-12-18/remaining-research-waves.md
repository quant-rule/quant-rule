# Remaining Fourteen Model Research Waves — Contract and Development Closeout

- Date: 2026-12-18 (UTC)
- Status: Closed for mechanical `model_dev` evaluation with 37 of 140 remaining premises blocked/unresolved after review remediation; independent validation and human acceptance remain open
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
- Post-review blocked/unresolved remaining premises: 37 of 140 — 21 pre-outcome, 12 claim-mismatch/overlap, 4 evaluator stop; 103 remaining premises resolved for development (113 with trend).
- Immutable retired claim histories are preserved; review remediation is recorded in `docs/reports/2026-12-18/wp5-review-remediation.md`.
- No claim was accepted, no model baseline changed, and no confirmation data
  was accessed. Failed and underpowered claims are retired under the human
  2026-12-18 instruction; development passes, if any, remain pending independent
  validation and human acceptance.
- Verification is sequential same-agent, not independent Quant Validator review.
