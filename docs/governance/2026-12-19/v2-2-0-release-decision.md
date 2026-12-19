# v2.2.0 Release Remediation and Tag Decision

- Date: 2026-12-19 (UTC)
- Status: Recorded; approved by human instruction `aprove proceed`
- Owner: human
- Claim type: ADR (Architecture Decision) / release and remediation record
- Related: [`final-closure-decisions.md`](../2026-12-18/final-closure-decisions.md), [`final-closure-decision-addendum.md`](final-closure-decision-addendum.md), [`v2-2-0-release-remediation.md`](../../execution-plans/2026-12-19/v2-2-0-release-remediation.md)

## Decisions approved

1. The confirmed re-review findings `F1`–`F5` are approved for remediation:
   the `price_impact_proxy` zero-volume/zero-range contract fix, canonical OHLCV
   close-convention provenance, partition documentation reconciliation,
   real 15-model orchestration integration coverage, and living-document drift.
2. The human authorizes the `v2.2.0` platform release and annotated tag after the
   remediation and release checks pass. This supersedes only the earlier “no
   release tag” wording for `v2.2.0`; it does not approve production migration.
3. `model:price-core@2026-12-13` and accepted baseline `MODEL-2026-12-15-01`
   remain frozen. No new claim or baseline is accepted, no confirmation or
   validation partition is accessed, and production strategy selection remains
   accept-only A/B claims from accepted model baselines.
4. The existing closure dispositions, negative/retired results, and the frozen
   `ASSESS-2026-12-18-01` dossier snapshot remain historical records. No
   production deployment or migration off `price-core` is authorized.

## Boundary

This decision authorizes the remediation work and the `v2.2.0` release tag only.
It records no model edge, no new claim acceptance, and no production migration.
