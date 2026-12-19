# Close Multi-Model Implementation Gaps — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `fix everything now close all gaps`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-17/close-multi-model-gaps.md`, `docs/ai-transparency-log/2026-12-17/close-multi-model-gaps.md`

## 1. Intent

Close the contract, governance, provenance, strategy baseline, and record
consistency gaps found in the 2026-12-17 multi-model implementation audit
without accepting a claim or baseline, opening confirmation data, changing
`model:price-core@2026-12-13`, or performing a release or production migration.

## 2. Scope

- Record the human decision for the choppiness narrow ADR and D6 allocation
  contract; record the sequential same-agent Quant Validator procedure review;
  fix execution-plan statuses and stale claim counts/doc statements.
- Freeze the per-instrument cohort in `trend-protocol.json` and mark the ten
  trend cells as preregistered pending development at the 2026-12-17 plan date
  (later evaluated and closed no-edge on 2026-12-18; no accepted claim).
- Add a `model-contracts` governance checker: four distinct schema checks,
  derived claim ownership, and complete four-dimensional claim relationship
  registry coverage.
- Strengthen programme-version, research-probe, and evidence claim-id
  validation.
- Make canonical input provenance use per-row `timeframe_secs` for `bar_end`
  and `available_at`; publish panel `available_at`/`staleness_secs`; record
  per-panel-source canonical metadata and exact-staleness/no-forward-fill policy.
- Require accepted evidence-ledger baselines for strategy selection reads and
  multi-model strategy stage submission (`model-baseline-unknown`).

Excluded (human/research gates, not implementation work): outcome evaluation,
confirmation-data access, claim acceptance, new model baselines, phase 5–6
research runs, release, production migration, and the expert dossier.

## 3. Decisions and assumptions

- The live `validation.json` records are immutable; the relationship registry
  and contract schema checks enforce completeness without rewriting history.
- The accepted baseline check requires the baseline record to exist in the
  profile ledger; no domain baseline is invented.
- Panel alignment is declared exact common closed-timestamp alignment with
  `max_staleness_secs = 0`; differing calendars remain a Data Lifecycle
  admission gate.

## 4. Verification

Commands: `cargo test -p quantrule-governance`, `cargo test -p quantrule-api
-p quantrule-research`, `cargo test -p quantrule-app artifact::model_bundle`,
`cargo test -p quantrule-evidence-service --test models --test governance
--test stages`, `cargo fmt --all -- --check`, `cargo clippy --workspace
--all-targets -- -D warnings`, `tools/gate.sh`, and
`cargo run -q -p quantrule-governance -- check --all`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| G-01 | Records and approvals | ADR/D6 approved, trend cohort corrected, plan statuses current, counts consistent | doc review and governance check | Consistent records | Updated approved ADR/D6, protocol cohort, plan statuses, claim counts | Pass | Sequential same-agent verifier | 2026-12-17 | Not independent external review |
| G-02 | Contract checker | Four schema separation, ownership, and relationship coverage enforced | `qr-governance check --all`; governance tests | Checker registered and passes | 42 checkers; `governance check ok`; contract tests pass | Pass | Sequential same-agent verifier | 2026-12-17 | |
| G-03 | Governance validation | Blank programme fields/probe claims/evidence ids rejected | API/research/evidence tests | Positive and negative fixtures pass | `quantrule-api` and `quantrule-research` tests pass; evidence governance tests pass | Pass | Sequential same-agent verifier | 2026-12-17 | |
| G-04 | Canonical panel metadata | Per-row timeframe provenance; panel available_at/staleness; accepted-baseline checks | app model-bundle tests; evidence models/stages tests | Tests pass | Targeted tests pass | Pass | Sequential same-agent verifier | 2026-12-17 | |
| G-05 | Full gate | Workspace checks and governance pass | commands in §4 | All pass | `tools/gate.sh` passed full; governance check ok; fmt/clippy/rustdoc/workspace tests/web 335 passed | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent, not independent |
