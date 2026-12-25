# Baselines

- Date: 2026-12-12 (UTC)
- Updated: 2026-12-25 (UTC) with revalidated model baseline `MODEL-2026-12-25-01`
- Status: Current; one accepted model baseline; no strategy or portfolio baseline
- Contract: [`docs/workflows/run-contract.md`](../workflows/run-contract.md)
- Claim type: baseline registry; no edge claim

A baseline is the accepted run the next tier is compared against. There is at
most one accepted baseline per tier. The human accepts it; an agent cannot.

| Tier | Baseline | Accepted by | Scope | Status |
|---|---|---|---|---|
| Model | `MODEL-2026-12-25-01` | Human, 2026-12-25 (instruction `aproveproceed`) | Revalidated magnitude claim set `CLM-0038` (`rvol_fast` → `abs_return_atr`) and `CLM-0172` (`signal.rvol_expansion` → `range_atr`) under `model:price-core@2026-12-25` / registry `2026-12-25.1`; `model_validation` 2021–2022, 1h, 0 bps; no strategy EV | Accepted |
| Strategy | — | — | — | None accepted |
| Portfolio | — | — | — | None accepted |

The 2026-12-12 reset retired the pre-`price-core` model and strategy evidence.
The model baseline `MODEL-2026-12-25-01` revalidates the magnitude claim set
after the 2026-12-25 model edition freeze; it is not a directional prediction
or cost-inclusive edge. The previous `MODEL-2026-12-24-01`
(`model:price-core@2026-12-24`) and `MODEL-2026-12-15-01`
(`model:price-core@2026-12-13`) are retained as superseded history, not current
evidence. The strategy tier may open only under the Strategy Research workflow
with a human-owned hypothesis, feasibility preflight, and pre-registration.
Pre-reset baselines remain in Git history and are not current evidence.

The revalidation record is
[`docs/reports/2026-12-25/model-baseline-revalidation.md`](../reports/2026-12-25/model-baseline-revalidation.md);
the prior records are
[`docs/reports/2026-12-24/model-baseline-revalidation.md`](../reports/2026-12-24/model-baseline-revalidation.md)
and [`docs/reports/2026-12-15/model-baseline-acceptance.md`](../reports/2026-12-15/model-baseline-acceptance.md).
Migration `0047` seeds `MODEL-2026-12-25-01` for the `default` profile with its
accepted date and exact model identity, superseding `MODEL-2026-12-24-01`, so a
fresh ledger resolves the current baseline without manual repair.

## Historical seeded rows

The evidence service retains the three pre-reset model baselines and the
superseded `MODEL-2026-12-15-01` and `MODEL-2026-12-24-01` rows for the
`default` profile so the append-only history stays readable. They are
historical, not current: `baseline show` ignores an acceptance date before
2026-12-12 and returns the latest accepted head; `baseline list` returns all
six rows. The reset tombstone `RESET-2026-12-12` records the pre-reset
retirement (see [`INVALIDATIONS.md`](INVALIDATIONS.md)).

| Baseline | Tier | Accepted by | Accepted on | Status |
|---|---|---|---|---|
| `MODEL-2026-11-04-04..05` | Model | Human | 2026-11-04 | Historical |
| `MODEL-2026-11-04-06..07` | Model | Human | 2026-11-04 | Historical |
| `MODEL-2026-11-04-10..11` | Model | Human | 2026-11-04 | Historical |
| `MODEL-2026-12-15-01` | Model | Human | 2026-12-15 | Superseded by `MODEL-2026-12-25-01` |
| `MODEL-2026-12-24-01` | Model | Human | 2026-12-24 | Superseded by `MODEL-2026-12-25-01` |
