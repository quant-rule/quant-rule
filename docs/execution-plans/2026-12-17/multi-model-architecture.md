# Multi-Model Architecture — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Verified: Sequential same-agent verifier pass, 2026-12-17 (UTC); PR #1704 merged at `cb8b6f7d`; not independent external review
- Approved: Human, 2026-12-17 (UTC), instruction `APROVED PROCEED WITH THE FULL IMPLEMENTATION`
- Approved design baseline: consolidated multi-model requirements and design record, Phase 0/1 design work and conditional Phase 2/3
- Claim type: ADR (Architecture Decision)
- Issues: none assigned; descriptive branch slug `multi-model-architecture`
- Plan and AI log: `docs/execution-plans/2026-12-17/multi-model-architecture.md`, `docs/ai-transparency-log/2026-12-17/multi-model-architecture.md`
- Workflow: Requirements & Design + Execution Plan + Model Change

## 1. Intent

Replace the single monolithic `model:price-core@2026-12-13` input assumption
with a modular portfolio of deterministic domain models. Each domain model has
its own identity, manifest, artifact, indicator bindings, event/claim ownership,
evidence, and baseline. A strategy may select one or more accepted models.

`model:price-core@2026-12-13` and its accepted baseline remain frozen and
supported. Production migration is not authorized by this plan.

## 2. Current state

- `model:price-core@2026-12-13` is the current model; 52 indicators and 154
  active events are in `docs/registry/indicators.json`.
- Model artifacts are assembled by `quantrule-app::artifact::model_bundle` and
  published through `quantrule-model-service`.
- Strategy configuration `quantrule.strategy/v11` consumes registered accepted
  claims from a single model bundle.
- The evidence/control plane is deterministic and content-addressed; model
  publishing is reference-only.
- No domain-model manifest, model-ownership map, domain artifact projection, or
  shared indicator dependency graph exists yet.

## 3. Scope

Included in this execution:

1. Phase 0/1 design records:
   - Model Portfolio Contract and four-contract boundary (indicator, event,
     claim, evidence).
   - Independent clarification: indicator definitions live in the shared
     registry/library; indicator bindings are reused; every event and claim has
     one owning domain model; acceptance is a separate immutable governance
     record.
   - Canonical OHLCV input requirements, causal `available_at` requirement, and
     the central evidence-grading rubric direction.
   - Candidate 15-domain-model inventory with `trend` and `volatility` selected
     as the Phase 2 vertical slice.
2. Phase 2 vertical slice:
   - Model catalog generated from the source registry with deterministic
     indicator/event ownership and shared computation dependency propagation.
   - Domain model manifests for `trend` and `volatility`.
   - Domain model artifact projection: only the model's bound reading columns
     and owned events are published; shared OHLCV bar identity stays.
   - Provenance records model identity, area, indicator bindings, event
     ownership, and shared dependencies; no validation grades or acceptance
     state are embedded in runtime artifacts.
   - Strategy bundle reader tolerates optional states/readings omitted by a
     domain artifact and fails closed on required fields.
   - Executable tests for ownership, causality/availability preservation,
     determinism, artifact isolation, dependency invalidation, and claim
     ownership metadata.
3. Contract enforcement:
   - Compiled claim metadata carries its owning candidate model.
   - `quantrule.strategy/v12` accepts a non-empty model selection and rejects a
     claim whose owner/model identity is not selected; `v11` remains readable.
4. Documentation, changelog, and transparent reporting of deferred phases.

Excluded from this execution or requiring later unrelated gates:

- Adding any of the 53 candidate indicators or modifying model formulas.
- Promoting new domain-model claims or accepting new baselines.
- Production migration off `price-core`; research runs or confirmation-data
  access; deployment/release.
- Full 15-model implementation, data admission, or expert dossier generation
  that depends on later research evidence.

## 4. Decisions and assumptions

- D1/D2/D5/D6/D7/D8 details remain recorded in the architecture/model/config
  contracts; this plan does not invent statistical acceptances or access
  confirmation data.
- A domain artifact is a strict subset of the shared model computation; the
  vertical slice proves artifact isolation and ownership before optimization to
  separate indicator-only compute.
- `available_at` is the existing event `available_bar_index`/candle timestamp
  contract; new indicators are not added in this slice.
- No new external crate is added; `serde_json` is already a workspace build
  dependency of other crates.

## 5. Work breakdown

