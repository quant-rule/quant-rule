# Balance Price Derived Constructs — Model Change Execution Plan

- Status: In Progress
- Date: 2026-12-28 (UTC); edition freeze date `2026-12-29` (UTC) under human exception
- Issue: unassigned (agreed slug `balance-price-model-change`)
- Claim type: Behaviour Claim
- Owner: Orchestrator
- Workflows: Model Change + Execution Plan
- Approved: Human, 2026-12-28 (UTC), instruction `approved proceeding with the Model Change prerequisites`
- Plan path: `docs/execution-plans/2026-12-28/balance-price-model-change.md`
- AI log: `docs/ai-transparency-log/2026-12-28/balance-price-model-change.md`
- Charter: [`balance-price-ten-premise-campaign.md`](../../governance/2026-12-28/balance-price-ten-premise-campaign.md)

## 1. Intent

Complete the prerequisite Model Change for `PROGRAM-2026-12-28-01` before any
cell outcome: register seven derived `balance_price` readings, the deterministic
causal `level.balance_price_test` event, and the two fixed parameters needed by
the campaign; freeze `model:price-core@2026-12-29` / registry `2026-12-29.1`;
add `interaction_delta` support for the structure event target used by `CELL-09`;
regenerate fresh `model_dev` evaluation bundles; and run the ten pre-registered
cells once without retuning. No claim or baseline is accepted and
`balance_price` remains diagnostic.

## 2. Current state

- Base edition: `model:price-core@2026-12-28` / registry `2026-12-28.1` with
  diagnostic indicator 88 `balance_price`, claim `CLM-0449`, and no events.
- Campaign charter and pre-registration exist on `main`; the programme is
  blocked before outcomes. `CELL-09` targets the `BP-07-test` structure claim.
- Model code: `crates/quantrule-model/src/readings/extended/{config,profile,readings,engine}.rs`,
  `crates/quantrule-model/src/events/extended/profile.rs` and `codes.rs`.
- Evaluation bundles from 2026-12-20 lack the derived readings and event.

## 3. Scope

Included:

- New fixed parameters `model.balance_price.migration_bars = 20` and
  `model.balance_price.test_atr = 0.25`; default `ExtendedConfig` and
  `ExtendedEventConfig` values and spec/provenance validation.
- Seven diagnostic readings as outputs of `balance_price`:
  `balance_price_displacement_atr`, `balance_price_reclaim_signal`,
  `balance_price_migration_atr`, `balance_price_compression_atr`,
  `abs_balance_price_displacement_atr`, `balance_price_upper_stretch_atr`,
  `balance_price_poc_relation`; and diagnostic event
  `level.balance_price_test` (code 179, role diagnostic).
- Registry version `2026-12-29.1`, model edition `model:price-core@2026-12-29`,
  diagnostic claim `CLM-0450`, indicator/event/claim contracts and
  relationships, generated tables/labels/verification, model golden fixtures,
  model-service and coupled-worker goldens, current configs and identity.
- New row, formula, causality, determinism, golden, edge, and property tests.
- `interaction_delta` structure-event target support and test.
- Fresh `model_dev` 1h evaluation bundles for BTCUSDT 2018–2020 and EURUSD
  2018–2019, ten single evaluator passes, results report, programme registry
  and charter closeout.
- Quant Validator record, AI transparency log, changelog, and full gate.

Excluded:

- Strategy access or strategy eligibility for the new constructs; no accepted
  claim, no baseline acceptance, no validation or confirmation data.
- Changing existing published readings or event values/formulas.
- Retuning cells, post-hoc threshold changes, or re-registering a failed cell.
- New workflows, architecture, dependencies, migrations, or API/UI fields.

## 4. Decisions

| ID | Decision | Consequence |
|---|---|---|
| D1 | Freeze new edition as `model:price-core@2026-12-29` / registry `2026-12-29.1` now | Human explicitly authorized the one-freeze-per-day exception; recorded honestly on 2026-12-28 UTC |
| D2 | Event definition: upper test = previous close and close > balance_price with `abs(low - balance_price) <= 0.25*ATR` (+1); lower mirror with high (-1); requires available balance_price and positive ATR; occurred = available = bar | Deterministic closed-bar OHLC test; no intrabar ordering assumption; inclusive tolerance; equality is not an approach |
| D3 | All constructs stay diagnostic and not strategy-readable | Indicator revision bumped to 2; event role diagnostic/claim none; CLM-0450 diagnostic; no strategy access |
| D4 | Keep claim `CLM-0449` immutable and append `CLM-0450`; append contracts/relationships | Preserves validation history |
| D5 | Use fresh single-source `price-core` model bundles for the five instrument-years | Deterministic `model_report` + `evaluation-bundle`; recorded manifests |

## 5. Acceptance criteria

- AC1. Contract `docs/model/2026-12-29/price-core.md` freezes formulas,
  availability, null rules, event tolerance/direction/availability, and
  diagnostic boundary; line count within cap.
- AC2. Registry `2026-12-29.1` has indicator `balance_price` outputs, event
  `level.balance_price_test` code 179, two fixed parameters, claim `CLM-0450`,
  contracts/relationships; counts 88 indicators / 175 active events / 450 claims
  / 154 parameters; governance check passes.
- AC3. Existing readings/events and prior golden columns remain byte-identical;
  new readings and event have formula, causality, determinism, golden, edge,
  and property evidence.
- AC4. Artifact columns, model-service oracle, coupled-worker digest, current
  configs, identity docs, lock, simulation criteria, and labels updated.
- AC5. `interaction_delta` supports structure event targets; focused test
  passes; `CELL-09` can evaluate.
