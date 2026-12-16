# Model Ten-Premise Campaign — AI Transparency Log

- Date: 2026-12-15 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `PROGRAM-2026-12-15-01` / `docs/reports/2026-12-15/model-ten-premise-campaign.md`
- Claim type: Behaviour Claim

## Intent and boundary

The human instructed the agent to run the model ten more times with ten
different premises/hypotheses and gather evidence, and to run the assessment
workflow only if no prediction resulted. The agent selected ten distinct
exploratory `model_dev` claims before running them, froze them in
`config/research/PROGRAM-2026-12-15-01/claims.json` and
`program.json`, and evaluated them over the five archived instrument-year
bundles. The work did not change model code, model configuration, registry
claims, data, strategy, execution, portfolio, or runtime behavior; it did not
open `model_validation`, accept a baseline, or claim an edge.

## Verification and evidence

| Item | Observed |
|---|---|
| Pre-registration | `claims.json` and `program.json` stored before evaluation |
| Evaluator | `qr-governance improvement model-claim` from merged `main` `2f969106` |
| CELL-01..CELL-08 | Magnitude reading claims; CELL-04 and CELL-05 nominal 95% pass, all fail the pre-registered campaign-corrected 99.5% screen |
| CELL-09 | Direction event `signal.opening_range_fade`; grade D, fail |
| CELL-10 | Context claim `rvol_regime=1` on `signal.momentum_zero_cross`; 322 entries, 287 clusters, grade A at corrected alpha 0.005; exploratory candidate |
| CELL-10 validation preflight | Count-only `model_validation` preflight: 162 eligible entries < 200 minimum; outcomes not evaluated; `development_only` |
| Reproducibility | CELL-10 rerun produced byte-identical `claim.json` and `direction/model_prediction.json` |
| Records | Campaign charter, evidence report, validation preflight, programmes registry updated; Expert Assessment dossier `ASSESS-2026-12-15-01` opened after the underpowered validation left no validated prediction |

## Learning

- The campaign was pre-registered with Bonferroni over all ten cells; two
  reading claims passed the evaluator's nominal 95% bound and failed the
  campaign-corrected 99.5% bound, so they were retired rather than promoted.
- `CELL-10` is a context claim candidate, not a strategy baseline: its target
  event claim is still `legacy`, the context claim is only in the campaign
  claims file, and `model_validation` access requires human approval.
- The assessment workflow was initially not started because the conditional
  trigger (no prediction) was not met; after the human asked to continue with
  the recommendation and the validation preflight stopped as underpowered, no
  validated prediction remained, so the assessment workflow was opened.
