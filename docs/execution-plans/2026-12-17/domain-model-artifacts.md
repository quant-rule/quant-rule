# Domain Model Artifacts — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), `aproved proceed with everyhthing do not stop until no action remains`
- Verified: Sequential same-agent verifier pass, 2026-12-17 (UTC); full gate and governance check passed; not independent external review
- Claim type: ADR (Architecture Decision)
- Plan and AI log: `docs/execution-plans/2026-12-17/domain-model-artifacts.md`, `docs/ai-transparency-log/2026-12-17/domain-model-artifacts.md`
- Workflow: Execution Plan + Model Change
- Contracts: [`model-portfolio.md`](../../architecture/model-portfolio.md), [`multi-model-contracts.md`](../../model/2026-12-17/multi-model-contracts.md), [`model-portfolio.md`](../../config/2026-12-17/model-portfolio.md)

## 1. Intent

Extend the existing `trend`/`volatility` domain artifact path to every
single-series candidate line whose active registry outputs fit the existing
model computation. `price-core@2026-12-13` and `MODEL-2026-12-15-01` remain
frozen; no new indicator, claim, baseline, confirmation data, or production
migration is included.

## 2. Scope

- 13 executable lines: `trend`, `momentum`, `volatility`, `risk`, `volume`,
  `participation`, `flow`, `price-action`, `structure`, `progression`, `path`,
  `session`, `calendar`.
- Planned: `liquidity` (no active registry indicator yet) and `cross-asset`
  (requires point-in-time panel inputs outside the single-series run).
- Closed reading-column lists per line in `quantrule-model::portfolio`.
- Domain-only `progress`, `leg_direction`, `progression_lifecycle_code`, and
  London session/calendar columns appended only to domain artifacts.
- Session readings exposed read-only from `TimeframeModel`; legacy CSV header
  and bytes unchanged.
- Ownership, isolation, provenance, determinism, and legacy-boundary tests;
  docs, changelog, and AI log updated.

## 3. Risks and recovery

No schema, data, or migration change. If the closed slice is wrong, revert the
domain artifact additions without affecting `price-core`; its legacy header is
asserted to omit the domain-only columns.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V-01 | Portfolio slices | 13 executable lines, 2 planned, unique closed columns | `cargo test -p quantrule-model portfolio` | Pass | Pass | Pass | Agent | 2026-12-17 | `portfolio.rs` tests pass |
| V-02 | Domain artifacts | Every executable line writes isolated readings/events/provenance; legacy bundle unchanged | `cargo test -p quantrule-app artifact::model_bundle` | Pass | Pass | Pass | Agent | 2026-12-17 | 22 tests pass |
| V-03 | Legacy/domain boundary | Legacy header omits domain-only columns; domain header appends declared columns | `cargo test -p quantrule-app artifact::model_bundle` | Pass | Pass | Pass | Agent | 2026-12-17 | Header and schema assertions pass |
| V-04 | Governance | Docs links, plan schema, and checkers pass | `cargo run --quiet -p quantrule-governance -- check --all` | Pass | Pass | Pass | Agent | 2026-12-17 | `governance check ok` |
| V-05 | Full gate | Format, clippy, workspace tests, docs, checks, web | `tools/gate.sh` | Pass | Pass | Pass | Agent | 2026-12-17 | Full gate passed; web 335 pass |
