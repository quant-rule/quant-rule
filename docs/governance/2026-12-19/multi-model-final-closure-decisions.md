# Multi-Model Final Closure — Human Decisions and Record Corrections

- Date: 2026-12-19 (UTC)
- Owner: human
- Claim type: ADR (Architecture Decision) / governance record
- Approved: Human instruction `APROVE PROCEED` (2026-12-19 UTC), approving
  `docs/execution-plans/2026-12-19/multi-model-final-closure.md`
- Boundary: no claim or baseline acceptance; no confirmation or validation
  partition access; no production migration; `model:price-core@2026-12-13` and
  `MODEL-2026-12-15-01` remain frozen.

## Decisions approved

1. **D-FIX-1 — complete search-space reconciliation.** Include all three
   `PROGRAM-2026-12-14-01` cells (`CELL-01`, `CELL-02`, `CELL-03`) in the prior
   search cells. The ledger now records 129 prior campaign cells (3 + 10 + 90 +
   26) and 887 total recorded opportunities (150 primary + 147 remaining-wave
   registered claims + 14 trend registered claims + 129 prior cells + 447
   legacy validation records). Add immutable programme version 4 via migration
   `0042_programme_search_space_v4`; the full-search alpha is
   `0.05/887 = 0.000056369785794813985`. Versions 1–3 and all raw historical
   result files remain immutable; every recorded outcome is fail, insufficient,
   stop, or blocked, so the stricter correction cannot create a pass.
2. **D-FIX-2 — complete ledger version 2.** Add
   `config/research/PROGRAM-2026-12-17-01/experiment-ledger-v2.json` with 279
   individual experiment entries (150 current cells and 129 prior cells),
   preserving `experiment-ledger.json` as frozen version 3 history. The 447
   legacy validation records are referenced by hashed
   `docs/registry/validation.json` manifest rather than fabricated as
   experiment rows.
3. **D-FIX-3 — time-of-day timezone contract.** Freeze `rvol_time_of_day` as a
   UTC time-of-day slot baseline and `time_of_day_baseline` /
   `calendar_seasonality_baseline` as session-timezone baselines; document and
   test both without changing model values.
4. **D-FIX-4 — evaluator hardening.** Enforce state-filter completeness,
   numeric types, no mixing of modes, and bounded intervals in the direct
   evaluator; add deterministic seeded permutation controls for non-event
   magnitude, context, and risk claims.
5. **D-FIX-5 — provenance and path hardening.** Use canonical session tokens in
   domain and cross-asset provenance; reject absolute, parent-traversing, and
   symlink-escaping panel sources; reject legacy strategy plus
   `run.json.models` in app and worker selection validation.
6. **D-FIX-6 — accepted boundaries.** Retain the bounded in-worker fan-out
   orchestration design and the no-migration/no-claim-acceptance boundary; keep
   external expert send/diagnosis as a human-only gate.
