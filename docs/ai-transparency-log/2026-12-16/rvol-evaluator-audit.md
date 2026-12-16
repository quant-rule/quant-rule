# RVOL Evaluator Audit — AI Transparency Log

- Date: 2026-12-16 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/audits/2026-12-16/rvol-evaluator-audit.md`
- Claim type: Behaviour Claim; read-only audit record, no model or edge claim

## Intent and boundary

At the human's direction, the agent audited the `PROGRAM-2026-12-16-01` RVOL
characterization evaluator against the charter, frozen protocol, development
evidence, and expert diagnosis `ASSESS-2026-12-16-01`. The audit was read-only:
no code, test, claim, registry, published evidence, or protocol was changed and
no remediation was implemented. Findings are `Open` in a `Draft` audit for the
Planner.

## Verification and evidence

| Item | Observed |
|---|---|
| Baseline | Read-only inspection from main commit `247bb42c` in a dedicated audit worktree |
| Diagnosis checks | Confirmed all six diagnosed evaluator defects by code, contract, test, and recorded-output inspection |
| Additional checks | Confirmed singleton-stratum variance omission, unenforced admissible-year/exclusion amendment, and matched non-overlap double counting |
| Recorded output | Read `rvol-characterization-development.json`: B-RANGE reports 2,549 matched pairs, passes preflight, and is retired; data-quality report lists 14 admissible instrument-years (2,800 pairs required at 200 per cell) |
| Existing tests | `cargo test -p quantrule-governance model_characterization` passed 23 tests; two tests explicitly codify the invalid randomization expectation and matched-pair event/control time equality |
| Audit record | Written `docs/audits/2026-12-16/rvol-evaluator-audit.md` with 3 Critical, 5 Major, and 1 Minor Open finding, evidence, options, recommendations, and verification criteria |

## Learning

- The charter itself (`model-rvol-characterization.md` §6 item 4) defines the
  randomization null as labelled block resampling with replacement, so fixing
  the code alone would not fix the methodology. The Planner must route a
  statistical-contract revision through the Quant roles.
- The passing test suite is not evidence of statistical validity: it asserts
  the defective behavior (`p == 1.0` for a constant positive effect and equal
  event/control block identity).
- The audit did not rerun raw local bundles; its conclusions about recorded
  verdicts come from the implemented gate/estimator logic and recorded counts,
  and that limitation is stated in the audit document.
