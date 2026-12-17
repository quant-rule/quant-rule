# ADR — Narrow Numerical Exception for Choppiness Index

- Date: 2026-12-17 (UTC)
- Status: Accepted
- Approved: Human, 2026-12-17 (UTC), instruction `fix everything now close all gaps` (recorded before confirmation data read)
- Claim type: ADR (Architecture Decision)
- Related: [`model-constructs.md`](../../model/2026-12-17/model-constructs.md), [`choppiness_index` premise PT-10](../../governance/2026-12-17/model-premise-campaign.md)

## Context

Premise PT-10 explicitly requires `choppiness_index`; the classical definition
uses a logarithm. The signal-path numeric contract permits only arithmetic,
comparison, clamp, sign, absolute value, and rounding unless a narrow ADR
authorizes a specific extension.

## Decision

Authorize one deterministic `log10` evaluation only inside the
`choppiness_index` reading: `100 * log10(sum(TR, n) / (max(high, n) -
min(low, n))) / log10(n)` with `n = 14`. The implementation uses a fixed
rational polynomial approximation (no platform libm) so the result is
bit-reproducible across conforming targets; the fixture is pinned by a golden
test. No fitted coefficient, regression, or statistical field enters a model
event value or a strategy decision; the reading remains a deterministic OHLCV
measurement.

## Consequences

- Only `choppiness_index` may call the fixed `log10` helper; any other use
  requires a new ADR.
- `price-core` output is unchanged: the reading is additive under the domain
  wave gate and never published in the frozen legacy artifact.
- A failed or unreviewed ADR leaves PT-10 blocked; it does not block other
  premise families.
