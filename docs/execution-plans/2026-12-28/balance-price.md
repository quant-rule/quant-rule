# Balance Price Diagnostic Reading — Agentic Execution Plan

- Status: Verified
- Date: 2026-12-28 (UTC)
- Issue: unassigned (no issue number; agreed slug `balance-price`)
- Claim type: Behaviour Claim
- Owner: Orchestrator
- Workflows: Model Change + Execution Plan
- Approved: Human, 2026-12-28 (UTC), instruction `aproved proceed with the full implementation`
- Plan path: `docs/execution-plans/2026-12-28/balance-price.md`
- AI log: `docs/ai-transparency-log/2026-12-28/balance-price.md`

## 1. Intent

Add one deterministic, causal, OHLCV-only diagnostic reading, `balance_price`, to
the current `price-core` model. It is the volume-weighted median price of the
existing rolling volume profile: the price that splits the window's
typical-price-allocated volume into equal halves. It gives the model a robust
equilibrium reference distinct from the POC mode (`volume_profile.poc`) without
adding a new window, parameter, event, or strategy surface.

Affected users are researchers inspecting model readings and users of the
`volume` domain model artifact. The reading is descriptive only and is not a
profitability or edge claim. No metrics layer is added: the reading belongs in
the model engine as a registered indicator.

## 2. Current state

- Current model: `model:price-core@2026-12-25`; registry `2026-12-25.1`; 87
  indicators, 174 active events, 448 validation claims, 152 parameters.
- `volume_profile` owns a 96-bar window (`model.profile.window`, fixed),
  24 equal-width price bins (`model.profile.bins`, fixed), 70% value area, and
  typical-price allocation `TP = (H + L + C) / 3`; it publishes `poc`, `vah`,
  `val`, `poc_distance_atr`, `va_position`, `profile_skew`,
  `profile_concentration`, and `poc_migration` from
  `crates/quantrule-model/src/readings/extended/profile.rs`.
- `ExtendedReadings` and the extended engine own the reading series
  (`readings/extended/readings.rs`, `readings/extended/engine.rs`).
- The flat price-core artifact `readings.csv` has an explicit header and row
  writer in `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs`; the
  domain `volume` artifact columns are in
  `crates/quantrule-model/src/portfolio.rs` (`VOLUME_COLUMNS`).
- Golden and row-level evidence live in
  `crates/quantrule-model/tests/extended_readings_golden.rs`,
  `per_row_extended_indicators.rs`, `edge_cases.rs`, and `domain_properties.rs`,
  with fixtures `extended_readings_golden.csv` and
  `extended_domain_readings_golden.csv`.
- Registry evidence is generated through `qr-governance` verification maps in
  `crates/quantrule-governance/src/verification/evidence.rs` and `build.rs`;
  generated artifacts are `docs/registry/indicators.md`,
  `docs/registry/verification.json`, the two verification matrices, and client
  labels.
- Model identity is locked in `docs/registry/model-golden-lock.json`, read from
  `docs/model/README.md`, and pinned in `crates/quantrule-model/src/lib.rs`
  (`REGISTRY_VERSION`) and
  `crates/quantrule-simulation-service/src/criteria.rs`
  (`ENTRY_MODEL_VERSION`, `ENTRY_REGISTRY_VERSION`).
- No `balance_price` or realized-price reading exists. The previous
  recommendation rejected a cumulative-from-start realized-price proxy and a
  metrics layer.

## 3. Scope

Included:

- One new indicator `balance_price` with the frozen definition in D2.
- New model contract edition `docs/model/2026-12-28/price-core.md` superseding
  the 2026-12-25 edition; registry version `2026-12-28.1`; one new diagnostic
  claim `CLM-0449` and its contract/relationship records.
- Engine computation in the existing profile pass, `ExtendedReadings` wiring,
  flat artifact column, and `volume` domain artifact column.
- Golden, causality, determinism, edge, property, artifact, scope, digest, and
  strategy-boundary tests.
