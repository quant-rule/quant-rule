# Typed Model Claim Contract and Claim-Aware Evaluation

- Status: In Review
- Date: 2026-12-14 (UTC)
- Approved: Human, 2026-12-14 (UTC)
- PR: https://github.com/quant-rule/quant-rule/pull/1690
- Issue: none assigned; descriptive branch slug `feat/typed-model-claims`
- Claim type: `ADR (Architecture Decision)`
- Owner: Orchestrator (plan), Quant Researcher (claims), Architect (boundary), Quant Developer (implementation), Test Engineer (evidence), Reviewer (verification), Human (approval)
- Workflow: [Execution Plan](../../workflows/execution-plan.md), with [Model Change](../../workflows/model-change.md), [Model Research](../../workflows/model-research.md), and [Requirements & Design](../../workflows/requirements-design.md)
- Contract: `AGENTS.md` sections 2, 3, 4, 10, 11, 12, 13, and 14
- Related: [decision-layers.md](../../architecture/decision-layers.md), [price-core.md](../../model/2026-12-13/price-core.md), [registry README](../../registry/README.md), [model-research.md](../../workflows/model-research.md), [model-information-diagnosis-v2.md](../../reports/2026-12-14/model-information-diagnosis-v2.md), [cell-03-validation.md](../../reports/2026-12-14/cell-03-validation.md)
- AI log: [`docs/ai-transparency-log/2026-12-14/typed-model-claims.md`](../../ai-transparency-log/2026-12-14/typed-model-claims.md)

## 0. Workflow selection

| Work | Workflow | Why |
|---|---|---|
| Model objective and typed claim taxonomy | Requirements & Design + Model Change | It changes a model contract and registry metadata; human approval is required |
| Validation schema and checker | Model Change | It changes the claim contract that governs every model output |
| Claim-aware evaluator | Execution Plan + Model Research tooling | It is substantial developer tooling with statistical behavior and tests |
| Pilot on `model_dev` | Model Research | It tests claims on the development partition; no validation or strategy |
| Closure | Execution Plan + Recordkeeping | Plan, changelog, AI log, board, PR, cleanup |

The plan is the single plan of record. The three PRs in section 7.1 are
delivery units, not separate plans. The Audit Workflow is not used because this
is not a defect in existing code; the Refactor Workflow is not used because the
claim contract is a behavior/contract change.

## 1. Intent

The model is not a directional predictor. It publishes a causal, as-of market
state: momentum is a signed magnitude, risk is a distributional property, and
context conditions another measurement. The current validation manifest and
research gate treat almost every published claim as a directional prediction.
That is the defect this plan fixes.

Observed today:

- `docs/registry/validation.json` has 206 claims.
- Of the 69 signal-role events, 23 declare a non-directional
  `primary_outcome`: 14 `participation`, 6 `structure`, and 3 `volatility`.
- The checker still requires `horizon_bars`, `target_atr`, `stop_atr`, and a
  barrier `baseline` for every signal event, and
  `qr-governance improvement model-prediction` evaluates them as directional
  barrier predictions.
- All 69 signal events carry the same 20-bar, 1 ATR target, 1 ATR stop claim
  except four; the registry claims are not event-specific.
- Context and diagnostic events are forced to
  `primary_outcome: "none"` and `predictive_status: "not_applicable"`, so a
  context measurement cannot carry a predictive claim at all.
- The strategy can read only 12 discrete states; the volume-profile readings
  with the only positive lower bound in Phase 0 (`poc_distance_atr`,
  `va_position`) are not exposed as states.

The intended outcome is a **typed claim contract** and a **claim-aware
evaluator**:

```text
model output = causal as-of state + typed, falsifiable claim
claim types  = direction | magnitude | risk | context | structure | diagnostic
```

Direction is one claim type, not the definition of the model. Each claim has
its own target, metric, horizon, baseline, and success criterion. EV remains an
analytics output measured from the strategy, execution, and portfolio chain.

The users are the Quant Researcher, Quant Developer, Quant Validator, strategy
researcher, and the human decision owner. There is no end-user CLI or browser
surface in this plan; the evaluator is developer/research tooling.

## 2. Current state

