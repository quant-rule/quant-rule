# Future-Dated Model Freeze Approval — Whole-Project Audit Remediation 2027-01-01

- Date: 2027-01-01 (UTC)
- Status: Approved
- Authority: Human instruction `aprove proceed` on 2027-01-01 approving the proposed plan `docs/execution-plans/2027-01-01/whole-project-audit-remediation.md` (decision D2: new frozen edition on the next unused date)
- Audit findings: `AUD-2026-12-31-01`, `AUD-2026-12-31-14`, `AUD-2026-12-31-15`
- Plan: [`docs/execution-plans/2027-01-01/whole-project-audit-remediation.md`](../../execution-plans/2027-01-01/whole-project-audit-remediation.md)
- Record: [`docs/registry/model-freeze-exceptions.json`](../../registry/model-freeze-exceptions.json)
- Contract: [`docs/architecture/identity-and-naming.md`](../../architecture/identity-and-naming.md)
- Claim type: Behaviour Claim; identity and release-governance policy

## 1. Decision

The human approved the remediation plan including a new immutable model edition
and registry revision for the model event and ELPM corrections:

- `model:price-core@2027-01-06`, correcting `signal.breakout_retest_hold`
  invalidation ordering, side-specific ELPM pressure denominators, and the
  extended-event deduplication key;
- registry revision `2027-01-06.1`, bumping the affected indicator and event
  implementation revisions.

Both are added to `docs/registry/model-freeze-exceptions.json` with approval
date 2027-01-01. All earlier editions and registry revisions remain unchanged
and historical.

## 2. Why 2027-01-06 and 2027-01-06.1

The `price-core` line already has one immutable edition on every UTC day through
2027-01-05, and the identity contract permits one freeze per line per UTC day.
The next unused edition date is therefore 2027-01-06, and the next registry
revision is 2027-01-06.1. The date is future-dated relative to the 2027-01-01
approval and is declared here as a dated exception.

## 3. Boundary

This approval covers only the three named audit corrections and their identity
bookkeeping. It does not accept any claim, baseline, strategy, or release; no
claim is made strategy-eligible and no edge or baseline is accepted. The model
change carries its regression tests, contract and registry updates, golden-lock
update, and Quant Validator record (sequential same-agent pass, not independent):
[`whole-project-audit-quant-validation.md`](whole-project-audit-quant-validation.md).