- Generated verification manifest, matrices, labels, and registry table.
- Model identity/lock/simulation/current-config updates and current-surface
  fixtures; Quant Validator record, changelog entry, AI transparency log.

Excluded:

- Any realized-price proxy, including the cumulative-from-start and rolling
  volume-weighted average variants. Deferred until a concrete decision use
  exists and a separate model change is approved.
- The proposed "metrics" layer; it is not an architecture stage.
- New events (no threshold, cross, or level event for `balance_price`).
- Strategy eligibility, claim validation, accepted baseline, strategy research,
  backtests, or portfolio research.
- New windows, bins, parameters, or configuration schema fields. The reading
  reuses `model.profile.window` and `model.profile.bins`.
- Changes to existing `volume_profile`, `vwap`, `anchored_vwap`, or any other
  reading formula or published value.
- New command, HTTP API, browser screen, or report field beyond the automatic
  artifact column; clients continue to read the existing model bundle.
- Revalidating or changing `MODEL-2026-12-25-01` or any historical record.

### Deferred candidate

`realized_price` (OHLCV proxy = rolling volume-weighted average traded price)
remains a future candidate only. Reopen only with a registered decision use,
an explicit window choice, and a separate Model Change plan.

## 4. Assumptions and uncertainty

- The human approves the measurement definition, diagnostic role, and the
  freeze date `2026-12-28` / registry `2026-12-28.1`. A second same-day freeze
  would wait for the next UTC day.
- The 96-bar/24-bin profile window is the right reuse. On 1h it is about four
  days; if a longer horizon is intended, that is a new decision and new
  parameter contract, not an implementation detail.
- `balance_price` is a diagnostic reading. No claim acceptance or baseline is
  required to publish it; no strategy may read it.
- Adding a column changes the new model edition's artifact bytes and canonical
  digest. Existing archived `2026-12-25` artifacts must stay byte-identical and
  are recovered from Git/image history, not re-generated.
- The existing accepted baseline stays historical for the old edition. This
  plan does not accept a new baseline; if the product requires one for the new
  edition, stop and route to the human baseline gate.
- The issue number is not yet assigned; the plan and AI log filename must use
  the assigned issue before the plan is committed.

## 5. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Add `balance_price` only; exclude realized price | Keeps scope to one honest, non-redundant reading | Proposed |
| D2 | Definition: volume-weighted median bin center over the existing 96-bar profile, 24 bins, typical-price allocation; `b = min j with cumulative_volume(j) >= total/2`; publish `low + (b + 0.5) * width`; null on incomplete/missing/zero volume or `high <= low` | Reuses frozen allocation and parameters; no interpolation or new knobs | Proposed |
| D3 | Role `diagnostic`, no events, not strategy-readable | Descriptive claim `CLM-0449`; no validation, grade, baseline, or strategy exposure | Proposed |
| D4 | Freeze `model:price-core@2026-12-28` with registry `2026-12-28.1`; baseline acceptance excluded | Lock, source constant, simulation criteria, and current configs update; old baseline remains historical | Proposed |
| D5 | Publish through existing `readings.csv` and `volume` domain artifact only | No new command/API/UI contract; regenerate labels/evidence as required | Proposed |
| D6 | Deliberately regenerate golden fixtures only after proving existing columns unchanged; require Quant Validator record before merge | Protects existing outputs and accepted claims | Proposed |

## 6. Acceptance criteria

- AC1. The 2026-12-28 model contract states the exact formula, availability,
  null rules, tie rule, units, reused parameters, and diagnostic boundary; no
  realized price or metrics layer is added.
- AC2. Registry has active indicator `balance_price`, code 88, taxonomy
  `volume`, role `diagnostic`, output `balance_price`, no events, reusing
  `model.profile.window`/`model.profile.bins`; `CLM-0449` and its contract and
  relationship records agree; registry version is `2026-12-28.1`; counts are
  88 indicators, 174 active events, 449 claims, 152 parameters.
