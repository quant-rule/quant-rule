# Multi-Model Plan Completion — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Merged: PR #1710 at `741948e9` (2026-12-17)
- Approved: Human, 2026-12-17 (UTC), instruction `CORRECTLY COMPLETE THEM CONTINUE UNTIL NO GAPS REMAIN`
- Claim type: ADR (Architecture Decision)
- Plan and AI log: `docs/execution-plans/2026-12-17/multi-model-completion.md`, `docs/ai-transparency-log/2026-12-17/multi-model-completion.md`
- Workflow: Requirements & Design + Execution Plan + Model Change + Model Research
- Contracts: [`model-portfolio.md`](../../architecture/model-portfolio.md), [`multi-model-contracts.md`](../../model/2026-12-17/multi-model-contracts.md), [`model-portfolio.md`](../../config/2026-12-17/model-portfolio.md)
- Program: `PROGRAM-2026-12-17-01`

## 1. Intent

Close the implementation gaps between the approved multi-model design record,
the Phase 0–8 plan, and the 150-premise research-specification inventory. Keep
`model:price-core@2026-12-13` and `MODEL-2026-12-15-01` frozen; consume no
confirmation or validation outcome data; accept no claim or baseline.

## 2. Current state

- All 15 candidate domain artifacts are executable: 14 single-series lines plus
  the `cross-asset` panel artifact over a point-in-time `quantrule.model-spec/v2`
  panel run. Registry ownership, shared dependency metadata, computation
  identity/cache, and strategy v12 owner selection are implemented.
- Closed in this work: D1–D9 records and four contract schemas; canonical OHLCV
  and partition-allocation records; research probe contract/fixture/tests;
  four-dimensional dependency/claim relationships; full computation identity
  and dependency-graph cache invalidation; strategy v12 baseline/timeframe/
  composition/probe checks; evidence migration 0036 with memory/Postgres stores
  and HTTP routes for programme versions, append-only experiment ledger,
  separate evidence/validator/acceptance records, and frozen probes; migration
  0037 and the multi-model `model_artifacts` strategy stage input with
  fail-closed bundle merge and `selection.json` model-selection manifest;
  remaining `NEW` indicators/events and session/panel/liquidity measures;
  evaluator direction-target `interaction_delta`; `models` and
  `model selection <config_id>` shell/browser read models (103-command
  surface); orchestration failure/dependency/scale fixtures and tests.

## 3. Scope

Included:

1. Record Phase 0/1 decisions D1–D9 and the four distinct contracts; add
   explicit canonical OHLCV input metadata and causal `available_at` contract.
2. Implement the remaining OHLCV indicators/events/session/panel measures needed
   by the 150-premise inventory, register them with construct claims and
   verification evidence, add liquidity and cross-asset domain slices, and
   correct premise names/sources in the approved inventory.
3. Complete the Model Portfolio manifest/cache identity over the full
   dependency graph, separate computation identity from acceptance, and enforce
   v12 baseline/availability/claim-relationship rules.
4. Add the frozen research probe contract, evidence schema/ledger, programme
   version and two-level confirmation records, plus executable tests for probe
   isolation and strategy rejection.
5. Add orchestration contract fixtures/tests for two-model failure, synthetic
   15-job fan-out/fan-in, shared-indicator invalidation, reference-only
   payloads, deterministic ordering, no partial publication, and scale
   invariance.
6. Update workflows, registry, changelog, and the AI transparency log.

Excluded: confirmation/validation access, claim/baseline acceptance, production
migration off `price-core`, a full 15-model outcome campaign, and release/tag
authorization.

## 4. Decisions and assumptions

- New indicators stay deterministic and rule-pure; numerical extensions require
  a narrow ADR (Bollinger MAD already recorded; choppiness log is recorded as a
  narrow ADR before implementation).
- Existing `price-core` artifacts and its wave gate remain byte-compatible.
- No external crate is added.
- Research outcomes remained pending at the 2026-12-17 plan date; they were
  evaluated and closed no-edge on 2026-12-18, no claim was accepted, and
  construct claims were registered only to make the measurement testable.

## 5. Work breakdown

