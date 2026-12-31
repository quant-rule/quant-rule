# Multi-Model Artifact and Strategy Configuration Contract

- Date: 2026-12-17 (UTC)
- Status: Current for the 15 executable domain-model artifacts (14 single-series plus the panel cross-asset line; ELPM is unified into `liquidity`)
- Architecture: [`model-portfolio.md`](../../architecture/model-portfolio.md)
- Approval: Human, 2026-12-19 (UTC), gap-closure decision record [`multi-model-gap-closure-decisions.md`](../../governance/2026-12-19/multi-model-gap-closure-decisions.md)
- Model contract: [`multi-model-contracts.md`](../../model/2026-12-17/multi-model-contracts.md)
- Claim type: configuration and artifact contract

## 1. Domain model identity

A domain artifact's `model_id` is `model:<candidate-line>@<YYYY-MM-DD>`.
Executable lines today are `trend`, `momentum`, `volatility`, `risk`, `volume`,
`participation`, `flow`, `liquidity` (which owns ELPM), `price-action`,
`structure`, `progression`, `path`, `cross-asset`, `session`, and `calendar`.
The retired `liquidation-pressure` identity is rejected as a current line.
`cross-asset`
requires a point-in-time `quantrule.model-spec/v2` panel run; it never
forward-fills a missing panel observation and fails closed when the evaluated
instrument or panel is absent. Any other model identity (including
`price-core`) keeps the legacy full bundle path.

The artifact is a content-addressed `model/` directory with:

| Artifact | Content |
|---|---|
| `readings.csv` | Base OHLCV identity columns plus only the model's bound reading/state columns and the row's canonical `available_at`; domain-only `progress`, `leg_direction`, `progression_lifecycle_code`, and London session columns are available to the models that bind them |
| `events.csv` | Header plus only rows whose `event_code` is owned by the model |
| `provenance.json` | `quantrule.provenance/v2` with top-level `active_events` and `config.model_portfolio` metadata; ELPM adds `config.elpm` grid/scales/lookback metadata |
| `distribution.ndjson` | `liquidity` only: separate canonical sparse in-grid ELPM distribution (empty when `elpm` is absent); the fixed 80 mass-output columns remain in `readings.csv` |

`config.model_portfolio` carries schema `quantrule.model-portfolio/v1`, model
line, area, `manifest_hash`, `cache_key`, `indicator_bindings`, `owned_events`,
`computation_dependencies`, complete `computation_identity` (data, universe,
model/manifest, dependency fingerprint, registry, parameters, code, runtime,
timeframes, alignment, output schema), and `canonical_input` metadata. It carries no evidence, grade,
or acceptance field. An indicator change invalidates every dependent model line
through the generated dependency graph while unrelated artifacts stay reusable.
The cross-asset artifact writes `readings.csv` (base OHLCV identity plus the
panel readings), `events.csv` filtered to its owned event codes, `panel.csv`
(the aligned panel rows), and `provenance.json`; its configuration fingerprints
record the panel inputs and point-in-time alignment policy. The legacy
`price-core` readings header does not include the domain-only
progression/session or wave-one/wave-two indicator columns; those are published
only in the bound domain slices.

## 2. Strategy configuration v12

`quantrule.strategy/v12` extends the typed event-composite grammar:

