# Multi-Model Final Gap Closure — Execution Plan

- Date: 2026-12-19 (UTC)
- Status: Approved
- Approved: Human, 2026-12-19 (UTC), instruction `APROVE PROCEED`
- Claim type: ADR (Architecture Decision) / requirements remediation
- Workflow: Audit Workflow + Requirements & Design + Model Change + Release & Operations + Expert Assessment
- Plan and AI log: `docs/execution-plans/2026-12-19/multi-model-final-closure.md`, `docs/ai-transparency-log/2026-12-19/multi-model-final-closure.md`
- Boundary: `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen; no claim/baseline acceptance and no confirmation/validation access.

## 1. Intent

Close every concrete gap found by the 2026-12-19 multi-model implementation
audit: evaluator state-filter and campaign-verdict defects, provenance and path
hardening, contract/document contradictions, time-of-day timezone ambiguity,
search-ledger/multiplicity decomposition, and verification/release evidence.
Do not manufacture an edge, change the no-migration decision, or fabricate an
external expert diagnosis.

## 2. Approved decisions

1. **D-FIX-1 — Search-space count.** Include
   `EXP-PROGRAM-2026-12-14-01-CELL-03` in the prior search cells: 127 prior
   cells and 885 total opportunities. Add immutable programme version 4 via
   migration `0042_programme_search_space_v4`; full-search alpha is
   `0.05/885 = 0.00005649717514124294`. Preserve versions 1–3 and all raw
   historical result files; every recorded outcome remains fail/insufficient/
   stop/blocked.
2. **D-FIX-2 — Ledger completeness.** Add
   `config/research/PROGRAM-2026-12-17-01/experiment-ledger-v2.json` with 277
   per-experiment rows (150 current cells + 127 prior cells), preserving the
   existing ledger as frozen v1. Record the 447 legacy validation records by
   hashed reference to `validation.json`, not as fabricated experiment rows.
3. **D-FIX-3 — Time-of-day timezone.** Document and test `rvol_time_of_day` as
   a UTC-slot causal baseline and `time_of_day_baseline` /
   `calendar_seasonality_baseline` as session-timezone baselines. This is a
   contract/test correction, not a model-value change.
4. **D-FIX-4 — Orchestration scope.** Retain the human-approved bounded
   in-worker fan-out design and accepted per-model RabbitMQ non-goal.
5. **D-FIX-5 — Release/migration boundary.** Retain frozen `price-core` and no
   production migration, claim acceptance, baseline change, or release tag
   without a separate human authorization.
6. **D-FIX-6 — Dossier boundary.** Build and verify a fresh dossier from the
   final tree; keep status `draft` until the human sends it. Do not fabricate
   external diagnosis.

## 3. Work packages

| WP | Work | Main paths |
|---|---|---|
| WP0 | Worktree, approved plan, AI log, decision record | `docs/execution-plans/`, `docs/ai-transparency-log/`, `docs/governance/` |
| WP1 | G1 state-filter hardening and G2 deterministic non-event campaign control | `crates/quantrule-governance/src/improvement/model_claim*.rs`, tests |
| WP2 | G3 canonical session provenance, G4 panel path safety and selection-shape defense | `crates/quantrule-app/src/artifact/model_bundle/`, `crates/quantrule-app/src/config/selection.rs`, `crates/quantrule-model/src/spec/v2.rs` |
| WP3 | G5 formula docs, G6 V-table reconciliation, G7 stale status sweep, G8 baseline timezone contract | `docs/model/2026-12-17/`, `docs/registry/`, execution plans, governance addenda |
| WP4 | Ledger v2, migration 0042/programme version 4, checker and tests | `config/research/PROGRAM-2026-12-17-01/`, `crates/quantrule-evidence-service/migrations/`, `crates/quantrule-governance/src/checks/research_contracts.rs` |
| WP5 | Full gate, clean image, Composed/multi-host tiers, live migration/rollback, fresh dossier, changelog | verification logs, `docs/assessments/`, `CHANGELOG.md` |
| WP6 | Repository status sweep, final fresh-context no-gap audit, records and cleanup | `docs/`, git worktree cleanup after merge |

## 4. Acceptance criteria

- G1: direct evaluator rejects missing conditions, empty/non-numeric values,
  mixed values and bounds, and inverted bounds; registered claims still pass.
- G2: non-event risk and indicator claims receive deterministic seeded control
  p-values and can pass/fail campaign verdict correctly; historical raw result
  files are unchanged.
- G3: domain and cross-asset provenance use the canonical session token;
  `price-core` bytes remain unchanged.
- G4: absolute, parent-traversing, and symlink-escaping panel sources are
  rejected; legacy strategy + `run.json.models` is rejected in app/worker
  selection validation.
- G5: every `close_location_volume_pressure` description matches
  `(2*(close-low)/(high-low)-1)*volume/mean(volume,5)`.
- G6: V01–V40 and VR-01..VR-25 records point to the same authoritative
  verification state with no “no table exists” contradiction.
- G7: no stale living `Status: In Progress`, `Pending`, or “later waves
  pending” statement remains without an explicit historical/external-gate label.
- G8: baseline timezone semantics are explicit in registry, contracts, and
  tests.
- D-FIX-1/D-FIX-2: migration 0042, programme version 4, 277-row ledger v2,
  127 prior cells, 885 opportunities, alpha `0.05/885`, 447 legacy references,
  and checker negative tests all pass.
- Full gate, image build, Composed tier, multi-host tier, live migration
  0036–0042 and rollback probe pass on the final commit; `price-core` and prior
  dossiers are unchanged.
- Fresh dossier Markdown/PDF/manifest hashes verify; external send/diagnosis is
  recorded as a human-only gate, not fabricated.

## 5. Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| FIX-01 | WP1/G1 | State-filter hardening and negative tests | `cargo test -p quantrule-governance --lib improvement::model_claim`; `check --all` | Pass | | Pending | | 2026-12-19 | |
| FIX-02 | WP1/G2 | Deterministic non-event campaign control | same targeted tests; historical result hash check | Pass | | Pending | | 2026-12-19 | |
| FIX-03 | WP2/G3 | Canonical session token provenance | `cargo test -p quantrule-app --lib artifact::model_bundle::domain_tests` | Pass | | Pending | | 2026-12-19 | |
| FIX-04 | WP2/G4 | Panel path and selection-shape defense | `cargo test -p quantrule-app --lib config`; model spec tests | Pass | | Pending | | 2026-12-19 | |
| FIX-05 | WP3/G5 | Formula documentation synchronized | `check --all`; repo search | Pass | | Pending | | 2026-12-19 | |
| FIX-06 | WP3/G6 | V-table contradiction resolved | doc review; `check --all` | Pass | | Pending | | 2026-12-19 | |
| FIX-07 | WP3/G7 | Stale status sweep | status search; `check --all` | Pass | | Pending | | 2026-12-19 | |
| FIX-08 | WP3/G8 | Baseline timezone contract and tests | `cargo test -p quantrule-model --test per_row_extended_indicators`; sessions tests | Pass | | Pending | | 2026-12-19 | |
| FIX-09 | WP4 | Ledger v2, version 4, migration 0042, checker | `cargo test -p quantrule-evidence-service --lib migrations`; governance research tests; `check --all` | Pass | | Pending | | 2026-12-19 | |
| FIX-10 | WP5 | Full quality gate on final commit | fmt, clippy, workspace tests, rustdoc, `tools/gate.sh`, governance | Pass | | Pending | | 2026-12-19 | |
| FIX-11 | WP5 | Clean image, Composed, multi-host, live migration/rollback | recorded logs and digests | Pass | | Pending | | 2026-12-19 | |
| FIX-12 | WP5 | `price-core` and historical immutables unchanged | hash/diff tests | Pass | | Pending | | 2026-12-19 | |
| FIX-13 | WP5 | Fresh dossier built and verified; external send human-gated | assessment build/check; hash verification | Pass | | Pending | | 2026-12-19 | |
| FIX-14 | WP6 | Status sweep, fresh no-gap audit, records, cleanup | audit report; git status; worktree check | Pass | | Pending | | 2026-12-19 | |

## 6. Risks and recovery

- Changing evaluator code must not rewrite historical raw results or accept a
  claim; keep all historical result and dossier files immutable.
- Changing domain provenance/session tokens must not alter the frozen
  `price-core` path; verify byte-compatibility tests after every edit.
- Migration 0042 and ledger v2 touch research governance; preserve versions 1–3
  and v1 ledger as history, and stop if a change requires confirmation access,
  claim acceptance, baseline change, or a new release decision.
- Multi-model research remains no-edge; no code change in this plan creates an
  accepted model baseline.

## 7. Stop conditions

Stop and request human direction if implementation threatens frozen
`price-core` bytes, requires accepting a claim/baseline, opening confirmation
or validation data, adding a dependency, changing the accepted orchestration
decision, or overriding the no-migration/no-external-diagnosis boundary.
