# Baselines

- Date: 2026-12-12 (UTC)
- Status: Current; no accepted baseline
- Contract: [`docs/workflows/run-contract.md`](../workflows/run-contract.md)
- Claim type: baseline registry; no edge claim

A baseline is the accepted run the next tier is compared against. There is at
most one accepted baseline per tier. The human accepts it; an agent cannot.

| Tier | Baseline | Accepted by | Scope | Status |
|---|---|---|---|---|
| Model | — | — | — | None accepted |
| Strategy | — | — | — | None accepted |
| Portfolio | — | — | — | None accepted |

The 2026-12-12 reset retired the pre-`price-core` model and strategy evidence.
The strategy tier stays closed until a model baseline is accepted from the new
model. Pre-reset baselines remain in Git history and are not current evidence.
