# Multi-Model Gap Closure 2 — Execution Plan

- Date: 2026-12-19 (UTC)
- Status: Verified
- Approved: Human, 2026-12-19 (UTC), instruction `APROVE PROCEED WITH FLL IMPLEMENTATION DO NOT STOP UNTIL COMPLETION`
- Claim type: ADR (Architecture Decision) / requirements remediation
- Workflow: Audit Workflow + Model Change + Model Research + Requirements & Design + Expert Assessment
- Plan and AI log: `docs/execution-plans/2026-12-19/multi-model-gap-closure-2.md`, `docs/ai-transparency-log/2026-12-19/multi-model-gap-closure-2.md`

## 1. Intent

Close the material gaps found by the read-only multi-model audit while keeping
`model:price-core@2026-12-13` and `MODEL-2026-12-15-01` frozen. No new claim or
baseline is accepted, no confirmation/validation partition is accessed, and no
production migration is authorized.

## 2. Approved scope and decisions

- W1 contracts/registry: synchronize `docs/registry/contracts.json` with
  `indicators.json`, `validation.json`, and `claim-relationships.json`; fix
  measured-move state 2 contract drift; populate event precedence and specific
  confirmation/availability fields where applicable; replace absent
  cross-file checks.
- W2 governance: reconcile multiplicity correction across programme version 3
  (new immutable migration 0041), protocols, claims, evaluator documentation,
  and reports; replace the 21 placeholder charter cells with concrete fields;
  make ledger order/hash/chronology and claims/protocol/ledger alignment
  checkable; commit structured per-cell result records and repository-relative
  evidence references without fabricating raw data.
- W3 cache/orchestration: remove the global registry-version dependency from
  selective model cache identity while retaining complete computation identity
  in provenance; add end-to-end tests for dependency change invalidation,
  unrelated reuse, actual 15-model orchestration, and scale/failure behavior;
  correct stale queue documentation.
- W4 verification/docs: add deterministic property tests and require property
  evidence for every active indicator/event; reconcile living docs and stale
  statuses; add checker coverage for the corrected records; run targeted and
  workspace gates.
- W5 dossier/release: freeze a new evidence snapshot and update assessment /
  release records only after verification; preserve the prior frozen dossier
  snapshot as history.

## 3. Constraints

- No new external dependency; no Python in the repository; no `unsafe`; no
  forbidden statistics in the signal path.
- No production migration, claim acceptance, baseline change, or confirmation
  access.
- Sequential same-agent verification is disclosed as non-independent.
- Historical immutable records are amended by dated appendices/versioned
  records, not silently rewritten.

## 4. Work breakdown

| Phase | Work | Main paths |
|---|---|---|
| W1 | Contract sync, checker hardening, event precedence and constructs | `docs/registry/`, `crates/quantrule-governance/src/checks/model_contracts.rs`, `crates/quantrule-api/src/model_contract.rs` |
| W2 | Multiplicity, charters, ledger, result records and evidence refs | `config/research/PROGRAM-2026-12-17-01/`, `crates/quantrule-evidence-service/migrations/`, governance reports |
| W3 | Selective dependency cache identity and orchestration tests | `crates/quantrule-app/src/artifact/model_bundle/`, `crates/quantrule-model-service/src/bundle.rs`, `crates/quantrule-backtest-service/`, `crates/quantrule-app/src/model_orchestration.rs` |
| W4 | Property tests, verification checker, docs/records reconciliation | `crates/quantrule-model/tests/`, `docs/registry/verification.json`, `docs/`, `CHANGELOG.md` |
| W5 | Full gate, new snapshot/dossier records, release record | `docs/assessments/`, `docs/releases/`, `CHANGELOG.md` |

## 5. Verification

