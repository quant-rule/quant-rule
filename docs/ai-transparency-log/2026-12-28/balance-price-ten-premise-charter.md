# AI Transparency Log — Balance-Price Ten-Premise Charter

- Date: 2026-12-28 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Workflow: Model Research pre-registration
- Charter: [`balance-price-ten-premise-campaign.md`](../../governance/2026-12-28/balance-price-ten-premise-campaign.md)
- Program: `PROGRAM-2026-12-28-01`
- Claim type: Behaviour Claim

## Intent and boundary

Record the approved ten-premise research charter and pre-registration for
model-tier hypotheses using the diagnostic `balance_price` reading. The work is
governance and pre-registration only: no model code, claim acceptance, baseline,
validation access, or evaluator run is authorized or performed.

## Verification and evidence

- `qr-governance research program --program
  config/research/PROGRAM-2026-12-28-01/program.json --check` returned
  `ok PROGRAM-2026-12-28-01 cells=10 primary=10 phase=dev`.
- Claims file and all ten cell claim snapshots were checked as valid JSON; the
  program manifest schemas and config paths validated.
- No cell was executed. `balance_price` remains diagnostic with only `CLM-0449`;
  the derived readings/event described in the charter are not current model
  outputs. The current model `model:price-core@2026-12-28` already froze on
  2026-12-28, so a prerequisite Model Change needs a later human-assigned
  freeze date (one freeze per line per UTC day).
- The programme is recorded in `docs/improvement/programmes.md` as approved,
  pre-registered, and blocked before outcomes.

## Learning

The hypothesis set requires derived constructs not present in the current
model; pre-registering the names and formulas now avoids post-outcome changes
but does not make the cells runnable. `CELL-09` also exposes a real evaluator
gap: `interaction_delta` does not yet evaluate a structure target. The honest
state is blocked, not executed; no result is claimed.
