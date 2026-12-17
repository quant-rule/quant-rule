# Domain Availability Metadata and Live Contract Records — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `aproved proceed with the full implementation until full correct completetion and no action remaining`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-17/domain-availability-contract-records.md`, `docs/ai-transparency-log/2026-12-17/domain-availability-contract-records.md`

## 1. Intent

Close two implementation gaps from the multi-model closure plan: publish explicit per-row availability timestamps in domain model readings/events and materialize complete live contract records for every active indicator, active event, and non-legacy claim. Keep frozen `model:price-core@2026-12-13` artifacts byte-identical.

## 2. Scope

- Add `available_at` to domain `readings.csv` columns and rows for single-series and cross-asset domain artifacts; add `occurred_at` and `available_at` to domain event rows with bar timestamps resolved from the model timeframe; keep legacy price-core event/read CSV headers and bytes unchanged.
- Generate `docs/registry/contracts.json` with complete indicator, event, and non-legacy claim contract records derived from the immutable registry/validation/relationship sources; extend `model-contracts` governance checking to enforce one-to-one live coverage, required fields, and schema-allowed fields.
- Update contract/registry docs and tests.

## 3. Verification

`cargo test -q -p quantrule-app artifact::model_bundle`, `cargo test -q -p quantrule-governance --lib model_contracts`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| D-01 | Domain availability | Domain readings/events expose row availability; legacy price-core remains unchanged | `cargo test -q -p quantrule-app artifact::model_bundle` | Tests pass; legacy assertions unchanged | 29 passed | Pass | Sequential same-agent verifier | 2026-12-17 | Not independent |
| D-02 | Live contract records | Every active indicator/event/non-legacy claim has a bounded contract record with required schema fields | `cargo test -q -p quantrule-governance --lib model_contracts`; `qr-governance check --all` | Checker passes | 1 passed; `governance check ok` | Pass | Sequential same-agent verifier | 2026-12-17 | |
| D-03 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full (workspace tests, fmt, clippy, rustdoc, governance, web 335, vite build) | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent, not independent |
