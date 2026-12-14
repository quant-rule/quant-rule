# ADR-2026-12-14: Typed Model Claims

- Date: 2026-12-14 (UTC)
- Status: Accepted 2026-12-14
- Contract: [`typed-claims.md`](../../model/2026-12-14/typed-claims.md)
- Supersedes: none
- Claim type: ADR (Architecture Decision)

## Context

The model publishes direction, magnitude, risk, and context measurements. The
validation manifest already names non-directional outcomes: 23 of 69 signal
events are registered as `participation`, `structure`, or `volatility`. The
checker and the research evaluator nevertheless force every signal event into a
directional barrier claim. Context and diagnostic events cannot carry a
predictive claim at all.

The result is a measurement layer tested as if it were a directional forecaster.
Phase 0 found no event family with event-timed information; the only positive
reading family, volume profile, is a persistent state. CELL-03 failed its
one-shot validation. This is not evidence that the model is empty; it is
evidence that the research question and the model contract disagree.

The model must not publish EV, a probability, a fitted score, or a position. The
decision is therefore about the **claim type**, not about adding a statistical
forecast.

## Decision

The model's objective is a causal as-of state partition with typed claims:

- `direction` — sign of the forward path or barrier outcome.
- `magnitude` — absolute return, realized range, MFE/MAE, or continuation.
- `risk` — realized range, downside, tail loss, or drawdown calibration.
- `context` — a change in another claim's effect; filter only.
- `structure` — path reaction at a level or progression reference.
- `diagnostic` — descriptive only.

Each claim carries its own metric, horizon, baseline, and success criterion in
`validation.json`. Direction is one type. A claim type is not inferred from the
event role; it is stated and checked. A `legacy` bridge lets the existing 206
claims migrate without an unverified bulk rewrite; a legacy claim cannot become
a baseline.

The model still publishes numbers only. The strategy composes the claims into
direction, size, and risk; EV remains analytics.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Keep the directional-only gate | It tests 23 non-directional claims as direction and cannot evaluate risk or context |
| Add a probabilistic model | It violates the rule-based, no-statistics-in-the-signal-path constraint |
| Publish EV from the model | It crosses the layer boundary; EV is a strategy/portfolio output |
| Add more indicators | It increases multiple testing without fixing the claim/evaluation mismatch |
| Rewrite all 206 claims at once | It is a large, unreviewable change with a high misclassification risk |

## Consequences

- The model contract, registry README, Model Research, Model Change, and
  Improvement Workflow define claim types and per-type evaluation.
- `validation.json` gains `claim_type` and type-specific fields; the checker
  enforces them and rejects a direction claim on a non-directional outcome
  without a recorded exception.
- A new `qr-governance improvement model-claim` tool evaluates the claim type
  against its own target. Direction dispatch must remain byte-identical to the
  existing `model-prediction` output.
- The model's numeric outputs and identity do not change in this decision. A new
  strategy-readable state is a separate Model Change.
- A risk claim can be useful without a directional edge; a context claim can
  filter without choosing a side. The strategy still needs a source of positive
  expected return.
- The research gate becomes less prone to testing the wrong object, and more
  exposed to claim-classification mistakes. The pilot set and the `legacy`
  bridge limit that risk.

## Links

- [`typed-claims.md`](../../model/2026-12-14/typed-claims.md)
- [`decision-layers.md`](../../architecture/decision-layers.md)
- [`validation.json`](../../registry/validation.json)
- [`model-research.md`](../../workflows/model-research.md)
- [`model-change.md`](../../workflows/model-change.md)
