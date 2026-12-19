# Two-Level Confirmation Partition Allocation (D6)

- Date: 2026-12-17 (UTC)
- Status: Approved allocation contract; reconciled 2026-12-19 with the approved 2023-01-01..2023-12-31 `model_confirmation` partition; no confirmation partition has been accessed
- Approval: Human, 2026-12-17 (UTC), instruction `fix everything now close all gaps` (allocation approval only; no data access); reconciled to `docs/config/2026-12-16/data-change-MODEL-CONFIRMATION-01.md` and `data/partitions.json` on 2026-12-19
- Owner: Data Steward + Quant Validator + human
- Claim type: ADR (Architecture Decision) / data contract
- Related: [`canonical-ohlcv.md`](canonical-ohlcv.md), [`data-lifecycle.md`](../../workflows/data-lifecycle.md), [`model-research-governance.md`](../../governance/2026-12-17/model-research-governance.md)

## 1. Allocation

| Evidence level | Partition window | Use | Access rule |
|---|---|---|---|
| Model development | `model_dev`: 2018-01-01..2020-12-31 | Exploratory model discovery and claim promotion | Open to development research |
| Model validation | `model_validation`: 2021-01-01..2022-12-31 | Historical model confidence validation | Untouched; one-shot access approval |
| Model confirmation | `model_confirmation`: 2023-01-01..2023-12-31, 8 approved instruments (`EURUSD`, `XAUUSD`, `XAGUSD`, `ESANDP500`, `AAPLUSUSD`, `GOOGLUSUSD`, `NVDAUSUSD`, `TSLAUSUSD`) | One-shot independent confirmation of frozen multi-model claim families | Untouched; one-shot access approval |
| Strategy development / selection | `strategy_dev`: 2018-01-01..2022-12-31 | Strategy rule and accepted-model subset construction | Model confirmation partition is not re-tuned here |
| Strategy confirmation | `strategy_validation`: 2024-01-01..2024-12-31 (governance alias `strategy_confirmation`) | One-shot validation of the complete frozen strategy | Untouched by model selection, strategy construction, parameter selection, or exploration |
| Portfolio development | `portfolio_dev`: 2024-01-01..2024-12-31 | Execution and portfolio variants after strategy acceptance | Not strategy re-tuning |
| Portfolio holdout | `portfolio_holdout`: 2025-01-01..2025-12-31 | One-shot portfolio holdout | Separate later gate |

`2023` belongs to the approved `model_confirmation` partition and is not part of
any other partition; existing partition windows stop at 2022 or start at 2024.
A model-confirmation result may be shared across multiple pre-registered model
hypotheses only when the complete frozen family and programme multiplicity
policy were declared before access.

## 2. Chronology, purge, and embargo

- Split boundaries are common chronological boundaries across the entire panel,
  never per-instrument boundaries.
- **Purge (label overlap).** Every forward outcome interval whose window
  overlaps a partition boundary is purged before evaluation. With the declared
  20-bar forward horizon, at least the final 20 bars of a preceding partition
  and the first 20 bars after a boundary are excluded from outcome evaluation
  for 1h; for another timeframe the purge is `ceil(20 * 1h / timeframe)` bars,
  never a fixed percentage.
- **Embargo (dependence risk).** After the label purge, exclude a declared
  dependence buffer based on the split design and common market shocks, not an
  arbitrary fixed percentage. Each charter declares `embargo_bars`; the minimum
  is the larger of the forward horizon and the maximum cross-instrument
  lead-lag horizon used by the family, plus one common panel bar. For the
  default 1h / 20-bar horizon and a one-bar panel lead-lag bound this is 21
  bars; a cross-asset or session family with a larger declared lag uses that
  larger value. The Data Steward and Quant Validator record the chosen buffer
  before access.
- For multi-instrument panels, missing observations are not forward-filled;
  a panel row is usable only when all declared instruments have a point-in-time
  available observation within the declared maximum staleness. Purge and
  embargo apply to the common panel boundaries.
- Any cross-asset, session, or calendar expansion requires a Data Lifecycle
  record and revised allocation before confirmation access; the existing
  `model_confirmation` universe is not assumed adequate for a new instrument
  universe.
- **Corporate actions and futures rolls.** Each admitted dataset records one
  explicit `adjustment_policy` (`raw`, `split`, `back`, or continuous-contract)
  and, for continuous contracts, a named roll rule and roll calendar. Equities
  use split-adjusted treatment for split events and record dividend treatment;
  futures use the declared continuous-contract roll rule; the panel rejects
  mixed adjustment or roll policies unless the Data Steward records an explicit
  cross-instrument alignment decision. No silent adjustment or roll
  substitution is permitted.

## 3. Access control

Confirmation access is one-shot per frozen hypothesis and is recorded in
`research.partition_access`. No confirmation or validation data is opened by
the Phase 0/1 contracts, the trend/volatility vertical slice, or the synthetic
probe fixture. The human approves the allocation and the first access.
