# Opening-Range Model Promotion

- Date: 2026-12-13 (UTC)
- Status: In Progress
- Owner: Human
- Coordinator: agent session
- Workflow: [Model Change](../../workflows/model-change.md) + [Execution Plan](../../workflows/execution-plan.md)
- Claim type: Behaviour Claim
- Model: `model:price-core@2026-12-13`
- Registry: `2026-12-13.1`
- Approval: the human approved the opening-range model change and directed the
  implementation to proceed on 2026-12-13. This plan records the implementation
  detail; the verification table is the reviewer's checklist.

## 1. Intent

Promote the existing London-session opening-range events from the spec-only
diagnostic path into the coupled model, so a strategy can read them. The coupled
model currently publishes the session family only through a staged spec run,
where every session event is `diagnostic` and cannot enter a strategy. The
opening-range formula and row tests already exist; this change makes the
measurement part of the normal model bundle.

## 2. Current state

- `crates/quantrule-model/src/events/session.rs` computes the session events,
  including `signal.opening_range_breakout` (133),
  `signal.opening_range_fade` (134), and `level.opening_range_break` (143).
- `crates/quantrule-model/src/spec/v2.rs` computes `SessionReadings` and
  `SessionEventSeries` only for a spec run.
- `crates/quantrule-model/src/timeframe.rs` computes the coupled timeframe
  without session readings or session events.
- `docs/registry/indicators.json` marks the opening-range signal events
  `diagnostic` with `claim: "none"`.
- `docs/model/2026-12-12/price-core.md` states that session events are spec-only
  diagnostics.
- The model identity is `model:price-core@2026-12-12`.

## 3. Scope

Included:

- Compute the fixed London session (08:00–16:00 local, two-bar opening range) in
  the coupled `TimeframeModel`.
- Add only the promoted opening-range signal events to `TimeframeModel::all_events`:
  `signal.opening_range_breakout` (133) and `signal.opening_range_fade` (134).
  `level.opening_range_break` (143) stays retired because it has no positive
  coupled row fixture; the other session events remain spec-only.
- Keep `events()` and `extended_events()` unchanged; the spec path must not
  receive a duplicate session batch.
- Change the registry role of 133/134 to `signal`, write their claims, and
  regenerate `docs/registry/indicators.md`. The retired 143 stays out of scope.
- Bump the model edition to `model:price-core@2026-12-13` and the registry to
  `2026-12-13.1`; update examples, defaults, docs, and tests.
- Add causality, determinism, golden, edge-case, and strategy-boundary tests.
- Regenerate the affected golden fixtures and canonical digests deliberately.
- Record the model change in `CHANGELOG.md` and the AI transparency log.
- Run a model research cell on `model_dev` after the change; no edge claim.

Excluded:

- No new indicator formula, event code, source, or subtype.
- No change to the spec-only role of the other session, calendar, or cross-asset
  events.
- No strategy configuration or strategy baseline.
- No data change or partition change.
- No change to execution or portfolio behavior.

## 4. Assumptions and uncertainty

- The coupled session is fixed to London. The spec path keeps its configurable
  session; a New York or UTC spec still computes its own session batch.
- The opening-range family has no forward-evidence claim yet. The promotion is a
  measurement change; the model research cell may conclude no edge.
- Adding events to `all_events` changes the model bundle bytes and every
  canonical digest. The change is deliberately regoldened.
- The strategy boundary filter already admits registered `signal` and `context`
  events and rejects `diagnostic`; the promoted events therefore become
  readable.

## 5. Decisions

| Decision | Options | Chosen | Consequence |
|---|---|---|---|
| Session configuration | Add a session section to `model/v4` / fixed London | Fixed London | No schema change; the coupled contract states one session |
| Event placement | Put session events in `events()` / separate `all_events` | `all_events` only | Spec path cannot duplicate its own session batch |
| Promoted set | Whole session family / opening-range only | Opening-range signals only (133, 134) | 143 stays retired; other session diagnostics remain spec-only |
| Identity | Same edition / new edition | `price-core@2026-12-13` | New model edition; examples and tests update |

## 6. Acceptance criteria

- The coupled `events.csv` contains 133 and 134 for the London session.
- The strategy input reads 133/134; it still cannot read a diagnostic event.
- The spec path produces its session events exactly once.
- Registry, contract, validation, and verification entries agree.
- Model and strategy tests pass; the full gate passes.
- A model research cell on `model_dev` is recorded with an honest result.

## 7. Work breakdown

