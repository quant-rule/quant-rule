# QuantRule — Kata

## Description

QuantRule turns an OHLCV hypothesis into reproducible, portfolio-constrained evidence that stays auditable after the submitting client closes. It separates rule-based edge from randomness and overfitting; not a prediction engine. A negative result is valid and the workflow can stop.

## Users

Multiple individual systematic researchers on one machine or a small internal server, each owning private profiles. A reviewer reproduces a result from a portable bundle, image digest, and canonical digest without an account. One operator runs the stack.

## Requirements

1. Accept candle uploads, identify bytes by content (`data_version`), and retain OHLCV series and timeframe ladder.
2. Measure every timeframe with deterministic readings, states, confirmed levels, events, progression, context; publish numbers, nulls, codes, never labels.
3. Evaluate model, strategy, execution, and portfolio constraints in one deterministic run with costs and no look-ahead.
4. Return `202` and continue after the client closes; expose the same capabilities through browser and shell, with parity tested.
5. Produce a bundle with provenance naming data version, config hash, model identity, image digest, canonical digest; refuse an incomplete bundle.
6. Make every command, argument, and output discoverable from help and identical interactively and non-interactively.
7. Start with one command on a Docker machine and one gateway port; offer a headless CLI needing no Docker and reading no local data.
8. Require an email account for multi-user deployment, including remote clients over HTTPS; keep candle data on the operator's network.

## Additional context

Candles only; deterministic rule-based signals, no statistical/ML path; no clock, unseeded randomness, or unordered iteration in signals. Service-Based Architecture: seven services, one image; data, control, and research planes. See [`docs/architecture/kata.md`](../../../architecture/kata.md). Clients: browser + shell on `quantrule.api/v1`; Windows/Linux; desktop retired; macOS unsupported. Non-goals: teams, sharing, tenancy, billing, cloud runtime, public download page, live trading, HA/failover (Real HA non-goal; lab max `Simulated HA`), profitability claims. Same inputs + image digest → same canonical digest; cross-machine is reviewer-executed.
