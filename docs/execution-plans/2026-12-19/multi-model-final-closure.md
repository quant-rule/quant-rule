# Multi-Model Final Gap Closure — Execution Plan

- Date: 2026-12-19 (UTC)
- Status: Verified
- Merged: PR #1747 at `b945bcc6e1600ea5c529edf4b088befdf202f179` (2026-12-19 UTC)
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

1. **D-FIX-1 — Search-space count.** Include all three
   `PROGRAM-2026-12-14-01` cells (`CELL-01`, `CELL-02`, `CELL-03`) in the prior
   search cells: 129 prior cells (3 + 10 + 90 + 26) and 887 total
   opportunities. Add immutable programme version 4 via migration
   `0042_programme_search_space_v4`; full-search alpha is
   `0.05/887 = 0.000056369785794813985`. Preserve versions 1–3 and all raw
   historical result files; every recorded outcome remains fail/insufficient/
   stop/blocked.
2. **D-FIX-2 — Ledger completeness.** Add
   `config/research/PROGRAM-2026-12-17-01/experiment-ledger-v2.json` with 279
   per-experiment rows (150 current cells + 129 prior cells), preserving the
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
- D-FIX-1/D-FIX-2: migration 0042, programme version 4, 279-row ledger v2,
  129 prior cells, 887 opportunities, alpha `0.05/887`, 447 legacy references,
  and checker negative tests all pass.
- Full gate, image build, Composed tier, multi-host tier, live migration
  0036–0042 and rollback probe pass on the final commit; `price-core` and prior
  dossiers are unchanged.
- Fresh dossier Markdown/PDF/manifest hashes verify; external send/diagnosis is
  recorded as a human-only gate, not fabricated.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| FIX-01 | WP1/G1 | State-filter hardening and negative tests | `cargo test -p quantrule-governance --lib`; `check --all` | Pass | 417 governance tests pass, including 40 `improvement::model_claim` tests and negative tests for missing conditions, invalid state values, mixed values/bounds, inverted bounds, non-context event `state_all` (event magnitude/risk), mixed `state_column`/`state_all`, non-consumer claim types (indicator magnitude/risk, structure, direction), missing-state context, and `state_all: null` presence; context event `state_all` is accepted per registry parity; `governance check ok` | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| FIX-02 | WP1/G2 | Deterministic non-event campaign control | targeted tests; historical raw-result diff check | Pass | `control_draws` adaptive floor verified at `0.05/887` with 2,000 requested draws for pass/fail magnitude controls and risk control; `model-claim` CLI test asserts effective/requested draws, corrected alpha, `random_p`, and campaign verdict; `model-prediction` draw-floor test passes; historical result files and v1 ledger unchanged | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| FIX-03 | WP2/G3 | Canonical session token provenance | `cargo test -p quantrule-app --lib artifact::model_bundle` | Pass | 36 model-bundle tests pass, including canonical session assertion and unchanged price-core fixture | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| FIX-04 | WP2/G4 | Panel path hardening and selection boundary | `cargo test -p quantrule-app --lib config`; spec/provenance/report tests | Pass | 140 config tests, 36 model-bundle tests, and 3 report-isolation tests pass; canonical resolution rejects absolute/`..`/symlink-escape paths with real symlink tests; shell fixture uses confined path; public-submission selection rejection remains; direct app/worker fixture boundary documented | Pass | Sequential same-agent verifier | 2026-12-19 | Accepted internal fixture boundary recorded in status-reconciliation |