```json
{
  "schema": "quantrule.strategy/v12",
  "id": "strategy:trend-filter@2026-12-17",
  "models": ["model:trend@2026-12-17"],
  "model_baselines": {"model:trend@2026-12-17": "MODEL-TREND-TEST-01"},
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
- `model_baselines` names the exact baseline reference for every selected model;
  missing or extra entries are rejected (`model-baseline-missing`), and the
  evidence-service selection and strategy-stage paths reject a reference that is
  not an accepted baseline in the profile ledger (`model-baseline-unknown`) or
  whose baseline `model_version` does not equal the selected model identity
  (`model-baseline-mismatch`).
- A production strategy rejects any research-probe reference
  (`research-probe-not-strategy`).
- Every referenced claim must have an eligible accepted A/B state, passing
  predictive status, and non-diagnostic role.
- The claim's compiled `owner_model` must equal the selected identity line and
  the claim's `model_version` must equal the selected identity exactly.
- The claim's declared timeframes must include the condition timeframe
  (`claim-timeframe-mismatch`).
- Related/overlapping claim pairs require a pre-registered
  `claim_compositions` pair (`claim-composition-policy`).
- A violation reports `claim-model-not-selected` naming the claim, owner, and
  model identity.
- `quantrule.strategy/v11` remains valid and rejects `models`; v12 does not
  reinterpret v11. Multi-model stages consume a canonical sorted set of one or
  more frozen model artifacts (`model_artifact` or `model_artifacts` input), and
  the strategy stage emits a `selection.json` model-selection manifest with the
  exact upstream artifacts, identities, and baseline references.
- A coupled `quantrule.run/v4` config may declare `models` (unique executable
  model identities, sorted); when its strategy is v12 the two selections must
  agree and `model_id` must be one of them. The evidence submit route validates
  the selection, checks accepted baselines, and records the sorted joined
  `model_version`.
- The backtest worker fans out one reference-only model-bundle request per
  selected identity concurrently (`data_version`, `config_id`, `model_id`),
  folds results in sorted identity order, and writes `model/selection.json`
  plus per-model artifact references (`model/*`, `models/01/*`, ...). A failed
  or missing required model blocks publication; the run row records
  `model_selection`. The digest is invariant to completion order and worker
  count; migration `0039_run_model_selection` adds the nullable
  `runs.runs.model_selection` jsonb column and is compatible with the previous
  image during rollback (leave the schema expanded).
- A frozen `quantrule.research-probe/v1` manifest may be executed through
  `POST /research/governance/probes/{probe_id}/execute` with
  `{data_version, config_id}`. The config must be coupled, its `model_id` must
  equal the probe's candidate model, and its data window must lie inside
  `model_dev` (2018-01-01..2020-12-31); validation and confirmation windows are
  refused, so a probe cannot access confirmation data. Execution requires the
  submitted config's `strategy.json`, `execution.json`, and `portfolio.json`
  content hashes to equal the frozen probe's `control_strategy`,
  `execution_config`, and `portfolio_config` hashes, then submits the normal
  coupled pipeline run and appends one diagnostic `coupled_probe_execution`
  experiment-ledger entry (`parent_hypothesis = probe_id`, `partition =
  model_dev`, `result_ref = run:<run_id>`). The returned
  `quantrule.probe-execution/v1` result and ledger payload keep
  `diagnostic_only = true`, `claim_acceptance_created = false`, and
  `production_strategy_selectable = false`; no evidence record, validator
  decision, acceptance, or baseline is written. Repeat execution of the same
  run is idempotent for the ledger entry and republishes the recovery intent.

## 3. Compatibility

The legacy `price-core` model path produces the previous full artifact set and
remains unchanged. Domain artifacts remain readable by the strategy bundle
reader even when unrelated state/context columns are absent; required base bar
identity, event headers, and explicitly requested measurement columns still
fail closed when missing. The evidence governance, programme-version, baseline-owner, model-selection,
and run-selection schema changes are registered in migrations
`0036_model_governance`, `0037_model_selection`, `0038_baseline_model_version`,
`0039_run_model_selection`, `0040_programme_search_space`, and
`0041_programme_search_space_v3`; the legacy `price-core` model path and its
artifact bytes are unchanged. Every active registry indicator and event carries
`implementation_revision`, included in the generated dependency fingerprint.
The selective app cache key uses the dependency/implementation fingerprint;
the model-service bundle prefix additionally includes the producing image
identity because cached bundle bytes contain image-specific provenance. The
global registry version remains a provenance field. Related/overlap claim
relationships are mirrored in `contracts.json` and require explicit
`claim_compositions` pairs. Event contracts include precedence for level events
where the engine enforces it.

## 4. ELPM configuration and diagnostics

`quantrule.model/v5` keeps the v4 model fields and adds an optional `elpm`
block with the immutable global grid (`k_min`, `k_max`, `anchor`,
`multiplier`), `price_scale`, `mass_scale`, and per-timeframe `lookback` for
`1m`, `5m`, `15m`, `1h`, and `4h`. The grid span is bounded to at most
1,000,000 boundaries; larger ranges are a configuration error. Distribution
`pressure_mass_units` is a decimal string preserving exact `u128` mass. A v4
config remains readable; selecting `model:liquidity@<date>` without an `elpm`
block is valid and publishes null ELPM readings with an empty
`distribution.ndjson` (never fabricated zeros). A v5 `elpm` block enables the
grid, mass, distribution, derived pressure shares, and signal event. The retired
`model:liquidation-pressure@2026-12-20` line is rejected and remains historical.
The new claims `CLM-0465`/`CLM-0466` are pending; `CLM-0448` remains diagnostic,
and no claim or baseline is accepted, so strategy v12 still rejects their use.
The `model elpm` shell command and browser Programme panel consume the shared
`/model/elpm/report` response for the `liquidity` line; neither client
recomputes grid lookup, leverage transforms, allocation, or aggregation.
