# AI Transparency Log — WP5 Remaining Model Waves

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `wp5-remaining-waves`; no issue assigned
- Plan: `docs/execution-plans/2026-12-18/wp5-remaining-waves.md`
- Branch: `feat/wp5-remaining-waves`

## Intent and boundary

Resolve the remaining 140 premises of `PROGRAM-2026-12-17-01` on `model_dev`
without confirmation access: freeze wave protocols, register typed claims,
run one evaluator pass per executable premise, and record pre-outcome blockers
where the approved role/evaluator/reading contract prevents representation.
No claim acceptance, baseline change, role promotion, model formula change, or
independent validation is claimed.

## Implemented

- Froze 14 wave protocols under `config/research/PROGRAM-2026-12-17-01/` and
  registered 147 typed primary/support claims `CLM-0301`..`CLM-0447` in
  validation, claim-contract, and claim-relationship registries; recorded 21
  pre-outcome blocked premises with explicit stop-rule reasons in protocols and
  the campaign inventory.
- Added event-target direction matching for `interaction_delta` prediction-sign
  state clauses and declared already-published progression state readings in
  the registry output list (with regenerated registry Markdown).
- Evaluated every registered claim once on composed `model_dev` evaluation
  bundles and recorded observed verdicts, counts, controls, and blockers in
  `docs/reports/2026-12-18/model-premise-remaining-waves.md`; retired failed/underpowered claims and updated the campaign,
  governance, registry documentation, master plan row, and changelog without
  accepting any claim or baseline.

## Verification

- `cargo test -q -p quantrule-governance model_claim` — 33 passed.
- `cargo run -q -p quantrule-governance -- check --all` — passed.
- One evaluator pass per executable claim on `model_dev`: 147 claims
  observed (0 development pass, 138 fail, 5
  insufficient/inconclusive, 4 evaluator stop); 21 pre-outcome blocked
  premises. Sequential same-agent verification, not independent.
- Updated three existing repository-count assertions (`claims_tests`, `model_catalog`, evidence `models`) from 300 to 447 because the validation registry added 147 immutable claim records; all other assertions were preserved.
- `tools/gate.sh` — full gate passed with the worktree-local target after the count updates.