| Area | Current behavior | Constraint / evidence |
|---|---|---|
| Model contract | `model:price-core@2026-12-13` publishes readings, states, events, levels, progression, context, coverage | `docs/model/2026-12-13/price-core.md` |
| Layer contract | Model publishes numbers; EV/probability/position belong to later layers | `docs/architecture/decision-layers.md` |
| Validation claims | 206 claims, one per active indicator/event; 69 signal events have barrier fields | `docs/registry/validation.json` |
| Checker | `checks/validation.rs` enforces directional fields for every signal event and forbids predictive context claims | `crates/quantrule-governance/src/checks/validation.rs` |
| Evaluator | `improvement model-prediction` supports barrier and forward outcomes, direction-matched base, random/shuffle/back-lag controls, and a 9-column state gate | `crates/quantrule-governance/src/improvement/model_prediction.rs` |
| Path tool | `improvement model-path` reports mean/median net R, but is not part of the gate | `crates/quantrule-governance/src/improvement/model_path.rs` |
| Strategy input | 12 state fields; `va_position` and `poc_distance_atr` are not readable | `docs/config/2026-11-06/strategy-config.md` |
| Phase 0 | No event family passes; volume profile is persistent, not event-timed | `docs/reports/2026-12-14/model-information-diagnosis-v2.md` |
| CELL-03 | Development pass, validation fail (+1.89% lift, LCB -1.49%) | `docs/reports/2026-12-14/cell-03-validation.md` |

The existing `primary_outcome` vocabulary already names the missing claim
types: `path_directional`, `reversal`, `structure`, `participation`,
`volatility`, `progression`, `trend_strength`, and `none`. The contract does
not use that vocabulary to select the evaluation. The plan closes that gap.

## 3. Scope

Included:

- A dated model document and ADR defining the model objective and the typed
  claim taxonomy.
- Updates to the model contract, architecture layer table, registry README,
  Model Research, Model Change, Improvement Workflow, and metric dictionary.
- A validation-claim v2 contract: `claim_type`, `metric`, target and horizon
  fields per type, `calibration`, `target_claim`, `state_column`, `min_effect`,
  and a `legacy` migration state.
- Checker enforcement and unit/integration tests for every claim type.
- A typed pilot set of claims covering direction, magnitude, risk, and context.
- A new `qr-governance improvement model-claim` command that reads a registered
  claim and evaluates it against its own target.
- A read-only pilot report on `model_dev`; no validation, strategy, or baseline.
- Changelog and AI transparency records.

Excluded:

- New indicators, readings, events, or states in the model engine.
- `va_position_state` or any other new strategy-readable state. That is a
  separate Model Change, gated on the pilot evidence and human approval.
- Any strategy, execution, portfolio, or validation-partition run.
- Acceptance of a model, strategy, or portfolio baseline; any edge or EV claim.
- A probabilistic forecast, fitted score, ML model, or new dependency.
- Classification of all 206 claims. The plan types a pilot set and uses a
  `legacy` bridge; a follow-up issue classifies the remainder.
- Cross-asset, session, timeframe, or data-partition changes.
- Gateway, browser, or product-command parity. This is developer tooling.

## 4. Assumptions and uncertainty

- The claim contract can be added without changing model outputs or the model
  identity. Phases 1-6 must not alter a reading, state, event, level, or
  progression value.
- `validation.json` is metadata; adding fields does not enter the signal path.
- The existing `model-prediction` outcome math can be shared with the new
  evaluator without changing its output. Parity is proved by fixture.
- Risk and magnitude claims can be evaluated from `readings.csv` and
  `events.csv` without a new model run.
- Context claims can be evaluated by gating a registered direction claim with a
  registered reading column at the prediction bar. Availability is proved by
  fixture.
- The pilot may find no claim passes. That is a valid result and stops the
  model-change route; it does not authorize a strategy run.
- A new strategy-readable state may be needed later; it is out of scope here.
- The repository is on `main` at `1868cad9`; the task branch and worktree are
  created after plan approval per `AGENTS.md` section 7.

## 5. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | The model objective is a causal as-of state partition with typed claims, not a directional forecast | The model contract and research gate become claim-type-aware | Human |
| D2 | Claim types are `direction`, `magnitude`, `risk`, `context`, `structure`, and `diagnostic` | `structure` covers level/progression path reaction; `diagnostic` carries no tradeable claim | Human |
| D3 | `validation.json` gains `claim_type`, `metric`, and type-specific fields; a `legacy` value bridges existing unclassified claims | The checker can be strict for new claims without a 206-row unverified rewrite | Human |
| D4 | The new evaluator is `qr-governance improvement model-claim`, not a product service | No gateway/browser parity; developer tooling only | Human |
| D5 | The model never publishes EV, probability, a fitted score, or a position | The strategy composes direction, size, and risk; EV stays analytics | Human |
| D6 | The pilot reads `model_dev` only; no validation partition, strategy run, or baseline | The pilot is diagnostic, not evidence of an edge | Human |
| D7 | `va_position_state` is deferred to a separate Model Change after pilot evidence | No model output/identity change in this plan | Human |
| D8 | Existing `improvement model-prediction` output remains byte-identical | Refactor has a parity fixture and no behavior change | Architect + Reviewer |
| D9 | The plan is delivered docs-first, in separate PRs, before evaluator code | The contract is reviewable before implementation | Human |

