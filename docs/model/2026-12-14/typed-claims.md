# Typed Model Claims

- Date: 2026-12-14 (UTC)
- Updated: 2026-12-16 for immutable claim identities and append-only history; 2027-01-01 for the 2027-01-06 current model edition (prior 2026-12-30 for the 2027-01-05 edition)
- Status: Current; approved 2026-12-14
- Model: `model:price-core@2027-01-06`
- Registry at model freeze: `2027-01-06.1`; validation schema `quantrule.validation/v3` since 2026-12-16
- Contract: [`price-core.md`](../2027-01-06/price-core.md)
- Decision: [`typed-model-claims.md`](../../adr/2026-12-14/typed-model-claims.md)
- Claim type: model contract; no strategy, EV, or edge claim

## 1. Purpose

This document fixes what the model publishes and how each published claim is
evaluated. The model is not a directional predictor. It publishes a causal,
as-of market state and a typed claim about the conditional distribution of
forward outcomes. Direction is one claim type; magnitude, risk, context,
structure, and diagnostic outputs are first-class.

EV is not a model output. The strategy composes the model's claims into a
position; analytics estimates EV from the strategy, execution, and portfolio
chain. A model can be useful for sizing or risk without a directional edge, and
a directional model can still lose after costs.

## 2. Objective

> For every configured timeframe and closed bar, publish a causal as-of state
> and a set of typed, falsifiable claims about the conditional distribution of
> forward outcomes — direction, magnitude, risk, and context — so a strategy can
> decide direction, size, and risk without computing an indicator; the model
> succeeds when each claim is calibrated or discriminating on unseen data
> against its own null, and it never publishes EV, probability, or a position.

## 3. Claim types

| Type | Published by | Claim target | Primary metric | Strategy use |
|---|---|---|---|---|
| `direction` | signal, level, divergence events | sign of the forward path or barrier outcome | lift, mean net R | choose side |
| `magnitude` | momentum, range, volatility-term, compression | absolute return, realized range, MFE/MAE, continuation | mean difference, ratio, continuation rate | time entry, size, filter |
| `risk` | ATR, downside risk, drawdown, volatility asymmetry | realized range, downside, tail loss, drawdown | rank IC, top/bottom ratio, risk ratio, coverage | size, stop, exposure |
| `context` | RVOL, ADX, context code, profile, session, breadth | change in another claim's effect | lift delta, mean-R delta, risk ratio | filter only |
| `structure` | pivots, levels, progression | level hold/break, progression path | path reaction, target-before-stop | side or filter |
| `diagnostic` | descriptive readings and events | none | none | never |

A `direction` claim may be attached only to an event whose registered claim is
directional. A `participation`, `volatility`, or `structure` claim is not
silently evaluated as a direction claim. An exception requires an explicit
`claim_type: direction`, a written rationale in the claim notes, and Quant
Researcher approval.

## 4. Claim contract

Every active indicator and event has at least one claim in
[`validation.json`](../../registry/validation.json); the current schema is
`quantrule.validation/v3`. A claim has a stable immutable identity
(`claim_id`, format `CLM-<digits>`), a subject (`subject`, kind `indicator` or
`event`), an immutable `definition` bound by `definition_sha256`, and an
append-only `history` of `seq`/`date`/`event`/`actor`/state events. The current
state is derived from the latest history event: `predictive_status`,
`trust_grade` (`A`/`B`/`C`/`D` or null), and `acceptance_status`
(`not_accepted`/`accepted`/`retired`/`superseded`). Editing a definition under
the same `claim_id` is rejected by the checker; a changed target, metric,
horizon, or rule is a new claim record, not an overwrite.

A typed claim definition carries:

| Field | Meaning |
|---|---|
| `claim_type` | `direction`, `magnitude`, `risk`, `context`, `structure`, `diagnostic`, or `legacy` |
| `metric` | The exact metric the claim predicts, such as `barrier_net`, `abs_return_atr`, `realized_range_atr`, `rank_ic`, `lift_delta`, `segment_return_atr`, `segment_range_atr`, or `interaction_delta` |
| `horizon_bars` | The claim's forward horizon; not a global default |
| `target_atr`, `stop_atr` | The barrier for a direction or structure claim |
| `baseline` | `matched_barrier`, `unconditional`, `matched_non_event`, or `target_claim` |
| `calibration` | For a risk claim: `target_coverage` (minimum fraction of outcome-valid bars with a defined reading), `min_rank_ic`, or `min_ratio` |
| `target_claim` | For a context claim: the registered `claim_id` it conditions |
| `source_column` | For a magnitude or risk indicator claim, or an indicator-state direction claim: the registered reading it evaluates |
| `state_column`, `state_values` / `state_min` / `state_max` | For a context claim: the single registered state gate |
| `state_all` | For a context claim: conjunctive clauses with `column` plus `values`/`min`/`max` (`min_exclusive`/`max_exclusive` optional) or `match_prediction` comparing the reading sign with the prediction direction |
| `expected_direction` | For a magnitude claim: `increase` (default) or `decrease`; a decrease requires the effect at or below `-min_effect` with an upper confidence bound below zero |
| `min_effect` | The smallest effect the claim treats as meaningful |
| `notes` | Why an exception or a special target applies |
| `source_version`, `model_version` | Source/contract version and model identity the claim was registered against |
| `units`, `timeframes`, `preregistration`, `data_partitions`, `validation_results` | Measurement metadata and evidence references |

`legacy` is a migration state, not a claim. A `legacy` claim cannot be cited by
a model baseline or a strategy. Every new or modified claim is typed. Only
claims whose latest history state is `accepted` with trust grade `A` or `B` and
`predictive_status: pass` are eligible for ordinary strategy consumption. Grade
`C` is diagnostic-only; grade `D`, legacy, pending, retired, superseded, and
unaccepted claims are ineligible. An evaluator writes a validation result or
grade; it never automatically accepts a claim.

## 5. Evaluation by type

| Type | Evaluation |
|---|---|
| `direction` | Target-before-stop or forward ATR return; event `direction_code` at `available_bar_index` or indicator-state reading sign; direction-matched base; overlap-aware cluster lower bound; block-preserving random, shuffle, and back-lag controls |
| `magnitude` | Realized absolute return, range, MFE/MAE, or continuation; conditional versus unconditional; HAC dependence-aware difference and block-preserving seeded controls; distinct-instrument replication; `expected_direction` applies to the signed effect and its confidence bound |
| `risk` | Realized range, downside, tail, or drawdown; rank IC across risk buckets; top/bottom ratio; coverage; moving-block bootstrap bounds and block-preserving control; no direction hit rate |
| `context` | The target claim inside and outside the state; effect delta, coverage, and HAC dependence-aware interval; `lift_delta` also uses the direction path controls; no side selection |
| `structure` | Path reaction at the named reference; target-before-stop or hold/break; no side inferred from a neutral event |
| `diagnostic` | Not evaluated for a tradeable claim; descriptive only |

A risk claim is judged by calibration or discrimination, not by directional hit
rate. A context claim is judged by its interaction, not by standalone accuracy.
A magnitude claim is judged by range or absolute return, not by sign.

### 5.1 Reading metric definitions

All magnitude/risk metrics are computed causally from the entry bar and the
forward close/high/low window; an unsupported metric is an error, never a
fallback. Entry-to-future values use the entry close `P0`, forward high/low
`Hmax`/`Lmin`, forward closes `C`, and `ATR0`:

| Metric | Formula and meaning |
|---|---|
| `abs_return_atr` | `abs(exit_close - P0) / ATR0` over the horizon |
| `range_atr`, `realized_range_atr` | `(Hmax - Lmin) / ATR0` over the forward window |
| `downside_atr` | `max(0, P0 - Lmin) / ATR0` |
| `tail_loss_atr` | `max(0, P0 - min(C)) / ATR0`; adverse close excursion from entry |
| `drawdown_atr` | maximum peak-to-trough decline of the forward close path, with `P0` as the initial peak, divided by `ATR0` |
| `mfe_atr` | `max(0, Hmax - P0) / ATR0`; long-side favorable excursion |
| `mae_atr` | `max(0, P0 - Lmin) / ATR0`; long-side adverse excursion |

Short-side strategies map favorable and adverse excursions by side; the
direction-neutral evaluator publishes the long-side convention above.

### 5.2 Risk calibration, inference, and stability

A risk claim's verdict requires every declared calibration criterion:
`coverage` is `valid reading entries / outcome-valid bars` and must meet
`target_coverage` when declared; `rank_ic` must meet `min_rank_ic` and its
deterministic moving-block bootstrap lower bound must be positive;
`top_bottom_ratio` must meet `min_ratio` and its deterministic moving-block
bootstrap lower bound must exceed `1.0`. The output also reports `monotonicity`
across value-ordered quintiles and `stability` (per-bundle rank-IC positive
share). The moving-block bootstrap resamples circular contiguous blocks of
time-ordered entries per bundle with block length equal to the claim horizon
and the recorded seed and draw count.