- AC3. The engine computes the reading causally and deterministically for every
  timeframe, with safe nulls on empty/short/missing/zero/gap/invalid-range
  inputs; no existing reading value changes.
- AC4. `readings.csv` and the `volume` domain artifact include
  `balance_price` in the declared position; headers remain unique; bundles are
  deterministic and content-addressed; no new API/command/browser field is
  introduced.
- AC5. Strategy cannot select or read `balance_price`; no accepted claim,
  baseline, or historical record changes.
- AC6. Model identity `model:price-core@2026-12-28` is frozen in the model docs,
  lock, source constants, simulation criteria, and current example configs;
  historical 2026-12-25 references remain untouched.
- AC7. Golden fixture and row/edge/property/artifact/scope/strategy-boundary
  tests pass; verification manifest, matrices, `indicators.md`, and labels are
  regenerated and current; existing golden columns are byte-identical before
  the new column.
- AC8. Quant Validator reproduction record exists; focused tests and
  `tools/gate.sh` pass; changelog and AI log are updated.
- AC9. PR is reviewed and merged after human acceptance; issue is `Done` with
  closed date; plan is `Verified`; worktree and local/remote branches are
  removed and the `Done` board item remains.

## 7. Work breakdown

| Phase | Work | Roles | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| WP0 | Intake, issue, worktree, plan commit, AI log skeleton | Orchestrator, Planner, Human | Plan approval | issue/board, `docs/execution-plans/2026-12-28/<issue>-balance-price.md`, AI log | Approved plan and task worktree | Human approval and separate Git authorization |
| WP1 | Requirement note and contract section | Quant Researcher, Quant Developer, Architect, Human | WP0 | `docs/model/2026-12-28/price-core.md`, `docs/model/README.md` | Approved definition and diagnostic boundary | Human approves behavior change |
| WP2 | Registry, claim, contract records, version bump | Quant Developer, Implementation | WP1 | `docs/registry/indicators.json`, `validation.json`, `contracts.json`, `claim-relationships.json`, `docs/registry/README.md`, `crates/quantrule-model/src/lib.rs` | Registry `2026-12-28.1`, `CLM-0449`, `REGISTRY_VERSION` | Registry/contracts/validation checks |
| WP3 | Engine implementation and wiring | Quant Developer, Implementation | WP2 | `crates/quantrule-model/src/readings/extended/{profile,readings,engine}.rs` | Causal deterministic reading inside profile pass | Model unit/row tests |
| WP4 | Artifacts, columns, fixtures, tests | Implementation, Test Engineer | WP3 | `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs`, `crates/quantrule-model/src/portfolio.rs`, model tests/fixtures, app/model-service tests | Published column, artifact tests, golden update | Focused tests; old columns unchanged |
| WP5 | Evidence, generated docs, identity freeze, current references | Implementation, Test Engineer, Quant Developer, Human | WP4 | governance verification maps, generated registry/verification/labels, `docs/registry/model-golden-lock.json`, simulation criteria, current configs/fixtures, new model doc finalization | Evidence manifest, matrices, labels, frozen identity | `check --all`, model-identity check |
| WP6 | Independent verification, documentation, PR, closure | Quant Validator, Code Reviewer, Release verifier, Orchestrator, Human | WP1–WP5 | validation report, `CHANGELOG.md`, AI log, plan table, PR/board | Quant record, full gate, merged PR, verified plan, cleaned task | Human acceptance/merge; cleanup check |

### WP0 — Intake and authorization

- Open the issue with the `Behaviour Claim` type and the goal/scope/done-when
  format from `AGENTS.md` section 8. Agree the `<issue>` filename and commit the
  approved plan at `docs/execution-plans/2026-12-28/<issue>-balance-price.md`.
- Create the sibling worktree `quant-rule--<issue>-balance-price` and branch
  `feat/<issue>-balance-price` (or the agreed branch name without an invented
  issue number). Keep the project directory on `main`.
