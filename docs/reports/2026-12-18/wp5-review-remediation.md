# WP5 Review Remediation — Record Correction

- Date: 2026-12-18 (UTC)
- Status: Review findings remediated in mutable records; immutable retired claim histories preserved
- Trigger: Human instruction `aprove proceed` after the sequential same-agent review of merged PRs #1733–#1735
- Claim type: Behaviour Claim / record correction

## 1. Scope and boundary

The review identified 12 premises whose evaluated claim definitions did not faithfully test the approved premise and 4 evaluator-stop cells that were presented too close to evaluated outcomes. Immutable `validation.json` definitions/histories were not edited and are not rewritten; their mechanical outcomes remain historical facts. Mutable programme protocols, inventory, relationships, reports, and master status now mark these cells as blocked/unresolved rather than valid resolutions. No claim is accepted, no baseline changed, and no claim was re-run as a variant.

## 2. Reclassified cells

| Premise | Wave | Claim | Previous inventory status | Mechanical outcome | New resolution | Reason |
|---|---|---|---|---|---|---|
| `CA-05` | cross-asset | `CLM-0418` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | Magnitude claim on diagnostic-role dispersion does not satisfy the signal/context role boundary. |
| `CL-04` | calendar | `CLM-0439` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | A directionless 'changes' premise was frozen with an assumed increase direction. |
| `CL-06` | calendar | `CLM-0443` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | No month-turn condition is published; high calendar_seasonality_baseline was substituted as a proxy. |
| `CL-09` | calendar | `CLM-0445` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | A directionless 'changes' premise was frozen with an assumed increase direction and an unrepresented high-volatility-month condition. |
| `CL-10` | calendar | `CLM-0447` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | A directionless 'changes' premise was frozen with an assumed increase direction. |
| `LQ-08` | liquidity | `CLM-0371` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | Only signal.confirmed_pivot_rejection_high was targeted; the premise covers confirmed-pivot rejection events on both sides. |
| `LQ-09` | liquidity | `CLM-0373` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | Only signal.confirmed_pivot_rejection_high was targeted; the premise covers confirmed-pivot rejection events on both sides. |
| `PA-01` | participation | `CLM-0341` | `retired_inconclusive` | `error` | `retired_evaluator_stop` | Evaluator stop: error in eval-all/BTCUSDT-2018/prediction.csv: no prediction rows |
| `PA-02` | participation | `CLM-0342` | `retired_inconclusive` | `error` | `retired_evaluator_stop` | Evaluator stop: error in eval-all/BTCUSDT-2020/prediction.csv: no prediction rows |
| `PA-04` | participation | `CLM-0344` | `retired_inconclusive` | `error` | `retired_evaluator_stop` | Evaluator stop: error in eval-all/BTCUSDT-2018/prediction.csv: no prediction rows |
| `PG-06` | progression | `CLM-0396` | `retired_inconclusive` | `inconclusive` | `retired_claim_mismatch` | The evaluated baseline was matched_non_event, not the premise's pending-target baseline. |
| `PT-08` | path | `CLM-0413` | `retired_inconclusive` | `error` | `retired_evaluator_stop` | Evaluator stop: the interaction claim has no evaluable in/out state entries (in=0, out=3200) |
| `RI-03` | risk | `CLM-0326` | `retired_no_edge` | `fail` | `retired_overlapping_evidence` | Duplicate rank-IC evidence unit with RI-04; overlapping evidence is not two independent resolutions. |
| `RI-04` | risk | `CLM-0327` | `retired_no_edge` | `fail` | `retired_overlapping_evidence` | Duplicate rank-IC evidence unit with RI-03; overlapping evidence is not two independent resolutions. |
| `SE-09` | session | `CLM-0434` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | A directionless 'changes' premise was frozen with an assumed increase direction on the high session_overlap side. |
| `VO-08` | volatility | `CLM-0321` | `retired_no_edge` | `fail` | `retired_claim_mismatch` | Categorical context_code=1 expanding vs coiling codes was tested as a numeric high-vs-low magnitude split, which does not test the premise. |

RI-03 and RI-04 are also marked `dependency_classification: overlapping`, mutually listed in `related_claims`, given explicit `semantic_overlap`, and set to `composition_policy: explicit_evidence_required` in `claim-relationships.json`. Their shared evidence is one rank-IC test, not two independent resolutions.

## 3. Resulting WP5 counts

- Remaining 14 waves: 103 premises resolved for development; 37 blocked/unresolved (21 pre-outcome + 12 claim-mismatch/overlap + 4 evaluator stop).
- All 15 waves: 113 premises resolved for development (10 trend + 103 remaining); 37 blocked/unresolved.
- Registered claims observed mechanically: 147 (0 development pass, 138 fail, 5 insufficient, 4 evaluator stop); no accepted claim or baseline.

## 4. Code and validation hardening

- Reject `state_column`, `state_values`, `state_min`, `state_max`, and `state_all` on direction, structure, indicator magnitude, and indicator risk claims where the evaluator does not consume them.
- Require a present randomization p-value for event controls in risk-event nominal verdicts and all event campaign verdicts; absent controls fail closed.
- Reject non-numeric `min`/`max` bounds in `state_all` instead of silently ignoring them; added focused tests for all three gates.
- Evaluator-stop cells were reclassified as `blocked_evaluator_stop` at remediation and are closed as `retired_evaluator_stop` by the final closure in mutable inventory/protocol records; their immutable retired histories remain unchanged and are annotated as stops.

## 5. Final closure

The 16 reclassified cells here are closed as human-approved retired outcomes without new evidence; see [`programme-2026-12-17-01-final-closure.md`](programme-2026-12-17-01-final-closure.md).
