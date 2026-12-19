# Final Closure Decision Addendum — VR Reconciliation and Dossier Review

- Date: 2026-12-19 (UTC)
- Status: Recorded; approved by human instruction `aprove proceed`
- Owner: human
- Claim type: ADR (Architecture Decision) / record addendum
- Related: [`final-closure-decisions.md`](../2026-12-18/final-closure-decisions.md), [`close-all-remaining-gaps.md`](../../execution-plans/2026-12-18/close-all-remaining-gaps.md), [`reconcile-master-vr.md`](../../execution-plans/2026-12-19/reconcile-master-vr.md), [`ASSESS-2026-12-18-01.manifest.json`](../../assessments/2026-12-18/dossier/ASSESS-2026-12-18-01.manifest.json), [`docs/assessments/README.md`](../../assessments/README.md)

## 1. Context

The final dossier and closure package merged as PR #1739 at `2acc490a`. A
follow-up review compared the merged master plan's `VR-01..VR-25` table with the
human-approved master execution plan text and identified four record issues:
the merged `VR` table had been reconstructed with different row meanings,
`VR-07` wording exceeded the implemented per-model queue design, the draft
dossier's human review/acceptance was not recorded, and several verification
limitations needed explicit acceptance or reconciliation. The human reviewed
that checklist and instructed `aprove proceed`. This dated addendum records the
decisions without rewriting the 2026-12-18 decision record.

## 2. Decisions approved

1. **Authoritative VR checklist.** The `VR-01..VR-25` criteria in the
   human-approved master execution plan text are authoritative. The master plan
   replaces the prior reconstructed table (introduced at `f9485756`) with that
   checklist, evidence, observed results, and honest qualifications.
2. **`VR-07` implementation interpretation and accepted risk.** The implemented
   design is one reference-only RabbitMQ run message (`run_id`) followed by
   in-worker concurrent reference-only model-service `bundle_for_model` fan-out
   (`JoinSet`), deterministic sorted fan-in, required-model failure blocking, and
   whole-run lease/retry/cancellation/idempotency plus the queue reference-payload
   guard. Separate per-model RabbitMQ stage jobs and per-model leases are not
   implemented; the later gap-closure 2 addendum records the added bounded
   fan-out semaphore (limit 4) and two-attempt per-model retry. Residual risk: a
   slow or failed model request occupies the worker run task until fan-out
   completes or aborts, and a whole-run retry repeats the selected fan-out; the
   selected set is bounded to the 15 executable domain lines. This interpretation
   and residual risk are accepted; next action is none unless per-model queue
   isolation or backpressure becomes a separate requirement.
3. **Verification limitations accepted as recorded.** The independent Quant
   Validator and code/security reviews are fresh-context subagent reviews, not
   external human audits or external model validation; the multi-host evidence
   is the local single-network harness, not a real three-host LAN/HA claim; the
   migration rollback evidence is a live previous-image evidence-service health
   probe (`QR_MIGRATE=0`) plus compatibility tests, not a full multi-service
   rollback drill; the forbidden-input boundary is structural because only the
   fixed six-column OHLCV CSV source exists; the Quant Validator review of WP5
   records was a post-outcome closure review, not per-wave pre-outcome approval;
   and no separate programme-specific `V01–V40` verification table existed at
   the time of the reconciliation (the later 2026-12-19 gap-closure plan added
   the authoritative `V01–V40` traceability table at
   `docs/execution-plans/2026-12-19/multi-model-gap-closure.md:135`; it and the
   `WP0-V1..WP6-V1` / `VR-01..VR-25` rows are both authoritative for their
   respective scopes).
4. **Human review/acceptance of the draft dossier.** Human review and acceptance
   of `ASSESS-2026-12-18-01` as the draft final-closure dossier is recorded from
   instruction `aprove proceed`. The manifest remains `draft` because the dossier
   has not been sent to an external expert and no diagnosis has been received.
   No send or diagnosis is fabricated; an optional external send remains a human
   action. The frozen snapshot `fc0f4233` briefing, manifest hashes, Markdown, and
   PDF are not modified; the dossier briefing's minor prior-assessment exclusion
   wording is recorded as a non-blocking note rather than rebuilt.
5. **Record hygiene.** The two 2026-12-18 execution plans whose rows were all
   `Pass` but whose headers still read `In Progress` (`research-condition-gates`
   and `wp5-remaining-waves`) are reconciled to `Verified`. The project and
   assessment indexes and changelog record the reconciliation.

## 3. Boundary

This addendum is a record reconciliation and human review acceptance only. It
does not accept any claim or baseline, change `model:price-core@2026-12-13`,
`MODEL-2026-12-15-01`, validation evidence, model/strategy behavior, confirmation
partition access, production migration, deployment, or release tag. The Phase 7
decision remains on frozen `price-core` with no migration or release.


## 4. Gap-closure 2 addendum (2026-12-19)

The 2026-12-19 gap-closure 2 implementation added the explicit bounded fan-out
semaphore (limit 4) and two-attempt per-model retry in the backtest worker, and
reconciled programme version 3 to the full recorded search ledger alpha
`0.05/884 = 0.00005656108597285068`. The earlier residual-risk wording in this
addendum about no explicit semaphore/per-model retry is superseded for that
implementation; separate per-model RabbitMQ stage jobs and per-model leases
remain outside the accepted bounded 15-model design. No claim/baseline
acceptance, confirmation access, production migration, or release tag for the
multi-model programme is created by this correction.

## 5. Final closure search-space addendum (2026-12-19)

Programme version 4 (migration `0042_programme_search_space_v4`) supersedes the
version 3 count: including all three prior `PROGRAM-2026-12-14-01` cells
(`CELL-01`, `CELL-02`, `CELL-03`), the prior campaign has 129 cells and the
full recorded search envelope is **887 opportunities**, with alpha
`0.05/887 = 0.000056369785794813985`. `experiment-ledger-v2.json` records 279
individual experiment entries and preserves `experiment-ledger.json` as
version 3 history; all 150 dispositions and raw result files are unchanged.
See [`multi-model-final-closure-decisions.md`](multi-model-final-closure-decisions.md).
