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
them. At the reset the reset model had no accepted baseline; on 2026-12-15 the
human accepted `MODEL-2026-12-15-01`, on 2026-12-24 the revalidated baseline
`MODEL-2026-12-24-01` superseded it for `model:price-core@2026-12-24`, and on
2026-12-25 `MODEL-2026-12-25-01` superseded `MODEL-2026-12-24-01` for
`model:price-core@2026-12-25`. None of those accepted baselines is invalidated.

The evidence service also seeds the earlier pre-reset tombstones for the
`default` profile (2026-11-01 through 2026-11-10) so the append-only history
stays readable. `invalidation list` returns them as history; they are not a
current invalidation of the reset model or strategy.

## Evidence advisories

| Evidence | Reason | Decided by | Date |
|---|---|---|---|
| [`typed-claim-pilot.md`](../reports/2026-12-14/typed-claim-pilot.md) | Evaluator defects `AUD-2026-12-15-01..09` affect magnitude/risk/context numeric results; no baseline was accepted and any rerun needs a new pre-registration after remediation | Human accepted remediation plan D6 | 2026-12-15 |
| [`rvol-characterization-methodology-advisory.md`](../reports/2026-12-17/rvol-characterization-methodology-advisory.md) | RVOL development evaluator defects `AUD-2026-12-16-01..09` mean the 12 failed cells are not confirmatory negatives and the 14 underpowered cells were unevaluated; no claim is upgraded and no baseline is invalidated | Human approved remediation plan P6 | 2026-12-17 |
| [`evaluator-statistical-validity-advisory.md`](../reports/2026-12-23/evaluator-statistical-validity-advisory.md) | Evaluator findings `AUD-2026-12-23-01..07` changed dependence inference, controls, replication, and resolution disclosure; historical results remain historical and are not rewritten or upgraded; any rerun needs new pre-registration | Human approved remediation plan, 2026-12-23 | 2026-12-23 |

The 2026-12-15 advisory is not a baseline invalidation because no model
baseline was accepted; it records that the pilot's numeric results cannot be
cited as acceptance evidence until the evaluator is remediated and rerun under
a new pre-registration.

The 2026-12-17 RVOL advisory is append-only and does not invalidate
`MODEL-2026-12-15-01`, `MODEL-2026-12-24-01`, or `MODEL-2026-12-25-01`, which were not produced by this RVOL evaluator. It
preserves the 26-cell artifacts and the historical `no_edge` closeout while
qualifying what the failed/underpowered cells do and do not establish; the
v2 evaluator does not retroactively convert old results into passing evidence.
