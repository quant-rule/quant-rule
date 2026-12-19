# Multi-Model Gap Closure Decisions — D1/D2/D5/D7/D8 and Validator Procedure

- Date: 2026-12-19 (UTC)
- Status: Recorded; approved by human instruction `FIX EVERY GAP NOW APROVED PROCEED WITH THE FULL IMPLEMENTATION DO NOT STOP UNTIL NO ACTION REMAINS`
- Owner: human
- Claim type: ADR (Architecture Decision) / governance record
- Related: [`multi-model-gap-closure.md`](../../execution-plans/2026-12-19/multi-model-gap-closure.md), [`model-research-governance.md`](../2026-12-17/model-research-governance.md), [`claim-contract.md`](../../model/2026-12-17/claim-contract.md), [`canonical-ohlcv.md`](../../config/2026-12-17/canonical-ohlcv.md)

## 1. Approved records

1. **D1/D2/D5/D7/D8 approvals.** The human approves the D1 research governance
   record, D2 centralized grading rubric, D5 canonical OHLCV contract, D7 Model
   Portfolio Contract, and D8 four-schema contract separation, as amended by the
   gap-closure work item. The records remain at their dated paths; this addendum
   supplies the explicit approval reference.
2. **Programme version 2.** The human approves migration
   `0040_programme_search_space`, which adds immutable programme version 2 for
   `PROGRAM-2026-12-17-01`. Version 2 records the complete search space covered
   by the programme-wide correction (150 primary cells, 147 remaining-wave
   registered claims including 28 support claims, 14 trend registered claims,
   126 prior campaign cells, and 447 legacy validation records; 884 recorded
   opportunities). Version 1 remains immutable history; no confirmatory access
   or claim acceptance is created.
3. **Experiment ledger.** The human approves committing the complete experiment
   ledger at `config/research/PROGRAM-2026-12-17-01/experiment-ledger.json` and
   enforcing its fields through `qr-governance check --all`.
4. **Probe config hashes.** The human approves replacing placeholder probe
   config names with exact content hashes for `strategy.json`, `execution.json`,
   and `portfolio.json` and enforcing them on probe execution. Trend and
   volatility probes are both recorded.
5. **Bounded multi-model fan-out.** The human approves the bounded in-worker
   fan-out (maximum four concurrent model requests), per-model retry (two
   attempts), idempotent model-service bundle reuse, required-model failure
   blocking, and whole-run lease/retry/cancellation as the implemented
   orchestration design. Separate per-model RabbitMQ stage jobs are not
   required for the bounded 15-model portfolio; the residual boundary is
   recorded in the master plan VR-07 note.
6. **Quant Validator procedure for future work.** Any future confirmatory
   partition access requires a pre-outcome Quant Validator record approving the
   procedure, correction family, and acceptance thresholds before the first
   outcome is read. The historical WP5 review remains a post-outcome closure
   review and is not represented as pre-outcome approval.
7. **D6 dependence-risk embargo and roll policy.** The human approves the
   concrete embargo rule (larger of forward horizon and declared cross-instrument
   lead-lag horizon plus one common panel bar) and the explicit corporate-action
   and futures-roll policy recorded in `partition-allocation.md` and
   `canonical-ohlcv.md`.
8. **Boundary.** No new claim acceptance, baseline, confirmation/validation
   access, production migration, deployment, or release tag is approved by this
   record. `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain
   frozen.


## 9. Gap-closure 2 amendment (2026-12-19)

Programme version 3 (migration `0041_programme_search_space_v3`) reconciles
the multiplicity rule to the full recorded 884-opportunity search ledger alpha
`0.05/884 = 0.00005656108597285068`; see
[`multi-model-gap-closure-2-decisions.md`](multi-model-gap-closure-2-decisions.md).
Version 2 remains immutable history and its 150-cell evaluation outputs are
preserved as historical evidence; no development pass existed, so the stricter
alpha preserves all fail/insufficient/stop dispositions. Contract records,
charters, event precedence, property evidence, and selective cache identity
were also reconciled by that work item. No claim or baseline acceptance,
confirmation access, production migration, or release tag is created.

## 10. Final closure amendment (2026-12-19)

Programme version 4 (migration `0042_programme_search_space_v4`) supersedes the
884-opportunity accounting in this record: the recorded corpus contains 129
prior campaign cells (including all three `PROGRAM-2026-12-14-01` cells), so
the conservative full-search envelope is **887 opportunities** and the
applied full-search alpha is `0.05/887 = 0.000056369785794813985`.
`experiment-ledger-v2.json` contains 279 individual experiment entries and the
447 legacy validation records are bound by SHA-256 to
`docs/registry/validation.json`; versions 1–3 and the v1 ledger remain
immutable history. See
[`multi-model-final-closure-decisions.md`](multi-model-final-closure-decisions.md).
