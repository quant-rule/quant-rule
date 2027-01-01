# Future-Dated Model Freeze Approval — Fresh Whole-Project Audit Remediation 2027-01-01

- Date: 2027-01-01 (UTC)
- Status: Approved
- Authority: Human instruction `aprove proceed` on 2027-01-01 approving WP-01
  with model edition `model:price-core@2027-01-07` and registry revision
  `2027-01-07.1`
- Audit findings: `AUD-2027-01-01-07`, `AUD-2027-01-01-08`
- Plan: [`docs/execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md`](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md)
- Record: [`docs/registry/model-freeze-exceptions.json`](../../registry/model-freeze-exceptions.json)
- Contract: [`docs/architecture/identity-and-naming.md`](../../architecture/identity-and-naming.md)
- Claim type: Behaviour Claim; identity and release-governance policy

## 1. Decision

The human approved the WP-01 model corrections and their future-dated freeze:

- `model:price-core@2027-01-07`, correcting `chaikin_oscillator` zero-range and
  missing-volume accumulation/distribution null semantics through the shared AD
  line, and evaluating `confirmed_pivot_rejection` against the latest confirmed
  major pivot high and low independently with bearish high rejection precedence
  on a same-bar tie;
- registry revision `2027-01-07.1`, bumping the affected indicator and event
  implementation revisions and recording the exact revised formulas.

Both are added to `docs/registry/model-freeze-exceptions.json` with approval
date 2027-01-01. All earlier editions and registry revisions remain unchanged
and historical.

## 2. Why 2027-01-07 and 2027-01-07.1

The `price-core` line already has one immutable edition on every UTC day through
2027-01-06, and the identity contract permits one freeze per line per UTC day.
The next unused edition date is therefore 2027-01-07, and the next registry
revision is 2027-01-07.1. The date is future-dated relative to the 2027-01-01
approval and is declared here as a dated exception.

## 3. Boundary

This approval covers only the two named audit corrections and their identity
bookkeeping. It does not accept any claim, baseline, strategy, or release; no
claim is made strategy-eligible and no edge or baseline is accepted. The model
change carries its regression tests, contract and registry updates, golden-lock
update, and Quant Validator record (sequential same-agent pass, not independent):
[`fresh-whole-project-audit-quant-validation.md`](fresh-whole-project-audit-quant-validation.md).
