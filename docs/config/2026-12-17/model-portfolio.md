# Multi-Model Artifact and Strategy Configuration Contract

- Date: 2026-12-17 (UTC)
- Status: Current for the 13 single-series domain model artifacts
- Architecture: [`model-portfolio.md`](../../architecture/model-portfolio.md)
- Model contract: [`multi-model-contracts.md`](../../model/2026-12-17/multi-model-contracts.md)
- Claim type: configuration and artifact contract

## 1. Domain model identity

A domain artifact's `model_id` is `model:<candidate-line>@<YYYY-MM-DD>`.
Executable lines today are `trend`, `momentum`, `volatility`, `risk`, `volume`,
`participation`, `flow`, `price-action`, `structure`, `progression`, `path`,
`session`, and `calendar`. `liquidity` and `cross-asset` remain planned and
fail closed. Any other model identity (including `price-core`) keeps the legacy
full bundle path.

The artifact is a content-addressed `model/` directory with:

| Artifact | Content |
|---|---|
| `readings.csv` | Base OHLCV identity columns plus only the model's bound reading/state columns; domain-only `progress`, `leg_direction`, `progression_lifecycle_code`, and London session columns are available to the models that bind them |
| `events.csv` | Header plus only rows whose `event_code` is owned by the model |
| `provenance.json` | `quantrule.provenance/v2` with top-level `active_events` and `config.model_portfolio` metadata |

`config.model_portfolio` carries schema `quantrule.model-portfolio/v1`, model
line, area, `indicator_bindings`, `owned_events`, and
`computation_dependencies`. It carries no evidence, grade, or acceptance field.
The legacy `price-core` readings header does not include the domain-only
progression/session or wave-one indicator columns; those are published only in
the bound domain slices.

## 2. Strategy configuration v12

`quantrule.strategy/v12` extends the typed event-composite grammar:

```json
{
  "schema": "quantrule.strategy/v12",
  "id": "strategy:trend-filter@2026-12-17",
  "models": ["model:trend@2026-12-17"],
  "engine": "event_composite",
  "execution_timeframe": "1h",
  "context_timeframes": [],
  "entry": [],
  "exit": [],
  "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5}
}
```

Rules:

- `models` is a non-empty unique list of executable model identities.
- Every referenced claim must have an eligible accepted A/B state, passing
  predictive status, and non-diagnostic role.
- The claim's compiled `owner_model` must equal the selected identity line and
  the claim's `model_version` must equal the selected identity exactly.
- A violation reports `claim-model-not-selected` naming the claim, owner, and
  model identity.
- `quantrule.strategy/v11` remains valid and rejects `models`; v12 does not
  reinterpret v11. Strategy-pack v12 selection and multi-model orchestration
  remain deferred.

## 3. Compatibility

The legacy `price-core` model path produces the previous full artifact set and
remains unchanged. Domain artifacts remain readable by the strategy bundle
reader even when unrelated state/context columns are absent; required base bar
identity, event headers, and explicitly requested measurement columns still
fail closed when missing. No database schema or migration changes are included
in this slice.
