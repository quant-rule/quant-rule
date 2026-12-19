# PROGRAM-2026-12-17-01 — Final WP5 Closure Record

- Date: 2026-12-18 (UTC)
- Status: Closed for development; all 150 premises have final dispositions; no accepted claim or baseline
- Program: `PROGRAM-2026-12-17-01`
- Human decision record: [`final-closure-decisions.md`](../../governance/2026-12-18/final-closure-decisions.md)
- Strategy closure: [`strategy-research-closure.md`](strategy-research-closure.md)
- Claim type: Behaviour Claim / research governance record

## 1. Final disposition counts

- Total premises: 150 (10 trend + 140 remaining).
- Development-resolved: 113 (10 trend + 103 remaining).
- Human-approved retired outcomes without new evidence: 37 (21 pre-outcome blockers, 10 claim-mismatch, 2 overlapping-evidence, 4 evaluator-stop).
- Remaining-wave registered claims mechanically observed: 147 (0 development pass, 138 fail, 5 insufficient/inconclusive, 4 evaluator stop); the separate trend wave has 14 registered claims also retired/failed; immutable claim histories preserved.
- Accepted claims/baselines: none added; existing `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen.

## 2. Human-approved retired outcomes

The 16 claim-mismatch/overlap/evaluator-stop cells are detailed in [`wp5-review-remediation.md`](wp5-review-remediation.md) and retain their mechanical histories.
The 21 pre-outcome blockers below are retired under the frozen stop rule; no claim was executed, and no variant is permitted.

| Premise | Wave model | Cell | Blocker reason |
|---|---|---|---|
| `VO-06` | volatility | `VO-06` | signal.compression_breakout is disabled in the frozen model config and has zero cohort events; matched coiling non-breakout baseline is not implemented |
| `RI-05` | risk | `RI-05` | signal.risk_expansion has zero events in the frozen model_dev cohort; no evaluable risk-event entries |
| `VL-03` | volume | `VL-03` | signal.profile_va_breakout has zero events in the frozen model_dev cohort; no evaluable direction entries |
| `VL-09` | volume | `VL-09` | signal.profile_poc_cross outside value area requires a union (va_position < 0 or > 1); state_all supports conjunctive clauses only |
| `PR-01` | price-action | `PR-01` | direction claim requires a signal-role event; signal.candle_momentum is context role and role promotion is not authorized |
| `PR-02` | price-action | `PR-02` | direction claim requires a signal-role event; signal.candle_rejection is context role and role promotion is not authorized |
| `PR-03` | price-action | `PR-03` | direction claim requires a signal-role event; signal.candle_marubozu is context role and role promotion is not authorized |
| `PR-05` | price-action | `PR-05` | direction claim requires a signal-role event; signal.pattern_engulfing is context role and role promotion is not authorized |
| `PR-06` | price-action | `PR-06` | direction claim requires a signal-role event; signal.pattern_hammer is context role and role promotion is not authorized |
| `PR-07` | price-action | `PR-07` | direction claim requires a signal-role event; signal.pattern_star is context role and role promotion is not authorized |
| `PR-08` | price-action | `PR-08` | direction claim requires a signal-role event; signal.pattern_three_soldiers is context role and role promotion is not authorized |
| `PR-09` | price-action | `PR-09` | direction claim requires a signal-role event; signal.pattern_three_crows is context role and role promotion is not authorized |
| `PG-08` | progression | `PG-08` | one-bar progress change is not a published reading; magnitude contrast cannot be computed from the progress level alone |
| `CA-01` | cross-asset | `CA-01` | direction claim requires a signal-role event; signal.relative_strength_cross is diagnostic role and promotion is not authorized |
| `CA-02` | cross-asset | `CA-02` | direction claim requires a signal-role event; signal.lead_lag_cross is diagnostic role and promotion is not authorized |
| `CA-04` | cross-asset | `CA-04` | context claim subject co_movement is diagnostic role; promotion is not authorized |
| `CA-09` | cross-asset | `CA-09` | subject/events relative_strength_cross and breadth_cross are diagnostic role; direction target and context claim require role promotion |
| `CL-01` | calendar | `CL-01` | context claim subject calendar_bucket is diagnostic role; context-role promotion is not authorized |
| `CL-02` | calendar | `CL-02` | context claim subject calendar_bucket is diagnostic role; context-role promotion is not authorized |
| `CL-07` | calendar | `CL-07` | signal.absorption_break has zero events in the frozen model_dev cohort; no evaluable context target lift |
| `CL-08` | calendar | `CL-08` | context claim subject calendar_bucket is diagnostic role; context-role promotion is not authorized |

## 3. Closure rule and immutable history

The preregistration manifest `config/research/PROGRAM-2026-12-17-01/program.json`
retains `preregistration_status: preregistered_pending_development_no_outcome_access`
as frozen history and records the reconciled closure status in `status`
(`closed_all_premises_resolved_no_accepted_claim`) at programme version 4
(migration `0042_programme_search_space_v4`). The programme closure status is
also recorded in `claims.json`, all 15 protocols, the human decision record,
and this report.

A retired human-approved outcome is a closed programme result, not a claim acceptance or new statistical evidence. The mechanical outcomes in `docs/registry/validation.json` remain immutable; mutable protocols, inventory, reports, and relationship scopes record the final closure. No failed or blocked premise is re-run as a variant.


## 4. Version 3 reconciliation and evidence preservation

- Programme version 3 (migration `0041_programme_search_space_v3`) records the
  full recorded search ledger correction `0.05/884 = 0.00005656108597285068`;
  historical raw claim outputs were generated under the 150-cell alpha and
  remain as evidence. All 147 remaining-wave claims and 14 trend claims have
  fail/insufficient/stop outcomes, so the stricter alpha cannot create a pass.
- The 21 pre-outcome blocker cells now carry concrete `null_hypothesis`,
  `target_variable`, and `expected_direction` fields in protocols, claims
  inventory, and ledger payloads; their retired dispositions are unchanged.
- Raw claim results and evaluation manifests are committed under
  `docs/reports/2026-12-18/model-premise-results/`; the ledger `result_ref`
  fields are repository-relative and the 150-cell summary is
  `cell-results.json`.
- No claim was accepted, no baseline changed, and no confirmation partition was
  accessed.

## 5. Version 4 final search-space reconciliation

- Programme version 4 (migration `0042_programme_search_space_v4`) supersedes
  the version 3 accounting: the full recorded search ledger is **887
  opportunities** — 150 primary cells, 147 remaining-wave registered claims
  (including 28 support claims), 14 trend registered claims, 129 prior campaign
  cells (3 + 10 + 90 + 26, including all three
  `PROGRAM-2026-12-14-01` cells), and 447 legacy validation records. The
  full-search alpha is `0.05/887 = 0.000056369785794813985`.
- `experiment-ledger-v2.json` contains 279 individual experiment entries
  (150 current cells + 129 prior cells), preserving `experiment-ledger.json` as
  frozen version 3 history. The 447 legacy records are bound by SHA-256 to
  `docs/registry/validation.json`.
- All 150 dispositions, the 147 registered claims, and the 14 trend claims are
  unchanged; no historical result file was rewritten and no claim or baseline
  was accepted.