- `cargo run -q -p quantrule-governance -- check --all`
- `cargo test -p quantrule-governance --lib model_contracts`
- `cargo test -p quantrule-model --lib portfolio`
- `cargo test -p quantrule-app --lib artifact::model_bundle::domain_tests`
- `cargo test -p quantrule-backtest --lib strategy`
- New property/cache/orchestration tests
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --no-fail-fast`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `tools/gate.sh`

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| MG2-01 | W1 | Contract/relationship registry has zero drift; checker fails on drift | `cargo run -q -p quantrule-governance -- check --all`; `cargo test -p quantrule-governance --lib model_contracts` | Pass | Pass: `governance check ok`; new cross-file checker validates 86 indicator, 174 event, and 447 claim contracts against registry/relationships; drift unit test rejects `related_claims` mismatch | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-02 | W1 | Measured-move ambiguous state is documented consistently | source/contract comparison; `cargo test -p quantrule-model --lib measured_move` | Pass | Pass: `indicators.json` and `contracts.json` both state state `2` ambiguous when one bar touches target and origin; `measured_move_state_is_ambiguous_when_one_bar_touches_target_and_origin` and `an_ambiguous_measured_move_state_never_emits_a_target_hit` pass | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-03 | W1 | Event precedence and timing contracts carry concrete rules | registry/contracts/checker review; governance check | Pass | Pass: `level.break` precedence `["level.cross","level.test"]`, `level.cross` `["level.test"]`, `level.test` `[]` in indicators, contracts, and schema-checked registry; checker verifies parity | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-04 | W2 | Multiplicity correction agrees across programme version 3, protocols, claims, reports, checker | governance checker; migration test; report/addendum review | Pass | Pass: programme version 3, all 15 protocols `corrected_alpha = 5.656108597285068e-05`, claims correction, ledger/report reconciliation all carry `0.05/884`; migration 0041 test and ledger checksum pass; historical raw results preserved with 150-cell alpha disclosed and no pass can flip | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-05 | W2 | 21 placeholder charter cells are concrete and checker rejects placeholders | protocol/claims/ledger audit; governance check | Pass | Pass: 21 pre-outcome cells have concrete `null_hypothesis`, `target_variable`, `expected_direction`, and positive minimum effect; all 150 cells match protocols/claims/ledger; placeholders rejected by checker; claim_type normalized | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-06 | W2 | Ledger ordering/alignment and structured cell results validate | governance check; `cell-results.json`; committed result files | Pass | Pass: 154-entry ledger chronologically ordered with 150 programme entries; 146 evaluated result refs point to 157 raw claim result files plus 4 error files; `cell-results.json` has 150 rows with raw result links/verdicts/outcomes; 5 evaluation manifests and README committed; checker passes | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-07 | W3 | Real dependency-change invalidation reuses unrelated artifacts | `cargo test -p quantrule-app --lib artifact::model_bundle`; `cargo test -p quantrule-model-service` | Pass | Pass: global registry label, code identity, and runtime/image label are provenance-only in selective keys; identity hash keeps them; `implementation_revision` is in generated dependency fingerprints; cache invalidation/reuse and model-service selective-key tests pass | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-08 | W3 | Real multi-model orchestration and scale/failure tests pass | worker/model-service/app tests | Pass | Pass: all-15 real domain models fan-out/sorted selection test, concurrent scale-invariance test, failure/bounded fan-out/retry tests, and strategy composition-policy test pass; full `cargo test --workspace --all-targets` passes | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-09 | W4 | Property evidence covers every active indicator/event | `cargo test -p quantrule-model --test domain_properties`; verification build; governance check | Pass | Pass: four deterministic property tests pass; verification builder emits `property` evidence for all 86 active indicators and 174 active events; regenerated `docs/registry/verification.json` and indicator verification matrix pass | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-10 | W4 | Docs and records have no stale contradictions | governance check; doc review | Pass | Pass: architecture/model/config/registry/governance/report/workflow docs reconciled for full-search alpha, implementation revision, selective cache identity, raw evidence, and bounded fan-out; historical screening/review records carry dated addenda; doc-length and link checks pass | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG2-11 | W5 | Full gate and dossier/release records pass | `tools/gate.sh`; `qr-governance assessment build`; `qr-governance check --all`; assessment/release records | Pass | Pass: commit `7ee90d22` frozen; draft `ASSESS-2026-12-19-01` built from 268 files (5.7M Markdown / 49M PDF); `ASSESS-2026-12-18-01` preserved; release status recorded (v2.2.1 current, no new tag/deployment/migration); governance check passes | Pass | Sequential same-agent verifier | 2026-12-19 | Sequential same-agent, not independent; dossier draft, no expert send/diagnosis |
| MG2-12 | W1-W5 | price-core/baseline frozen; no claim/baseline acceptance/confirmation access | diff and registry review | Pass | Pass: `docs/registry/validation.json`, `MODEL-2026-12-15-01`, and `price-core` paths untouched; no claim accepted, baseline changed, confirmation/validation partition accessed, production migration, or release tag created | Pass | Sequential same-agent verifier | 2026-12-19 | Diff review |

## 7. Risks and recovery

Changing cache keys or research records affects reproducibility; make
record-level changes explicit and versioned, keep complete identity in
provenance, and rerun all deterministic tests. If a change threatens frozen
`price-core` bytes or requires a new claim/baseline or confirmation access,
revert that change and stop for human direction.

## 8. Stop conditions

Stop and request human direction if implementation requires accepting a claim
or baseline, consuming confirmation/validation data, altering frozen
`price-core` output, adding an external dependency, or making an unapproved
public contract change.

## Superseding correction — 2026-12-19 final closure

The 887-opportunity programme version 4 reconciliation and 279-row ledger v2
supersede the 884/127-row figures in the historical table above: prior campaign
cells are 129 (3 + 10 + 90 + 26) and full-search alpha is
`0.05/887 = 0.000056369785794813985`. See
`docs/governance/2026-12-19/multi-model-final-closure-decisions.md`; historical
raw results and the version 1 ledger remain unchanged.