| Step | Work | Roles | Paths |
|---|---|---|---|
| C0 | Record contracts, D1–D9, four schemas, canonical input, probe, dependency relations | Architect, Quant Researcher | `docs/architecture/`, `docs/model/2026-12-17/`, `docs/config/2026-12-17/`, `docs/governance/2026-12-17/`, `docs/workflows/` |
| C1 | Implement remaining readings/events and model slices; register and verify | Quant Developer, Test Engineer | `crates/quantrule-model/`, `docs/registry/`, `docs/model/2026-12-17/`, `crates/quantrule-app/` |
| C2 | Complete manifest/cache identity, dependency graph, strategy v12 checks | Quant Developer, Test Engineer | `crates/quantrule-model/`, `crates/quantrule-app/`, `crates/quantrule-backtest/` |
| C3 | Add evidence/probe/ledger schema and governance checks | Quant Developer, Test Engineer | `crates/quantrule-evidence-service/`, `crates/quantrule-api/`, `crates/quantrule-service-api/` |
| C4 | Add orchestration contract fixtures/tests; multi-model stage input, bundle merge, selection manifest, migration 0037 | Architect, Quant Developer, Test Engineer | `crates/quantrule-app/`, `crates/quantrule-backtest-service/`, `crates/quantrule-model/`, `crates/quantrule-api/`, `crates/quantrule-evidence-service/` |
| C5 | Update premise inventory, workflows, changelog, AI log; run checks | Orchestrator, Test Engineer | `docs/`, `CHANGELOG.md` |
| C6 | Implement evidence governance stores/routes, model roster/selection read models, shell/browser parity | Quant Developer, Test Engineer | `crates/quantrule-evidence-service/`, `crates/quantrule-gateway/`, `crates/quantrule-shell/`, `apps/web/`, `contracts/` |

## 6. Verification

- `cargo test -p quantrule-model`
- `cargo test -p quantrule-app artifact::model_bundle config::strategy`
- `cargo test -p quantrule-backtest strategy`
- `cargo test -p quantrule-evidence-service`
- `cargo test --workspace --no-fail-fast`
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `cargo run -q -p quantrule-governance -- check --all`
- `tools/gate.sh`

## 7. Risks and recovery

- Adding active registry rows changes generated ownership and strategy tables;
  build generators and ownership tests must be updated together.
- New readings are gated so the legacy `price-core` artifact bytes stay frozen;
  domain artifacts expose the closed slices.
- Registry source/event code ranges and schema enums must move together with
  the checker constants; a mismatch fails the registry gate.
- Rollback is reverting this branch; no production data or migration is touched.

## 8. Stop conditions

Stop and request human direction if a change would alter `price-core` output,
accept a claim/baseline, access confirmation data, add an external dependency,
or authorize production migration/release.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| C-V01 | C0 | D1–D9, four schemas, canonical input, probe, dependency relations recorded | governance check and doc review | Contracts present and consistent | `governance check ok`; records and schema files present | Pass | Sequential same-agent verifier | 2026-12-17 | |
| C-V02 | C1 | Remaining NEW indicators/events implemented and registered; premise names corrected | model tests, registry/validation/verification checks | All rows covered; tests pass | 86 indicators / 174 active events / 300 claims; governance and model tests pass | Pass | Sequential same-agent verifier | 2026-12-17 | |
| C-V03 | C1 | Liquidity and cross-asset domain slices executable | artifact tests, portfolio tests | Both slices executable | 15 executable domain lines; panel test `cross_asset_panel_artifact_is_executable_from_a_v2_spec` passes; cross-asset docs updated | Pass | Sequential same-agent verifier | 2026-12-17 | Panel path uses v2 panel run and never forward-fills |
| C-V04 | C2 | Full computation identity/cache invalidation and v12 checks | dependency/cache/strategy tests | Shared dependency invalidates dependents; rules enforced | Cache identity, dependency invalidation, baseline/timeframe/composition/probe checks pass | Pass | Sequential same-agent verifier | 2026-12-17 | |
| C-V05 | C3 | Probe, evidence acceptance separation, programme version, append-only ledger, routes/stores | evidence/schema/route tests | Probe isolated; acceptance separate; ledger append-only; routes store records | Migrations 0036 and 0037 registered; memory/Postgres governance stores and HTTP routes pass `governance` route tests; probe hash verifies | Pass | Sequential same-agent verifier | 2026-12-17 | Postgres-backed route tests remain composed-tier; in-memory route tests cover state machine |
| C-V06 | C4 | Orchestration failure, synthetic 15-job, dependency, scale and reference-only tests; multi-model stage path | orchestration, stage and app merge tests | Scenarios pass without claiming 15 models; stage validates required artifacts | 5 orchestration tests, 3 evidence multi-model selection tests, 2 app bundle merge tests pass; strategy stage merges bundles and emits selection manifest | Pass | Sequential same-agent verifier | 2026-12-17 | Coupled-run 15-model outcome campaign remains human-gated |
| C-V07 | C5/C6 | Full gate, governance, client parity and documentation checks | commands in §6 | Pass | Full `tools/gate.sh` passed; fmt, clippy, rustdoc, workspace tests, governance, web 335 passed | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent pass, not independent review |
| C-V08 | C6 | Model roster/baseline/grade/selection read models exposed in shell and browser | model route tests, shell tests, contract/web conformance | Both clients render the read models | 2 evidence model route tests, 3 shell model command tests, web contract/screen tests pass; contract surface 103 commands | Pass | Sequential same-agent verifier | 2026-12-17 | |
