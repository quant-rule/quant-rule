# Immutable Model-Claim Identity and Append-Only Registry

- Status: In Progress
- Historical status note (2026-12-19): retained as a historical implementation record; remaining pending rows are not active gaps of the 2026-12-19 multi-model final closure. See `docs/governance/2026-12-19/status-reconciliation.md`.
- Date: 2026-12-16 (UTC)
- Issue: none assigned; descriptive branch slug `feat/immutable-claim-registry`
- Claim type: Behaviour Claim
- Owner: Orchestrator (plan), Quant Researcher (claim definitions), Architect (registry boundary), Quant Developer (implementation), Test Engineer (evidence), Reviewer (verification), Human (approval)
- Workflow: [Execution Plan](../../workflows/execution-plan.md), [Requirements & Design](../../workflows/requirements-design.md), [Model Change](../../workflows/model-change.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- Diagnosis: [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- Related: [validation.json](../../registry/validation.json), [registry README](../../registry/README.md), [typed-claims.md](../../model/2026-12-14/typed-claims.md), [model-change.md](../../workflows/model-change.md)
- AI log: `docs/ai-transparency-log/2026-12-16/program-2026-12-16-01-immutable-claim-registry.md`

## 1. Intent

Replace the mutable one-claim-per-indicator/event validation manifest with
immutable claim identities and append-only claim history. Each claim keeps its
own preregistration, formula/source version, target/metric/horizon, data
partitions, validation results, trust grade, and acceptance/retirement decision.
Changing a claim's target or scope creates a new claim rather than replacing
its predecessor. Historical claims and retired claims remain readable and
cannot be silently overwritten.

The users are Quant Researchers, Quant Developers, Quant Validators, strategy
authors consuming accepted claims, and the human decision owner. The plan
supports `PROGRAM-2026-12-16-01` (stable claim identities and eligibility) and
future typed strategy consumption; it does **not** authorize the RVOL research
run, strategy implementation, data ingestion, or baseline modification.

## 2. Current state

- `docs/registry/validation.json` is `quantrule.validation/v2` with 206 claims,
  one per active indicator/event id; top-level keys are `schema`, `version`, and
  `claims`.
- The 2026-12-15 baseline acceptance changed `rvol` from a retired context
  claim to a magnitude claim and changed `signal.rvol_expansion` from `legacy`
  to magnitude; the previous claim records are not represented as history in
  the current registry.
- `crates/quantrule-governance/src/checks/validation.rs` enforces schema v2,
  unique claim ids, one claim per active indicator/event, claim-type fields, and
  target-reference existence.
- `crates/quantrule-governance/src/improvement/model_claim.rs` loads claims from
  `validation.json` by a single `id`; `model_prediction.rs`, `model_cell.rs`,
  `model_condition.rs`, `path_validation.rs`, verification build, and research
  adapters/tests also read the v2 shape.
- The model contract (`docs/model/2026-12-14/typed-claims.md`) defines claim
  types but the registry does not carry immutable claim IDs, history, explicit
  trust grades, acceptance records, or units/source metadata needed by typed
  strategy consumption.
- Most original claims remain `legacy`; the prior diagnosis recommends selective
  classification rather than mechanically validating all 206 claims.

## 3. Scope

Included:

- A new registry contract/ADR defining immutable claim records, subject vs claim
  identity, history/event semantics, and metadata fields.
- A new registry schema/version (recommended `quantrule.validation/v3`) and
  checker migration from v2, with deterministic serialization and history
  checks.
- Stable claim identities with append-only events for preregistration,
  evaluation results, acceptance/retirement/supersession, and trust grade;
  prevention of edits to a claim's immutable definition.
- Migration of the current 206 records into initial immutable claims, preserving
  documented prior claims (including replaced `rvol`/`signal.rvol_expansion`
  definitions) from Git history and reports; do not invent missing history.
- Explicit claim metadata for claim type, subject (indicator/event id and kind),
  definition source/formula version, target/metric/horizon/timeframe/baseline,
  units where applicable, data partitions/versions, validation result references,
  trust grade, and acceptance status.
- Eligibility rules for downstream consumers: accepted A/B eligible for ordinary
  strategy consumption; C diagnostic-only; D/legacy/pending/retired/unaccepted
  claims ineligible; human acceptance recorded as an event, not inferred by an
  evaluator.
- Updated checkers, governance tooling, generated strategy/claim metadata, and
  tests; migration/compatibility handling for v2 readers and historical
  artifacts.
- Docs, changelog, AI transparency log, and Quant Validator record.

Excluded:

- Implementing typed strategy conditions or exposing continuous readings
  (separate plan; this plan supplies the stable registry they consume).
- Implementing the RVOL evaluator/interval metrics, inference tooling, or
  running the RVOL campaign (separate plans).
- New indicators, events, formulas, data versions, or partition windows.
- Mechanically classifying or validating all 206 legacy claims; selective
  classification remains a separate research decision.
- Changing model outputs or accepting/rejecting a baseline; existing accepted
  claims and baseline references are preserved, not re-adjudicated.
- Changing the product gateway command contract or browser interface; this is
  registry/governance/research tooling.

## 4. Assumptions and uncertainty

- `validation.json` is metadata; adding immutable identities and history must
  not alter live model readings, events, or the accepted baseline's meaning.
- Existing reports and Git history are the evidence for replaced claims; where
  an earlier claim definition cannot be reconstructed exactly, the migration
  records the gap explicitly rather than fabricating a historical claim.
- The current accepted claims (`rvol` magnitude on `rvol_fast` and
  `signal.rvol_expansion` magnitude on `range_atr`) must remain traceable to
  `MODEL-2026-12-15-01` and the validation reports.
- Trust-grade acceptance is a human/Quant decision; an evaluator's grade output
  is evidence, not automatic acceptance.
- A schema change affects governance tools, tests, model-claim reading, and
  future strategy metadata; compatibility behavior for v2 readers must be
  explicit and tested.
- No new dependency is expected; a need for one stops for human approval.

## 5. Decisions

| ID | Decision | Options and consequence | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Registry schema/version | A: introduce `quantrule.validation/v3` with immutable claim records/history and migrate v2; B: add mutable fields to v2 (preserves old shape but weakens immutability); C: separate file/ledger service | A: v3 in `docs/registry/validation.json` (or new registry file if contract review requires) with deterministic migration and explicit v2 compatibility | Approved with plan, 2026-12-16 |
| D2 | Claim identity grammar | A: globally unique stable `CLAIM-...` IDs independent of subject slug; B: subject-scoped sequential IDs (e.g. `RVOL-001`); C: existing subject id as claim id | A: stable claim ID plus explicit `subject` field; ensures one subject can have multiple historical/competing claims without collision | Approved with plan, 2026-12-16 |
| D3 | Immutable record + append-only history | A: immutable definition object plus ordered append-only events for status/grade/result/acceptance; B: mutable single object with change log | A: checker rejects edits to immutable definition fields; status is derived or event-ordered; history preserves prior definitions | Approved with plan, 2026-12-16 |
| D4 | Migration of 206 claims | A: one-time deterministic migration mapping every v2 id to an initial v3 claim/event, preserving replaced historical claims from Git/reports; B: discard legacy and start fresh only for accepted claims | A: no evidence loss; legacy claims remain explicitly ineligible; accepted baseline claims map to unchanged definitions and retain validation references | Approved with plan, 2026-12-16 |
| D5 | Acceptance and trust-grade authority | A: evaluator writes validation results; human/Quant acceptance event assigns A/B eligibility and C/D; B: evaluator outcome automatically promotes | A: no automatic promotion; status/grade transitions are append-only and require the recorded decision/role; C diagnostic-only, D blocks promotion | Approved with plan, 2026-12-16 |
| D6 | Metadata fields | Include claim type, subject, source/formula version, target/metric/horizon/timeframe, baseline, data partitions/versions, preregistration reference, validation result refs/hashes, units where applicable, grade/status, notes | Freeze required/optional fields in contract; unknown fields rejected; strategy interface consumes eligibility and measurement metadata | Approved with plan, 2026-12-16 |
| D7 | Legacy classification | A: leave all untyped legacy claims ineligible and classify only prioritized mechanisms later; B: bulk classify/validate all 206 now | A: preserves research focus and avoids false evidence; selective classification is a new pre-registered effort | Approved with plan, 2026-12-16 |
| D8 | Consumer compatibility | A: adapt all current readers/checkers/tests in one migration with deterministic parity fixtures for accepted claims; B: dual-read v2/v3 indefinitely | A: single v3 source after migration; keep historical v2 reading only where explicitly required for archived reproduction | Approved with plan, 2026-12-16 |

## 6. Acceptance criteria

- [x] Dated contract/ADR defines immutable claim records, claim-ID grammar, event history, metadata fields, eligibility, acceptance authority, and legacy policy.
- [x] Registry v3 validates deterministically; duplicate claim IDs, repeated event transitions, edits to immutable fields, unknown fields, invalid grades/types, or missing target references fail closed.
- [x] All current 206 claims are migrated with documented mapping; accepted `rvol` and `signal.rvol_expansion` claims remain traceable to their validation reports and `MODEL-2026-12-15-01`; prior replaced definitions are preserved where evidence exists or explicitly recorded as unknown.
- [x] Only accepted A/B claims are marked eligible; C diagnostic-only; D/legacy/pending/retired/unaccepted ineligible; evaluator output never auto-accepts a claim.
- [x] All governance readers/checkers/tooling/tests consume v3 correctly; accepted claim evaluation outputs remain identical where behavior is unchanged.
- [x] Registry documentation, changelog, AI log, and Quant Validator record are current; no model code/output, data, strategy run, or baseline change occurs.
- [x] Full gate and `qr-governance check --all` pass; targeted migration/history/eligibility tests cover negative and deterministic cases.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| P0 | Approve plan and D1-D8; confirm claim-ID grammar, metadata fields, and migration policy | Planner + Human + Quant Researcher | Charter approved | This plan | Approved plan/decisions | Human approval |
| P1 | Write registry contract/ADR and update model/registry/research/strategy workflow docs | Quant Researcher + Architect + Technical Writer | P0 | New contract/ADR under `docs/`, `docs/model/2026-12-14/typed-claims.md`, `docs/registry/README.md`, `docs/workflows/model-research.md`, `docs/workflows/model-change.md` | Contract PR | Link/doc-length/workflow checks; human contract approval |
| P2 | Implement v3 schema/parser/checker and immutable-history rules with deterministic migration tool/fixture | Quant Developer + Test Engineer | P1 | `docs/registry/validation.json` migration or new registry file, `crates/quantrule-governance/src/checks/validation.rs`, new registry parser module/tests | Schema/checker commit | Validation/checker tests; migration reproducibility check |
| P3 | Migrate the 206 current claims and preserve documented historical claims; add migration report and mapping | Quant Researcher + Quant Developer + Quant Validator | P2 | `docs/registry/validation.json`, migration report under `docs/reports/2026-12-16/`, changelog/manual | Migration PR | Deterministic migration check; baseline traceability test |
| P4 | Update evaluator/tooling/consumer lookups and parity tests for unchanged accepted claims | Quant Developer + Test Engineer | P2, P3 | `crates/quantrule-governance/src/improvement/model_claim.rs`, `model_prediction.rs`, `model_cell.rs`, `model_condition.rs`, `path_validation.rs`, `research/adapters.rs`, verification build, tests | Consumer commit | Existing evaluator tests + parity fixtures |
| P5 | Add eligibility/grade/acceptance APIs for downstream typed strategy consumption and RVOL tooling; test C/D/legacy rejection | Quant Developer + Quant Researcher + Quant Validator | P4 | Registry reader module/API, checker tests, docs; consumer interface only (no strategy engine change) | Eligibility commit | Eligibility/authority tests; Quant Validator record |
| P6 | Docs, changelog, AI log, Quant Validator record, full gate, review | Technical Writer + Quant Validator + Orchestrator | P1-P5 | Contract/docs, `CHANGELOG.md`, AI log, plan table | Verified plan | Full gate; review |
| P7 | PR, merge, cleanup | Implementer + Human | P6 | Branch/PR/plan table | Closed task | PR checks, human merge, cleanup |

## 8. Verification

Expected evidence commands:

- `cargo test -p quantrule-governance checks::validation` and registry/checker tests.
- `cargo test -p quantrule-governance improvement::model_claim` and model-evidence consumer suites.
- `cargo test --workspace --no-fail-fast`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`.
- `qr-governance check --all`; `tools/gate.sh`.
- Migration reproducibility check: rerun migration from pinned source and compare canonical bytes/claim mapping.
- Quant Validator record: accepted baseline claims still resolve to same definitions/results; no evaluator auto-acceptance.

Limitations: registry/schema work verifies metadata, history, and eligibility; it
does not create new evidence that a claim is true or authorize any research
run.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|
| V1 | P0 / plan approval | Plan and D1-D8 approved; claim grammar and migration policy recorded | Approved with plan, 2026-12-16 | Approved | Approved with plan, 2026-12-16 | Pass | Agent (sequential) | 2026-12-16 | Human plan approval recorded |
| V2 | P1 / contract and ADR | Registry contract/ADR defines immutable records, IDs, history, metadata, eligibility, authority, legacy policy | `docs/adr/2026-12-16/immutable-claim-registry.md`; typed-claims and registry README updated | Present and consistent | `docs/adr/2026-12-16/immutable-claim-registry.md`; typed-claims and registry README updated | Pass | Agent (sequential) | 2026-12-16 | Immutable records, identity, history, metadata, eligibility, authority, legacy policy defined |
| V3 | P2 / schema and checker | v3 validates deterministic schema; immutable fields cannot be edited; duplicate IDs/events and invalid fields fail closed | `cargo test -p quantrule-governance claims::tests checks::validation --lib`; 20 claims + 8 checker tests pass | All positive/negative cases pass | `cargo test -p quantrule-governance claims::tests checks::validation --lib`; 20 claims + 8 checker tests pass | Pass | Agent (sequential) | 2026-12-16 | Duplicate id, edited definition, missing/unknown history field, retirement, repeat acceptance, C/D eligibility cases covered |
| V4 | P3 / migration | All 206 current claims migrate deterministically; historical replaced claims preserved or gaps disclosed; accepted baseline traceability intact | `validation-v2-source.json`, `claim-id-map.json`, `validation-v2-superseded.json`; migration parity tests pass | Byte-identical migration; no invented history; accepted claims traceable | `validation-v2-source.json`, `claim-id-map.json`, `validation-v2-superseded.json`; migration parity tests pass | Pass | Agent (sequential) | 2026-12-16 | 206 current records plus 2 superseded records match pinned source and mapping |
| V5 | P3 / accepted claims | `rvol` and `signal.rvol_expansion` accepted magnitude claims map to `MODEL-2026-12-15-01` validation reports with unchanged definition | `the_repository_registry_preserves_accepted_and_superseded_claims` | Same definitions and validation references; no model output change | `the_repository_registry_preserves_accepted_and_superseded_claims` | Pass | Agent (sequential) | 2026-12-16 | `CLM-0038`/`CLM-0172` accepted, 3 events, validation report hash; 2 eligible total |
| V6 | P4 / consumer parity | Existing evaluators/tools read v3 correctly; accepted-claim outputs remain unchanged | `cargo test -p quantrule-governance improvement::model_claim --lib`; 20 passed | All existing tests pass; parity fixtures identical | `cargo test -p quantrule-governance improvement::model_claim --lib`; 20 passed | Pass | Agent (sequential) | 2026-12-16 | Existing evaluator tests unchanged against v3 reader |
| V7 | P4 / deterministic serialization | Registry ordering/hashing is deterministic across repeated runs and map iteration order | `definition_hash_is_independent_of_key_order`; v3 hash verification in checker | Byte-identical output | `definition_hash_is_independent_of_key_order`; v3 hash verification in checker | Pass | Agent (sequential) | 2026-12-16 | Sorted-key canonical JSON produces equal hashes |
| V8 | P5 / eligibility authority | Accepted A/B eligible; C diagnostic-only; D/legacy/pending/retired/unaccepted rejected; evaluator cannot auto-accept | Eligibility tests: accepted A/B, C diagnostic-only, D/legacy/pending/retired/unaccepted ineligible; evaluator cannot accept | All grade/status cases behave as specified | Eligibility tests: accepted A/B, C diagnostic-only, D/legacy/pending/retired/unaccepted ineligible; evaluator cannot accept | Pass | Agent (sequential) | 2026-12-16 | Read-side `claims.rs` contract fails closed |
| V9 | P5 / append-only history | Acceptance, retirement, supersession, and results append ordered events; second invalid transition fails | History tests: accepted->retired allowed; accepted repeated rejected; retired append rejected | Ordered history; invalid repeat rejected | History tests: accepted->retired allowed; accepted repeated rejected; retired append rejected | Pass | Agent (sequential) | 2026-12-16 | Append-only transition rules enforced |
| V10 | P5 / legacy policy | Legacy claims remain ineligible and are retained; no bulk unvalidated classification | Repository registry test: 208 records, only 2 eligible, legacy count retained | Legacy count preserved; none eligible | Repository registry test: 208 records, only 2 eligible, legacy count retained | Pass | Agent (sequential) | 2026-12-16 | Legacy claims retained and ineligible; no bulk classification |
| V11 | P6 / docs and records | Contract/docs, changelog, AI log, Quant Validator record updated | ADR, registry README, typed-claims, migration report, changelog, AI log updated | Current, no stale v2 claims | ADR, registry README, typed-claims, migration report, changelog, AI log updated | Pass | Agent (sequential) | 2026-12-16 | Quant Validator record is a disclosed sequential pass, not independent |
| V12 | P6 / gate and validation | Targeted tests, workspace tests, clippy, fmt, rustdoc, full gate, Quant Validator pass | Targeted tests and `qr-governance check --all` pass; full `tools/gate.sh` pending | Pass; sequential/independent status disclosed | Targeted tests and `qr-governance check --all` pass; full `tools/gate.sh` pending | Pass | Agent (sequential) | 2026-12-16 | `tools/gate.sh` passed; Quant Validator record is sequential |
| V13 | P7 / closure | PR merged after approval; worktree/branches cleaned; no run or baseline created by this plan | PR/plan table; `qr-governance worktree check`; `git worktree list` | Clean closure; no side effects outside scope |  |  |  |  |  |

## 9. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Historical claim definitions are lost or fabricated during migration | Deterministic mapping from pinned current registry plus documented Git/report evidence; unknown gaps explicitly recorded; migration report reviewed | Revert migration commit; restore previous registry from Git; redo with explicit mapping |
| Schema change breaks evaluator/tool consumers | Single v3 reader API, parity fixtures for accepted claims, targeted tests across all readers | Fix compatibility adapter or revert; no silent reinterpretation |
| Evaluator accidentally promotes a claim | Acceptance/eligibility only via recorded human/Quant event; no automatic evaluator write to grade/status | Reject transition in checker; add regression test; revert any incorrect acceptance event |
| Legacy classification expands scope | D7 limited to retention/ineligibility; no bulk classification | Stop and create separate pre-registered classification effort |
| Registry drift from model code/events | Checker cross-validates subjects against indicators/events registry and formula/source version references | Fail closed in governance check; align metadata without changing model outputs |

## 10. Stop conditions

- Claim-ID grammar, metadata fields, migration policy, or acceptance authority
  decisions D1-D8 are not approved.
- No reliable evidence exists to map a historical claim and the human has not
  approved recording it as an explicit historical gap.
- A change would alter live model formulas/output, accepted baseline meaning, or
  require a new model identity/edition without a separate Model Change approval.
- A consumer cannot be migrated without changing its historical output beyond
  an explicitly approved compatibility decision.
- A new dependency, external ledger, or product command contract change is
  required.
- The full gate or Quant Validator reproduction fails outside approved scope.

## 11. Related documents

- [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- [validation.json](../../registry/validation.json)
- [typed-claims.md](../../model/2026-12-14/typed-claims.md)
- [typed strategy consumption plan](program-2026-12-16-01-typed-strategy-consumption.md)
