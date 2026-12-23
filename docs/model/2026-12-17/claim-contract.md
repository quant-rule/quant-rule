# Claim, Evidence, and Schema Contract

- Date: 2026-12-17 (UTC)
- Status: Current Phase 0/1 contract (D2, D7, D8)
- Approval: Human, 2026-12-19 (UTC), gap-closure decision record [`multi-model-gap-closure-decisions.md`](../../governance/2026-12-19/multi-model-gap-closure-decisions.md) (D2/D7/D8)
- Claim type: ADR (Architecture Decision) / contract
- Related: [`model-portfolio.md`](../../architecture/model-portfolio.md), [`multi-model-contracts.md`](multi-model-contracts.md), [`model-research-governance.md`](../../governance/2026-12-17/model-research-governance.md)
- Schemas: `docs/registry/{indicator,event,claim,evidence,model-portfolio,computation-identity}.schema.json`; active contract records: `docs/registry/contracts.json` (87 indicator, 174 event, 448 claim contracts), synchronized with `indicators.json`, `validation.json`, and `claim-relationships.json`

## 1. Four distinct contracts

Indicator, event, claim, and evidence records are separate contracts. They share
only an identity/provenance envelope (`record_id`, `schema_version`, owner,
source version, created date, links). Each JSON schema rejects fields owned by
another contract.

| Contract | Required content | Must reject |
|---|---|---|
| Indicator | Stable ID, formula, inputs, parameters, units, warm-up, numerical behavior, dependencies, causal `available_at`, reconstructed OHLCV allocation methodology, edge cases, version provenance | Null hypothesis, minimum effect, correction family, validation result, grade, acceptance |
| Event | Stable ID, trigger, occurrence anchor (`event_time`), confirmation rule, lifecycle, `available_at`, observation/resolution split, source indicator bindings, precedence | Research/evidence fields, future outcome data, grades |
| Claim | `claim_id`, owner model, target variable, horizon, units, evaluation population, available_at/event_time causal provenance, null hypothesis, expected direction, minimum meaningful effect, metric, baseline, correction family, validation requirements, source indicator/event binding, `primitive_family`, `related_claims`, `computation_dependencies`, `semantic_overlap`, `evidence_dependence`, `permitted_composition`, `source_indicators`, `model_owner`, preregistration reference | Measured results, grades, acceptance status, runtime values |
| Evidence | Claim reference, partition/data keys, sample counts, cohort, measured results, uncertainty, controls, correction family/method, corrected thresholds, grade, immutable history | Formula/parameter authority, runtime model values |

A runtime model artifact publishes readings, states, events, levels, progression,
context, and provenance only. It never contains a validation result, evidence
score, grade, or acceptance status. The immutable governance chain is:

```text
claim -> evidence record -> validator decision -> human baseline acceptance
```

A later decision appends a governance record; it never edits the evidence
record. Acceptance status is not a field of the model artifact or the claim
definition.

`qr-governance improvement claim-decision` is the deterministic bridge from a
governance decision record to the append-only claim history consumed by strategy
compilation. It appends `validation_recorded`, `decision_recorded`, `accepted`,
or `retired` with the immutable definition hash, validates the resulting history
with the same fail-closed parser, and never edits the claim definition.

## 2. Claim dependency and relationship registry

The single mixed classification is replaced by four distinct fields:

| Field | Meaning |
|---|---|
| `computation_dependencies` | Shared indicators, registry definitions, and source fields |
| `semantic_overlap` | Similar underlying market constructs and definitions |
| `evidence_dependence` | Observed dependence in research; names evidence, scope, and conditions |
| `composition_policy` | Conditions under which a strategy may use the claims together |

`distinct` means distinct construct definition, not statistical independence.

Claim contract records mirror the relationship registry field-for-field
(`related_claims`, `computation_dependencies`, `semantic_overlap`,
`evidence_dependence`, and `permitted_composition.policy`); the governance
checker fails closed on drift. The 191 historical legacy `price-core` claim
contracts are explicitly exempt from modern pre-registration completeness
(`horizon: legacy` / `evaluation_population: legacy_price_core`) and remain
ineligible for strategy selection.

Every relationship record carries a structured `evidence_dependence` entry
with `scope=<scope>;condition=<condition>;evidence=<repo-relative-evidence-path>`.
Pending placeholders are rejected; every evidence path must exist. Unvalidated,
retired, and closed claims point to a closure or disposition report with a
non-empty condition; accepted claims point to their validation evidence.
Empirically correlated claims remain correlated despite separate IDs and
owners. Claim ownership stays exclusive; an indicator formula is implemented
once in the shared registry/library.

## 3. Strategy v12 validation

Public submission paths reject a legacy strategy combined with
`run.json.models`; the app/worker config loader retains the legacy fixture
shape for direct synthetic harnesses, while accepted-baseline ledger membership
is enforced by the evidence-service submission gate because that service owns
the baseline ledger.

