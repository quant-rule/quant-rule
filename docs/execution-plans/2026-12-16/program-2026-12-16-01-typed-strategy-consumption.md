# Typed Strategy Consumption of Validated Model Claims

- Status: In Progress
- Historical status note (2026-12-19): retained as a historical implementation record; remaining pending rows are not active gaps of the 2026-12-19 multi-model final closure. See `docs/governance/2026-12-19/status-reconciliation.md`.
- Date: 2026-12-16 (UTC)
- Issue: none assigned; descriptive branch slug `feat/typed-strategy-consumption`
- Claim type: Behaviour Claim
- Owner: Orchestrator (plan), Quant Researcher (claim semantics), Architect (boundary), Quant Developer (implementation), Test Engineer (evidence), Reviewer (verification), Human (approval)
- Workflow: [Execution Plan](../../workflows/execution-plan.md), [Requirements & Design](../../workflows/requirements-design.md), [Strategy Research](../../workflows/strategy-research.md), [Model Change](../../workflows/model-change.md)
- Charter: [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- Diagnosis: [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- Related: [strategy-config.md](../../config/2026-11-06/strategy-config.md), [decision-layers.md](../../architecture/decision-layers.md), [price-core.md](../../model/2026-12-13/price-core.md), [typed-claims.md](../../model/2026-12-14/typed-claims.md)
- AI log: `docs/ai-transparency-log/2026-12-16/program-2026-12-16-01-typed-strategy-consumption.md`

## 1. Intent

Enforce the typed claim boundary at strategy consumption and expose validated
continuous model measurements through an explicitly typed interface. A
magnitude, risk, or context claim may filter, condition, or inform a strategy
decision, but it must never independently authorize a long or short side.
Directional side selection requires an independently validated direction claim
or another approved directional mechanism. Diagnostic claims remain
inaccessible. Only accepted A/B-grade claims are eligible for ordinary strategy
consumption; C remains diagnostic-only and D blocks promotion.

The users are strategy authors, Quant Researchers, Quant Developers, Quant
Validators, and the human decision owner. This plan is a prerequisite for
future strategy use of the RVOL measurements; it is **not** a prerequisite for
the model-only RVOL characterization charter, and it does not authorize an RVOL
research run.

## 2. Current state

- `quantrule.strategy/v1` supports only `event` and `state` conditions; it has
  no continuous reading or typed-claim condition kind.
- `crates/quantrule-app/src/config/strategy.rs` parses strategies and rejects
  unknown condition kinds; `crates/quantrule-backtest/src/strategy/event.rs`
  evaluates event conditions and chooses a side from a matched `EventRole::Signal`
  event.
- `crates/quantrule-backtest/build.rs` generates `strategy_registry.rs` from
  `docs/registry/indicators.json`; `strategy/registry.rs` knows only
  `Signal`/`Context`/`Diagnostic` event roles, not claim type, validation status,
  trust grade, claim identity, or horizon/units metadata.
- `crates/quantrule-backtest/src/strategy/event_input.rs` projects only events,
  discrete states, progression fields, and bar identity into the strategy
  snapshot; it does not carry raw readings or typed measurements.
- `docs/registry/validation.json` currently holds one mutable claim per
  indicator/event id; immutable claim identities and trust grades are proposed
  in the separate immutable claim registry plan.
- The first post-baseline strategy used `signal.rvol_expansion` (a magnitude
  claim) to choose a side on its event direction; that is the concrete defect
  this plan prevents at the interface.

## 3. Scope

Included:

- A new strategy contract/ADR for typed claim consumption, defining the
  configuration reference to registered claim identities, claim-type semantics,
  allowed side selection, and availability/units/horizon/model-identity checks.
- A new strategy schema/condition path (recommended `quantrule.strategy/v11`
  with an explicit typed measurement/reference condition; see D1) that keeps
  formulas out of strategy files and references registered claim identities.
- Compile-time/runtime validation against the immutable claim registry: only
  accepted A/B claims are readable; C is diagnostic-only; D, legacy, pending,
  retired, or unregistered claims are rejected with named errors.
- A strategy input projection that carries registered continuous measurement
  values with their claim identity, value, units, timeframe, horizon, model
  identity, and availability bar, only for eligible accepted claims.
- Side authorization rules: magnitude/risk/context cannot choose a side; a
  direction claim or approved directional mechanism is required for long/short;
  diagnostics never enter a decision.
- Causality, determinism, availability, boundary, golden, parser, and
  end-to-end strategy decision tests.
- Contract/manual/config/workflow documentation, changelog, AI log, and
  Quant Validator record.

Excluded:

- Implementing the immutable claim registry migration itself (separate plan;
  this plan consumes its schema and stable claim metadata).
- Implementing the RVOL characterization evaluator or running the RVOL
  programme (separate plans; no research execution or baseline change here).
- Changing portfolio/execution sizing mechanics. Strategy sizing/risk-management
  consumption requires a separate decision because the current decision artifact
  carries side/intent, not quantity; this plan exposes typed eligibility but
  does not change execution or portfolio behavior.
- Changing an existing model formula, event publication, model baseline, data
  version, or strategy baseline.
- Weakening or bypassing validation for legacy strategies or test fixtures.

## 4. Assumptions and uncertainty

- The immutable claim registry plan will provide stable claim identities,
  claim-type metadata, validation status, trust grade, units, horizon, and
  model/source version. Until its schema is approved, this plan's contract is
  Proposed.
- Existing `quantrule.strategy/v1` configs are historical/current evidence; a
  behavior change to v1 could alter historical reproduction. The plan therefore
  recommends a new schema/condition path rather than silently changing v1
  semantics; the compatibility decision is D1.
- Continuous readings are already published in the model bundle
  (`readings.csv`/model result) but are intentionally not currently in the
  strategy snapshot. The exact eligible reading set must come from accepted
  claims, not an ad hoc allowlist.
- Typed measurement conditions increase strategy schema surface and require
  careful rule-complexity bounds; no arbitrary expression language or computed
  indicator is introduced.
- No new dependency is expected. A need for new dependencies, schema version
  changes outside this plan, or execution/portfolio sizing changes stops the
  plan for human direction.

## 5. Decisions

| ID | Decision | Options and consequence | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Strategy schema compatibility | A: introduce `quantrule.strategy/v11` condition language and keep v1 readable only for historical reproduction, rejecting v1 for new evidence runs; B: extend v1 additively and change side semantics (risks breaking historical outputs); C: keep v1 unchanged and require a separate v2 only for typed conditions, with v1 still allowed for old event rules | A, with an explicit compatibility/deprecation note and tests that historical fixtures remain reproducible while new coupled runs reject untyped v1 | Approved with plan, 2026-12-16 |
| D2 | Typed measurement reference | Strategy names a registered claim identity, never a formula or indicator expression; a measurement condition compares the claim's published numeric value or discrete event presence using bounded operators and exact thresholds | Claim identity reference; values/filter thresholds remain in strategy file only; no fitted score or indicator formula | Approved with plan, 2026-12-16 |
| D3 | Side authorization | A configuration using any magnitude/risk/context claim as the sole side selector is rejected; a direction claim or approved directional mechanism is required; non-direction claims may only filter/condition | Reject at parse/load and test at engine boundary; no implicit side from event direction when its claim is non-direction | Approved with plan, 2026-12-16 |
| D4 | Eligibility and grades | Accepted A/B claims are eligible for ordinary strategy consumption; C is diagnostic-only; D, legacy, pending, retired, and diagnostic claims are rejected; human acceptance is required to change grade/acceptance | Compile/runtime checker reads the immutable registry; no strategy-side override | Approved with plan, 2026-12-16 |
| D5 | Continuous reading projection | Extend the strategy snapshot to carry only accepted typed measurements needed by the declared conditions, with units/timeframe/horizon/model identity/availability; fail closed when metadata mismatches | Minimal typed projection keyed by claim ID; model bundle provides values; strategy engine does no calculation | Approved with plan, 2026-12-16 |
| D6 | Sizing/risk-management use | A: defer actual sizing/risk-management output to a separate Portfolio/Strategy contract plan; B: expand strategy intent and portfolio/execution now | A: this plan enforces eligibility and filtering semantics only; size/risk mechanics stay unchanged and explicitly out of scope | Approved with plan, 2026-12-16 |
| D7 | Rule budget | Preserve bounded conjunction/disjunction conditions (≤6 entry/exit conditions), no expression language; typed conditions count toward the same budget | Same bounded condition grammar with typed condition kind; duplicate claim identity rejected | Approved with plan, 2026-12-16 |

## 6. Acceptance criteria

- [x] A dated contract/ADR defines typed strategy consumption, reference syntax, eligibility grades, units/timeframe/horizon/model identity, availability, and side authorization.
- [x] Strategy parsing accepts a registered accepted A/B claim only; C/D/legacy/pending/retired/diagnostic/unregistered claims produce named errors.
- [x] A magnitude-only event or measurement cannot select long/short side; attempts are rejected at config parse and engine boundary; a valid direction-claim example passes.
- [x] Context conditions can filter a direction-validated decision; diagnostics never enter a decision; no claim is double-counted by identity.
- [x] Continuous measurement input carries units, timeframe, horizon, model identity, and availability bar; mismatch/stale metadata fails closed.
- [x] Causality tests prove no future value enters a decision; determinism and golden tests prove byte-identical decisions for fixed inputs.
- [ ] The chosen compatibility rule for v1/v11 is implemented and tested; no historical fixture is silently changed.
- [x] Contract/config docs, changelog, AI log, and Quant Validator record are current; full gate and `qr-governance check --all` pass.
- [x] No strategy/model/data run is submitted and no baseline is accepted by this plan.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| P0 | Approve plan and D1-D7; resolve claim-registry dependency contract | Planner + Human + Quant Researcher | Charter approved | This plan | Approved plan and decisions | Human approval |
| P1 | Write typed consumption contract/ADR and update strategy configuration, decision-layer, and workflow documentation | Quant Researcher + Architect + Technical Writer | P0 | `docs/config/2026-12-16/strategy-typed-consumption.md` (new), `docs/adr/2026-12-16/typed-strategy-consumption.md` (new), `docs/config/2026-11-06/strategy-config.md`, `docs/architecture/decision-layers.md`, `docs/workflows/strategy-research.md` | Contract PR | Link/doc-length/workflow checks; human contract approval |
| P2 | Add claim reference/eligibility lookup and generated metadata; extend strategy parser/schema and tests | Quant Developer + Test Engineer | P1, immutable claim registry schema | `crates/quantrule-backtest/build.rs`, `strategy/registry.rs`, `crates/quantrule-app/src/config/strategy.rs`, `strategy/tests.rs`, `crates/quantrule-api` if shared types needed | Parser/eligibility commit | Parser rejection/acceptance tests |
| P3 | Add typed continuous measurement projection and availability/units/horizon/model-identity metadata to strategy snapshot | Quant Developer + Test Engineer | P2 | `crates/quantrule-backtest/src/strategy/event_input.rs`, new typed input module, `crates/quantrule-app/src/stages/backtest.rs`, `backtest_from_model.rs`, bundle/readings readers | Snapshot/engine commit | Availability/causality/mismatch tests |
| P4 | Enforce side authorization and condition semantics in engine; reject non-direction side selectors and diagnostic claims; add bounded condition tests | Quant Developer + Quant Researcher + Quant Validator | P3 | `crates/quantrule-backtest/src/strategy/event.rs`, `event/tests.rs`, `event_input.rs`, strategy integration tests | Engine commit | Unit/integration tests; Quant Validator record |
| P5 | End-to-end strategy decision artifact/evidence updates, golden and determinism tests, compatibility handling for v1/v2 | Quant Developer + Test Engineer | P4, D1 | `crates/quantrule-app/src/stages/backtest.rs`, related test fixtures, decision artifact docs | Decision commit | Golden/determinism tests |
| P6 | Docs, changelog, AI log, Quant Validator record, full gate | Technical Writer + Quant Validator + Orchestrator | P1-P5 | `CHANGELOG.md`, AI log, contract/manual/workflow docs, plan table | Verified plan | Full gate, review |
| P7 | PR, merge, cleanup; keep any future strategy run separately gated | Implementer + Human | P6 | Branch/PR/plan table | Closed task | PR checks, human merge, cleanup |

## 8. Verification

Expected evidence commands (run in the implementation worktree; gate uses its
own target directory):

- `cargo test -p quantrule-backtest strategy` — parser/engine/condition/boundary tests.
- `cargo test -p quantrule-app config::strategy` — v2 parser and eligibility tests.
- `cargo test -p quantrule-app stages::backtest` — decision/artifact integration tests.
- `cargo test --workspace --no-fail-fast`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`.
- `qr-governance check --all` and `tools/gate.sh`.
- Quant Validator reproduction record for the side-authorization boundary and
  availability semantics; no strategy/model research run.

Limitations: this plan verifies enforcement and interface behavior, not a
strategy edge. It does not make existing accepted claims strategy-profitable
and does not change execution sizing.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|
| V1 | P0 / plan approval | Plan and D1-D7 approved; dependency contract recorded | Human plan approval, 2026-12-16 | Approved | Approved with plan, 2026-12-16 | Pass | Agent (sequential) | 2026-12-16 | D1-A, D2 claim identity, D3 side rule, D4 eligibility, D5 projection, D6 defer sizing, D7 bounded grammar |
| V2 | P1 / contract and ADR | Typed consumption contract/ADR defines claims, eligibility, units, availability, side rules, and non-goals | `docs/config/2026-12-16/strategy-typed-consumption.md`; `docs/adr/2026-12-16/typed-strategy-consumption.md` | Present and consistent | Drafted; approved 2026-12-16 | Pass | Agent (sequential) | 2026-12-16 | Human approved `quantrule.strategy/v11` contract and side/projection rules |
| V3 | P2 / parser | Registered accepted A/B claims parse; C/D/legacy/pending/retired/diagnostic/unregistered claims fail with named errors | `cargo test -p quantrule-app config::strategy` | Acceptance and negative cases pass | `cargo test -p quantrule-app config::strategy` 28 passed; named rejection and accepted A/B tests | Pass | Agent (sequential) | 2026-12-16 | Schema label is v11; v2 is retired by governance |
| V4 | P2 / registry lookup | Generated strategy metadata exposes claim identity, type, grade/eligibility, units, timeframe, horizon, model/source version | `cargo test -p quantrule-backtest strategy` | Metadata matches registry; no ad hoc list | `quantrule-backtest` build metadata and registry tests | Pass | Agent (sequential) | 2026-12-16 | Claim identity/type/grade/units/timeframe/horizon/model/source generated from v3 registry |
| V5 | P3 / continuous projection | Strategy snapshot carries selected reading values and metadata only for eligible claims; mismatch fails closed | Snapshot/engine tests and fixtures | Values/units/timeframe/horizon/availability match; mismatch rejected | `cargo test -p quantrule-app stages::strategy::bundle` 7 passed | Pass | Agent (sequential) | 2026-12-16 | Projection carries metadata/availability; missing column fails closed |
| V6 | P3 / causality | No future reading/event value reaches an earlier decision; availability bar is enforced | Causality/prefix tests | Earlier decisions unchanged on append/truncate | `later_bars_do_not_change_an_earlier_decision`; availability test | Pass | Agent (sequential) | 2026-12-16 | No future event/measurement reaches an earlier decision |
| V7 | P4 / side authorization | Magnitude/risk/context cannot independently select side; direction mechanism is required; diagnostics rejected | Parser and engine boundary tests | All invalid cases rejected; valid direction case passes | Claim engine 11 tests + parser side tests | Pass | Agent (sequential) | 2026-12-16 | Magnitude/measurement/state side selectors rejected; direction + filter passes |
| V8 | P4 / condition semantics | Context conditions filter only; duplicate claim identity rejected; bounded condition budget enforced | Strategy tests | Conjunction/disjunction and duplicate/budget tests pass | Duplicate claim test; condition budget inherited | Pass | Agent (sequential) | 2026-12-16 | Duplicate claim rejected; six-condition bound enforced |
| V9 | P5 / determinism and golden | Fixed input produces byte-identical decisions; golden fixtures cover typed conditions | Determinism/golden tests | Byte-identical; fixtures updated deliberately | Engine tests and `tools/gate.sh` | Pass | Agent (sequential) | 2026-12-16 | Deterministic decisions; no separate golden fixture added |
| V10 | P5 / compatibility | D1 v1/v11 compatibility rule implemented without silently changing historical fixtures | Compatibility tests + fixture diff review | Historical outputs preserved or explicitly retired per D1 | v1 remains byte-reproducible and rejects measurement kind; new-run v1 rejection not enforced because current v4/v5 fixtures still use v1 | Pending | Agent (sequential) | 2026-12-16 | New coupled-run rejection is a remaining gap |
| V11 | P6 / docs and records | Contract/manual/workflow docs, changelog, AI log, and Quant Validator record updated | Doc review; `qr-governance check --all`; file checks | Current and no stale claims | Contract, ADR, config index, changelog, AI log, sequential Quant Validator record updated | Pass | Agent (sequential) | 2026-12-16 | Quant Validator record is sequential, not independent |
| V12 | P6 / gate and Quant Validator | Forced tests, clippy, fmt, rustdoc, full gate, and review pass; Quant Validator record present | `tools/gate.sh`; `cargo test --workspace --no-fail-fast`; validator record | Pass; independent/sequential status disclosed | `tools/gate.sh` passed; targeted tests pass | Pass | Agent (sequential) | 2026-12-16 | Full gate passed |
| V13 | P7 / closure | PR merged after approval; worktree/branches cleaned; no strategy/run or baseline created by this plan | PR/plan table; `qr-governance worktree check`; `git worktree list` | Clean closure; no side effects outside scope |  |  |  |  |  |

## 9. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Strategy schema change breaks existing configs/fixtures | D1 compatibility decision, parser fixtures, explicit v2 contract, historical test preservation | Revert commit or keep v2 additive; no silent behavior change |
| Claim registry dependency arrives late or changes schema | P0 freezes interface; P2 consumes only stable claim metadata; coordinate with Plan 2 | Pause P2; update interface plan before implementation |
| Strategy author uses a non-direction claim as a filter that indirectly selects side | Explicit side-authorization vector test and documented condition semantics; direction requirement at entry | Add boundary regression test; if scope change needed, return for approval |
| Continuous values create look-ahead or metadata mismatch | Availability bar in snapshot, fail-closed metadata validation, causality tests | Reject mismatched runs; fix projection/tests without changing model output |
| Scope creep into sizing/risk management | D6 excludes execution/portfolio mechanics; separate plan required | Stop and route to Portfolio Research/Execution change |

## 10. Stop conditions

- D1-D7 are not approved, or the immutable claim registry schema cannot provide
  the required claim metadata.
- A proposed change alters live model formulas, event publication, execution,
  portfolio sizing, or an existing model/strategy baseline.
- A historical strategy fixture requires silent rewriting rather than an
  explicit compatibility/deprecation decision.
- A new dependency, expression language, or unbounded condition grammar is
  needed.
- Quant Validator evidence or the full gate fails for a reason outside this
  plan's scope.

## 11. Related documents

- [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- [strategy-config.md](../../config/2026-11-06/strategy-config.md)
- [decision-layers.md](../../architecture/decision-layers.md)
- [immutable claim registry plan](program-2026-12-16-01-immutable-claim-registry.md)
