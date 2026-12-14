# Typed Model Claims

- Date: 2026-12-14 (UTC)
- Status: Current; approved 2026-12-14
- Model: `model:price-core@2026-12-13`
- Registry: `2026-12-13.1`
- Contract: [`price-core.md`](../2026-12-13/price-core.md)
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

Every active indicator and event has one claim in
[`validation.json`](../../registry/validation.json); the current schema is
`quantrule.validation/v2`. A typed claim carries:

| Field | Meaning |
|---|---|
| `claim_type` | `direction`, `magnitude`, `risk`, `context`, `structure`, `diagnostic`, or `legacy` |
| `metric` | The exact metric the claim predicts, such as `barrier_net`, `abs_return_atr`, `realized_range_atr`, `rank_ic`, or `lift_delta` |
| `horizon_bars` | The claim's forward horizon; not a global default |
| `target_atr`, `stop_atr` | The barrier for a direction or structure claim |
| `baseline` | `matched_barrier`, `unconditional`, `matched_non_event`, or `target_claim` |
| `calibration` | For a risk claim: `target_coverage`, `min_rank_ic`, or `min_ratio` |
| `target_claim` | For a context claim: the registered claim it conditions |
| `source_column` | For a magnitude or risk indicator claim: the registered reading it evaluates |
| `state_column`, `state_values` / `state_min` / `state_max` | For a context claim: the registered state gate |
| `min_effect` | The smallest effect the claim treats as meaningful |
| `notes` | Why an exception or a special target applies |

`legacy` is a migration state, not a claim. A `legacy` claim cannot be cited by
a model baseline or a strategy. Every new or modified claim is typed.

## 5. Evaluation by type

| Type | Evaluation |
|---|---|
| `direction` | Target-before-stop or forward ATR return; direction-matched base; cluster-robust lower bound; random, shuffle, and back-lag controls |
| `magnitude` | Realized absolute return, range, MFE/MAE, or continuation; conditional versus unconditional; cluster-robust difference and seeded controls |
| `risk` | Realized range, downside, tail, or drawdown; rank IC across risk buckets; top/bottom ratio; coverage; no direction hit rate |
| `context` | The target claim inside and outside the state; effect delta, coverage, and cluster-robust interval; no side selection |
| `structure` | Path reaction at the named reference; target-before-stop or hold/break; no side inferred from a neutral event |
| `diagnostic` | Not evaluated for a tradeable claim; descriptive only |

A risk claim is judged by calibration or discrimination, not by directional hit
rate. A context claim is judged by its interaction, not by standalone accuracy.
A magnitude claim is judged by range or absolute return, not by sign.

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

- [`price-core.md`](../2026-12-13/price-core.md)
- [`decision-layers.md`](../../architecture/decision-layers.md)
- [`registry README`](../../registry/README.md)
- [`model-research.md`](../../workflows/model-research.md)
- [`model-change.md`](../../workflows/model-change.md)
- [`metric dictionary`](../../manual/21-metric-dictionary.md)
