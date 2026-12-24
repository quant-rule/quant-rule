# Decision Layers and Evidence Boundary

- Date: 2026-12-14 (UTC)
- Status: Current; approved 2026-12-14
- Part of: [`README.md`](README.md)
- Contract: [`AGENTS.md`](../../AGENTS.md) section 2 and section 3
- Related: [Model contract](../model/2026-12-24/price-core.md),
  [engine artifacts](../config/2026-11-06/engine-artifacts.md),
  [Improvement Workflow](../workflows/improvement-workflow.md),
  [Model Research](../workflows/model-research.md),
  [Strategy Research](../workflows/strategy-research.md),
  [Portfolio Research](../workflows/portfolio-research.md),
  [metric dictionary](../manual/21-metric-dictionary.md)
- Claim type: Behaviour Claim

## 1. Purpose

This document fixes the one-way boundary between the model, strategy, execution,
portfolio, and analytics layers. It answers what each layer publishes, what it
must never publish, and how a no-edge result is diagnosed before anyone changes
a tier.

The model owns information. The strategy owns the mapping from information to
positions. Execution turns positions into fills. Portfolio turns fills into cash
and equity. Analytics evaluates the chain and never feeds a decision.

## 2. Layer outputs

| Layer | Publishes | Does not publish | Evidence |
|---|---|---|---|
| Model | Readings, discrete states, event records, confirmed levels, progression legs, context, coverage, and one typed claim per published indicator/event | EV, probability, fitted score, label, position | Conditional forward behaviour per claim type: directional lift, magnitude, risk calibration, context interaction, stability, coverage, causality |
| Strategy | Decisions: side, entry, exit, reason, conditions, as-of context | Fills, cash, P&L | Net EV, profit factor, drawdown, trade count on unseen data |
| Execution | Orders, fills, rejections, fees, slippage | Direction | Fill quality and realized cost |
| Portfolio | Positions, cash, equity, trades, metrics | Signal | Account return, drawdown, exposure, holdout |
| Analytics | EV, profit factor, drawdown, IC, significance | Decisions | Evaluation only; it never feeds a rule |

The stage artifact contracts are in
[`engine-artifacts.md`](../config/2026-11-06/engine-artifacts.md). This document
does not repeat their file and field lists.

## 3. Model output

The model publishes the per-timeframe state vector and event stream:

- **Readings:** EMA, RSI, ATR, RVOL, MACD, ADX, VWAP, profile, momentum,
  volatility asymmetry, downside risk.
- **States:** ordinal codes such as `ema_stack`, `rsi_zone`, `adx_regime`,
  `vol_regime`, `structure_state`, `progression_stage`.
- **Events:** typed level, divergence, and signal records with direction,
  occurrence bar, availability bar, and measured values.
- **Levels, progression, context, coverage.**

An event direction is a deterministic directional claim, not a probability. A
missing measurement is null with an unavailable reason; it is never zero.

Every published indicator and event also carries one **typed claim**. The types
are `direction`, `magnitude`, `risk`, `context`, `structure`, and `diagnostic`.
Direction is one type: momentum is a magnitude, risk is a distributional
property, and context conditions another claim. The contract is
[`typed-claims.md`](../model/2026-12-14/typed-claims.md).

## 4. Quant framing

Let `X_t` be the model state at bar `t`, `w_t` the strategy position, `r_{t+1}`
the forward return, and `c` the cost.

```text
model information = E[r_{t+1} | X_t] - E[r_{t+1}]
strategy P&L      = G_t = w_t * r_{t+1} - c * |w_t - w_{t-1}|
edge / EV         = E[G_t] estimated out-of-sample after costs
```

A model can contain information and a strategy can still lose after costs. A
model with no information cannot be rescued by a better rule, except through a
structural risk premium or an execution advantage. Changing the model because a
strategy failed is usually the wrong diagnosis.

## 5. What the model does not output

The model does not publish EV, a probability of profit, a fitted prediction, a
confidence score, a composite score, a strategy decision, a fill, cash, equity,
or P&L. It also does not publish a cross-timeframe aggregate; a reporting
consumer computes descriptive cross-timeframe views. A strategy may read only
registered `signal` and `context` events and states; a `diagnostic` never enters
a decision. A deterministic directional claim is allowed; a probability is not.

## 6. Diagnosis before a program

Phase 0 is read-only and uses `model_dev`. It measures whether the current model
families contain forward information: conditional lift, stability across regimes,
coverage, and cluster counts. It does not read strategy P&L.

| Outcome | Route | Not allowed |
|---|---|---|
| Information missing | Model amplification or Model Change | Strategy runs |
| Information present but rule failed | Strategy Research | Model change to rescue the rule |
| Strategy EV present but account outcome poor | Execution or Portfolio Research | Re-tuning the strategy |
| Data or program defect | Audit or Data Lifecycle | Any tier run |

The diagnosis record is a dated `docs/reports/<YYYY-MM-DD>/<scope>-diagnosis.md`.
The phase and its gates are in the
[Improvement Workflow](../workflows/improvement-workflow.md).

## 7. Autonomous campaign

The product command path never submits, compares, or accepts a run on its own.
An agent operator may run an **approved, bounded autonomous campaign**:

- generate, run, rank, and propose exploratory cells;
- record every cell and every failure, including abandoned ideas;
- apply a multiple-testing correction that covers the whole campaign;
- declare the selection rule before the first run;
- stop at the campaign budget, a falsified premise, or the human's stop.

The campaign may not promote a cell to validation, accept a baseline, reuse a
validation partition, hide a failed cell, or change the event, timeframe,
target, stop, horizon, filter, or cost after seeing a result. Validation and
holdout access remain human-approved and one-shot. A failed cell is retired, not
retried as a variant.

## 8. Authority map

| Question | Authority |
|---|---|
| What does the model publish? | [Model contract](../model/2026-12-24/price-core.md); [engine artifacts](../config/2026-11-06/engine-artifacts.md) |
| What may a strategy read? | [Strategy configuration](../config/2026-11-06/strategy-config.md); [Strategy Research](../workflows/strategy-research.md) |
| How is a run identified and recorded? | [Run contract](../workflows/run-contract.md) |
| How is a model baseline accepted? | [Model Research](../workflows/model-research.md); [Improvement Workflow](../workflows/improvement-workflow.md) |
| How is a strategy validated? | [Strategy Research](../workflows/strategy-research.md) |
| How is the portfolio holdout opened? | [Portfolio Research](../workflows/portfolio-research.md) |
| How is EV measured? | [Metric dictionary](../manual/21-metric-dictionary.md) |
| How are programs and campaigns bounded? | [Research Mandate](../governance/2026-11-04/research-mandate.md); [charter template](../governance/2026-11-04/program-charter-template.md) |

## 9. Non-goals

- This document does not define an indicator, event, strategy, execution, or
  portfolio rule.
- It does not approve a model, strategy, or portfolio baseline.
- It does not permit a cross-timeframe model aggregate or a diagnostic field in
  a strategy.
- It does not replace the stage artifact contract or the research workflows.