### 5.3 Partition, continuity, and replication rules

- A missing timestamp never satisfies a split filter; split checks fail closed.
  Readings require the `timestamp` column and a timestamp on every row.
- Bar indices must be consecutive (step one); timestamps must advance by a whole
  multiple of the timeframe. A jump greater than one timeframe is a recorded
  market gap; an outcome whose horizon spans a gap is excluded rather than
  evaluated across it.
- Instrument replication counts distinct instrument identities, not bundles.
  Identity is read from provenance (`instrument`, `spec.instrument`,
  `config.data.instrument`, or `config.instrument`); a bundle label with a
  trailing year suffix (`-YYYY`/`_YYYY`) is normalized to its instrument stem
  when provenance has no identity. Year folds and provenance `regime` folds are
  reported separately and never count as independent instruments.
- Typed reading and interaction claims enforce the declared `min_instruments`
  count: per instrument, the effect must follow the declared direction and meet
  the declared `min_effect` (and `min_rank_ic` when a risk claim declares it),
  with a strict nonzero sign when the threshold is zero or absent
  (conditional-minus-baseline for events, rank IC for risk, high-minus-low for
  magnitude/structure, in-state-minus-out-state for interaction) before that
  instrument counts. The claim output reports `replication`,
  `instrument_effects`, and `min_instruments`; a pass without the required
  distinct positive instruments is demoted to fail.

### 5.4 Correlated-event voting

A model-spec vote counts at most one vote per event family `(event_type,
subtype)` per bar. Correlated events in one family contribute one vote when
they agree; opposite sides in the same family cancel that family's vote for the
bar. Independent families still count separately, and the rule applies to both
`vote` and `direction` prediction kinds.

### 5.5 Dependence-aware inference, controls, and resolution disclosure

- Typed-claim magnitude, event, structure, and context-interaction contrasts use
  a per-bundle calendar-bar influence series with Newey-West Bartlett HAC
  variance at primary bandwidth `3H` for `H = horizon_bars`; sensitivity is
  reported at `H`, `2H`, and `3H` with the primary scale marked. The previous
  fixed `bar.div_euclid(horizon)` block independence assumption is retired.
- Linear magnitude/event/structure controls use seeded block wild sign flips on
  centered influence block sums with block length `H`; risk controls use
  circular block permutation of time-ordered outcomes with block `H`; the
  directional path uses circular moving-block base-outcome bootstrap and block
  permutation of directions. Controls preserve the declared temporal blocks
  and are deterministic for a fixed seed.
- `cluster_stats` fails closed when any contributing bundle has fewer than two
  clusters; it returns no standard error and the evaluator does not substitute
  an independence-based Wilson bound.
- Control outputs disclose requested/effective draws, exceedance count, minimum
  attainable p-value, and resolution-boundary flag
  (`random_*`/`shuffle_*` fields; the claim output reports the equivalent
  `random_valid_draws`, `random_exceedances`, `random_min_attainable_p`, and
  `random_at_resolution_boundary`). The methodology is frozen in
  `docs/governance/2026-12-23/evaluator-statistical-validity-methodology.md`.
- `--shuffle-draws` is a direction/context `lift_delta` control; typed reading
  and `interaction_delta` claims reject an explicitly supplied flag, and
  reading claims use `--random-draws`.

## 6. Model success and baseline

A model claim passes when its pre-registered effect survives on unseen data
against its own null, with the declared sample, cluster, control, timing or
calibration, and replication criteria. A model baseline is a **claim set**, not
only a directional event. A direction claim may choose a side; a context claim
may filter; a risk claim may size or stop; a diagnostic never enters a decision.

A failed claim is retired. It is not retried as a variant with a different
event, timeframe, horizon, target, stop, filter, or cost. A new hypothesis needs
a new premise and a new pre-registration.

## 7. Non-goals

- No probability, EV, confidence, fitted score, or machine-learning output.
- No price forecast, composite buy/sell number, or position.
- No cross-timeframe aggregate; the model is per timeframe.
- No diagnostic field in a strategy decision.
- No statistical or fitted field in the signal path; statistics serves
  evaluation only.

## 8. Related documents

- [`price-core.md`](../2027-01-06/price-core.md)
- [`decision-layers.md`](../../architecture/decision-layers.md)
- [`registry README`](../../registry/README.md)
- [`model-research.md`](../../workflows/model-research.md)
- [`model-change.md`](../../workflows/model-change.md)
- [`metric dictionary`](../../manual/21-metric-dictionary.md)
