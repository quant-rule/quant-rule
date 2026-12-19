# Multi-Model Gap Closure 2 — Human Decisions and Record Corrections

- Date: 2026-12-19 (UTC)
- Owner: human
- Claim type: ADR (Architecture Decision) / governance record
- Approved: Human instruction `APROVE PROCEED WITH FLL IMPLEMENTATION DO NOT STOP UNTIL COMPLETION` (2026-12-19)
- Plan: [`multi-model-gap-closure-2.md`](../../execution-plans/2026-12-19/multi-model-gap-closure-2.md)
- Boundary: no claim or baseline acceptance; no confirmation or validation
  partition access; no production migration; `model:price-core@2026-12-13` and
  `MODEL-2026-12-15-01` remain frozen.

## Decisions approved

1. **D-MULT-A — full-search multiplicity.** Apply the recorded programme-wide
   full-search correction `0.05 / 884 = 0.00005656108597285068` for
   `PROGRAM-2026-12-17-01`. Add immutable programme version 3 through migration
   `0041_programme_search_space_v3`; keep versions 1 and 2 as history.
   Historical raw claim outputs were produced under the 150-cell alpha and are
   preserved; every recorded development verdict was fail/insufficient/stop and
   a stricter alpha cannot create a pass. Living protocols, claims inventory,
   reports, and checker records now carry the full-search alpha and method.
2. **D-CHARTER-A — concrete charter fields.** Complete the 21 pre-outcome
   blocker cells' `null_hypothesis`, `target_variable`, and declared direction
   in the protocols, claims inventory, and ledger payloads. Keep their retired
   dispositions; do not retry failed hypotheses as variants.
3. **D-LEGACY-A — historical contract exemption.** Treat the 191 legacy
   `price-core` validation records as historical evidence, not as modern
   pre-registered claims. Their `legacy` placeholders remain frozen and are
   explicitly excluded from the active claim-contract completeness rule.
4. **D-QUEUE-A — bounded in-worker orchestration.** Retain the implemented
   reference-only run message plus bounded in-worker model-bundle fan-out
   (semaphore limit 4), two-attempt per-model retry, deterministic sorted
   fan-in, and required-model failure blocking. Separate per-model RabbitMQ
   stage jobs/leases remain an accepted non-goal for the 15-model portfolio;
   all records are corrected to state the implemented design.
5. **D-EVIDENCE-A — committed structured results.** Commit raw claim result
   files (`docs/reports/2026-12-18/model-premise-results/*.json`), evaluation
   bundle manifests, the 150-cell disposition summary `cell-results.json`,
   and repository-relative result references in the experiment ledger. Raw
   evaluation bundles remain external historical inputs; their manifests and
   outputs are preserved as repository evidence.
6. **D-DATA-A — metadata and implementation revision.** Add
   `implementation_revision` to every active registry indicator and event;
   dependency fingerprints include it. `model_manifest_hash` omits the global
   registry version label, and selective cache keys exclude global
   image/runtime labels while retaining the complete computation identity in
   provenance. Model-service selective bundle keys exclude the image digest;
   artifact provenance records the producing image identity.
7. **D-CONTRACT-A — cross-file contract synchronization.** Regenerate or
   fail-closed-check `contracts.json` against `indicators.json`,
   `validation.json`, and `claim-relationships.json`; expand related/overlap
   records for same-subject claims; populate level-event precedence; and add
   `property` evidence for every active indicator/event.
8. **D-RELEASE-A — final records.** Run the full workspace gate, refresh the
   assessment/dossier records for this snapshot, and record release status
   honestly; no production migration or claim/baseline acceptance is implied.

## Boundary

This record approves record corrections and contract/test implementation, not
a trading edge, claim acceptance, baseline change, confirmation access,
production migration, or external expert diagnosis.
