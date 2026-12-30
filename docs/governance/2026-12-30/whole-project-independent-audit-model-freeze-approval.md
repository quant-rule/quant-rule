# Future-Dated Model Freeze Approval — 2026-12-30

- Date: 2026-12-30 (UTC)
- Status: Approved
- Authority: Human instruction `do it now everytyhing even uf exception` on
  2026-12-30, authorizing the model-event audit remediation with the required
  new model edition, registry revision, and declared exception
- Audit findings: `AUD-2026-12-30-80`, `AUD-2026-12-30-81`
- Record: [`docs/registry/model-freeze-exceptions.json`](../../registry/model-freeze-exceptions.json)
- Contract: [`docs/architecture/identity-and-naming.md`](../../architecture/identity-and-naming.md)
- Prior decision: [`docs/governance/2026-12-29/future-dated-model-freeze-approval.md`](../2026-12-29/future-dated-model-freeze-approval.md)
- Claim type: Behaviour Claim; identity and release-governance policy

## 1. Decision

The human authorized the model-event boundary corrections in
`AUD-2026-12-30-80` and `AUD-2026-12-30-81` and approved the required
future-dated freeze:

- `model:price-core@2027-01-03`, for the strict `level.vwap_cross` crossing
  predicate and neutral direction `0` on exact-zero sign transitions of
  `signal.vwap_slope`, `signal.obv_slope`, and `signal.profile_skew`;
- registry revision `2027-01-02.1`, which bumps the changed indicator and event
  implementation revisions.

Both are added to `docs/registry/model-freeze-exceptions.json` with approval
date 2026-12-30. All earlier editions and registry revisions remain unchanged
and historical.

## 2. Why 2027-01-03 and 2027-01-02.1

The `price-core` line already has one immutable edition on every UTC day from
2026-12-29 through 2027-01-02, and the identity contract permits one freeze per
line per UTC day. Reusing or rewriting an earlier identity is forbidden. The
next free edition date is therefore 2027-01-03, and the next registry revision
is 2027-01-02.1.

## 3. Boundary

This approval covers only the two named audit corrections and their identity
bookkeeping. It does not accept any claim, baseline, strategy, or release; no
claim is made strategy-eligible and no edge or baseline is accepted. The model
change still carries its regression tests, contract and registry updates,
golden-lock update, and Quant Validator record.