- Do not make code edits before the plan is `Approved`; commits, push, PR,
  merge, and branch/worktree cleanup follow the separate authorization gates in
  `AGENTS.md` section 9 unless the current human instruction explicitly requests
  a step.

### WP1 — Contract

- Write the new model contract edition with the exact definition:
  `n = model.profile.window = 96`, `bins = model.profile.bins = 24`,
  `TP_i = (H_i + L_i + C_i) / 3`, window low/high over the 96 closed bars,
  `width = (high - low) / 24`, each candle's complete volume assigned to the
  bin containing `TP_i` (zero volume contributes zero), window unavailable if
  any required volume is missing, total volume is not positive, or
  `high <= low`. Balance bin is the lowest index whose cumulative bin volume is
  at least half of total window volume; `balance_price` is that bin's center.
  Null before 96 complete bars; null is never zero.
- State the causal availability, prefix property, bounds (output lies inside
  `[low, high]`), units (price), reused fixed parameters, diagnostic claim,
  excluded events/strategy use, and the old edition as historical.
- Update `docs/model/README.md` current-model row and add the edition-changes
  entry only after the human approves the behavior change.

### WP2 — Registry and records

- Append indicator `balance_price` (code 88) to
  `docs/registry/indicators.json` with taxonomy `volume`, role `diagnostic`,
  descriptive claim, formula, inputs `high, low, close, volume`, reused
  parameters, output `balance_price`, availability, empty `events`, active
  status, implementation revision `1`, and the standard test classes
  (`causality`, `determinism`, `golden`, `edge_cases`, `property`).
- Append immutable validation claim `CLM-0449` with `claim_type: diagnostic`,
  `primary_outcome: none`, `predictive_status: not_applicable`,
  `units: "price"`, `model_version: model:price-core@2026-12-28`,
  `source_version: docs/registry/indicators.json@2026-12-28.1`, descriptive
  notes, empty validation results, and `construct_tests` pointing to the new
  row contract. Follow the CLM-0448 diagnostic record shape.
- Add matching indicator-contract, claim-contract, and claim-relationship
  records (`contracts.json`, `claim-relationships.json`) with owner
  `volume`, primitive family convention for volume, semantic overlap with
  `volume_profile`/`vwap`, no accepted evidence, and explicit-evidence
  composition policy. Do not edit historical claims.
- Bump registry version to `2026-12-28.1`; update registry counts and README
  history; update `REGISTRY_VERSION` in `crates/quantrule-model/src/lib.rs`.
- Refresh `docs/registry/indicators.md` with
  `cargo run -q -p quantrule-governance -- registry --write`.

### WP3 — Engine

- Extend the existing `ProfileSeries::compute` pass so the same window scan and
  bin allocation produce `balance_price`; do not duplicate the allocation or
  run a second pass.
- Add `balance_price: ReadingSeries` to `ExtendedReadings`, empty
  initialization in `engine.rs`, and wiring from the profile series.
- Keep computation pure and deterministic; no I/O, clock, randomness,
  unordered iteration, or new dependency. Missing values stay `None`.
- Add focused unit tests in `profile.rs` for the median rule, exact-half tie,
  single-bin distribution, zero-volume bars, missing volume, and `high == low`.

### WP4 — Publication, fixtures, and tests

- Append `balance_price` to `READINGS_HEADER` and the row values in
  `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs`; preserve all
  existing column positions.
- Add `balance_price` to `VOLUME_COLUMNS` in
  `crates/quantrule-model/src/portfolio.rs`; ensure the `volume` domain artifact
  emits the column and the artifact-column checker agrees with the registry.
- Add the new reading to `per_row_extended_indicators.rs` row contract, the
  extended golden renderer (`extended_readings_golden.rs`), and the golden
  fixtures. Regenerate fixtures only with the deliberate ignored generator
  after a test proves every pre-existing column is byte-identical; append the
  new column deliberately. Update `edge_cases.rs` and `domain_properties.rs`.