### 5.1 Human approval record

| Gate | Required action | Record |
|---|---|---|
| Plan approval | Approve scope, order, and verification table | Status becomes `Approved`; date and approver recorded |
| Model contract / ADR | Approve the typed claim objective and taxonomy | ADR status `Accepted`; date and approver recorded |
| Pilot protocol | Approve the pilot claim set, `model_dev` only | Date and approver recorded; no validation access |
| Any Model Change | Separate plan; `va_position_state` is not authorized here | New plan and approval |
| Baseline / edge | Not requested | No baseline is accepted by this plan |

## 6. Acceptance criteria

- [ ] A dated model document and ADR define the model objective, claim types,
  targets, success criteria, and non-goals; links and doc-length checks pass.
- [ ] `price-core`, `decision-layers`, registry README, Model Research, Model
  Change, Improvement Workflow, and metric dictionary are consistent.
- [ ] The validation checker enforces each claim type and rejects a direction
  claim on a non-directional outcome without an explicit exception.
- [ ] The pilot claims are typed; every other claim is explicitly `legacy` and
  cannot be used for a model baseline.
- [ ] `model-claim` evaluates direction, magnitude, risk, and context claims on
  fixture bundles and writes deterministic `claim.json` and `claim.md`.
- [ ] Direction claims match the existing `model-prediction` metrics on the same
  fixture; no existing output changes.
- [ ] Tests cover empty, single-bar, short-history, missing ATR, zero ATR, NaN,
  duplicate bars, unsorted CSV, unavailable events, unknown claim, inactive
  claim, and context/risk edge cases.
- [ ] A read-only pilot report on `model_dev` records per-claim tables, controls,
  limitations, and a `pass`/`fail`/`insufficient` verdict; it claims no edge,
  EV, or baseline.
- [ ] `cargo fmt`, clippy, workspace tests, rustdoc, `qr-governance check --all`,
  and the full gate pass.
- [ ] Changelog and AI transparency log are current; the PR, board, and cleanup
  records follow `AGENTS.md` sections 7 and 9.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| P0 | Preflight and approval: confirm `main`, clean tree, issue, claim type, branch/worktree plan; no code | Orchestrator + Human | — | `docs/execution-plans/2026-12-14/<issue>-typed-model-claims.md` | Approved plan | Human approval |
| P1 | Write the model objective and typed claim contract; add ADR; update layer/registry/workflow docs | Quant Researcher + Architect | P0 | `docs/model/2026-12-14/typed-claims.md`, `docs/adr/2026-12-14/typed-model-claims.md`, `docs/model/2026-12-13/price-core.md`, `docs/architecture/decision-layers.md`, `docs/registry/README.md`, `docs/workflows/model-research.md`, `docs/workflows/model-change.md`, `docs/workflows/improvement-workflow.md`, `docs/manual/21-metric-dictionary.md` | Docs PR | Link, term, doc-length, manual checks |
| P2 | Add validation-claim v2 fields and checker rules; classify the pilot claims; mark the rest `legacy`; add checker tests | Quant Developer + Test Engineer | P1 merged | `docs/registry/validation.json`, `crates/quantrule-governance/src/checks/validation.rs`, its tests | Checker PR | `check --checker validation`, `registry`, `verification` |
| P3 | Refactor shared outcome/reading helpers; add `model-claim` direction dispatch with parity; add CLI/help | Quant Developer | P2 | `crates/quantrule-governance/src/improvement/model_common.rs`, `model_prediction.rs`, `model_claim.rs`, `improvement.rs` | Evaluator PR, part 1 | `cargo test -p quantrule-governance`, parity fixture |
| P4 | Add magnitude and risk evaluators with calibrated/rank metrics and controls | Quant Developer + Test Engineer | P3 | `model_claim/magnitude.rs`, `model_claim/risk.rs`, `research/eval.rs` or `research/stats.rs` helpers | Evaluator PR, part 2 | Unit and fixture tests |
| P5 | Add context evaluation: target claim + registered state gate; extend readings storage beyond 9 columns; availability tests | Quant Developer + Test Engineer | P4 | `model_claim/context.rs`, `model_prediction.rs` shared row reader, tests | Evaluator PR, part 3 | Context fixture, availability test |
| P6 | Add integration fixtures and golden outputs; edge/property/determinism tests; update tool READMEs | Test Engineer | P5 | `crates/quantrule-governance/tests/claim_eval.rs`, `crates/quantrule-governance/tests/fixtures/claim/`, `tools/improvement/README.md`, `tools/research/README.md` | Test PR/fixtures | `cargo test --workspace`, full gate |
| P7 | Run the read-only pilot on `model_dev`; write the report; no baseline | Quant Researcher + Quant Validator | P6 | `docs/reports/2026-12-14/typed-claim-pilot.md`; local `data/research/` output | Pilot report | Human review; no validation access |
| P8 | Decide the next route: no edge, one Model Change (`va_position_state` candidate), or a new claim set | Human + Triage | P7 | New issue/plan if approved | Decision | Human only |
| P9 | Closure: changelog, AI log, PR evidence, board, merge, worktree/branch cleanup | Orchestrator + Implementer | P8 | `CHANGELOG.md`, `docs/ai-transparency-log/2026-12-14/<issue>-typed-model-claims.md` | Closed task | Full gate, PR checks, cleanup |