| Phase | Work | Roles | Paths |
|---|---|---|---|
| P0 | Record Phase 0/1 contracts and approval boundary; no statistical acceptance or data access | Orchestrator, Architect, Quant Researcher | `docs/architecture/model-portfolio.md`, `docs/model/2026-12-17/multi-model-contracts.md`, `docs/config/2026-12-17/model-portfolio.md`, architecture/model indexes |
| P1 | Generate selector/maintain the 15-line candidate catalog in `quantrule-model` from `docs/registry/indicators.json`; verify every active indicator/event has one owner and dependency propagation | Quant Developer, Test Engineer | `crates/quantrule-model/build.rs`, `src/portfolio.rs`, module docs/tests |
| P2 | Implement domain artifact projection and provenance for `trend` + `volatility`; filter readings/events; preserve `price-core` path unchanged | Quant Developer, Test Engineer | `crates/quantrule-app/src/artifact/model_bundle/*` |
| P3 | Make domain artifacts readable by the strategy bundle reader with fail-closed required fields | Quant Developer, Test Engineer | `crates/quantrule-app/src/stages/strategy/bundle.rs`, tests |
| P4 | Carry owner model in compiled claim metadata; implement strategy v12 model selection enforcement | Quant Developer, Test Engineer | `crates/quantrule-backtest/build.rs`, `src/strategy/*`, `crates/quantrule-app/src/config/strategy*` |
| P5 | Docs, changelog, AI log; targeted tests; full gate; report deferred gates | Orchestrator, Test Engineer | docs, `CHANGELOG.md`, verification records |

## 6. Verification

Commands after implementation:

- `cargo test -p quantrule-model portfolio`
- `cargo test -p quantrule-backtest strategy`
- `cargo test -p quantrule-app artifact::model_bundle`
- `cargo test -p quantrule-app config::strategy`
- `cargo test -p quantrule-app stages::strategy`
- `cargo test --workspace --no-fail-fast`
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `tools/gate.sh`
- `qr-governance check --all`

## 7. Risks and recovery

- Existing artifacts/tests depend on the full `price-core` bundle; the new
  branch is additive and keyed by the model identity line, preserving the old
  path byte-for-byte.
- Optional state columns in the strategy reader must not hide missing required
  columns; tests assert each required field fails closed.
- Generated model catalog must be deterministic (sorted keys); build rerun
  tracks the registry input.
- Rollback is restoring the previous branch; no database or migration changes.

## 8. Stop conditions

Stop and request human direction when a change would alter `price-core`
artifacts, add an indicator/formula, accept a claim/baseline, access
confirmation data, add a dependency, or alter production migration.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 | Consolidated contracts and candidate inventory recorded with final clarifications | `cargo run -q -p quantrule-governance -- check --all` | Records present and consistent | `governance check ok`; contracts and indexes recorded | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V02 | P1 | 15 candidate model lines derived from source registry; all active indicators/events owned exactly once | `cargo test -q -p quantrule-model --lib portfolio` | Tests pass; no unowned/duplicate ownership | 4 passed; 15 lines, 52 indicators, 154 active events owned | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V03 | P1 | Shared computation dependency propagation deterministic | portfolio dependency tests | Shared dependency invalidates all dependent model lines | 4 passed; shared `atr` and `rvol` dependency propagation asserted | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V04 | P2 | Trend/volatility artifacts contain only bound reading columns and owned events; provenance separates runtime from evidence | model-bundle tests | Isolation and no-evidence assertions pass | 20 passed; trend/volatility isolation and runtime provenance checks pass | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V05 | P2 | Domain artifacts byte-identical on repeat and order changes; `price-core` unchanged | model-bundle determinism/compatibility tests | Deterministic bytes; old fixture bytes unchanged | 20 passed; domain digest determinism and full `price-core` artifact set asserted | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V06 | P3 | Strategy bundle reader loads domain artifacts with missing unrelated states and fails closed on required fields | strategy bundle tests | Domain fixture loads; malformed/missing required columns rejected | 19 passed; domain artifacts load; required base/measurement failures remain closed | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V07 | P4 | Compiled claims carry owner model; strategy v12 enforces selected model ownership while v11 remains readable | backtest/app strategy tests | Unselected owner rejected; v11 fixtures pass | `quantrule-backtest` strategy 71 passed; `quantrule-app` `config::strategy` 33 passed; v12 selected-owner tests pass | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V08 | P5 | Targeted tests, workspace tests, fmt, clippy, rustdoc, gate, and governance checks pass | Commands in §6 | All observed results recorded truthfully | Workspace tests passed; `cargo fmt --all -- --check` passed; clippy `-D warnings` passed; rustdoc `-D warnings` passed; `tools/gate.sh` passed full; `governance check ok` | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V09 | P5 | Deferred gates disclosed: no indicators added, no claims/baselines accepted, no confirmation data read, no production migration, full 15-model execution not done | Final report and docs | Explicitly recorded limitations | Scope recorded in plan, contracts, changelog, and AI log; `price-core` remains frozen; deferred phases disclosed | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
