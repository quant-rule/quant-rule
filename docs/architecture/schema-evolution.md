# Schema Evolution and Compatibility Policy

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`migrations.md`](migrations.md), [`data-governance.md`](data-governance.md), [`data-authority.md`](data-authority.md)
- Claim type: Behaviour Claim

Contracts under `quantrule.*/v1`, manifests, bundles, and artifacts evolve
additively within a schema version and require a new version for a breaking
meaning change. This page states the compatibility expectations and where they
are tested.

## 1. Compatibility policy

| Contract family | Backward (new reader, old data) | Forward (old reader, new data) | Breaking change rule |
|---|---|---|---|
| `quantrule.api/v1` request/response types | Current reader parses prior `v1` fixtures; missing optional fields use documented defaults | Unknown additive object fields are ignored by tolerant readers; `deny_unknown_fields` request types reject unknown fields and require a new schema version | New schema/version or new endpoint/command contract; human approval |
| `quantrule.internal/v1` run manifest | Current `RunManifest::from_bytes` accepts the checked-in `v1` fixture | Additive unknown fields are accepted; schema string change is refused | New `quantrule.run-manifest/vN` reader and migration plan |
| Improvement run manifest | `quantrule.improvement-run/v3` parses the checked-in fixture | Strict reader rejects unknown fields; historical `v2` and unknown schemas are refused, so adding a field requires a new schema version | New manifest schema; never rewrite stored records |
| Stage manifest / config bundle / model bundle | Current `vN` reader accepts its checked-in fixture / roundtrip | Additive optional fields only; required-field or identity change is a new version | Version bump plus stage/runtime compatibility test |
| Research protocol | `quantrule.research-protocol/v1` checker accepts all required fields and reported-metric subset | New optional fields may be added; missing seed/correction/sample or undeclared reported metrics fail | New protocol schema; historical wave protocols untouched |
| Artifacts / canonical digest | `canonical_digest` keeps the documented file-selection rule; provenance changes do not alter digest | New artifact names that match no canonical rule are excluded; changing rule is an ADR | Rule change is an ADR + golden fixture update |

## 2. Migration and review rules

- Prefer additive expand/contract (`migrations.md`): add optional field/table,
  switch readers/writers, remove only after the rollback window.
- A breaking contract change needs a human decision, a new version, and a
  migration/dual-read plan; never silently reinterpret an existing field.
- Historical records are immutable: a new rule applies prospectively or via a
  new versioned schema; old records stay readable under their schema.
- Fixtures live beside the contract test (`crates/quantrule-api/tests/fixtures`,
  `crates/quantrule-service-api/tests/fixtures`); update fixtures only when an
  intentional additive change is documented in the same change.

## 3. Evidence

- `crates/quantrule-api/tests/compatibility.rs`: improvement v3 fixture,
  historical/unknown schema rejection, strict unknown-field rejection, missing
  seed and tier failure.
- `crates/quantrule-service-api/tests/compatibility.rs`: run-manifest v1 fixture,
  wrong schema rejection, additive field.
- Existing roundtrip/idempotence tests in `quantrule-api`, `quantrule-app`, and
  `quantrule-service-api` cover canonical bytes and pack identity; the
  `contract check` and client-parity checks guard the gateway surface.