P7 status on 2026-12-14: **complete**. The model bundles were regenerated per
instrument-year from the M1 sources, and the 15-claim pilot report is
[`typed-claim-pilot.md`](../../reports/2026-12-14/typed-claim-pilot.md). No
validation, strategy, baseline, or edge claim is made. The plan remains
`In Review` because the verification table is not reviewed row by row; the P7
pilot itself is done.

### 7.1 Worktree, branch, and delivery order

- Worktree: `../quant-rule--typed-model-claims`.
- Branch: `feat/<issue>-typed-model-claims`; if no issue number is assigned,
  `feat/typed-model-claims`. Do not invent an issue number.
- Keep the project directory on `main`; work only in the task worktree.
- Deliver in three reviewable PRs:
  1. `docs`: P1 (model contract + ADR + workflow docs).
  2. `feat`: P2-P6 (schema/checker + evaluator + tests).
  3. `docs`: P7 (pilot report).
- If the human prefers one PR, keep the commits in that order and keep the
  docs commit first. The plan's gates are unchanged.
- Commits, pushes, PRs, and merges require explicit human authorization under
  `AGENTS.md` section 9, even after plan approval.

### 7.2 Agentic roles and separation

| Role | Work | Boundary |
|---|---|---|
| Orchestrator | Sequence phases, enforce gates, collect evidence, stop at approvals | No implementation or self-verification |
| Quant Researcher | Claim taxonomy, pilot claim classification, pilot protocol, interpretation | No production code; no post-hoc threshold |
| Architect | Layer boundary, ADR, no model-output change | No approval of behavior change |
| Quant Developer | Checker, evaluator, shared helpers, tests | No claim changes after seeing a result |
| Test Engineer | Fixtures, edge cases, determinism, gate evidence | No weakening a test |
| Code Reviewer | Read-only diff review for correctness, scope, and contract drift | No silent edits |
| Quant Validator | Independent read-only reproduction of the pilot and claim semantics | No self-validation, no repair |
| Human | Plan, contract, any Model Change, baseline, merge, cleanup | Sole final authority |

If separate agents are unavailable, the orchestrator performs sequential
role-specific passes and discloses that they were not independent agents. No
independent review is claimed.

## 8. Detailed design

### 8.1 Model objective

> For every configured timeframe and closed bar, publish a causal as-of state
> and a set of typed, falsifiable claims about the conditional distribution of
> forward outcomes — direction, magnitude, risk, and context — so a strategy can
> decide direction, size, and risk without computing an indicator; the model
> succeeds when each claim is calibrated or discriminating on unseen data
> against its own null, and it never publishes EV, probability, or a position.

### 8.2 Claim taxonomy