| Phase | Work | Role | Paths |
|---|---|---|---|
| P1 | Write and commit this plan | Planner | `docs/execution-plans/2026-12-13/opening-range-model.md` |
| P2 | Add coupled session computation and promoted events | Quant Developer | `crates/quantrule-model/src/timeframe.rs`, `events/session.rs` |
| P3 | Update model identity and defaults | Implementer | `config/`, docs, tests |
| P4 | Registry roles, claims, generated table | Quant Developer | `docs/registry/indicators.json`, `indicators.md` |
| P5 | Tests: causality, determinism, golden, edge, boundary | Test Engineer | model, app, backtest test files |
| P6 | Contract and docs | Implementer | `docs/model/2026-12-13/price-core.md`, `docs/config/`, `CHANGELOG.md` |
| P7 | Quant Validator pass and model research cell | Quant Validator | validation record, run artifacts |
| P8 | Review, PR, merge, cleanup | Human + Implementer | plan table, worktree |

## 8. Verification

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test -p quantrule-model`
- `cargo test -p quantrule-backtest`
- `cargo test -p quantrule-app`
- `qr-governance check --all`
- `tools/gate.sh`
- A coupled run on the `model_dev` window containing 133 and 134.
- A strategy boundary test proving diagnostic events are excluded.
- A spec test proving its session events are not duplicated.

Limitations: the promotion is a behavior change, not an edge claim. The
Quant Validator pass is a sequential same-agent pass if no independent agent is
available; it is disclosed as such.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | P1 plan | Plan file exists and is approved | `test -f docs/execution-plans/2026-12-13/opening-range-model.md` | exists | exists; uncommitted | Pending |  |  |  |
| V2 | P2 coupled sessions | 133/134 present in `all_events` | model unit test + coupled run `events.csv` | present | coupled_opening_range: 2 tests pass; events_csv uses all_events | Pending |  |  |  |
| V3 | P2 spec isolation | spec session events appear once | `cargo test -p quantrule-model spec` | pass | spec tests and prefix test pass | Pending |  |  |  |
| V4 | P3 identity | no `price-core@2026-12-12` remains in current configs and current model docs | `rg 'price-core@2026-12-12' config docs/model docs/architecture` | no current reference | current config examples and model docs updated; historical fixtures keep the old label | Pending |  |  |  |
| V5 | P4 registry | roles/claims agree | `qr-governance check --checker registry` | pass | registry, validation, verification checks ok | Pending |  |  |  |
| V6 | P4 generated table | `indicators.md` current | `qr-governance check --checker registry` | pass | indicators.md regenerated; registry check ok | Pending |  |  |  |
| V7 | P5 tests | model, app, backtest tests pass | `cargo test -p quantrule-model -p quantrule-app -p quantrule-backtest` | pass | model, app, and backtest tests pass | Pending |  |  |  |
| V8 | P5 golden | fixtures regenerated deliberately | `git diff --stat` + fixture tests | only expected rows | model-service baseline digest updated to sha256:a2dfe710… | Pending |  |  |  |
| V9 | P6 docs | contract/docs updated | `cargo doc` + review | no warnings | gate doc tests pass; contract updated | Pending |  |  |  |
| V10 | P6 changelog/AI log | records present | file check | present | CHANGELOG Unreleased and AI log present | Pending |  |  |  |
| V11 | P7 gate | full gate passes | `tools/gate.sh` | `gate passed: full` | gate passed: full | Pending |  |  |  |
| V12 | P7 research | model research cell recorded | local exploratory cell on 2018 Q1 and 2019 Q2 | recorded; no robust edge | 2018 Q1 fade short 24h net +1.61% (15m) and +1.71% (1h); 2019 Q2 fade short -1.80% and -2.25%; breakout long edge negative; no cross-regime edge | Pending |  |  |  |
| V13 | P8 cleanup | worktree and branch removed after merge | `git worktree list`, `git branch` | clean | pending commit, PR, merge, and cleanup | Pending |  |  |  |

## 10. Risks and recovery

- The model bundle bytes change; every canonical digest and golden fixture must
  move deliberately. Recovery is `git revert` of the model change.
- The fixed London session is a contract choice. A later configurable session is
  a new model change.
- The opening-range claim may fail. The promotion still publishes the
  measurement; the model research result is `no edge` if so, and the strategy
  tier stays closed. The local Q1/Q2 cell found no cross-regime edge: the fade
  short was positive in the 2018 bear and negative in the 2019 bull, and the
  breakout long edge was negative in both against the direction baseline.
- The spec path duplication risk is covered by V3.

## 11. Stop conditions

- The registry cannot accept the role change without a new event identity.
- The spec path cannot be isolated without a schema change.
- A test requires weakening or a fixture regeneration that is not deliberate.
- The full gate fails on an unrelated path.
- The model research cell cannot be run on the development partition.