- Add tests that the flat `price-core` bundle header contains `balance_price`,
  the `volume` domain bundle contains it, the header is unique, repeated bundle
  builds are byte-identical, the scoped artifact matches the full model's
  filtered output, and cache/identity changes when the registry implementation
  revision or reading changes.
- Add a strategy-boundary test proving a diagnostic indicator/reading cannot be
  named by strategy v12 and no event is emitted for it.

### WP5 — Evidence and identity freeze

- Register `balance_price` in the governance evidence map:
  `ROW_INDICATOR_CONTRACTS` and the appropriate volume area in
  `crates/quantrule-governance/src/verification/evidence.rs`; ensure
  `row_test` resolves `per_row_extended_indicators::balance_price_row_contract`.
- Rebuild generated artifacts:
  `verification build` (verification manifest and matrices),
  `labels generate --write` (generated shell/browser labels), and
  `registry --write` (indicator table). Review every generated diff.
- Freeze `model:price-core@2026-12-28`: finalize
  `docs/model/2026-12-28/price-core.md`, update `docs/model/README.md`,
  `docs/registry/model-golden-lock.json` (`model_id`, `registry_version`,
  recomputed `golden_sha256`), `crates/quantrule-simulation-service/src/criteria.rs`
  (`ENTRY_MODEL_VERSION`, `ENTRY_REGISTRY_VERSION`), and current example config
  `model_id` values. Update current-surface fixtures/tests that pin the current
  model/registry identity and the model-service golden hash. Do not touch
  historical model contracts, archived run records, accepted baseline records,
  or old fixtures.

### WP6 — Verification and closure

- Record the Quant Validator reproduction under
  `docs/reports/2026-12-28/balance-price-validation.md`: commands, observed
  results, reproduction of golden/artifact bytes, proof old columns unchanged,
  proof strategy exclusion, residual risks, and disclosure if the pass is
  sequential rather than independent.
- Run focused crate tests, `cargo run -q -p quantrule-governance -- check --all`,
  and `tools/gate.sh` from the task worktree with its own target directory.
- Update `CHANGELOG.md` under `## [Unreleased]` (`Added`: diagnostic
  `balance_price` reading in `model:price-core@2026-12-28`), the AI transparency
  log, and the plan verification table. Open the PR with the required fields.
- After human acceptance and merge: move the issue to `Done` with the UTC closed
  date, verify the acceptance criteria, run `qr-governance worktree check`,
  remove the task worktree and local/remote task branches, and keep the `Done`
  board item.

## 8. Verification strategy

```text
cargo test -q -p quantrule-model
cargo test -q -p quantrule-app
cargo test -q -p quantrule-model-service
cargo test -q -p quantrule-backtest
cargo test -q -p quantrule-governance
cargo run -q -p quantrule-governance -- registry --write
cargo run -q -p quantrule-governance -- verification build
cargo run -q -p quantrule-governance -- labels generate --write
cargo run -q -p quantrule-governance -- check --all
tools/gate.sh
```

Additional evidence:

- `git diff` of `extended_readings_golden.csv` and
  `extended_domain_readings_golden.csv` shows only the appended `balance_price`
  column; a focused test asserts all prior columns match `HEAD`.
- Two builds of the same `price-core` bundle produce identical bytes and the
  same canonical digest; the new model identity is recorded in provenance.
- `qr-governance` model-identity check passes; historical `2026-12-25`
  contracts, fixtures, and baseline records are unchanged.
- Quant Validator record states observed commands, results, and limitations; a
  sequential pass is disclosed and not called independent.