| Claim type | Applies to | Target | Primary metric | Null / baseline | Strategy use |
|---|---|---|---|---|---|
| `direction` | signal event, level/divergence event | sign of forward path or barrier outcome | lift, mean net R | direction-matched base | choose side |
| `magnitude` | momentum, range, volatility-term, compression | absolute return, realized range, MFE/MAE, continuation | mean difference, ratio, continuation rate | unconditional or matched | time entry, size, filter |
| `risk` | ATR, downside risk, drawdown, volatility asymmetry | realized range, downside, tail loss, drawdown | rank IC, top/bottom ratio, risk ratio, coverage | unconditional | size, stop, exposure |
| `context` | RVOL, ADX, context code, profile, session, breadth | change in a target claim's effect | lift delta, mean-R delta, risk ratio | target claim without the context | filter only |
| `structure` | pivots, levels, progression | level hold/break, progression stage path | path reaction, target-before-stop | matched reference | side or filter |
| `diagnostic` | descriptive readings/events | none | none | not applicable | never |

A `direction` claim may only be attached to a signal/level/divergence event
whose registered claim is directional. A `participation` or `volatility` claim
must not be silently evaluated as a direction claim. An exception requires an
explicit `claim_type: direction` plus a written rationale in the claim notes and
Quant Researcher approval.

### 8.3 Validation claim v2

Add these fields to `docs/registry/validation.json`:

| Field | Required | Meaning |
|---|---|---|
| `claim_type` | yes for new/changed; `legacy` for unclassified | `direction`, `magnitude`, `risk`, `context`, `structure`, `diagnostic`, or `legacy` |
| `metric` | yes for typed | `barrier_net`, `forward_net`, `abs_return_atr`, `range_atr`, `mfe_atr`, `mae_atr`, `realized_range_atr`, `downside_atr`, `tail_loss_atr`, `rank_ic`, `risk_ratio`, `lift_delta`, `mean_r_delta`, `path_reaction` |
| `horizon_bars` | direction/magnitude/risk/context/structure | The claim's horizon, not a global default |
| `target_atr`, `stop_atr` | direction/structure barrier claims | The claim's barrier, not a global default |
| `baseline` | direction/magnitude/risk | `matched_barrier`, `unconditional`, `matched_non_event`, `target_claim` |
| `calibration` | risk claims | `target_coverage` or `min_rank_ic`, `min_ratio` |
| `target_claim` | context claims | The registered claim ID being conditioned |
| `state_column`, `state_values` / `state_min` / `state_max` | context claims | The registered reading/state gate |
| `min_effect` | context/magnitude | The pre-registered minimum effect |
| `notes` | optional | Why an exception or a special target applies |

The existing `primary_outcome` remains the reporting family. A consistency rule
requires a `direction` claim to have `primary_outcome` in
`path_directional`/`reversal`/`structure`/`progression`/`trend_strength`, unless
`notes` records a Quant Researcher exception.

`legacy` is a migration state, not a claim. A `legacy` claim keeps
`predictive_status: "pending"` and cannot be cited by a model baseline or a
strategy. The checker requires explicit `claim_type` for every new or modified
claim.

### 8.4 Pilot claim set

Classify these first; the exact target/horizon is proposed by the Quant
Researcher and frozen before the pilot. Do not change a target after a result.

| Claim ID | Type | Metric | Target / gate |
|---|---|---|---|
| `signal.ema_pair_cross` | direction | barrier_net | 20 bars, 1 ATR / 1 ATR, matched barrier |
| `signal.profile_poc_cross` | direction | barrier_net | 20 bars, 1 ATR / 1 ATR, matched barrier (the registered claim; the CELL-03 2/1/20 override is historical and is not reused) |
| `signal.opening_range_breakout` | direction | barrier_net | 20 bars, 1 ATR / 1 ATR, matched barrier |
| `atr` | risk | realized_range_atr | 20 bars; source `atr`; rank IC and top/bottom ratio |
| `downside_risk` | risk | downside_atr | 20 bars; source `downside_risk`; rank IC and risk ratio |
| `drawdown_atr` | risk | drawdown_atr | 20 bars; source `drawdown_atr`; rank IC |
| `volatility_asymmetry` | risk | abs_return_atr | 20 bars; source `volatility_asymmetry`; rank IC |
| `momentum` | magnitude | abs_return_atr | 20 bars; source `momentum_atr`; high vs low |
| `range_expansion` | magnitude | range_atr | 20 bars; source `range_expansion`; expansion vs contraction |
| `atr_term` | magnitude | range_atr | 20 bars; source `extended_atr_ratio`; compressed vs expanded |
| `signal.compression_breakout` | magnitude | range_atr | 20 bars; event `signal.compression_breakout`; breakout vs non-event baseline |
| `context` | context | lift_delta | target `signal.ema_pair_cross`, `context_code=1` |
| `adx` | context | lift_delta | target `signal.ema_pair_cross`, `adx_regime=1` |
| `rvol` | context | lift_delta | target `signal.ema_pair_cross`, `rvol_regime` high |
| `volume_profile` | context | lift_delta | target `signal.profile_poc_cross`; gate `poc_distance_atr >= 1 ATR` |

