# Evaluator Statistical Validity Remediation

- Date: 2026-12-23 (UTC)
- Status: Verified — PR #1830 merged; sequential same-agent verifier closure and cleanup complete
- Approved: Human approval of the plan and decisions D1-D9, 2026-12-23 (UTC)
- Claim type: Behaviour Claim
- Issue: none assigned; plan-tracked under descriptive slug `evaluator-statistical-validity-remediation`
- AI log: [`docs/ai-transparency-log/2026-12-23/evaluator-statistical-validity-remediation.md`](../../ai-transparency-log/2026-12-23/evaluator-statistical-validity-remediation.md)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) + [Execution Plan](../../workflows/execution-plan.md)
- Source audit: [`docs/audits/2026-12-23/evaluator-statistical-validity-audit.md`](../../audits/2026-12-23/evaluator-statistical-validity-audit.md) (`Published`; findings `Verified`)
- Source diagnosis: [`ASSESS-2026-12-23-01`](../../assessments/2026-12-23/diagnosis/ASSESS-2026-12-23-01.md)
- Baseline: `43813992e42d47cdb76b40784b0f371c40097849` on `main`
- Quant roles: Quant Researcher (methodology), Quant Developer (implementation), Quant Validator (independent reproduction)

## 1. Intent

Remediate the seven evaluator findings `AUD-2026-12-23-01`..`07` so the
typed-claim and directional/prediction evaluators have valid dependence-aware
inference, calibrated controls, enforced replication, disclosed Monte Carlo
resolution, and deterministic synthetic calibration evidence before any new
predictive research.

This is evaluator correctness and statistical-methodology work. It does not
change live model formulas, readings, events, indicators, data, baselines,
claims, strategies, portfolio accounting, or production state. It does not
attempt to turn any failed or positive exploratory premise into a baseline.

## 2. Current state

- Audit `docs/audits/2026-12-23/evaluator-statistical-validity-audit.md` is
  `Published`; findings `AUD-2026-12-23-01`..`07` are `Triaged` and none is
  stale or duplicate.
- `AUD-2026-12-23-01` is Critical; `-02`..`-06` are Major; `-07` is Minor.
  Each has at least two remediation options recorded in the audit.
- The current evaluator tree has 40 passing `model_claim` tests, 17 passing
  `model_prediction` tests, and 2 calibration tests belonging only to
  `model_characterization::v2`; the typed-claim and directional paths have no
  synthetic calibration suite.
- Existing deterministic probes reproduced the defects: `model_claim` accepted
  a two-bundle claim with `--min-instruments 2` while one bundle had rank IC
  `0.0257`; the permutation probe yielded 17% rejection at nominal 5% under
  independent AR(1) phi 0.8; the block-coverage probe yielded 0.93/0.85
  nominal-95 coverage at phi 0.8/0.95 under overlapping windows.
- At plan drafting no evaluator code, tests, contracts, registry, historical
  evidence, or baselines had been changed and the plan was `Proposed`.
- Execution update (2026-12-23): the approved implementation and local
  sequential same-agent verification are complete in the task worktree and
  recorded in the validation report
  [`evaluator-statistical-validity-validation.md`](../../reports/2026-12-23/evaluator-statistical-validity-validation.md).
  Closure update: PR #1830 merged to `main` at `4553223f` after remote CI
  passed; findings moved to `Verified` in a sequential same-agent Improvement
  Verifier pass (not independent), and task worktree cleanup was completed.

## 3. Scope

Included:

- `AUD-2026-12-23-01`: replace fixed `bar.div_euclid(horizon)` block inference
  in `model_claim/stats.rs` and `interaction.rs` with a dependence-aware method
  approved by the Quant roles; cover risk bootstrap and contrast bounds.
- `AUD-2026-12-23-02`: define and calibrate dependence-preserving null/control
  procedures for `random_p`, `non_event_random_p`, `random_control`, and
  `shuffle_control`, or remove invalid controls from pass gates with a contract
  amendment.
- `AUD-2026-12-23-03`: fail closed on singleton contributing bundles in
  `research/eval.rs` directional cluster inference and remove the
  independence-based Wilson fallback for the clustered path, or implement an
  approved finite-sample policy.
