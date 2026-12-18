# AI Transparency Log — WP5 Review Remediation

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `wp5-review-remediation`; no issue assigned
- Plan: `docs/execution-plans/2026-12-18/wp5-review-remediation.md`
- Branch: `fix/wp5-review-remediation`

## Intent and boundary

Remediate the sequential same-agent review findings from merged PRs
#1733–#1735: validate unsupported state filters, require event randomization
controls, reject malformed bounds, and correct WP5 mutable records so
mis-specified premises, overlapping evidence, and evaluator stops are not
presented as valid independent resolutions. Immutable retired claim
definitions/histories are preserved; no acceptance, baseline, confirmation
access, or independent review is claimed.

## Implemented

- Added `state_keys.rs` validation to reject state-filter keys on direction,
  structure, indicator magnitude, and indicator risk claims where the evaluator
  does not consume them; added validation tests.
- Hardened `state_all` bound parsing so non-numeric `min`/`max` are rejected;
  added a validation test.
- Required a present randomization control in risk-event nominal verdicts and all
  event campaign verdicts; added an event-control test.
- Reclassified 12 semantic-mismatch/overlap premises and 4 evaluator-stop cells
  in mutable protocols, campaign inventory, and claim relationships; linked
  RI-03/RI-04 as overlapping evidence with `explicit_evidence_required`; wrote
  `docs/reports/2026-12-18/wp5-review-remediation.md`; updated the original
  report, model contract, governance/programme docs, master WP5 row, registry
  note, and changelog. Immutable validation histories were preserved.

## Verification

- `cargo test -q -p quantrule-governance validation` — 21 passed.
- `cargo test -q -p quantrule-governance model_claim` — 34 passed.
- `cargo run -q -p quantrule-governance -- check --all` — passed.
- `cargo fmt --all -- --check` — passed.
- `tools/gate.sh` — full gate passed with the worktree-local target.
- Sequential same-agent verification, not independent.
