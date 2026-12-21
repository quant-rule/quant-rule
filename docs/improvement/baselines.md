# Baselines

- Date: 2026-12-12 (UTC)
- Updated: 2026-12-15 (UTC) with accepted model baseline `MODEL-2026-12-15-01`
- Status: Current; one accepted model baseline; no strategy or portfolio baseline
- Contract: [`docs/workflows/run-contract.md`](../workflows/run-contract.md)
- Claim type: baseline registry; no edge claim

A baseline is the accepted run the next tier is compared against. There is at
most one accepted baseline per tier. The human accepts it; an agent cannot.

| Tier | Baseline | Accepted by | Scope | Status |
|---|---|---|---|---|
| Model | `MODEL-2026-12-15-01` | Human, 2026-12-15 (instruction `continue continue continue`) | Magnitude claim set `CELL-15` (`rvol_fast` → `abs_return_atr`) and `CELL-57` (`signal.rvol_expansion` → `range_atr`); `model_validation` 2021–2022, 1h, 0 bps; no strategy EV | Accepted |
| Strategy | — | — | — | None accepted |
| Portfolio | — | — | — | None accepted |

The 2026-12-12 reset retired the pre-`price-core` model and strategy evidence.
The model baseline `MODEL-2026-12-15-01` is a validated magnitude claim set; it
is not a directional prediction or cost-inclusive edge. The strategy tier may
open only under the Strategy Research workflow with a human-owned hypothesis,
feasibility preflight, and pre-registration. Pre-reset baselines remain in Git
history and are not current evidence.

The acceptance record is
[`docs/reports/2026-12-15/model-baseline-acceptance.md`](../reports/2026-12-15/model-baseline-acceptance.md).
The evidence service seeds `MODEL-2026-12-15-01` with its accepted date and
exact model identity `model:price-core@2026-12-13` for the `default` profile,
so a fresh ledger resolves the current baseline without manual repair.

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