- `AUD-2026-12-23-04`: enforce distinct-instrument replication (`min_instruments`)
  for magnitude, risk, structure, and interaction reading claims, using
  canonical instrument identity from provenance/labels and reporting
  per-instrument effects.
- `AUD-2026-12-23-05`: disclose Monte Carlo resolution fields (requested and
  effective draws, exceedances, minimum attainable p, resolution-boundary flag)
  for random and shuffle controls in evaluator outputs/reports.
- `AUD-2026-12-23-06`: add a deterministic synthetic calibration suite for the
  typed-claim and directional/prediction evaluators across independent,
  autocorrelated, volatility-clustered, overlapping-horizon, and regime-change
  DGPs plus known alternatives and replication.
- `AUD-2026-12-23-07`: make `--shuffle-draws` behavior explicit: reject it on
  unsupported reading-claim paths or implement a validated uniform shuffle
  control.
- Regression tests for every finding (fail-before/pass-after where practical),
  synthetic calibration tests, contract/documentation updates, quantified
  methodology record, changelog and AI-log updates, Quant Validator reproduction
  record, and any append-only advisory/invalidation required by changed research
  evaluator interpretation.

Excluded:

- New indicators/events/model formulas/readings, edits to live model rust
  signal path, new data or cohort, data partitions, validation/confirmation
  access, or data migration.
- Running new predictive research campaigns or the participation confirmation
  experiment; those wait for this remediation and separate approval.
- Accepting, retiring, replacing, or re-grading claims and baselines (including
  `MODEL-2026-12-15-01`); no redirect of `docs/registry/validation.json`.
- Strategy, execution, portfolio, P&L, deployment, release, or production
  migration work; no new dependencies without separate approval.
- Rewriting historical reports/raw artifacts; corrections are dated append-only
  advisories.

## 4. Assumptions and uncertainty

- The Audit Agent's findings are accepted as confirmed for planning after
  Planner code and probe verification, but the remediation method must be
  frozen by the Quant Researcher/Validator before implementation. The plan's
  option recommendations are proposals, not an approved statistical method.
- Changing dependence inference, controls, replication, or resolution output
  may change historical verdicts if rerun. Historical artifacts remain
  byte-identical; any effect is an append-only advisory and future reruns are
  new pre-registered research.
- No new Rust dependency is expected; deterministic synthetic data can use
  existing `Random` and test fixtures. Any dependency proposal stops for human
  approval.
- The typed-claim and directional evaluators share statistical helpers only
  conceptually; implementation must keep their modules cohesive and not create
  a catch-all utility layer or change live model output.
- Full workspace gate and Quant Validator reproduction are required; sequential
  same-agent verification, if used, must be disclosed and is not independent.

## 5. Decisions

| ID | Decision | Options and consequence | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Dependence-aware inference for typed-claim/interaction/risk paths | A: pre-registered HAC or moving-block/bootstrap estimator with overlap-aware clustering, justified bandwidth/block length, sensitivity; B: transitive overlap clusters with conservative boundary handling; C: suppress corrected/inferential passes until validated | A with B sensitivity and C fallback | Approved (2026-12-23) — human; Quant roles sequential same-agent |
| D2 | Control nulls | A: design-specific dependence-preserving permutation/sign-flip/moving-block nulls calibrated on synthetic nulls/alternatives; B: bootstrap only for intervals and remove unvalidated randomization from pass gates; C: fail closed/no control pass until null defined | A, B for any path without a defensible null; C interim | Approved (2026-12-23) — human; Quant roles sequential same-agent |
| D3 | Singleton cluster policy in directional evaluator | A: return no contrast/error when any contributing bundle has fewer than two clusters; B: approved finite-sample variance policy; C: require per-bundle cluster minimum in preflight | A with C preflight; remove Wilson fallback on clustered path | Approved (2026-12-23) — human; Quant roles sequential same-agent |
| D4 | Reading-claim replication | A: enforce count of distinct instruments with effect in expected direction; B: require per-instrument effect output and fail closed if identity/effect missing; C: disable reading pass until implemented | A+B using canonical instrument identity | Approved (2026-12-23) — human; Quant roles sequential same-agent |
| D5 | Monte Carlo disclosure schema | A: add all five fields to evaluator outputs and reports; B: versioned summary/digest artifact while preserving old schema; C: fail closed on resolution-boundary pass | A with versioning decision; C interim if needed | Approved (2026-12-23) — human; additive fields |
| D6 | Synthetic calibration matrix and tolerances | A: shared deterministic DGP matrix and pre-frozen MC tolerances covering all specified dependence/regime/alternative cases; B: per-evaluator calibration plus matrix in governance; C: fail-closed until matrix exists | A | Approved (2026-12-23) — human; Quant roles sequential same-agent |
| D7 | Version/schema compatibility | A: additive versioned fields for claim/prediction outputs, existing historical artifacts untouched; B: new schema token with adapter; C: in-place change with migration note | A; if breaking schema is required stop for approval | Approved (2026-12-23) — human; additive versioned fields |
| D8 | Evidence impact handling | A: preserve historical evidence, append dated advisory/invalidation if evaluator interpretation changes, no claim/baseline status edits; B: silently regenerate; C: leave old results unqualified | A | Approved (2026-12-23) — human; append-only advisory |
| D9 | `--shuffle-draws` handling | A: reject/document on reading paths; B: implement validated shuffle control uniformly; C: remove flag from non-direction paths | A now; B if contract updated to require shuffle | Approved (2026-12-23) — human; explicit rejection |

