# Future-Dated Model Freeze Approval — 2026-12-29

- Date: 2026-12-29 (UTC)
- Status: Approved
- Authority: Human instruction `APROVE PROCEED` on 2026-12-29, following the
  decision request for `AUD-2026-12-29-03`
- Audit finding: `AUD-2026-12-29-03`
- Record: [`docs/registry/model-freeze-exceptions.json`](../../registry/model-freeze-exceptions.json)
- Contract: [`docs/architecture/identity-and-naming.md`](../../architecture/identity-and-naming.md)
- Claim type: Behaviour Claim; identity and release-governance policy

## 1. Decision

The human approved the declared-exception remediation option for
`AUD-2026-12-29-03`. The existing future-dated model editions
`model:price-core@2026-12-30`, `2026-12-31`, `2027-01-01`, and `2027-01-02`, and
the future-dated registry revisions `2026-12-30.1`, `2026-12-31.1`, and
`2027-01-01.1`, are recorded as dated human-approved exceptions. The earlier
`model:price-core@2026-12-29` edition remains covered by its separate recorded
2026-12-28 one-freeze-per-day exception.

No model edition, registry revision, validation claim, formula, baseline, or
historical record is re-dated or rewritten. Any later future-dated model
edition or registry revision must be added to the exception record with an
explicit human approval date before the gate accepts it.

## 2. Why not re-freeze on 2026-12-29

The model identity rule permits one freeze per line per UTC day. On 2026-12-29
the line `price-core` already has the immutable, human-approved
`model:price-core@2026-12-29` edition, and every intermediate date through
`2027-01-02` is occupied by an immutable edition. Creating a new edition on the
current UTC day would require reusing an identity or rewriting historical
claims, both of which the identity contract forbids. The declared-exception
path preserves the immutable history and makes the remaining future dates
explicit and auditable.

## 3. Boundary

This decision does not accept any claim, baseline, strategy, or release. It does
not approve a future model behavior change; any such change still requires the
Model Change workflow and a new human freeze decision. The `model-dates`
governance checker enforces that undeclared future-dated model editions,
registry versions, and claim dates fail the gate.