- AC6. Five fresh evaluation bundles exist with manifests committed; ten cells
  run once at `--primary-cells 907` with raw results committed; report, charter
  closeout, programme registry, validation record, AI log, and changelog record
  observed results honestly.
- AC7. `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, rustdoc, governance checkers, and `tools/gate.sh`
  pass.
- AC8. Branch pushed, PR opened with required fields, CI green; worktree and
  branches cleaned after merge.

## 6. Work breakdown and verification

| Phase | Work | Roles | Output |
|---|---|---|---|
| WP0 | Worktree, plan, AI log | Orchestrator | Sibling worktree/branch and plan |
| WP1 | Model readings, event, config, provenance | Quant Developer, Implementation | Engine changes |
| WP2 | Registry, claims, contracts, relationships, generated docs/labels | Quant Developer, Implementation | Registry `2026-12-29.1` |
| WP3 | Tests/goldens/identity/simulation/config updates | Test Engineer, Implementation | Fixtures, tests, current identity |
| WP4 | Structure-target interaction evaluator | Implementation | `interaction.rs` + test |
| WP5 | Fresh model bundles and evaluation manifests | Quant Developer | Five `model_dev` bundles |
| WP6 | Ten cell runs, results report, charter/programme closeout | Quant Researcher, Quant Developer | CELL-01..CELL-10 + report |
| WP7 | Quant Validator sequential record, full gate, PR/CI | Quant Validator, Release verifier | Validation record, green gate, PR |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | WP0 worktree/plan | Dedicated sibling worktree/branch; approved plan and AI log | `git worktree list`, `git status --short --branch` | `quant-rule--balance-price-model-change` on `feat/balance-price-model-change` | Sibling worktree `quant-rule--balance-price-model-change` on `feat/balance-price-model-change`; plan and AI log created; no issue number was invented | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V2 | WP1 formulas/event/config | AC1/AC3 exact readings and event; fixed params wired | Focused model tests; `docs/model/2026-12-29/price-core.md` | Values match frozen formulas; event upper/lower/mirror/tolerance/null cases pass | `cargo test -q -p quantrule-model` passed, including new unit/row/golden/event tests; contract frozen at 314 lines | Pass | Sequential AI Quant Developer | 2026-12-28 | |
| V3 | WP2 registry/claims/contracts | AC2 counts, codes, diagnostic boundary, CLM-0450 | `qr-governance registry --write`, `verification build`, `labels generate --write`, `check --all` | `governance check ok`; 88/175/450/154 | `governance check ok`; `verification build` wrote 88 indicators/175 events; labels/registry table regenerated; 88 indicators, 175 active events, 450 claims, 154 parameters | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V4 | WP3 existing values unchanged | AC3 old readings/events and golden columns unchanged | Compare `HEAD` golden columns; `cargo test -p quantrule-model` | 109 prior reading columns and prior event values identical | 109 prior reading columns byte-identical; prior event records identical after filtering new code 179; 16 new code-179 fixture records; model suite passed | Pass | Sequential AI Quant Developer | 2026-12-28 | |
| V5 | WP3 identity/goldens | AC4 lock, identities, model-service/coupled digests updated deliberately | `check --checker model-identity`, model-service and backtest-service tests | Checks and tests pass with observed digests | `check --checker model-identity` passes; model-service 8 passed with hash `sha256:402b6202…`, 67,624 bytes; coupled worker passes with `sha256:d8bd4c0c…`; v5 e2e passes with `sha256:4377ba5e…` | Pass | Sequential AI release verifier | 2026-12-28 | |
| V6 | WP4 interaction structure target | AC5 CELL-09 target evaluable | `cargo test -p quantrule-governance improvement::model_claim` | All tests pass including structure target | 65 governance model-claim tests passed, including structure-target interaction and explicit-subject v2 claim loading; CELL-09 evaluated | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V7 | WP5 bundles | AC6 five fresh bundles with manifests | `model_report` + `evaluation-bundle` outputs under data tmp; manifests copied | 5 manifests with matching SHA-256 and new columns/event | Five manifests committed with SHA-256 values in the report; 136 reading columns, 8 derived readings, code 179 and code 37 events present | Pass | Sequential AI Quant Developer | 2026-12-28 | |
| V8 | WP6 cells | AC6 ten single passes; no retuning | `qr-governance improvement model-claim ...`; raw results committed | Ten cells evaluated once; verdicts recorded; failed cells retired | CELL-01..CELL-09 failed and retired; CELL-10 evaluator stop (`in=2541,out=0`) and retired; raw results/manifests committed; no retuning | Pass | Sequential AI Quant Researcher | 2026-12-28 | |
| V9 | WP6 closeout docs | AC6 report, charter, programme index, AI log, validation, changelog | Review docs/reports/2026-12-28/, governance charter, `docs/improvement/programmes.md` | Observed results match raw outputs; no claim/baseline accepted | Report, charter closeout, programme registry, validation record, AI log, and changelog updated with observed results | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V10 | WP7 gate | AC7 full gate green | `tools/gate.sh` | `gate passed: full` | `gate passed: full` with local `target/gate`; fmt, clippy `-D warnings`, workspace tests, rustdoc, governance checkers, svelte-check, Bun tests, and vite build passed | Pass | Sequential AI release verifier | 2026-12-28 | |
| V11 | WP7 PR/cleanup | AC8 PR open, CI green; cleanup after merge | `gh pr view`, CI checks, worktree check | PR URL and CI status recorded | | Pending | | | |

## 7. Risks and stop conditions

Stop and report honestly if a prerequisite cannot be completed within scope, a
cell fails to evaluate, a golden changes unexpectedly, the full gate remains
red, or cleanup finds unclassified data/containers. Do not accept claims,
baselines, or validation data, and do not retune a failed cell.