The pilot may add a claim only by a written amendment approved before the run;
the amendment is recorded in the plan and the report.

### 8.5 Evaluator

Command:

```text
qr-governance improvement model-claim \
  --bundle NAME=DIR [--bundle ...] \
  --claim-id <registry-id> \
  --partition model_dev --split-start 2018-01-01 --split-end 2020-12-31 \
  [--timeframe 3600] [--cost-bps 0] [--seed 0] \
  [--primary-cells 1] [--random-draws 1000] [--shuffle-draws 1000] \
  [--out <dir>]
```

Dispatch:

| Claim type | Computation |
|---|---|
| `direction` | Reuse the existing barrier/forward outcome, direction-matched base, cluster stats, random/shuffle/back-lag controls. Emit the same metric names as `model-prediction`. |
| `magnitude` | For each event/state bar, compute `abs(close[t+H]-close[t])/atr[t]`, realized range, MFE/MAE, or same-sign continuation. Compare conditional vs unconditional; cluster-robust mean difference and seeded controls. |
| `risk` | For each bar, compute realized range/downside/tail/drawdown over H. Evaluate rank IC across risk buckets, top/bottom ratio, monotonicity, and (where the claim names it) coverage. For risk events, compare in-state vs matched non-event. |
| `context` | Evaluate the target `direction` claim inside and outside the state gate; report target lift/mean R in both, the delta, coverage, and cluster-robust CI. The context claim never selects a side. |
| `structure` | Evaluate the level/progression reaction with the direction barrier or path-reaction metric named by the claim; no side is inferred from a neutral event. |
| `diagnostic` / `legacy` | Refuse with a clear error; not evaluable. |

Output:

- `claim.json`, schema `quantrule.model-claim/v1`: claim identity, type,
  partition, horizon, target, stop, cost, seed, n, clusters, effect, effect LCB,
  effect UCB, controls, per-instrument and per-fold tables, criteria, verdict,
  limitations.
- `claim.md`: a deterministic Markdown table of the same numbers.
- Console: `ok <claim-id> <type> grade=<...> verdict=<...> -> <dir>`.

Rules:

- Use `available_bar_index` for event entries; never `occurred_bar_index`.
- A missing reading is null, never zero. A zero denominator yields
  `insufficient`, not a fabricated value.
- Sort bundles by name, bars by bar, per-instrument years by year; never rely on
  CLI order.
- Use the existing seeded `Random` for controls; record the seed.
- No new crate dependency. Add only pure Rust helpers.
- Direction dispatch must produce byte-identical JSON/Markdown to
  `model-prediction` on the parity fixture, apart from the schema/claim wrapper
  fields.

### 8.6 Existing evaluator refactor

Create `crates/quantrule-governance/src/improvement/model_common.rs` for:

- `Row` and `read_readings`, storing every readings column in a `BTreeMap`;
- `Outcome`, `barrier_outcome`, `forward_outcome`, `outcome_for`;
- `read_predictions`, `read_csv`;
- cluster/base helpers that are shared without changing behavior.

Keep `model_prediction.rs` as the owner of its CLI and output. Add
`pub(super)` visibility only where needed. The refactor must not change the
existing command's numbers, JSON keys, or Markdown. A fixture proves parity.

Add `crates/quantrule-governance/src/improvement/model_claim.rs` with
submodules (`direction`, `magnitude`, `risk`, `context`) and tests. Keep each
file below the 1,000-line limit; split if needed.

### 8.7 Strategy boundary

This plan does not add a strategy-readable state. The claim type is research
metadata; the strategy parser is unchanged. If the pilot shows that a context
claim is useful and the strategy must read it, the follow-up Model Change adds a
discrete state such as `va_position_state` with its own contract, registry,
tests, and Quant Validator record. A context claim is not a license to read an
arbitrary reading in the strategy.

## 9. Verification

