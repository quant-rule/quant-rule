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

## Historical seeded rows

The evidence service retains three pre-reset model baselines for the `default`
profile so the append-only history stays readable. They are historical, not
current: `baseline show` ignores an acceptance date before 2026-12-12, while
`baseline list` still returns them. The reset tombstone `RESET-2026-12-12`
records their retirement (see [`INVALIDATIONS.md`](INVALIDATIONS.md)).

| Baseline | Tier | Accepted by | Accepted on | Status |
|---|---|---|---|---|
| `MODEL-2026-11-04-04..05` | Model | Human | 2026-11-04 | Historical |
| `MODEL-2026-11-04-06..07` | Model | Human | 2026-11-04 | Historical |
| `MODEL-2026-11-04-10..11` | Model | Human | 2026-11-04 | Historical |
