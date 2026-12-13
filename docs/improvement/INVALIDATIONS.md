# Invalidations

- Date: 2026-12-12 (UTC)
- Status: Current; the 2026-12-12 reset tombstone retires the pre-reset model baselines
- Registry: [`README.md`](README.md)
- Claim type: invalidation registry; no edge claim

An invalidation records that a previously accepted baseline can no longer be
used as evidence. The human decides it; the evidence service stores it.

| Baseline | Reason | Decided by | Date |
|---|---|---|---|
| `MODEL-2026-11-04-04..05`, `MODEL-2026-11-04-06..07`, `MODEL-2026-11-04-10..11` | Retired by the 2026-12-12 price-core reset; historical and not current evidence | Human | 2026-12-12 |

The 2026-12-12 reset retired the pre-`price-core` model and strategy evidence.
The reset is recorded as one append-only tombstone (`RESET-2026-12-12`) in
migration 0035; it retires the three seeded model baselines without rewriting
them. The reset model has no accepted baseline yet, so there is no current
baseline to invalidate.

The evidence service also seeds the earlier pre-reset tombstones for the
`default` profile (2026-11-01 through 2026-11-10) so the append-only history
stays readable. `invalidation list` returns them as history; they are not a
current invalidation of the reset model or strategy.