| Check | Command | Expected |
|---|---|---|
| Format | `cargo fmt --all -- --check` | clean |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Tests | `cargo test --workspace --no-fail-fast` | pass |
| Docs | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | clean |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | ok |
| Registry | `qr-governance check --checker registry` | ok |
| Validation | `qr-governance check --checker validation` | ok |
| Verification | `qr-governance check --checker verification` and `--checker verification-matrix` | ok |
| Links | `qr-governance check --checker links` | ok |
| Doc length | `qr-governance check --checker doc-length` | ok |
| Changelog | `qr-governance check --checker changelog` | ok |
| Full gate | `tools/gate.sh` | `gate passed: full` |
| Direction parity | fixture command | `claim.json` metrics equal `model_prediction.json` |
| Magnitude fixture | fixture command | expected mean/ratio/continuation |
| Risk fixture | fixture command | expected rank IC/ratio/coverage |
| Context fixture | fixture command | expected in/out delta and coverage |
| Availability | fixture with occurred < available | entry at available only |
| Edge cases | fixture suite | no panic; `insufficient` for missing data |
| Determinism | run twice; reverse bundle order | byte-identical JSON/MD |

Composed, multi-host, HA, and port-parity tiers are not applicable: no service,
queue, object store, deployment, or ported computation changes. Record this
explicitly in the PR.

## 10. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Typed claims become a data-mining tool | Pre-register one claim per output; one-shot validation; FDR/Bonferroni; no post-hoc target change; model_dev only | Invalidate the run; record in `INVALIDATIONS.md`; stop the programme |
| 206-claim migration is misclassified | Pilot set only; `legacy` bridge; Quant Researcher review; checker rejects `legacy` as evidence | Correct the claim in a new reviewed change; no silent rewrite |
| Refactor changes `model-prediction` | Parity fixture; no output-key change; separate commit | Revert the refactor commit; keep the new command isolated |
| Context gate reads a future value | Gate evaluated at the prediction bar; availability fixture; no later rows | Fail the row; fix and rerun; invalidate affected claim |
| Risk metric is gamed by scaling | Rank IC/ratio, not absolute fit; out-of-sample; no fitted coefficient in the signal path | Mark `inconclusive`; do not promote |
| The pilot finds no claim | That is a valid result | Record no edge; do not add another indicator; route to data/mechanism |
| Docs and code drift | Docs-first PR; checker enforces fields; CI `check --all` | Stop; correct the contract before further code |
| New dependency is needed | Not allowed without approval | Stop and request a decision |
| Plan scope expands to `va_position_state` | Separate Model Change plan | Stop; do not mix the PRs |

## 11. Stop conditions

- The human rejects the typed claim objective or the ADR.
- A claim type cannot be defined without changing model behavior.
- A new dependency, probabilistic model, or fitted score is required.
- The existing `model-prediction` output changes.
- A context/risk metric cannot be computed causally.
- The pilot would need `model_validation`, a strategy run, or a baseline.
- A verification row fails and the fix changes the approved scope.
- The full gate fails for a reason outside the approved scope.
- Cleanup would remove a board item or requires destructive Git action.

## Verification table

