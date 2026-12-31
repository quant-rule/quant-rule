# Future-Dated Registry Approval — Liquidity ELPM Unification

- Date: 2026-12-31 (UTC)
- Status: Approved
- Authority: Human instruction `aprove proceed with the full implementation do not stop until no action remanains then verify everything is implemented if so next minor tag`
- Record: [`docs/registry/model-freeze-exceptions.json`](../../registry/model-freeze-exceptions.json)
- Plan: [`liquidity-elpm-unification.md`](../../execution-plans/2026-12-31/liquidity-elpm-unification.md)
- Claim type: Behaviour Claim; identity and release-governance policy

## 1. Decision

The human authorized unifying ELPM into the `liquidity` domain line and the
resulting registry revision. Because the current registry version is
`2027-01-04.1` and the current UTC date is `2026-12-31`, the next monotonically
valid registry version `2027-01-05.1` requires a dated exception. The new
liquidity model edition is frozen on the current UTC date as
`model:liquidity@2026-12-31`, so it needs no future-date exception.

The exception covers only registry version `2027-01-05.1`, which moves
`anchored_price_activity` to `liquidity`, adds its scalar outputs and signal
event, and registers the two pending predictive claims `CLM-0465`/`CLM-0466`.
It accepts no claim, baseline, strategy, or edge.

## 2. Boundary

Earlier editions and registry revisions remain immutable and historical. The
change still requires its tests, governance checks, Quant Validator record, and
full gate before release.