`quantrule.strategy/v12` validates each referenced claim's exact model identity,
exact model baseline reference when declared, accepted A/B status, owner model,
availability and timeframe compatibility, rule compatibility, and the explicit
composition policy for a group of claims. A correlated pair that is not
pre-registered as complementary is rejected or requires the declared strategy
research evidence.

## 4. Grading rubric (D2)

The rubric is common across model families; numerical thresholds are
metric- and construct-specific and frozen before outcomes. A model never gets a
more permissive interpretation because of its identity.

| Criterion | Grade A | Grade B | Grade C | Grade D |
|---|---|---|---|---|
| Construct, causality, availability | Complete and tested | Complete with a documented limitation | Complete but diagnostic value only | Missing or leaked |
| Sample/coverage/power | Pre-registered minimum met | Minimum met with declared power caveat | Underpowered but descriptive | Below minimum or invalid |
| Practical effect size | Meets pre-registered minimum | Meets minimum with limitation | Below practical threshold |Wrong sign or no effect |
| Uncertainty/lower bound | Lower bound clears threshold | Lower bound clears with limitation | Boundary/uncertain | Fails |
| Controls/dependence | Pre-registered controls pass | Minor uncontrolled dependence disclosed | Diagnostic only | Control failure |
| Multiplicity correction | Passes declared programme + family correction | Passes with documented caveat | Exploratory only | Fails correction |
| Replication/stability | Pre-registered folds/instruments stable | Stable with limitation | Single-slice observation | Unstable |
| Reproducibility + validator | Byte-identical and validator record | Byte-identical with limitation | Incomplete | Not reproducible |

Grade A/B layers are eligible only when `predictive_status` is `pass` and the
claim is accepted by a separate human decision. Grade C is diagnostic-only;
grade D blocks promotion. Grade A/B is never evidence of statistical
independence between accepted models.

## 5. Metric-specific threshold rule (D2)

Each claim family freezes its own numeric acceptance values before outcomes:
direction uses barrier net/lift and the matched-barrier base; magnitude uses
`abs_return_atr` or `range_atr` with the positive lower bound; risk uses the
declared calibration/ranking metric (`target_coverage`, `min_rank_ic`, or
`min_ratio`); context uses lift/interaction delta on a named target claim; and
structure uses path reaction or target-before-stop. The same rubric applies to
every model line; only the declared metric and threshold differ.

## 6. Typed evaluator condition gates

- `state_all` clauses evaluate as a conjunction over published readings. A
  clause chooses exactly one mode: `values`/`min`/`max` bounds,
  `match_prediction`, `oppose_prediction`, `match_column`, or `oppose_column`.
  Prediction and cross-column modes compare nonzero signs; a missing or null
  reading fails the clause. `interaction_delta` applies `state_all` to the
  target direction claim, honors `expected_direction: decrease`, and reports
  nominal and campaign-corrected effect bounds.
- Event magnitude and risk claims may filter event entries by one reading with
  `state_column` plus `state_values` or `state_min`/`state_max`, evaluated at
  the event's available bar; a missing reading drops the entry. `state_all` is
  context-only and is rejected on event claims.
- For an event target, an `interaction_delta` prediction-sign clause compares
  the reading sign with the target event's event-direction entry; for an
  indicator target it compares with the target's sign prediction.
- Indicator risk claims retain the rank-IC/top-bottom-ratio calibration path
  (`target_coverage`, `min_rank_ic`, `min_ratio`). Event risk claims use the
  directional conditional-versus-baseline effect with `min_effect`,
  `expected_direction`, campaign-corrected bound, randomization control, and
  calibrated `target_coverage`.

## 7. Dependence-aware evaluator obligations

- Typed magnitude/event/structure/context-interaction contrasts use Newey-West
  Bartlett HAC variance on per-bundle calendar-bar influence series with
  primary bandwidth `3H` (`H = horizon_bars`) and reported sensitivity at `H`,
  `2H`, and `3H`. Indicator risk lower bounds use circular moving-block
  bootstrap with block length `H`. Directional cluster inference keeps
  overlap-aware clusters and fails closed on any contributing singleton bundle;
  no independence-based Wilson fallback is used.
- Linear null controls use seeded block wild sign flips on centered influence
  blocks; risk controls use circular block permutation; directional random and
  shuffle controls use circular moving-block base-outcome resampling and block
  permutation of directions. All are deterministic for a fixed seed.
- Reading and interaction verdicts enforce distinct-instrument replication
  through `min_instruments` using canonical provenance or normalized label
  identity, and report replication count and per-instrument effects. Each
  instrument must meet the declared direction and practical threshold
  (`min_effect`; `min_rank_ic` for risk when declared; strict sign otherwise).
  A pass below `min_instruments` is demoted to fail.
- Control outputs disclose valid draws, exceedance count, minimum attainable
  p-value, and resolution-boundary flag as additive fields. `--shuffle-draws`
  is rejected for reading and `interaction_delta` claims.
- The frozen method and calibration tolerances are recorded in
  [`evaluator-statistical-validity-methodology.md`](../../governance/2026-12-23/evaluator-statistical-validity-methodology.md).
