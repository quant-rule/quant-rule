# v2.2.1 Release Decision and v2.2.0 Withdrawal

- Date: 2026-12-19 (UTC)
- Status: Recorded; approved by human instruction `aprove proceed` and the release rule for a failed release
- Owner: human
- Claim type: Security/release record
- Related: [`v2-2-0-release-decision.md`](v2-2-0-release-decision.md), [`v2.2.0.md`](../../releases/2026-12-19/v2.2.0.md), [`v2.2.1.md`](../../releases/2026-12-19/v2.2.1.md)

## Decision

The tagged `v2.2.0` release workflow failed the strict CVE gate before the image
was published: Grype attributed two Critical `Module::Load` advisories to
`perl-base` (the module is absent) and one unfixed High SQLite CLI-only `.recover`
advisory to `libsqlite3-0` (no CLI is present and no service binary links the
library). The published tag is immutable and is retained as withdrawn.

The superseding `v2.2.1` release removes the unused runtime packages
(`perl-base`, `liblastlog2-2`, `libsqlite3-0`) from the final image instead of
weakening or allowlisting Critical findings. Product behavior, model/strategy
claims, baselines, and the frozen `model:price-core@2026-12-13` /
`MODEL-2026-12-15-01` boundary are unchanged; no production migration,
confirmation access, or new claim acceptance is authorized.
