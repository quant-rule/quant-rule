# Model Portfolio Contract

- Date: 2026-12-17 (UTC)
- Status: Current for Phase 0/1 contracts and the 15 executable domain-model artifacts (14 single-series plus the panel cross-asset line)
- Approval: Human, 2026-12-17 (UTC), `APROVED PROCEED WITH THE FULL IMPLEMENTATION`
- Scope: model portfolio governance, ownership, contract separation, dependency resolution
- Claim type: ADR (Architecture Decision)
- Contracts: [`multi-model-contracts.md`](../model/2026-12-17/multi-model-contracts.md), [`model-portfolio.md`](../config/2026-12-17/model-portfolio.md)
- Plan: [`multi-model-architecture.md`](../execution-plans/2026-12-17/multi-model-architecture.md)

## 1. Purpose

The model layer is a modular portfolio of deterministic domain models, not 15
statistically independent experts and not one monolithic model. The `liquidity`
line owns the unified estimated liquidation-pressure (ELPM) surface and its
pending predictive claims `CLM-0465`/`CLM-0466`. Each domain
model owns one trading-area question, its event and claim ownership, artifact
manifest, tests, evidence, and baseline. A strategy selects one or more accepted
domain-model identities and consumes only their accepted claims.

`model:price-core@2026-12-25` and `MODEL-2026-12-25-01` remain frozen history.
Current `model:price-core@2027-01-07` makes `chaikin_oscillator` null at and after the first zero-range or missing-volume bar through the shared AD line and evaluates `confirmed_pivot_rejection` against the latest confirmed major high and low independently with high precedence on a same-bar tie under the `2027-01-07.1` freeze; the prior `model:price-core@2027-01-06` edition checks retest invalidation before the missing/zero-ATR guard, uses side-specific ELPM denominators, and preserves distinct primary values and availability in event deduplication; `model:price-core@2027-01-05` requires value-area re-entry close inside `[VAL, VAH]` and publishes Ichimoku/Bollinger crossed boundary/band primary with close reference under the `2027-01-04.1` freeze; registry `2027-01-05.1` moves ELPM into `liquidity` and adds the derived pressure readings/event; `model:price-core@2027-01-04` fixed CMF cross direction and numeric-target measured-move identity; `model:price-core@2027-01-03` fixed strict VWAP crossing and neutral zero-transition directions; `model:price-core@2027-01-02` makes session value-area acceptance one event per streak and clarifies Fibonacci reaction episode wording; `model:price-core@2026-12-30` added range-aware volume-profile scopes and multi-leg Fibonacci measurements; `model:price-core@2026-12-29` added the diagnostic `balance_price` derived readings, the diagnostic `level.balance_price_test` event, and claim `CLM-0450`; no baseline is accepted or migration added.

## 2. Model Portfolio Contract

The Model Portfolio Contract is a governance and composition layer, not a model:

| Responsibility | Rule |
|---|---|
| Approved model identities | Domain model line comes from the candidate inventory; edition date freezes at human assignment |
| Computational dependencies | Indicator definitions and bindings form a deterministic dependency graph |
| Ownership | Every event and claim has one owning domain model; shared indicator definitions remain registry/library-owned |
| Baseline references | Each model baseline is separately accepted; no claim or grade is copied across model identities |
| Strategy eligibility | A strategy names selected model identities; every consumed claim must belong to a selected identity |
| Timeframes/availability | Model artifact timeframes and `available_at` must fit the strategy execution/context contract |
| Artifact resolution | Content-addressed model artifacts are resolved deterministically by identity and dependency set |
| Portfolio manifest | Provenance records model line, area, indicator bindings, owned events, and dependencies |

Non-goals: fitted weights, forecasts, automatic aggregation of directional
claims, a hidden extra model, or a replacement strategy/execution layer.

## 3. Ownership and contract separation

| Object | Owner | Reuse |
|---|---|---|
| Indicator definition | Shared registry/library | One formula, inputs, units, warm-up, availability, dependencies |
| Indicator binding | Domain model manifest | Several models may bind one definition to different outputs or facets |
| Event | Exactly one domain model | Unique event code; another model cannot republish it |
| Claim | Exactly one domain model | Unique claim identity bound to its source indicator/event |
| Evidence record | Evidence registry | Immutable measured results linked to a claim |
| Validator decision | Governance record | Separate immutable validator verdict linked to evidence |
| Human acceptance | Governance record | Separate immutable acceptance linked to validator/evidence; never rewrites evidence |

Contracts have distinct fields: indicator (formula/parameters/units/availability),
event (trigger/anchor/confirmation/availability), claim (owner/target/horizon/
effect/evaluation population/hypothesis/composition), evidence (samples/results/
uncertainty/correction/grade). A runtime model artifact carries computed values
and provenance only; it carries no validation result, grade, or acceptance state.

Approved identities, dependencies, ownership, baselines, eligibility,
timeframes/availability, resolution, and portfolio manifest are defined by the
generated catalog and `quantrule.model-portfolio/v1`. Claim relationships are in
`docs/registry/claim-relationships.json`; probes are the only way diagnostic or
unaccepted claims are evaluated. See [`claim-contract.md`](../model/2026-12-17/claim-contract.md)
and [`model-research-governance.md`](../governance/2026-12-17/model-research-governance.md).