At approval, every row names the plan item, acceptance criterion, evidence or
command, and expected result. The implementer fills `Observed`; the reviewer
fills `Status`, `Reviewer`, and `Date`.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | P1 / model objective doc | The doc defines the objective and the six claim types with targets and nulls | `test -f docs/model/2026-12-14/typed-claims.md`; `qr-governance check --checker links` | file exists; links ok |  |  |  |  |  |
| V2 | P1 / ADR | ADR records the decision, alternatives, and consequences; <=110 lines | `qr-governance check --checker doc-length` | ok |  |  |  |  |  |
| V3 | P1 / `price-core` contract | Scope and validation boundary name typed claims; no output change | `git diff -- docs/model/2026-12-13/price-core.md`; `qr-governance check --checker links` | consistent |  |  |  |  |  |
| V4 | P1 / `decision-layers` | Model publishes typed claims; EV remains analytics | `git diff -- docs/architecture/decision-layers.md`; doc length | consistent; <=170 lines |  |  |  |  |  |
| V5 | P1 / registry + workflows | Registry README, Model Research, Model Change, Improvement Workflow, metric dictionary agree | `qr-governance check --all` | ok |  |  |  |  |  |
| V6 | P2 / validation schema | `claim_type` and type-specific fields are accepted and documented | `qr-governance check --checker validation` | ok |  |  |  |  |  |
| V7 | P2 / checker | Each claim type has a positive test and a rejection test | `cargo test -p quantrule-governance checks::validation` | pass |  |  |  |  |  |
| V8 | P2 / pilot claims | Pilot claims typed; all others `legacy`; `legacy` cannot be a baseline | `qr-governance check --checker validation`; fixture | ok |  |  |  |  |  |
| V9 | P3 / shared refactor | Existing `model-prediction` output is byte-identical | parity fixture + `cargo test -p quantrule-governance` | pass |  |  |  |  |  |
| V10 | P3 / direction dispatch | Direction claim matches the existing evaluator on the same fixture | `cargo test -p quantrule-governance model_claim::direction` | pass |  |  |  |  |  |
| V11 | P4 / magnitude | Fixture returns the expected mean absolute return, range, or continuation | `cargo test -p quantrule-governance model_claim::magnitude` | pass |  |  |  |  |  |
| V12 | P4 / risk | Fixture returns the expected rank IC, ratio, and coverage | `cargo test -p quantrule-governance model_claim::risk` | pass |  |  |  |  |  |
| V13 | P5 / context | Fixture returns the expected in/out delta and coverage | `cargo test -p quantrule-governance model_claim::context` | pass |  |  |  |  |  |
| V14 | P5 / availability | An event with occurrence < availability enters at availability only | fixture test | pass |  |  |  |  |  |
| V15 | P6 / edge cases | Empty, single, short, missing ATR, zero ATR, NaN, duplicate, unsorted, unknown/inactive claim | `cargo test -p quantrule-governance --test claim_eval` | pass; no panic |  |  |  |  |  |
| V16 | P6 / determinism | Repeated run and reversed bundle order are byte-identical | fixture twice + `cmp` | identical |  |  |  |  |  |
| V17 | P6 / output schema | `claim.json` validates the `quantrule.model-claim/v1` shape; `claim.md` is deterministic | fixture + `serde_json` test | pass |  |  |  |  |  |
| V18 | P6 / tool docs | `tools/improvement/README.md` and `tools/research/README.md` name the command and limits | `qr-governance check --checker manual` or link check | ok |  |  |  |  |  |
| V19 | P7 / pilot | Report has per-claim tables, controls, limitations, and a verdict; no edge/EV/baseline | `sed -n` review; `qr-governance check --checker links` | present; no claim |  |  |  |  |  |
| V20 | P7 / partition | Pilot uses `model_dev` only; no validation or holdout access | command log; report | compliant |  |  |  |  |  |
| V21 | Verification / fmt | Formatting clean | `cargo fmt --all -- --check` | clean |  |  |  |  |  |
| V22 | Verification / clippy | No warnings | `cargo clippy --workspace --all-targets -- -D warnings` | clean |  |  |  |  |  |
| V23 | Verification / tests | Workspace tests pass | `cargo test --workspace --no-fail-fast` | pass |  |  |  |  |  |
| V24 | Verification / rustdoc | Docs build without warnings | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | clean |  |  |  |  |  |
| V25 | Verification / governance | All checkers pass | `qr-governance check --all` | ok |  |  |  |  |  |
| V26 | Verification / full gate | Full gate passes | `tools/gate.sh` | `gate passed: full` |  |  |  |  |  |
| V27 | Closure / changelog | Unreleased entry names the typed claim contract and evaluator | `qr-governance check --checker changelog` | ok |  |  |  |  |  |
| V28 | Closure / AI log | AI transparency log records intent, evidence, and learning | `test -f docs/ai-transparency-log/2026-12-14/<issue>-typed-model-claims.md` | present |  |  |  |  |  |
| V29 | Closure / PR | PR has summary, scope, workflow, records, verification, changelog, risks, claim type | GitHub PR review | complete |  |  |  |  |  |
| V30 | Closure / board | Issue is `In Review` with green checks, then `Done` after acceptance | Project board | correct |  |  |  |  |  |
| V31 | Closure / cleanup | Worktree and local/remote branch removed; `Done` item remains | `qr-governance worktree check <worktree>`; `git worktree list`; `git branch -a` | check passes; branch gone; board item present |  |  |  |  |  |

## 13. Related documents

- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/model-change.md`](../../workflows/model-change.md)
- [`docs/workflows/model-research.md`](../../workflows/model-research.md)
- [`docs/workflows/improvement-workflow.md`](../../workflows/improvement-workflow.md)
- [`docs/architecture/decision-layers.md`](../../architecture/decision-layers.md)
- [`docs/model/2026-12-13/price-core.md`](../../model/2026-12-13/price-core.md)
- [`docs/registry/README.md`](../../registry/README.md)
- [`docs/registry/validation.json`](../../registry/validation.json)
- [`docs/reports/2026-12-14/model-information-diagnosis-v2.md`](../../reports/2026-12-14/model-information-diagnosis-v2.md)
- [`docs/reports/2026-12-14/cell-03-validation.md`](../../reports/2026-12-14/cell-03-validation.md)
- [`AGENTS.md`](../../../AGENTS.md)
