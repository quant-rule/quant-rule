# Improvement Registry

- Date: 2026-12-12 (UTC)
- Status: Current; v3 pre-registration lives in the evidence service
- Contract: [`docs/workflows/run-contract.md`](../workflows/run-contract.md)
- Claim type: research record boundary; no edge claim

## Current write target

An improvement run is a v3 pre-registration in the evidence service's
`research.improvement_runs` table. The gateway commands are `research create`,
`research submit`, `research list`, `research show`, `research compare`, and
`research decide`. The linked pipeline run carries the canonical digest.

The local `docs/improvement/` files are not a current run store. They are a
read-only index and template boundary:

| File | Holds |
|---|---|
| `index.md` | Current run index; empty after the 2026-12-12 reset |
| `baselines.md` | Current accepted baselines |
| `programmes.md` | Current programme list |
| `INVALIDATIONS.md` | Current invalidation tombstones |
| `README.md` | This boundary and the record rules |

Pre-reset v2 run records, baselines, and invalidations were purged from the
current tree on 2026-12-12. They remain in Git history and are not current
evidence. The model and strategy identities before `model:price-core@2026-12-12`
were retired with them.

## Rules

- A baseline is accepted by the human, not by an agent.
- A programme starts only after the human approves its charter; a `Proposed`
  charter authorizes no run.
- An approved autonomous campaign may rank exploratory cells, but promotion to
  validation and baseline acceptance remain human-only.
- A validation or holdout run is one-shot per hypothesis.
- A failed hypothesis is not re-pre-registered as a variant.
- The current model has no accepted baseline; the strategy and portfolio tiers
  stay closed until the model tier accepts one.
- The seeded pre-reset rows are historical and ignored by `baseline show`; they
  remain readable through `baseline list`, and `RESET-2026-12-12` records their
  retirement in `invalidation list`.