## 4. Candidate model inventory

The 15 candidate lines are a design inventory, not a final claim that the areas
are statistically independent or complete. Fourteen single-series lines have
executable artifact contracts over existing registry readings/events, including
`liquidity`, which owns the optional ELPM configuration and the unified
derived-pressure surface; `cross-asset` has an executable panel artifact
contract over a point-in-time `quantrule.model-spec/v2` panel run. The fixed
list and ownership map are generated from `docs/registry/indicators.json` by
`crates/quantrule-model/build.rs`.

| Line | Area | Slice status |
|---|---|---|
| `trend` | trend | Executable |
| `momentum` | momentum | Executable |
| `volatility` | volatility | Executable |
| `risk` | risk | Executable |
| `volume` | volume | Executable |
| `participation` | participation | Executable |
| `flow` | flow | Executable |
| `liquidity` | liquidity | Executable; OHLCV proxies plus unified ELPM fixed mass, `distribution.ndjson`, derived shares, and signal event; not order-book liquidity |
| `price-action` | price_action | Executable |
| `structure` | structure | Executable |
| `progression` | progression | Executable |
| `path` | path | Executable |
| `cross-asset` | cross_asset | Executable over a point-in-time panel run; no forward fill |
| `session` | session | Executable |
| `calendar` | calendar | Executable |

Boundary rules: trend (persistent structure/continuation) differs from momentum
(rate/acceleration/exhaustion); price-action differs from structure; volume,
participation, flow, and liquidity have distinct proxies; volatility measures
magnitude while risk measures adverse path behaviour; progression measures leg
development while path measures movement quality; session and calendar remain
separate modules with a high burden for calendar.

## 5. Dependency graph and invalidation

Shared indicator definitions are not duplicated. Every active indicator/event
has a deterministic owner line from the registry taxonomy and an
`implementation_revision` folded into the dependency fingerprint. A shared
definition or implementation revision change propagates through
`INDICATOR_INPUTS` to every dependent line; `affected_models_by_indicator_change`
returns all affected lines and the selective cache reuses unrelated artifacts.
`registry_version`, source/build identity, and runtime/image identity remain in
complete provenance (`ComputationIdentity`). The selective app cache key uses
the dependency+implementation fingerprint; the model-service bundle prefix also
includes the producing image identity because cached bundle bytes carry
image-specific provenance. The model service supplies the catalog data digest
as `data_version`; provenance records code/runtime image strings and the exact
`canonical_input.data_identity` beside the config source label.

Each executable artifact column set is a closed slice over shared bar identity.
No reading or state owned by another model enters the artifact; domain-only
progression and London session columns are explicit and provenance declares
`active_events` as owned event identifiers. A coupled multi-model run fans out
one reference-only model request per selected identity, folds results in sorted
order, and records a selection manifest; a missing or failed required model
publishes nothing.

## 6. Strategy selection

Public submission rejects a legacy strategy combined with `run.json.models`;
accepted-baseline ledger membership is enforced by the evidence-service
submission gate because that service owns the baseline ledger.

`quantrule.strategy/v12` adds a non-empty `models` list of executable model
identities and a `model_baselines` map giving the exact baseline reference for
each selected model. Each registered claim referenced by the strategy must have:

- an owning candidate model line equal to the selected identity line;
- a `model_version` equal to one selected model identity;
- accepted grade A/B, passing predictive status, and non-diagnostic role;
- a timeframe declared by the claim (`claim-timeframe-mismatch` otherwise);
- every declared `model_baselines` reference is an accepted baseline in the
  profile evidence ledger whose declared `model_version` equals the selected
  model identity (`model-baseline-unknown` / `model-baseline-mismatch`
  otherwise);
- a pre-registered `claim_compositions` pair when two claims are related or
  overlapping under the claim relationship policy
  (`claim-composition-policy` otherwise);
- no production reference to a research probe (`research-probe-not-strategy`).

`quantrule.strategy/v11` remains readable and rejects `models`. A v12 strategy
cannot select an unknown model line or a claim owned by an unselected model.
Related/overlapping claims have reciprocal `related_claims` in
`claim-relationships.json`; related pairs require a declared
`claim_compositions` pair and `contracts.json` mirrors the relationship fields.
Event contracts record level-event precedence where enforced. Probes are
research-only and never production-selectable; the stage path consumes frozen
artifacts through a model-selection manifest. A single-timeframe ladder can
combine all 15 domain lines (including cross-asset); mixed multi-timeframe
selections must keep the same ladder across selected artifacts.

## 7. Evidence and runtime boundary

A runtime artifact may exist before a model baseline is accepted. Computation
identity (artifact hash and manifest/provenance) is separate from evidence
acceptance (claim/baseline registry). The wave-one trend/volatility additions
(`supertrend`, `ichimoku`, `bollinger_bands` MAD envelope,
`chaikin_volatility`) are implemented and closed with no accepted claim;
existing formulas are unchanged, the legacy `price-core` path disables the
additive wave gate, no confirmation data is consumed, and no claims or
baselines are accepted. The risk/claim contract stays deterministic; statistics belongs to evaluation and grading, not runtime output.