## 9. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Registry version blast radius | Bump in WP2/WP5 with generated artifacts; review full diff | Revert branch/PR; no released edition or accepted baseline is rewritten |
| Golden fixture accidental change | Regenerate only via deliberate ignored test; prove old columns identical first | Restore fixture from Git and regenerate deliberately after fixing cause |
| Existing artifact bytes/digests changed | Test old columns/values unchanged; compare pre/post bundles | Stop and fix before freeze; old archived artifacts remain untouched |
| Model identity/baseline mismatch | New edition only; old baseline remains historical; no new baseline acceptance | Stop for human baseline decision if a new edition baseline is required |
| Model-service golden hash changed unexpectedly | Update hash only after reviewing full diff and running model tests | Revert hash change and investigate; stop if unexplained |
| Strategy exposure | Diagnostic role, no events, strategy-boundary negative test | Remove any exposure and stop for human review |
| Scope creep (realized price, metrics layer, new UI) | Explicit exclusions and stop conditions | Reject and route to a new approved plan |
| Baseline/identity assumptions wrong | Human approval gate on D2/D4 | Stop and request revised decision before freeze |

## 10. Stop conditions

Stop and request human direction if:

- the definition, bin-center/tie rule, diagnostic role, or freeze date is not
  approved;
- a new parameter, config field, event, command, API field, or UI change is
  needed;
- any existing reading value, column, artifact byte, digest, accepted claim,
  baseline, or historical record would change;
- the model edition or registry version cannot be frozen without altering
  `MODEL-2026-12-25-01` history or a migration;
- strategy can read the diagnostic reading or `balance_price` would become
  strategy-eligible without an accepted claim;
- a dependency, schema migration, or security decision is needed;
- Quant Validator reproduction fails or the full gate remains red;
- worktree cleanup reports containers, local data, or an unclassified file.

## 11. Roles and execution rules

- Orchestrator coordinates phases and records untriaged conflicts; it does not
  approve behavior changes.
- Quant Researcher owns the measurement requirement and confirms no edge claim.
- Quant Developer owns engine/registry/formula implementation and the
  diagnostic claim shape; Test Engineer owns row/edge/property/artifact tests;
  Architect checks the layer boundary and purity; Code Reviewer reviews the full
  diff; Quant Validator independently reproduces or discloses a sequential
  pass; Release verifier checks the gate and release notes.
- One agent writes a given file at a time; no parallel writes to the same
  workstream. Use the dedicated worktree and `tools/gate.sh`; never share Cargo
  target directories across worktrees.
- If independent agents are unavailable, sequential role passes are permitted
  only with disclosure in the plan and validator record.

## Verification table