## 6. Acceptance criteria

- [x] `AUD-2026-12-23-01`: typed-claim magnitude/risk/context bounds use an approved dependence-aware method; synthetic coverage is within frozen tolerance under overlapping 20-bar windows, autocorrelation, and volatility clustering; adjacent-block overlap fixture, block/bandwidth sensitivity, and output method metadata are present.
- [x] `AUD-2026-12-23-02`: random/shuffle controls preserve declared dependence; null rejection rates are within frozen Monte Carlo tolerance; a constant positive effect rejects; no test or code expects a degenerate p-value of 1.0 for a true effect; output records control method.
- [x] `AUD-2026-12-23-03`: a mixed singleton/multi-cluster directional fixture fails closed (or follows an approved variance policy); no contributing bundle is silently omitted; Wilson fallback is not used as a clustered path.
- [x] `AUD-2026-12-23-04`: `--min-instruments` is enforced in reading-claim verdict paths; the two-bundle probe with a near-zero second instrument fails; two positive distinct instruments pass; year-suffix bundles of one instrument count once; per-instrument effect fields are reported.
- [x] `AUD-2026-12-23-05`: both evaluators emit requested/effective draws, exceedance count, minimum attainable p, and resolution-boundary flag for random and shuffle controls; boundary fixtures assert the flag; existing artifacts remain readable.
- [x] `AUD-2026-12-23-06`: deterministic synthetic calibration suite exists for both typed-claim and directional/prediction paths across IID, AR(1), volatility clustering, overlapping horizons, regime changes, known alternatives, and pooled-only replication; tests fail on the baseline defects and pass after remediation.
- [x] `AUD-2026-12-23-07`: reading claim paths reject or document `--shuffle-draws`, or implement a validated shuffle control; no accepted flag is silently ignored.
- [x] Regression guard exists for every finding (or written reason fail-before is impossible), test determinism/reproducibility is preserved, and no live model reading/event/strategy behavior changes.
- [x] Contract/documentation updates (`typed-claims.md`, `claim-contract.md`, relevant API/report docs), an append-only evidence advisory if historical interpretation changes, AI transparency log, and changelog decision are recorded; no registry claim or baseline is rewritten.
- [x] `cargo test` targeted and workspace, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc --workspace --no-deps` with warnings denied, `tools/gate.sh`, and `qr-governance check --all` pass; Quant Validator record present.
- [ ] Audit findings move `Triaged -> Planned -> Fixed -> Verified` with the approved verification record and PR/closure evidence; worktree and local/remote branches cleaned after human acceptance.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Gate |
|---|---|---|---|---|---|
| P0 | Approve plan and D1-D9; freeze exact estimator/null/bandwidth/replication/tolerance decisions; create fix issues/sub-issues if human requests | Human + Planner + Quant Researcher + Quant Validator | Audit published | This plan; audit links; AI log | Human approval; findings move `Triaged -> Planned` |
| P1 | Write and approve methodology addendum for evaluator remediation (DGP matrix, estimator, nulls, tolerances, output schema decisions) | Quant Researcher + Quant Validator | P0 | `docs/governance/2026-12-23/evaluator-statistical-validity-methodology.md` (new governance addendum), contract docs | Human approval; no code before this gate |
| P2 | Implement dependence-aware inference and valid control nulls in typed-claim/prediction paths; fail closed on singleton directional clusters | Quant Developer + Test Engineer | P1 | `crates/quantrule-governance/src/improvement/model_claim/stats.rs`, `model_claim.rs`, `model_claim/interaction.rs`, `research/eval.rs`, `model_prediction/eval_metrics.rs`, `model_prediction.rs`, tests | Fail-before/pass-after tests for AUD-01/02/03; Quant Validator review |
| P3 | Enforce reading-claim replication, add resolution disclosure fields, resolve `--shuffle-draws` behavior; update report/output handling | Quant Developer + Test Engineer | P1, P2 | `model_claim.rs`, `model_claim/direction.rs`, `model_claim/verdict.rs`, `model_claim/output.rs`, `model_prediction/eval_metrics.rs`, `model_prediction/output.rs`, contract docs | Probe and CLI tests for AUD-04/05/07; no schema break without D7 approval |
| P4 | Add deterministic synthetic calibration suite and regression tests for all findings; validate DGP matrix/tolerances | Test Engineer + Quant Developer + Quant Validator | P1-P3 | `crates/quantrule-governance/src/improvement/model_claim/tests.rs`, `model_claim/tests/gates.rs`, `model_prediction/tests.rs`, new calibration test modules/fixtures | Calibration tests fail-before and pass-after; Quant Validator reproduction record |
| P5 | Update contracts/docs, add append-only evidence advisory if needed, changelog decision, AI log, methodology/run records | Technical Writer + Quant Validator + Orchestrator | P1-P4 | `docs/model/2026-12-14/typed-claims.md`, `docs/model/2026-12-17/claim-contract.md`, evaluator docs, `docs/reports/2026-12-23/` advisory if needed, `docs/improvement/INVALIDATIONS.md` if needed, `CHANGELOG.md`, AI log | Documentation checks; no historical rewrite; no claim/baseline changes |
| P6 | Full verification, code review, PR, merge, verifier closure, cleanup | Implementer + Code Reviewer + Improvement Verifier + Human | P2-P5 | PR, audit finding statuses, plan verification table, worktree/branch cleanup | Green gate; merge authorization; verifier closure; cleanup check |

Every P2-P4 implementation change carries a regression test that fails on the
baseline for the corresponding `AUD-2026-12-23-NN` finding and passes after the
fix, or records why fail-before is impossible. If a change would alter live
model readings/events, model formulas, indicators, strategy decisions, data, or
claims, stop and route it to the owning Model Change/Research workflow.

## 8. Verification

Expected evidence commands after approval (use the implementation worktree's
own Cargo target directory; do not share targets across worktrees):

- `cargo test -p quantrule-governance --lib model_claim`
- `cargo test -p quantrule-governance --lib model_prediction`
- `cargo test -p quantrule-governance --lib calibration` and new calibration
  test target(s) for both evaluator paths
- `cargo test --workspace --no-fail-fast`
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `tools/gate.sh`
- `qr-governance check --all`
- `git diff --check`
- Deterministic reproduction of the audit probes and a baseline-vs-fixed
  Quant Validator record for `AUD-2026-12-23-01`..`07`
- Hash/preservation check for historical evidence and accepted registry
  records; no unrelated changes.

Limitations: this plan verifies evaluator correctness and statistical
calibration, not profitability or a trading edge. Any rerun of historical
hypotheses or new participation confirmation requires a separate approved
pre-registered research protocol after remediation verification.

## 9. Traceability

| Finding | Phase(s) | Issue/sub-issue | PR | Verification rows |
|---|---|---|---|---|
| AUD-2026-12-23-01 | P1, P2, P4, P6 | none assigned (plan-tracked) | TBD | V02, V03, V04, V11, V18, V19 |
| AUD-2026-12-23-02 | P1, P2, P4, P6 | none assigned (plan-tracked) | TBD | V02, V05, V06, V11, V18, V19 |
| AUD-2026-12-23-03 | P1, P2, P4, P6 | none assigned (plan-tracked) | TBD | V07, V11, V18, V19 |
| AUD-2026-12-23-04 | P1, P3, P4, P6 | none assigned (plan-tracked) | TBD | V08, V09, V18, V19 |
| AUD-2026-12-23-05 | P3, P4, P6 | none assigned (plan-tracked) | TBD | V10, V11, V18, V19 |
| AUD-2026-12-23-06 | P4, P6 | none assigned (plan-tracked) | TBD | V12, V13, V18, V19 |
| AUD-2026-12-23-07 | P3, P4, P6 | none assigned (plan-tracked) | TBD | V14, V18, V19 |

## 10. Risks and recovery

| Risk | Mitigation / recovery |
|---|---|
| Statistical method changes historical verdicts | Freeze method/tolerances before code; keep historical artifacts immutable; add append-only advisory; reruns require new pre-registration and human approval |
| New estimator introduces numerical instability or dependencies | Use existing deterministic primitives; no new crate without approval; deterministic seeds and byte-identical repeat tests; stop on dependency need |
| Scope creep into live model/strategy behavior | Restrict edits to evaluator/tests/contracts; test live model output unchanged; stop if any signal-path/event/readings change |
| Replication output/schema compatibility | Decide D7 versioning before P3; preserve old output readability; add versioned fields/tests; no silent schema break |
| Singleton/control fixes over-reject or underpower | Quant Researcher freezes null/coverage tolerances; Quant Validator reproduces on synthetic matrix; fail closed when undefined |
| Test suite too slow or non-deterministic | Deterministic seeds and bounded fixture sizes; performance checked in P4; deterministic repeat/reorder tests; no wall-clock dependency |
| Unauthorized claim/baseline/data access | Explicit stop conditions and diff boundary audit; no registry/validation/baseline edits |

## 11. Stop conditions

Stop and request human direction when:

- D1-D9 methodology, estimator, null, tolerance, replication, or schema choices are not approved by the human and Quant roles;
- a change would alter live model formulas, readings, events, indicators, strategy decisions, execution, portfolio, data, or production behavior;
- a new dependency, data source, partition, validation/confirmation access, or migration is required;
- historical evidence would need rewriting or a claim/baseline would need status changes;
- a required regression or calibration check cannot meet the approved tolerance;
- a gate, security check, Quant Validator reproduction, or contract check fails outside the approved scope;
- worktree/branch/PR/merge authorization is missing.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 — plan and decisions | Human approves plan and D1-D9; findings move to Planned when fixes are issue-tracked | Human approval + audit links | Approved; decisions frozen | Human approved plan and D1-D9 on 2026-12-23; plan `In Progress`; findings `In progress` (no separate issue created) | Pass | Human approval recorded by OpenCode | 2026-12-23 | Plan-tracked work item |
| V02 | P1 — methodology addendum | Quant Researcher/Validator freeze DGP matrix, estimator, nulls, bandwidth/block rule, replication and tolerances; human approves before code | Approved methodology addendum | Approved before implementation | `docs/governance/2026-12-23/evaluator-statistical-validity-methodology.md` frozen with HAC bandwidth 3H, block rules, tolerances and schema decisions | Pass | OpenCode sequential self-check | 2026-12-23 | Sequential same-agent Quant roles; not independent |
| V03 | P2 / AUD-01 | Typed-claim inference uses dependency-aware method and records method metadata | Targeted tests + synthetic coverage probe + contract review | Coverage within pre-frozen tolerance; no fixed-block shortcut | HAC Bartlett primary 3H; coverage 0.908/0.908/0.917/0.925 for phi 0/0.5/0.8/0.95 in [0.88,0.99]; output records method/bandwidth/scales | Pass | OpenCode sequential self-check | 2026-12-23 | `model_claim` tests |
| V04 | P2 / AUD-01 | Adjacent overlap fixture and block/bandwidth sensitivity test pass | `cargo test -p quantrule-governance --lib model_claim`; overlap test | Bars 19/20 do not get independent-block treatment; sensitivity reported | `hac_contrast_includes_cross_block_overlap_covariance`, `primary_hac_bandwidth_scales_with_the_claim_horizon` pass; `dependence.scales` has H/2H/3H with primary flag | Pass | OpenCode sequential self-check | 2026-12-23 | 3H primary disclosed |
| V05 | P2 / AUD-02 | Random/shuffle null procedures preserve declared dependence and are calibrated | `cargo test ... calibration`; new null fixtures | Null rejection within pre-frozen tolerance; deterministic seeds | Typed linear control null rejection 0.025-0.117 across 7 DGPs (<=0.13); directional random/shuffle null rates <=0.15 across phi 0/0.8/0.95 | Pass | OpenCode sequential self-check | 2026-12-23 | Reduced deterministic reps disclosed |
| V06 | P2 / AUD-02 | Known constant positive effect rejects; degenerate p=1 expectation removed | Alternative fixture test | Effect detected; no p=1 artifact | Typed constant-effect fixture p<=0.05 deterministic; directional alternating-trend fixture random/shuffle p<=0.05 with boundary flags | Pass | OpenCode sequential self-check | 2026-12-23 | Deterministic seeds |
| V07 | P2 / AUD-03 | Singleton contributing bundle fails closed or approved variance policy | Mixed singleton/multi-cluster fixture; `model_prediction` tests | No bound/error; no Wilson clustered fallback | `cluster_stats` returns `se: None` when `singleton_bundles>0`; Wilson fallback removed; `singleton_cluster_from_any_bundle_fails_closed` passes | Pass | OpenCode sequential self-check | 2026-12-23 | Fail-closed |
| V08 | P3 / AUD-04 | `--min-instruments` enforced in magnitude/risk/structure/interaction reading paths | Replication probe; targeted tests | Two-bundle near-zero second instrument fails; two positive distinct passes | Probe rerun gives replication=1<2, verdict=fail, campaign_verdict=fail; unit tests cover threshold, two-positive, failure override | Pass | OpenCode sequential self-check | 2026-12-23 | Probe output `out-probe-remediated/claim.json` |
| V09 | P3 / AUD-04 | Canonical instrument identity and per-instrument effect reported | Year-suffix same-instrument fixture; provenance fixture | Same instrument counts once; per-instrument effects present | `bundle_instrument` tests provenance and year suffix; `same_instrument_year_bundles_count_once_for_replication`, `interaction_replication_counts_only_instruments_with_declared_effect` pass; `instrument_effects` emitted | Pass | OpenCode sequential self-check | 2026-12-23 | Interaction included |
| V10 | P3 / AUD-05 | Requested/effective draws, exceedances, min attainable p, resolution-boundary flag emitted | Output schema test; boundary fixture | All fields present; boundary flag true at p floor | Reading and prediction fields present; floor fixture flags true; zero-draw reading fields null without fabricated draws; direction controls include requested/effective draws | Pass | OpenCode sequential self-check | 2026-12-23 | Additive fields |
| V11 | P3-P4 / AUD-06 | Deterministic synthetic calibration suite covers IID, AR(1), volatility clustering, overlapping horizons, regime changes, alternatives, pooled-only replication | New calibration tests; `cargo test` | Baseline defects fail before fix; fixed tree passes; deterministic seeds | `model_claim/tests/calibration.rs` 6 tests + `model_prediction/tests/calibration.rs` 2 tests pass; fail-before evidence audit probes; reduced reps documented | Pass | OpenCode sequential self-check | 2026-12-23 | Same-agent; not independent |
| V12 | P4 / determinism | Repeated runs and reordered bundles produce identical canonical outputs | Determinism/reorder tests | Byte/canonical identical; no wall-clock/unordered iteration effect | Existing repeated-runs tests plus deterministic control fixtures pass; ordered BTreeMaps used; no wall clock/randomness introduced | Pass | OpenCode sequential self-check | 2026-12-23 | `model_claim`/`model_prediction` tests |
| V13 | P4 / schema compatibility | Output schema changes are versioned or additive; historical artifacts remain readable and unchanged | Schema/compatibility tests; hashes | Existing artifacts readable; no historical rewrite | Additive fields only; schema tokens unchanged; no historical artifact modified | Pass | OpenCode sequential self-check | 2026-12-23 | D7 honored |
| V14 | P3 / AUD-07 | `--shuffle-draws` rejected/documented on reading paths or validated uniformly | CLI test/output review | No silently ignored flag | Reading and `interaction_delta` claims reject explicit flag; direction/`lift_delta` supported; `shuffle_draws_is_rejected_for_reading_claims` passes | Pass | OpenCode sequential self-check | 2026-12-23 | Probe explicit flag exits 1 |
| V15 | P5 — docs/contracts | `typed-claims.md`, `claim-contract.md`, evaluator/report docs match behavior | `qr-governance check --all`; doc diff | Current, accurate, no stale claims | `typed-claims.md`, `claim-contract.md`, methodology, advisory and validation report updated; `check --all` ok | Pass | OpenCode sequential self-check | 2026-12-23 | No stale fixed-block claims |
| V16 | P5 — evidence advisory | Impact on historical evidence recorded append-only; no claim/baseline rewrite | Advisory file if needed; registry diff | Advisory present if applicable; registry/baselines unchanged | Advisory added and `INVALIDATIONS.md` row appended; registry claims/baselines unchanged | Pass | OpenCode sequential self-check | 2026-12-23 | No baseline status edit |
| V17 | P5 — changelog/AI log | Unreleased changelog entry or no-entry reason; AI transparency log updated | `CHANGELOG.md`, AI log | Accurate entry/reason; log complete | Unreleased Fixed entry added; AI log updated with implementation and sequential validator passes | Pass | OpenCode sequential self-check | 2026-12-23 | Append-only log |
| V18 | P6 — Quant Validator | Independent reproduction record covers all seven findings and synthetic matrix | Quant Validator validation report | Present; all findings mapped; independence/sequential limitation disclosed | `docs/reports/2026-12-23/evaluator-statistical-validity-validation.md` present; sequential same-agent; independence limitation disclosed | Pass | OpenCode sequential self-check | 2026-12-23 | Not independent |
| V19 | P6 — gate | Targeted/workspace tests, fmt, clippy, rustdoc, `tools/gate.sh`, `check --all` pass | Commands listed in §8 | All pass; no test weakening/skips | `tools/gate.sh` -> `gate passed: full`; `qr-governance check --all` -> `governance check ok`; model_claim 58, model_prediction 23, governance lib 461 passed; fmt/clippy/rustdoc clean; web 364 tests passed | Pass | OpenCode sequential self-check | 2026-12-23 | Sequential same-agent; not independent |
| V20 | P6-P7 — review/merge | PR reviewed, merged after human authorization; findings `Fixed`; verifier checks closure | PR, audit table, verification record | Merged authoritatively; findings `Fixed`/`Verified`; no unrelated diff | PR #1830 merged to `main` at `4553223f` after remote CI passed (`plan_and_check`, `rust`, `Gate`, `sync`); human instruction `aproved proceeed` accepted and authorized merge; sequential same-agent verifier pass reran merged-main `model_claim` 58, `model_prediction` 23, governance lib 461, probe verdict `fail` (`replication=1 < 2`), and `qr-governance check --all` ok; audit findings `Verified` | Pass | Human acceptance; OpenCode sequential same-agent verifier | 2026-12-23 | Sequential verifier pass, not independent |
| V21 | P7 — cleanup | Worktree and local/remote task branches removed after acceptance; plan `Verified` | `qr-governance worktree check`; `git worktree list`; `git branch -a` | Clean; plan Verified | Generated blockers (`apps/web/dist`, `apps/web/node_modules`, `crates/quantrule-app/target`) removed; `qr-governance worktree check` reported `status: clean`, empty blockers/local_data, no containers; local/remote task branch `docs/assess-2026-12-23-01` deleted and task worktree removed; closure branch cleanup completed after closure merge; plan `Verified` | Pass | OpenCode sequential same-agent verifier | 2026-12-23 | Cleanup completed before final closure report |
Every row V01-V21 is `Pass` with sequential same-agent evidence, remote CI and
human authorization recorded for PR #1830, and cleanup completed. The
Improvement Verifier closure and cleanup passes were sequential same-agent
passes, not independent-agent verification; the plan is `Verified`.
