# Inference and Evidence Tooling for RVOL Characterization

- Status: In Progress (pure metrics/inference module, CLI, bundle extractor, and proposed 26-cell protocol implemented; human protocol approval and golden fixtures pending)
- Historical status note (2026-12-19): retained as a historical implementation record; its remaining pending rows are not active gaps of the 2026-12-19 multi-model final closure. See `docs/governance/2026-12-19/status-reconciliation.md`.
- Date: 2026-12-16 (UTC)
- Issue: none assigned; descriptive branch slug `feat/rvol-inference-evidence`
- Claim type: Behaviour Claim
- Owner: Orchestrator (plan), Quant Researcher (claim definitions), Quant Developer (implementation), Test Engineer (evidence), Reviewer (verification), Human (approval)
- Workflow: [Execution Plan](../../workflows/execution-plan.md), [Model Research](../../workflows/model-research.md), [Improvement Workflow](../../workflows/improvement-workflow.md)
- Charter: [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- Diagnosis: [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- Related: [typed-claims.md](../../model/2026-12-14/typed-claims.md), [run-contract.md](../../workflows/run-contract.md), [research-mandate.md](../../governance/2026-11-04/research-mandate.md)
- AI log: `docs/ai-transparency-log/2026-12-16/program-2026-12-16-01-inference-evidence-tooling.md`

## 1. Intent

Build the deterministic inference, preflight, and evidence tooling required to
evaluate the frozen `PROGRAM-2026-12-16-01` claim family without hidden p-value
floors, IID controls, overlapping-window overstatement, or ambiguous interval
metrics. The tooling must implement the charter's exact statistical rules:
at least 100,000 deterministic randomization and shuffle draws with an explicit
p-value resolution floor; temporal/instrument-preserving block construction;
cluster-robust contrasts with the frozen confidence-bound convention; block
bootstrap; non-overlapping-entry sensitivity; purged partition boundaries;
count-only feasibility and separate statistical power/MDE gates; exact segment
return/range metrics; and deterministic evidence artifacts.

The users are Quant Researchers, Quant Developers, Quant Validators, and the
human decision owner. This plan provides tooling only: no RVOL research run,
claim acceptance, strategy implementation, data ingestion, or baseline change is
authorized. The new evaluator family is distinct from the historical
`improvement model-claim` behavior, which remains reproducible.

## 2. Current state

- `crates/quantrule-governance/src/improvement/model_claim.rs` loads one claim
  from `docs/registry/validation.json` and dispatches `direction`/`context` vs
  `magnitude`/`risk`; it has default `random_draws = 1000`,
  `shuffle_draws = 1000`, `primary_cells = 1`, seed 0, and min instruments 1.
- `crates/quantrule-governance/src/improvement/model_claim/stats.rs` has
  `random_p` using IID sampling of entries from all rows; `contrast_se` groups
  clusters by `(bundle, bar / horizon)` with a finite-sample factor and uses
  `1.96` in current callers; `quintile_monotonicity`, `risk_lcbs`, and basic
  summary helpers exist.
- `crates/quantrule-governance/src/improvement/model_claim/outcomes.rs` defines
  whole-horizon reading metrics; it does not implement the charter's exact
  `SegmentReturn`/`SegmentRange` metrics, tolerance matching above `1.5`,
  interaction contrasts, or the 26-cell family correction/power preflight.
- `crates/quantrule-research/src/rng.rs` and
  `crates/quantrule-governance/src/research/random.rs` provide deterministic
  PRNGs; the charter freezes the CPython-compatible MT19937 `Random::new(seed)`
  behavior used by the repository for randomization/shuffle controls.
- `crates/quantrule-governance/src/improvement/model_prediction.rs` implements
  direction/shuffle controls for directional barrier evaluation; it is not a
  substitute for the claim-family block procedures.
- Existing tests cover current claim semantics and golden outputs; they do not
  cover the new charter procedures, exact resolution floor, matched controls,
  interval metrics, power/MDE, or family-level correction.

## 3. Scope

Included:

- A new deterministic family-evaluator/preflight path (recommended
  `qr-governance improvement model-characterization`; see D1) that reads a
  frozen family definition/claims and runs count-only preflight, power/MDE
  gate, per-claim evaluation, and family reporting.
- Shared pure metric/stats refactor with parity tests proving existing
  `model-claim` and `model-prediction` outputs remain byte-identical where
  unchanged.
- Exact charter implementations:
  - native-timeframe `15m`/`1h` support and elapsed-horizon mapping (`20h` = 20
    bars on 1h, 80 bars on 15m);
  - exact `SegmentReturn_{a,b}` and `SegmentRange_{a,b}` metrics for D intervals
    `(1,5)`, `(6,10)`, `(11,20)`, `(21,40)`, with entry `ATR_t` and evaluator
    metric names;
  - A value-group cutpoints frozen from development data and monotonicity;
  - B event-control matching above `1.5` with development-frozen tolerance,
    one-to-one without replacement, deterministic nearest tie-break by earliest
    bar, and unmatched reporting;
  - C high/low within-range interaction/effect-modification contrast with both
    conditional event effects reported alongside A/B;
  - E native-timeframe portability at 20h with 15m claims and 1h reference;
- Frozen charter statistical procedures:
  - stratum `(provenance instrument id, year, timeframe)` and exact block
    construction by `floor(entry_bar_index / L)` with claim-specific L;
  - matched-pair observation keyed by event entry bar;
  - cluster-robust contrast SE with influence sums, finite-sample factor
    `J/(J-1)`, and two-sided corrected LCB using `alpha_corr = 0.05 / 26`;
  - deterministic CPython-compatible MT19937 PRNG, domain seeds (recorded seed,
    +1, +2), fixed stratum consumption order, 100,000+ draws, exact
    `(1 + extreme)/(1 + draws)` p-value and `1/100,001` resolution floor;
  - block bootstrap resampling and empirical `alpha_corr/2` lower bound;
  - stratified randomization block resampling and chunk-shuffle null with
    deterministic chunk assignment;
  - non-overlapping entry sensitivity with stride `S` per horizon and `S >= 40`
    for D;
  - purge of forward windows crossing partitions, instrument-year boundaries,
    or recorded gaps;
  - count-only feasibility preflight by instrument/year/timeframe/cell and a
    separate pre-outcome power/MDE gate at 80% power using a frozen variance
    source/conservative bound.
- Deterministic evidence outputs: claim-family manifest/params/methods/seeds/
  draws/p-floor/block counts/matched counts/groups/cutpoints/conditional spreads/
  non-overlap and block-bootstrap sensitivity/power report/verdicts; schema
  versioning and golden fixtures.
- Unit, property, golden, determinism, edge, fail-before/pass-after, and
  integration tests; documentation, changelog, AI log, and Quant Validator
  record.

Excluded:

- Running the RVOL characterization on real candidate data or opening 2023+
  validation (separate data lifecycle plan and future approval).
- Implementing typed strategy consumption (separate plan); the family evaluator
  is model-tier tooling and does not submit strategy decisions.
- Changing model formulas, indicators, events, or baseline outputs; the only
  code change is research/governance evaluator tooling and its artifacts.
- Changing existing `model-claim` behavior or historical claim outputs; parity
  fixtures preserve old behavior, while new behavior is opt-in/new path.
- Accepting claims/baselines, promoting cells, or claiming edge/EV.

## 4. Assumptions and uncertainty

- The immutable claim registry plan will provide stable claim IDs and claim
  metadata; until its schema is approved, this plan consumes the frozen family
  claim document through a narrow interface and records the dependency.
- The exact charter algorithms (D1-D7 of the charter and §6 thereof) are
  approved; implementation must not substitute "equivalent" methods. If an
  algorithm is infeasible/ambiguous, stop and return for human/Quant review.
- Existing `Random` MT19937 implementation is deterministic across platforms;
  reference sequences and seed domain behavior are tested. Any PRNG change is a
  contract change and needs approval.
- Fixture bundles can verify metrics/availability/causality without opening new
  validation data or running the RVOL programme.
- Existing `model-claim` output has historical value; preserving its defaults
  and output is required unless a separate contract decision changes it.
- No new dependency is expected; any dependency for statistics or PDF/reporting
  stops for approval.

## 5. Decisions

| ID | Decision | Options and consequence | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Evaluator surface | A: add a new family command `improvement model-characterization` with shared pure helpers; B: extend `model-claim` flags/metrics and risk changing existing output; C: standalone script outside Rust | A: new Rust governance command with frozen family protocol; existing `model-claim` remains byte-identical for historical claims | Approved with plan, 2026-12-16 |
| D2 | Claim-family input | A: reads frozen family claims/protocol referencing stable claim IDs from the immutable registry plan; B: inline JSON only in command args | A: claims file/protocol records 26 cells, correction, minimum effects, cutpoints/tolerances, power rules; command takes paths/out only | Approved with plan, 2026-12-16 |
| D3 | Exact interval/outcome semantics | Implement the charter's exact `SegmentReturn_{a,b}` and `SegmentRange_{a,b}` using `ATR_t`, D intervals `(1,5)`, `(6,10)`, `(11,20)`, `(21,40)`, and explicit missing/gap/zero-ATR behavior; no new model indicators | Exact formulas; missing denominator/out-of-range/gap yields no entry, never zero | Approved with plan, 2026-12-16 |
| D4 | Matching/interaction semantics | Implement B one-to-one matched controls with `rvol_fast >= 1.5`, no new cross, development-frozen tolerance `δ`, same instrument-year/timeframe, nearest tie-break earliest bar; C interaction with conditional effects disclosed; A groups/median split pre-frozen | Deterministic matching with unmatched count reporting; C never promotes alone; B/C/D/E use matched-pair cluster key | Approved with plan, 2026-12-16 |
| D5 | Statistical algorithm freeze | Implement charter §6 exactly: strata/block IDs, cluster influence SE, corrected z convention, MT19937 domain seeds, 100,000+ draws, p floor, block bootstrap/shuffle/randomization algorithms, non-overlap strides, purge rules | One frozen implementation with reference fixtures; no "equivalent" fallback; method/seed metadata in outputs | Approved with plan, 2026-12-16 |
| D6 | Power and preflight separation | Implement count-only preflight and separate pre-outcome power/MDE gate (80% power at corrected alpha; frozen variance source/design effect); fail as `underpowered` if any primary cell fails either gate | Stop before outcomes; report per instrument/year/timeframe/cell counts and power; no pooled rescue | Approved with plan, 2026-12-16 |
| D7 | Evidence artifact and compatibility | New versioned result schema with deterministic ordering, hashes/seeds/methods, per-cell and family tables; preserve existing `model-claim` schema/output and add parity tests | New output schema for family runner; historical `claim.json`/`claim.md` unchanged for unchanged paths | Approved with plan, 2026-12-16 |
| D8 | Testing boundary | Synthetic/fixture bundles exercise all formulas, matches, dependence, floor, power, failure cases; no real validation outcomes in this plan | Fixtures only; actual RVOL run is a separately approved execution step | Approved with plan, 2026-12-16 |

## 6. Acceptance criteria

- [ ] New family tooling reads a frozen 26-cell protocol, validates cell definitions, and fails closed on unsupported claim/metric/field or inconsistent correction/primary cell count.
- [ ] Exact D segment metrics, A cutpoint monotonicity, B matched controls within `δ`, C conditional/interaction contrasts, and E native-timeframe `15m`/`1h` are implemented with tests.
- [ ] Stratum/block construction, cluster influence SE, exact corrected LCB convention, 100,000+ deterministic draws, p-value resolution floor, block bootstrap, randomization and chunk-shuffle procedures match the charter and have reference fixtures.
- [ ] Non-overlapping sensitivity uses exact per-horizon stride and `>= 40` for D; purged partition/instrument-year/gap boundaries are enforced fail-closed.
- [ ] Count-only preflight and separate power/MDE gate produce per-instrument/year/timeframe/cell reports and stop as `underpowered` without outcome pooling.
- [ ] Deterministic reruns produce byte-identical outputs; seeds, methods, blocks, matched counts, conditional effects, sensitivity, and p-floor are recorded.
- [ ] Existing `model-claim` and `model-prediction` behavior/parity fixtures remain unchanged; no model formula/reading/event/strategy/baseline change.
- [ ] Docs/help/changelog/AI log/Quant Validator record are current; full gate and `qr-governance check --all` pass; no RVOL run authorized.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| P0 | Approve plan and D1-D8; confirm interface with claim-registry schema and frozen charter protocol | Planner + Human + Quant Researcher | Charter Revision 2 approved | This plan | Approved plan/decisions | Human approval |
| P1 | Contract/CLI design for family runner and frozen protocol format; define output schemas and method metadata; document formulas/algorithms | Quant Researcher + Architect + Quant Developer | P0 | `docs/config/2026-12-16/inference-evidence-tooling.md` (new), `docs/model/2026-12-14/typed-claims.md` if needed, governance help/docs | Design/contract PR | Link/doc/help/check tests |
| P2 | Extract pure shared stats/outcome helpers without changing current behaviors; add PRNG/reference tests and parity fixtures | Quant Developer + Test Engineer | P1 | `crates/quantrule-governance/src/improvement/model_claim/stats.rs`, `outcomes.rs`, `model_claim.rs`, new pure modules/tests | Shared helpers commit | Existing `model-claim`/`model-prediction` tests and parity fixtures |
| P3 | Implement family protocol reader/preflight, A/B/C/D/E metrics and matching/interaction semantics | Quant Developer + Test Engineer | P2 | New governance modules under `crates/quantrule-governance/src/improvement/`, `improvement.rs`, tests/fixtures | Metrics/family commit | Unit/property/edge tests; fixture golden |
| P4 | Implement exact block/cluster/inference/sensitivity/power procedures and p-floor; wire family result schema | Quant Developer + Test Engineer | P3, D5, D6 | New stats/PRNG/family modules, tests/reference vectors | Inference commit | Determinism/reference/floor/stride/purge tests |
| P5 | CLI/help/docs and fixture integration; fail-before/pass-after regression tests; Quant Validator reproduction record | Quant Developer + Test Engineer + Quant Validator | P4 | `crates/quantrule-governance/src/improvement.rs`, CLI/help docs, tests/fixtures, validation record | Tooling PR | Targeted + workspace tests; Quant Validator record |
| P6 | Docs/changelog/AI log/full gate/review | Technical Writer + Quant Validator + Orchestrator | P1-P5 | Contract/docs, `CHANGELOG.md`, AI log, plan table | Verified plan | Full gate and review |
| P7 | PR, merge, cleanup; leave RVOL run for separately approved execution | Implementer + Human | P6 | Branch/PR/plan table | Closed task | PR checks, human merge, cleanup |

## 8. Verification

Expected evidence commands:

- `cargo test -p quantrule-governance improvement::model_claim` — existing parity + new helpers/metrics/inference tests.
- `cargo test -p quantrule-governance improvement::model_characterization` (or new module path per D1) — family protocol/preflight/power/determinism tests.
- `cargo test --workspace --no-fail-fast`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`.
- `qr-governance check --all`; `tools/gate.sh`.
- Deterministic reference fixture: repeat run with same seed/config produces byte-identical claim-family JSON; seed/draw/method metadata present; `1/100,001` floor reported at 100,000 draws.
- Negative fixture tests: IID/non-block row count mismatch, insufficient counts, insufficient power, overlapping sensitivity fail, partition/gap crossing, missing timestamps/ATR, unmatched events, too few matched pairs, invalid claim cell definitions.
- Quant Validator record covering method parity, floor, matching, interval metrics, power gate, and deterministic outputs.

Limitations: tooling verification with fixtures does not demonstrate an RVOL
effect or authorize data/validation access; actual RVOL research execution
requires the data lifecycle plan and a separate human-approved execution step.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|
| V1 | P0 / plan approval | Plan and D1-D8 approved; dependency interfaces recorded | Human plan approval 2026-12-16 | Approved | Approved with plan, 2026-12-16 | Pass | Agent (sequential) | 2026-12-16 | D1-D8 recorded |
| V2 | P1 / contract and protocol | Family runner/protocol/output schemas and method docs define formulas, fields, errors, and frozen algorithms | `docs/config/2026-12-16/inference-evidence-tooling.md` + `check --all` | Present, consistent, no unspecified equivalent method | Contract and CLI schema documented; raw bundle extractor noted pending | Pass | Agent (sequential) | 2026-12-16 | No "equivalent" method fallback |
| V3 | P2 / parity | Existing model-claim/model-prediction outputs unchanged by refactor | Existing `improvement::model_claim` tests + workspace suite | Byte-identical historical outputs | Existing model-claim tests and full workspace tests pass | Pass | Agent (sequential) | 2026-12-16 | No changes to historical evaluator dispatch |
| V4 | P3 / metrics A-E | Exact D segment metrics, A groups/monotonicity, B matching `>=1.5` tolerance, C interaction/conditional effects, E 15m/1h native horizon implemented | `extract_cell` tests for A/B/C/D plus 22 module tests | Formulas/matching/interaction/native horizons pass; edge cases fail closed | A/B/C/D/E extraction and metrics pass, including an independent 15m E fixture | Pass | Agent (sequential) | 2026-12-16 | C conditional pair contrasts emitted; E native fixture covered |
| V5 | P3 / protocol validation | Family protocol rejects unsupported metrics/fields, wrong cell count/correction, ambiguous or invalid definitions | Negative protocol tests + `protocol.json` validation | All invalid inputs error with named reasons | Protocol rejects bad draws/cells/4h/cutpoint/tolerance/threshold; approved 26-cell protocol parses; 26 pending claims registered | Pass | Agent (sequential) | 2026-12-16 | Protocol approval recorded; no execution authorized |
| V6 | P4 / deterministic inference | Stratum/block construction, cluster SE, corrected LCB, MT19937 seeds, 100,000+ draws, p floor, block bootstrap/shuffle/randomization match charter reference vectors | Reference fixture tests + repeat-run byte comparison | Exact reference values; repeat byte-identical; floor reported | Determinism and 100,000-draw tests; p floor 1/100,001 | Pending | Agent (sequential) | 2026-12-16 | Module reference tests pass; no golden fixture or CLI evidence file yet |
| V7 | P4 / overlap and purge | Non-overlap stride per horizon and D `>=40`; forward windows crossing partition/instrument-year/gap purged | Overlap/purge fixtures | Expected entries excluded/included; no crossing leakage | `non_overlapping_selection_uses_the_minimum_stride`; `purging_excludes_partition_year_and_gap_crossings` | Pending | Agent (sequential) | 2026-12-16 | Helpers tested; bundle gap/partition integration pending |
| V8 | P4 / power | Count-only preflight and separate power/MDE gate report per instrument/year/timeframe/cell and stop `underpowered` | Preflight/power tests + CLI underpowered fixture | Counts-only and MDE gate pass/fail as declared; no pooled pass | Count preflight and separate MDE/power gate tested; empty-observation CLI stops all cells `underpowered`; per-instrument/year sub-table pending | Pending | Agent (sequential) | 2026-12-16 | Runner reports per cell; per-instrument/year sub-tables pending |
| V9 | P5 / artifacts | Family outputs include schema, methods, seeds, draws, block/cluster/matched counts, groups/cutpoints, conditional spreads, sensitivity, power, verdicts deterministically | CLI fixture test `the_cli_writes_a_deterministic_result_and_stops_underpowered_cells` | Complete, deterministic, no missing required field | Deterministic schema/methods/seeds/preflight/power/sensitivity fields present; group/cutpoint/conditional tables pending | Pending | Agent (sequential) | 2026-12-16 | Prepared-observation output pending full family tables |
| V10 | P5 / edge and fail-before | Causality/availability, missing timestamps/ATR, unmatched, insufficient pairs, fail-before/pass-after tests pass | Targeted tests | All edge/negative cases handled; regression guards pass |  |  |  |  |  |
| V11 | P5 / Quant Validator | Independent/sequential Quant Validator record covers method semantics and deterministic reproduction | `rvol-inference-tooling-quant-validation.md` | Present with limitation disclosed; no self-approval | Sequential same-agent record present; raw bundle integration disclosed pending | Pass | Agent (sequential) | 2026-12-16 | Not independent review |
| V12 | P6 / docs and gate | Docs/changelog/AI log updated; full gate, clippy, fmt, rustdoc, governance pass | `tools/gate.sh`; `qr-governance check --all` | Pass; no stale contract text | Full gate and governance pass | Pass | Agent (sequential) | 2026-12-16 | Full family integration remains pending |
| V13 | P7 / closure | PR merged; worktree/branches cleaned; no RVOL run or data/validation change created | PR/plan table; `qr-governance worktree check`; `git worktree list` | Clean closure; no side effects outside tooling |  |  |  |  |  |

## 9. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Algorithm implementation drifts from approved charter | Reference vectors, exact formulas/ordering, parity and golden tests, Quant Validator review; no "equivalent" fallback | Revert commit; correct against charter/reference fixtures; re-review |
| p-value floor or draw count misreported | Explicit draw count, floor field, p formula test at 100,000 draws, negative fixture | Fix/reject invalid output; regenerate fixture |
| Matching/interaction or segment metrics change definitions | Frozen claim protocol schema, fixture cases at boundary values, Quant Researcher/Validator review | Retire affected evidence; fix algorithm and re-run only approved cells |
| Refactor changes historical model-claim outputs | Parity fixtures and old tests mandatory; new behavior on new command/path | Revert/isolate changes; restore old behavior before proceeding |
| Power calculation depends on post-hoc or candidate outcomes | Pre-outcome variance source/conservative bound frozen in protocol; only development/fixture data used | Stop and return for protocol amendment; rerun preflight before outcomes |
| Scope creep into strategy/data/run authorization | Explicit exclusions; plan stops at tooling verification; no data or baseline touched | Stop and require separate approved plan |

## 10. Stop conditions

- D1-D8 or any exact charter algorithm cannot be implemented as frozen, or the
  claim-registry schema conflict changes claim identity/metadata.
- A refactor changes existing `model-claim`/`model-prediction` outputs beyond an
  approved parity decision.
- A new dependency, PRNG, or statistical method outside the charter is needed.
- The power/MDE gate cannot be computed from a frozen pre-outcome variance
  source or conservative bound without candidate outcomes.
- Any request would run real RVOL outcomes, open 2023+ validation, ingest data,
  change a model/baseline, or submit a strategy run.
- Full gate, Quant Validator reproduction, or golden/parity tests fail outside
  approved scope.

## 11. Related documents

- [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- [typed-claims.md](../../model/2026-12-14/typed-claims.md)
- [run-contract.md](../../workflows/run-contract.md)
- [immutable claim registry plan](program-2026-12-16-01-immutable-claim-registry.md)