At approval, every row names the plan item, acceptance criterion, evidence or
command, and expected result. Implementer fills `Observed`; reviewer fills
`Status`, `Reviewer`, and `Date`.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | WP0 / issue, worktree, plan commit | Issue has one claim type; approved plan committed; task worktree exists | `git worktree list`, issue record | Issue `In Progress` with claim type; plan `Approved`; sibling worktree present | Sibling worktree `quant-rule--balance-price` on `feat/balance-price`; plan committed `f7f80faa`; no issue number exists so no issue was invented (slug `balance-price`, claim type recorded in plan) | Pass | Sequential AI review (not independent) | 2026-12-28 | Plan status moved to In Progress |
| V2 | WP1 / model contract | AC1: exact formula, availability, null/tie rules, reused params, diagnostic boundary, no realized price/metrics layer | Review `docs/model/2026-12-28/price-core.md` + human approval record | Contract matches D2; scope exclusions present; approval recorded | Contract created with formula, null/tie rules, reused parameters, diagnostic boundary, exclusions; human approved implementation instruction | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V3 | WP1/WP2 / registry entry | AC2: indicator code 88, `balance_price`, volume/diagnostic, output, reused params, no events, active | `cargo run -q -p quantrule-governance -- check --checker registry`; inspect `indicators.json` | Registry check passes; 88 indicators; entry matches contract | Registry check passed; `balance_price` code 88, taxonomy volume, role diagnostic, output `balance_price`, parameters `model.profile.window`/`model.profile.bins`, events empty, active revision 1 | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V4 | WP2 / claim and contracts | AC2: `CLM-0449` diagnostic typed claim and contract/relationship records aligned; no historical edit | `cargo run -q -p quantrule-governance -- check --all`; inspect `validation.json`, `contracts.json`, `claim-relationships.json` | 449 claims; all contract/relationship checks pass; only append | `check --all` passed; `CLM-0449` definition hash matches; 449 claims; entries appended only | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V5 | WP2 / registry version and source constants | AC2/AC6: registry `2026-12-28.1`; `REGISTRY_VERSION` matches | `check --checker registry`, `check --checker model-identity`, diff | Versions agree; README counts 88/174/449/152 | Registry, `REGISTRY_VERSION`, and lock all `2026-12-28.1`; README/model README counts 88/174/449/152 | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V6 | WP3 / engine computation | AC3: balanced median bin-center formula matches; available after 96 complete positive-volume bars | `cargo test -q -p quantrule-model profile`, row contract | Exact values; availability boundaries correct | Focused profile tests and `per_row_extended_indicators` passed; POC 1.75 and balance 3.25 on the median fixture | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V7 | WP3 / causality and determinism | AC3: later bars never change earlier output; repeated and reordered computation identical | `cargo test -q -p quantrule-model --test extended_readings_golden --test domain_properties --test determinism_order` | Both properties pass | Extended golden/causality, determinism, and domain property tests passed | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V8 | WP3 / edge cases | AC3: empty, <96 bars, missing volume, zero volume, `high<=low`, exact-half tie, zero total are safe | `cargo test -q -p quantrule-model --test edge_cases`; profile unit tests | Nulls as specified; no NaN/panic; no zero substitution | `edge_cases` passed; focused tests cover missing volume, flat range, zero volume, exact-half crossing, short/empty series | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V9 | WP3 / property invariants | AC3: length matches input, finite values, output within window `[low, high]`, no value before window | `cargo test -q -p quantrule-model --test domain_properties` | Properties pass | `domain_properties` passed with `balance_price` included in the extended series list | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V10 | WP4 / artifact publication | AC4: `balance_price` appended to `readings.csv` and `volume` domain artifact; unique header; all existing columns unchanged | `cargo test -q -p quantrule-app`; inspect generated headers | New column present; prior columns/values identical | App bundle tests passed; unique header contains `balance_price`; volume slice contains `balance_price`; flat header appended after `risk_regime` | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V11 | WP4 / golden fixtures | AC7: fixtures updated deliberately; only new column differs from HEAD | `git diff` fixtures; focused old-column test | Only appended `balance_price`; no accidental golden drift | Fixture has 108 old columns byte-identical to `HEAD`, 109th column `balance_price`; regenerated deliberately | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V12 | WP4 / model-service and canonical digest | AC4: deterministic bundle/digest, model-service tests and golden hash updated only after review | `cargo test -q -p quantrule-model-service` | Repeated compute identical; manifest/provenance identity correct | Model-service tests passed; oracle hash `sha256:f1e801e5...`, bytes 67,593; repeat compute test passed | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V13 | WP4/WP5 / scope and strategy boundary | AC5: diagnostic reading not strategy-readable; no event; no accepted claim/baseline change | `cargo test -q -p quantrule-backtest strategy`; governance strategy boundary tests | Strategy rejects/does not read it; baseline history unchanged | Claim boundary test confirms `CLM-0449` diagnostic and `ClaimIneligible`; no event; `MODEL-2026-12-25-01` migration/records untouched | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V14 | WP5 / verification evidence and generated docs | AC7: `ROW_INDICATOR_CONTRACTS`, area map, manifest, matrices, `indicators.md`, labels regenerated and current | `verification build`, `labels generate --write`, `registry --write`, `check --all` | Generated artifacts match; check all passes | Verification build wrote 88 indicators/174 events; matrices, registry table, and labels regenerated; `check --all` passed | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V15 | WP5 / model edition freeze | AC6: `model:price-core@2026-12-28` in model docs, README, lock, source, simulation criteria, current configs | `check --checker model-identity`; grep current identity | All current surfaces name 2026-12-28 / `2026-12-28.1` | Model docs, READMEs, lock, `REGISTRY_VERSION`, simulation criteria, example configs, and current-surface fixtures updated; model-identity check passed | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V16 | WP5 / historical preservation | AC5/AC6: `model:price-core@2026-12-25`, registry `2026-12-25.1`, old contracts/fixtures/baseline untouched | `git diff --stat` on historical paths; targeted grep/tests | No historical or accepted-baseline edits | No historical contract, migration 0047, accepted baseline record, or old fixture edited | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V17 | WP6 / Quant Validator | AC8: independent or disclosed sequential reproduction record with evidence and residual risks | Review `docs/reports/2026-12-28/balance-price-validation.md` | Record complete; reproduction matches; disclosure stated | Validator record written with command results, fixture proof, residual risks, and explicit sequential disclosure | Pass | Sequential AI Quant Validator (not independent) | 2026-12-28 | |
| V18 | WP6 / focused tests and gate | AC8: all focused and workspace checks pass | `tools/gate.sh` plus focused crate commands in section 8 | Gate green; no fmt/clippy/doc/governance failures | `tools/gate.sh` returned `gate passed: full`; fmt, clippy, workspace tests, rustdoc, checkers, svelte-check, bun tests, and build passed | Pass | Sequential AI release verification (not independent) | 2026-12-28 | |
| V19 | WP6 / changelog, AI log, docs | AC8: `CHANGELOG.md` Unreleased entry, AI log, plan evidence, living references updated | `check --checker changelog`, review docs/AI log | Entry present; AI log records actual usage; no stale current-identity text | Changelog Added entry present; AI log updated with actual evidence; living docs current; `check --all` passed | Pass | Sequential AI review (not independent) | 2026-12-28 | |
| V20 | WP6 / PR and board | AC9: PR open with required fields; issue `In Review`; checks green; human review requested | PR record, board status | PR linked; issue `In Review` with start date; checks green | PR #1844 opened from `feat/balance-price` with required fields; no issue number exists so no issue/board item was invented; local full gate green | Pass | Sequential AI review (not independent) | 2026-12-28 | https://github.com/quant-rule/quant-rule/pull/1844 |
| V21 | WP6 / merge and acceptance | AC9: human accepts; PR merged; acceptance criteria verified; issue `Done` with closed date; plan `Verified` | Merge record, board record, verification table | Merged; issue `Done`; every row Pass/Accepted risk; plan Verified | PR #1844 merged as `1cfedb83` after human approval instruction `aproved proceed`; CI gate, rust, web, web-e2e, and web-cross-browser passed; all acceptance rows pass; no issue number existed so no issue/board item was created | Pass | Sequential AI review (not independent) | 2026-12-28 | https://github.com/quant-rule/quant-rule/pull/1844 |
| V22 | Closure / worktree and branches | AC9: worktree check passes; task worktree and local/remote branches removed; `Done` item remains | `qr-governance worktree check <worktree>`; `git worktree list`; `git branch -a` | Check passes; no task worktree/branch; Done board item present | `qr-governance worktree check` reported `status: clean`; task worktree `quant-rule--balance-price` removed; local and remote `feat/balance-price` branches deleted; no issue/board item exists (no issue number was assigned) | Pass | Sequential AI review (not independent) | 2026-12-28 | |

## Related documents

- [`AGENTS.md`](../../../AGENTS.md)
- [`docs/workflows/model-change.md`](../../workflows/model-change.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/model/2026-12-25/price-core.md`](../../model/2026-12-25/price-core.md)
- [`docs/registry/README.md`](../../registry/README.md)
- [`docs/architecture/decision-layers.md`](../../architecture/decision-layers.md)
