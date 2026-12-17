# ADR — Rule-Pure Bollinger Bands with Mean Absolute Deviation

- Date: 2026-12-17 (UTC)
- Status: Accepted
- Approved: Human, 2026-12-17 (UTC), instruction `aprove proceed`
- Claim type: ADR (Architecture Decision)
- Related: [`trend-volatility-indicators.md`](../../model/2026-12-17/trend-volatility-indicators.md)

## Context

The signal path permits addition, subtraction, multiplication, division,
comparison, clamp, sign, rounding, and absolute value. Classical Bollinger
Bands use a standard deviation, whose square root is outside that arithmetic
set. The approved `volatility` premise VO-09 names `bollinger_bands` and
explicitly requires an ADR before implementation.

## Decision

Implement `bollinger_bands` as a deterministic mean-absolute-deviation
envelope: `middle = SMA(close, 20)`, `mad = mean(abs(close - middle))`,
`upper = middle + 2 * mad`, `lower = middle - 2 * mad`, and
`bandwidth = (upper - lower) / middle`. All operations are in the permitted
set, causality is unchanged, and the outputs remain numeric with null on
missing denominator.

## Consequences

- The name refers to the MAD envelope contract, not the classical
  standard-deviation formula; claims and documentation must state the MAD
  definition.
- No new dependency or transcendental operation enters the signal path.
- Existing VWAP bands and other readings are unchanged; `price-core` formulas
  are not modified.
