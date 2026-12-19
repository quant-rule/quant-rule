# Multi-Model Gap Closure 2 — Execution Plan

- Date: 2026-12-19 (UTC)
- Status: In Progress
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

## 6. Verification table

| ID | Work | Criterion | Evidence | Expected | Observed | Status | Reviewer | Date |
|---|---|---|---|---|---|---|---|---|
| MG2-01 | W1 | Contract/relationship registry has zero drift; checker fails on drift | cross-file script and checker test | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-02 | W1 | Measured-move ambiguous state is documented consistently | source/contract comparison test | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-03 | W1 | Event precedence and timing contracts carry concrete rules | registry/contracts/checker tests | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-04 | W2 | Multiplicity correction agrees across programme version 3, protocols, claims, reports, checker | governance checker/test and report review | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-05 | W2 | 21 placeholder charter cells are concrete and checker rejects placeholders | protocol audit/checker tests | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-06 | W2 | Ledger ordering/alignment and structured cell results validate | checker tests; evidence artifact review | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-07 | W3 | Real dependency-change invalidation reuses unrelated artifacts | end-to-end cache test | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-08 | W3 | Real multi-model orchestration and scale/failure tests pass | worker/app tests | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-09 | W4 | Property evidence covers every active indicator/event | verification checker/tests | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-10 | W4 | Docs and records have no stale contradictions | governance checks/review | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-11 | W5 | Full gate and dossier/release records pass | commands/logs/checks | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |
| MG2-12 | W1-W5 | price-core/baseline frozen; no claim/baseline acceptance/confirmation access | diff and registry review | Pass | Pending | Pending | Sequential verifier | 2026-12-19 |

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
