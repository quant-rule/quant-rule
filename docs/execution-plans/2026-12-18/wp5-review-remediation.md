# WP5 Review Remediation — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `aprove proceed` (remediate the review findings)
- Claim type: Behaviour Claim
- Workflow: Audit follow-up + Execution Plan
- Plan and AI log: `docs/execution-plans/2026-12-18/wp5-review-remediation.md`, `docs/ai-transparency-log/2026-12-18/wp5-review-remediation.md`

## 1. Intent

Remediate the findings recorded in the sequential same-agent review of merged
main after PRs #1733–#1735 without rewriting immutable claim history or
accepting any claim/baseline. Fix code fail-open validation/control defects,
reclassify mis-specified WP5 premises so they are not counted as valid
resolutions, disclose overlapping evidence, and distinguish evaluator stops
from evaluated outcomes.

## 2. Scope

Included:

1. Reject state-filter keys on claim types that cannot evaluate them
   (direction, structure, indicator magnitude/risk).
2. Require a present randomization control when an event verdict uses one, and
   validate malformed `state_all` numeric bounds instead of silently ignoring
   them.
3. Reclassify the review's semantic-mismatch premises and evaluator-stop cells
   in the mutable protocol/inventory/report/relationship records; mark the
   RI-03/RI-04 evidence as overlapping and mutually related; update WP5 counts
   and the master/governance/model documents truthfully.
4. Add focused validation/evaluator tests, update changelog/AI log, run the
   full gate, and merge/clean up.

Excluded:

- Rewriting immutable `validation.json` definitions or histories of already
  retired claims; acceptance, baseline change, confirmation access, role
  promotion, formula change, or independent review claims.
- Re-running failed/ambiguous claims as variants.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| RR-01 | Validation/control fixes | State keys rejected on unsupported claim types; event randomization control and malformed bounds fail closed | `cargo test -q -p quantrule-governance validation`, `model_claim` | Pass | validation 21 passed; model_claim 34 passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| RR-02 | WP5 record corrections | Affected premises reclassified; RI-03/RI-04 overlap disclosed; evaluator stops distinguished; docs/counts updated | `qr-governance check --all`; docs review | Complete | 12 mismatch/overlap and 4 stop cells reclassified; RI-03/RI-04 overlap linked; remediation report and counts updated; governance passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| RR-03 | Full gate | fmt/clippy/tests/governance/gate pass | `cargo fmt --all -- --check`, `tools/gate.sh` | Pass | fmt, governance check, and full `tools/gate.sh` passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