| FIX-05 | WP3/G5 | Formula documentation synchronized | `check --all`; repo search | Pass | `close_location_volume_pressure` docs use `mean(volume, 5)`; governance check passes | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| FIX-06 | WP3/G6 | V-table contradiction resolved | doc review; `check --all` | Pass | Master VR-25/addendum and gap-closure plan cross-reference the authoritative V01–V40 table; governance check passes | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| FIX-07 | WP3/G7 | Stale status sweep | status search; `status-reconciliation.md`; `check --all` | Pass | v2.2.1 plan set Verified; stale living trend/later-wave/pending statements corrected in contracts and programmes; historical plans qualified by date; earlier statuses retained as historical records with reconciliation record | Pass | Sequential same-agent verifier | 2026-12-19 | Historical statuses documented, not silently rewritten |
| FIX-08 | WP3/G8 | Baseline timezone contract and tests | `cargo test -p quantrule-model --lib sessions`; `per_row_extended_indicators` | Pass | UTC-slot and London DST session-clock tests pass; 67 per-row extended indicator tests pass; registry/contracts updated | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| FIX-09 | WP4 | Ledger v2, version 4, migration 0042, checker | migrations tests; migration_contract; governance tests; live check | Pass | 22 migration tests and 5 migration-contract tests pass; live Postgres version 42 checksum `8b70dab0274b8e2d`; programme version 4 row records 887/129; ledger v2 has 279 entries; 417 governance tests include ledger negative tests (wrong count, duplicate/unknown prefix, missing legacy, hash mismatch, malformed legacy/prior records) and prior-cell reconciliation against programme records | Pass | Sequential same-agent verifier | 2026-12-19 | Live stack was worktree project quantrule-final |
| FIX-10 | WP5 | Full quality gate on final commit | `tools/gate.sh`; `check --all` | Pass | `tools/gate.sh` at `68484ec6`: exit 0 (`gate passed: full`), including fmt, clippy, workspace tests, rustdoc, governance, 335 web tests; `governance check ok` | Pass | Sequential same-agent verifier + fresh-context final review | 2026-12-19 | Final code commit `68484ec6` |
| FIX-11 | WP5 | Clean image, Composed, multi-host, live migration/rollback | clean build; `tools/test_tiers.sh composed`; `tools/test_tiers.sh multi-host`; rollback probe | Pass | At `68484ec6`: image `sha256:090cbf...`, Composed exit 0 with v4 digest `sha256:553498...` and v5 `sha256:6fa5c2...`, local multi-host exit 0 with same v4 digest, live migration 0042 applied with 887/0.000056369785794813985/129 row; earlier previous-image `QR_MIGRATE=0` rollback probe exit 0 | Pass | Sequential same-agent verifier | 2026-12-19 | Local Composed/multi-host, not real HA/LAN |
| FIX-12 | WP5 | `price-core` and historical immutables unchanged | `git diff main -- docs/registry/validation.json`; price-core tests; git diff path audit | Pass | `validation.json` unchanged; price-core 2 tests pass; frozen raw results and v1 ledger untouched; no claim/baseline/confirmation access | Pass | Sequential same-agent verifier | 2026-12-19 | No production migration |
| FIX-13 | WP5 | Fresh dossier built and verified; external send human-gated | assessment build/check; hash verification | Pass | `ASSESS-2026-12-19-02` manifest snapshot `d3232ea0`, status `draft`, 313 included files; briefing/MD/PDF SHA-256 hashes match build metadata (`3a07b753...`, `252fc7be...`, `3ff12d04...`); `check --checker assessments` and `check --all` pass; external send/diagnosis remains human gate | Pass | Sequential same-agent verifier | 2026-12-19 | Dossier snapshot is `d3232ea0`; not independent |
| FIX-14 | WP6 | Status sweep, fresh no-gap audit, records, cleanup | audit reports; git status; worktree check | Pass | Fresh-context reviews at `5da4ee1a`, `3c589d8d`, `54c92b58`, `68484ec6`, and `47b35cb2` completed; final review approved at `47b35cb2` and recorded; dossier built and verified from snapshot `d3232ea0`; PR #1747 checks (`plan_and_check`, `rust`, `web`, `web-cross-browser`, `web-e2e`, `Gate`, `sync`) passed and merged at `b945bcc6e1600ea5c529edf4b088befdf202f179`; task worktree and local/remote branch removed after `qr-governance worktree check` returned clean; main clean | Pass | Fresh-context subagent + sequential same-agent verifier | 2026-12-19 | No external human audit |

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
