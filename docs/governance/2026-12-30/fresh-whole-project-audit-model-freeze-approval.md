# Future-Dated Model Freeze Approval — Fresh Audit 2026-12-30

- Date: 2026-12-30 (UTC)
- Status: Approved
- Authority: Human instruction `APPROVE PROCEED` on 2026-12-30, authorizing
  remediation of findings `AUD-2026-12-30-86` and `AUD-2026-12-30-87` with the
  required new model edition, registry revision, and declared exception
- Audit findings: `AUD-2026-12-30-86`, `AUD-2026-12-30-87`
- Record: [`docs/registry/model-freeze-exceptions.json`](../../registry/model-freeze-exceptions.json)
- Contract: [`docs/architecture/identity-and-naming.md`](../../architecture/identity-and-naming.md)
- Prior decision: [`docs/governance/2026-12-30/whole-project-independent-audit-model-freeze-approval.md`](whole-project-independent-audit-model-freeze-approval.md)
- Claim type: Behaviour Claim; identity and release-governance policy

## 1. Decision

The human authorized the model-event corrections in `AUD-2026-12-30-86` and
`AUD-2026-12-30-87` and approved the required future-dated freeze:

- `model:price-core@2027-01-04`, for `signal.cmf_cross` direction following
  the CMF cross and numeric-target measured-move state/hit identity;
- registry revision `2027-01-03.1`, which bumps the changed `cmf`,
  `measured_move_targets`, and affected event implementation revisions.

Both are added to `docs/registry/model-freeze-exceptions.json` with approval
date 2026-12-30. All earlier editions and registry revisions remain unchanged
and historical.

## 2. Why 2027-01-04 and 2027-01-03.1

The `price-core` line already has one immutable edition on every UTC day from
2026-12-29 through 2027-01-03, and the identity contract permits one freeze per
line per UTC day. Reusing or rewriting an earlier identity is forbidden. The
next free edition date is therefore 2027-01-04, and the next registry revision
is 2027-01-03.1.

## 3. Boundary

This approval covers only the two named audit corrections and their identity
bookkeeping. It does not accept any claim, baseline, strategy, or release; no
claim is made strategy-eligible and no edge or baseline is accepted. The model
change still carries its regression tests, contract and registry updates,
golden-lock update, and Quant Validator record.
