# Two-Level Confirmation Partition Allocation (D6)

- Date: 2026-12-17 (UTC)
- Status: Approved allocation contract; no confirmation partition has been accessed
- Approval: Human, 2026-12-17 (UTC), instruction `fix everything now close all gaps` (allocation approval only; no data access)
- Owner: Data Steward + Quant Validator + human
- Claim type: ADR (Architecture Decision) / data contract
- Related: [`canonical-ohlcv.md`](canonical-ohlcv.md), [`data-lifecycle.md`](../../workflows/data-lifecycle.md), [`model-research-governance.md`](../../governance/2026-12-17/model-research-governance.md)

## 1. Allocation

| Evidence level | Partition window | Use | Access rule |
|---|---|---|---|
| Model development | `model_dev`: 2018-01-01..2020-12-31 | Exploratory model discovery and claim promotion | Open to development research |
| Model confirmation | `model_confirmation`: 2021-01-01..2022-12-31 (existing `model_validation` alias) | One-shot validation of frozen model claim families | Untouched; one-shot access approval |
| Strategy development / selection | `strategy_dev`: 2018-01-01..2022-12-31 | Strategy rule and accepted-model subset construction | Model confirmation partition is not re-tuned here |
| Strategy confirmation | `strategy_confirmation`: 2024-01-01..2024-12-31 (existing `strategy_validation` alias) | One-shot validation of the complete frozen strategy | Untouched by model selection, strategy construction, parameter selection, or exploration |
| Portfolio holdout | `portfolio_holdout`: 2025-01-01..2025-12-31 | One-shot portfolio holdout | Separate later gate |

2023 remains excluded from every partition. A model-confirmation result may be
shared across multiple pre-registered model hypotheses only when the complete
frozen family and programme multiplicity policy were declared before access.

## 2. Chronology, purge, and embargo

- Split boundaries are common chronological boundaries across the entire panel,
  never per-instrument boundaries.
- Every forward outcome interval whose window overlaps a partition boundary is
  purged before evaluation. With the declared 20-bar forward horizon, at least
  the final 20 bars of a preceding partition and the first 20 bars after a
  boundary are excluded from outcome evaluation for 1h; for another timeframe
  the purge/embargo is `ceil(20 * 1h / timeframe)` bars, never a fixed
  percentage.
- For multi-instrument panels, missing observations are not forward-filled;
  a panel row is usable only when all declared instruments have a point-in-time
  available observation within the declared maximum staleness. Purge and
  embargo apply to the common panel boundaries.
- Any cross-asset, session, or calendar expansion requires a Data Lifecycle
  record and revised allocation before confirmation access; the existing 2023
  exclusion is not assumed adequate for a new universe.

## 3. Access control

Confirmation access is one-shot per frozen hypothesis and is recorded in
`research.partition_access`. No confirmation or validation data is opened by
the Phase 0/1 contracts, the trend/volatility vertical slice, or the synthetic
probe fixture. The human approves the allocation and the first access.
