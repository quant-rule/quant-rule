# RVOL Evaluator v2 Correctness Remediation

- Date: 2026-12-16 (UTC)
- Status: Verified
- Approved: Human, 2026-12-16 (UTC)
- Verified: Sequential same-agent Improvement Verifier pass, 2026-12-17 (UTC); PR #1702 merged at `9492e944`; not independent external review
- P1 addendum: [`docs/governance/2026-12-16/rvol-evaluator-v2-methodology.md`](../../governance/2026-12-16/rvol-evaluator-v2-methodology.md) (`Approved`, human 2026-12-16)
- Claim type: Behaviour Claim
- Issue: none assigned; descriptive branch slug `rvol-evaluator-remediation`
- AI log: [`docs/ai-transparency-log/2026-12-16/rvol-evaluator-remediation.md`](../../ai-transparency-log/2026-12-16/rvol-evaluator-remediation.md)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) + [Execution Plan](../../workflows/execution-plan.md)
- Source audit: [`docs/audits/2026-12-16/rvol-evaluator-audit.md`](../../audits/2026-12-16/rvol-evaluator-audit.md) (findings `AUD-2026-12-16-01..09`)
- Source diagnosis: `ASSESS-2026-12-16-01` (`docs/assessments/2026-12-16/diagnosis/ASSESS-2026-12-16-01.md`)
- Baseline: `247bb42cce3621af45127334209c069587804fb2` on `main`; builds on audit record commit `608584d0` on `docs/rvol-evaluator-audit`

## 1. Intent

Make the RVOL characterization evaluator capable of distinguishing genuine
association from persistence and sampling artefacts by repairing the defects
confirmed in `AUD-2026-12-16-01..09`. The result is a new evaluator version
with a valid null, justified dependence-aware uncertainty, charter-complete
per-instrument-year gates and power, full five-group Experiment A evaluation,
pair-aware temporal identities, timestamp-aware horizons, cohort enforcement,
and fail-closed variance/count handling.

This is evaluator correctness and statistical-methodology work. It does not add
indicators or events, change model readings, accept a baseline, upgrade a claim,
open `model_confirmation`, or start an absorption or strategy experiment.

## 2. Current state

- Main baseline `247bb42c` is the frozen tree inspected by the audit. The audit
  document is committed on `docs/rvol-evaluator-audit` at `608584d0` as
  `Draft` with nine `Open` findings.
- The existing evaluator (`crates/quantrule-governance/src/improvement/model_characterization*`)
  passes 23 focused tests, including tests that codify two defects: the
  invariant-contrast randomization test expects `p == 1.0`, and the matched-pair
  extractor test asserts equal event/control bar and block identity.
- The frozen RVOL development evidence reports 12 `fail`, 14 `underpowered`,
  and 0 `pass`; B-RANGE was evaluated and retired with 2,549 matched pairs
  pooled across 14 admissible instrument-years although the charter requires
  2,800 (200 per cell). The `no_edge` closeout remains a historical programme
  decision; no accepted baseline used these evaluator verdicts.
- The approved charter itself defines the invalid labelled block-resampling
  randomization null in §6 item 4, so the methodology contract must be revised
  as well as the code.
- No implementation, protocol, claim, registry, or historical-evidence change
  has been made for the remediation findings; this is a `Proposed` plan.

## 3. Scope

Included:

- `AUD-2026-12-16-01`: replace the invalid randomization null with a defined,
  calibrated null appropriate to each design.
- `AUD-2026-12-16-02`: replace or justify the overlapping-block dependence
  treatment; use a dependence-aware estimator with sensitivity and all-offset
  non-overlap reporting.
- `AUD-2026-12-16-03`: enforce per-instrument-year preflight and design-correct
  power/MDE before outcomes; revise claim dispositions only through the owning
  research record, not in code.
- `AUD-2026-12-16-04`: retain all five Experiment A groups and implement the
  pre-registered monotonicity criterion.
- `AUD-2026-12-16-05`: preserve event and control time identity and use a
  pair-aware dependence treatment.
- `AUD-2026-12-16-06`: enforce timestamp monotonicity/cadence and gap purging;
  make the 15m 20-hour horizon elapsed-time aware.
- `AUD-2026-12-16-07`: fail closed when a contributing stratum has one cluster.
- `AUD-2026-12-16-08`: parse and enforce the frozen admissible-year,
  excluded-instrument, and cohort rules.
- `AUD-2026-12-16-09`: count non-overlapping windows in pair/window units for
  matched cells.
- A new evaluator version and protocol/result schema, with the old version
  retained for reproducing frozen evidence.
- Regression tests, synthetic statistical-calibration tests, contract/docs,
  append-only RVOL methodology advisory, Quant Validator reproduction record,
  changelog, and AI log.

Excluded:

- New indicators, model formula/edition changes, threshold search, new
  protocol/candidate, RVOL reanalysis, or any claim acceptance/retirement change.
- Opening `model_confirmation` (2023), adding data, or changing the data
  admission rules.
- Absorption, volume-climax, strategy, portfolio, or execution research.
- Changes to the accepted baseline `MODEL-2026-12-15-01` or
  `model:price-core@2026-12-13`.
- New dependencies, destructive data migration, or live signal-path changes.

## 4. Assumptions and uncertainty

- The nine findings are accepted as confirmed for this plan based on the audit's
  code, contract, test, and recorded-output evidence. The exact statistical
  method for the null and dependence estimator is not yet approved; it must be
  frozen in P1 before implementation.
- No new Rust dependency is expected. Any proposed dependency stops for human
  approval.
- The local development bundles are not in the repository; verification uses
  synthetic fixtures and recorded-output/count fixtures. A rerun on real data is
  a separate research action under a new protocol.
- A valid randomization test requires a design-specific exchangeability
  argument. If no sound null can be specified for a design, the contract must
  omit that gate rather than use a bootstrap as a p-value; that is a methodology
  decision requiring human approval.
- Historical evidence must not be rewritten. Any advisory is append-only and
  does not convert failed or underpowered cells into passes.
- No issue number is assigned; the approved plan and branch slug track the work
  unless the human creates fix issues/sub-issues.

## 5. Decisions

| ID | Decision | Options and consequence | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Evaluator versioning and v1 retention | A: add a new `quantrule.model-characterization/v2` evaluator/protocol/result schema and retain v1 for reproducing frozen evidence; B: change v1 in place with version markers; C: archive v1 externally and replace the module | A; v1 historical inputs/outputs and 26-cell artifacts stay unchanged | Proposed |
| D2 | Randomization null | A: design-specific true permutation/sign-flip null calibrated on synthetic nulls/alternatives; B: justified block-permutation null with block-length sensitivity; C: remove randomization from the pass gate with a contract amendment | A, with the exact null and exchangeability rule frozen by Quant Researcher in P1 | Proposed |
| D3 | Dependence and uncertainty estimator | A: dependence-aware HAC or moving-block estimator with justified bandwidth/block length, sensitivity, and all fixed-offset non-overlap reporting; B: retain block clusters with a non-overlapping/padded construction; C: make pre-registered non-overlap sampling primary | A; exact estimator, bandwidth/block length, and calibration criteria are fixed in P1 | Proposed |
| D4 | Preflight and power/MDE | A: per-instrument-year minima stop any failing cell before outcomes; MDE uses limiting-stratum group/pair counts, pre-outcome variance source, and dependence adjustment; B: pooled counts descriptive only under a pre-registered hierarchical model; C: separate per-stratum claims with corrected alpha | A; no pooled rescue | Proposed |
| D5 | Experiment A five-group rule | A: retain all five groups and require the pre-registered monotonicity criterion alongside high–low; B: explicitly redefine A as extreme-group only with human protocol amendment; C: pre-registered trend statistic over all five groups | A; exact monotonicity statistic/criterion frozen in P1 | Proposed |
| D6 | Matched-pair temporal identity | A: retain event and control bar/timestamp/block and use a pair-aware dependence rule; B: restrict matching to one temporal block; C: use an unpaired time-controlled design | A, with the pair-aware estimator and cluster rule specified in P1 | Proposed |
| D7 | Timestamp/gap horizon rule | A: require unique monotonic timestamps, exact cadence, elapsed-time horizon, and fail-closed gap purge; B: elapsed endpoint only when all exact-cadence bars exist, otherwise purge; C: reject a whole bundle on any requested-window gap | A; wire the existing purge concept into the v2 extractor and report purges | Proposed |
| D8 | Protocol cohort enforcement | A: parse admissible years, excluded instruments, and cohort rules from the protocol; also require a frozen cohort manifest of exact bundle slices; B: manifest only; C: upstream attestation only | A; reject out-of-cohort data before extraction/preflight | Proposed |
| D9 | Fail-closed variance and count units | A: return no contrast if any contributing stratum has J <= 1 and count one non-overlap window per matched pair; B: approved singleton variance policy and separate pair/window thresholds; C: rely on preflight only | A; fail closed rather than silently omit variance | Proposed |
| D10 | Historical RVOL evidence handling | A: preserve all original artifacts, add an append-only methodology advisory, and change no claim status or baseline in this plan; B: regenerate old results; C: leave old results without qualification | A; later claim/status decisions belong to the owning model-research workflow with the human | Proposed |

## 6. Acceptance criteria

- [ ] The v2 evaluator/protocol/result schema is distinct from v1; v1 and the frozen 26-cell artifacts remain unchanged and reproducible.
- [ ] P1 methodology addendum fixes the null, estimator/bandwidth, variance/power source, monotonicity criterion, pair-aware dependence, timestamp/gap rule, and cohort rule before implementation.
- [ ] `AUD-2026-12-16-01`: synthetic null/alternative calibration tests verify the new randomization procedure; no test expects `p == 1.0` for an invariant positive effect.
- [ ] `AUD-2026-12-16-02`: dependence-aware inference is demonstrated on synthetic overlapping-window data with sensitivity over bandwidth/block length and all fixed non-overlap offsets reported.
- [ ] `AUD-2026-12-16-03`: any failing instrument-year stratum stops the cell as `underpowered` before outcome fields; power/MDE uses correct pair/group counts, variance source, and dependence adjustment.
- [ ] `AUD-2026-12-16-04`: all five A groups are retained and a non-monotone extreme contrast fails the monotonicity gate.
- [ ] `AUD-2026-12-16-05`: matched pairs retain both event and control time identities and the estimator uses the approved pair-aware dependence rule.
- [ ] `AUD-2026-12-16-06`: non-monotonic/duplicate/wrong-cadence timestamps fail closed; a recorded gap excludes a crossing window; 20-hour 15m horizon is elapsed-time aware.
- [ ] `AUD-2026-12-16-07`: a mixed singleton-stratum fixture returns no contrast; no stratum is silently omitted from variance.
- [ ] `AUD-2026-12-16-08`: excluded instrument or inadmissible year fails before preflight/preflight output; the 14 approved slices pass cohort validation.
- [ ] `AUD-2026-12-16-09`: a paired fixture reports one non-overlap window per selected pair position, with threshold tests at 49 and 50.
- [ ] Append-only RVOL methodology advisory is recorded; no accepted baseline, claim, registry, or frozen report is rewritten; no 2023 validation access is opened.
- [ ] Targeted tests, synthetic calibration suite, workspace tests, fmt, clippy, rustdoc, `tools/gate.sh`, and `qr-governance check --all` pass; Quant Validator record and independent code/methodology review are present.
- [ ] Audit findings move `Open -> Triaged -> Planned -> Fixed -> Verified` under the workflow; PR merged, worktree/branches cleaned after acceptance, changelog and AI log updated.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Gate |
|---|---|---|---|---|---|
| P1 | Write v2 statistical-methodology addendum and versioning design; freeze D1-D10 specifics (null, estimator, bandwidth, variance, monotonicity, pair dependence, gap/cohort rules) | Quant Researcher + Quant Validator | Audit published, plan approved | `docs/governance/2026-12-16/rvol-evaluator-v2-methodology.md`; plan decisions | Human approval of methodology addendum before P2 implementation; Quant Validator methodology review |
| P2 | v2 observation/pair schema and extraction: five A groups, event/control identities, timestamp/gap enforcement, cohort validation, non-overlap window units (AUD-04, 05, 06, 08, 09) | Quant Developer + Test Engineer | P1 | `crates/quantrule-governance/src/improvement/model_characterization*`, new v2 modules, protocol parser, fixtures/tests | Fail-before/pass-after fixtures; targeted tests |
| P3 | v2 inference: valid null, dependence-aware SE/LCB/bootstrap/shuffle, sensitivity outputs, singleton fail-closed (AUD-01, 02, 07) | Quant Developer + Test Engineer | P1, P2 | `model_characterization*` v2 inference module, statistical fixtures, runner method metadata | Synthetic calibration/coverage tests; Quant Validator review |
| P4 | v2 preflight/power and Experiment A gate; integrate all findings in v2 runner/output (AUD-03, 04) | Quant Developer + Test Engineer | P2, P3 | v2 preflight/power/runner modules, result schema, protocol validation, tests | Per-stratum/MDE/A monotonicity fixtures; no pooled rescue; v1 untouched |
| P5 | Full regression + synthetic calibration suite; targeted/workspace tests, fmt/clippy/doc, gate; independent Quant Validator reproduction and code/methodology review | Test Engineer + Quant Validator + Code Reviewer | P2-P4 | Tests/fixtures, validation record under `docs/reports/2026-12-16/` | `tools/gate.sh`, `qr-governance check --all`, review record |
| P6 | Append-only RVOL methodology advisory; update evaluator docs, changelog, AI log; no claim/registry rewrite | Technical Writer + Quant Validator + Orchestrator | P1-P5 | advisory report, `docs/improvement/INVALIDATIONS.md` if linked, evaluator docs, `CHANGELOG.md`, AI log | Doc/checker pass; artifact hashes unchanged; advisory states no claim upgrade |
| P7 | Publish PR, review, merge, mark audit findings `Fixed`; independent Improvement Verifier checks closure and moves to `Verified`; cleanup | Implementer + Code Reviewer + Improvement Verifier + Human | P1-P6, approvals | PR, audit table, plan verification table, worktree/branch cleanup | Green checks; PR merge; independent verification; cleanup check |

Every P2-P4 fix carries a fail-before/pass-after regression test where practical.
Existing tests that assert defective behavior are replaced only with tests of
the approved v2 behavior; no unrelated test is weakened. Any change to live
model readings/events, new dependency, new protocol/candidate run, or new data
access stops the plan.

## 8. Verification

Expected commands after approval (use the implementation worktree's own target
directory; do not share Cargo targets across worktrees):

- `cargo test -p quantrule-governance improvement::model_characterization`
  and focused v2 module tests for extraction, inference, gates, cohort, and
  record formats.
- `cargo test --workspace --no-fail-fast`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo fmt --all -- --check`, and
  `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`.
- `tools/gate.sh` and `qr-governance check --all`.
- Artifact-preservation check: hashes of the frozen 26-cell RVOL development
  report/JSON and closeout are unchanged from the pre-remediation baseline.
- Quant Validator reproduction record covering synthetic null calibration,
  overlapping-window coverage, per-stratum gate behavior, five-group
  monotonicity, timestamp/gap fixtures, cohort rejection, singleton failure,
  and pair/window counts.

Limitations: the plan verifies evaluator correctness and statistical calibration,
not profitability or the existence of an RVOL edge. It does not rerun the old
RVOL protocol or open validation data. A future model-research charter requires
separate human approval after verification.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P1 / methodology addendum | Null, dependence estimator, bandwidth/variance, monotonicity, pair dependence, timestamp/gap, and cohort rules are frozen and approved | Human approval + Quant Validator review of `rvol-evaluator-v2-methodology.md` | Approved before code | Human approved 2026-12-16; sequential Quant Validator pass recorded | Pass | Human + sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V02 | P0 / decisions | D1-D10 approved and audit findings linked for remediation | Plan approval + audit links | Approved; findings `Triaged`/`Planned` | Plan approved by Human 2026-12-16; D1-D10 recorded; findings progressed `Triaged`/`Planned` to `Verified` after PR #1702 | Pass | Human + sequential Improvement Verifier (same-agent) | 2026-12-17 | Not independent external review |
| V03 | P2 / D1 versioning | v2 schema/evaluator exists; v1 frozen artifacts remain byte-identical | `git diff` on frozen reports/JSON; schema tests | v1 unchanged; v2 isolated | V2 protocol/extraction/inference/runner modules use separate `quantrule.model-characterization/v2` and `.../result/v2` schemas; v1 source/tests unchanged (23 v1 tests pass); frozen reports untouched | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V04 | P2 / AUD-04 | Five A groups retained and monotonicity gate rejects non-monotone extreme contrast | Fixture test + extraction output | All five groups reported; non-monotone fails | Extraction retains all five group ordinals; `five_group_gate_rejects_non_monotone_pooled_means` passes and result reports pooled/per-stratum means, adjacent differences and gate | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V05 | P2 / AUD-05 | Event and control bar/timestamp/block identities retained and pair-aware rule applied | Extractor + inference fixture | Both identities preserved; expected pair-aware SE | Separate event/control bars, timestamps, window ends, values and deterministic pair ID retained; `inference_uses_both_event_and_control_calendar_times` passes | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V06 | P2 / AUD-06 | Timestamp cadence/gap and elapsed-time horizon enforced | Gap, non-monotonic, duplicate, and exact-cadence fixtures | Gap-crossing entries purged; invalid timestamps error | Strict timestamp/bar monotonicity, phase, exact cadence and full-window check; 15m gap fixture purges 120 crossing/incomplete entries and keeps 80 valid; loader rejects invalid timestamps | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V07 | P2 / AUD-08 | Admissible-year/excluded-instrument/cohort rules enforced before extraction | Cohort fixtures including `GOOGLUSUSD` and disallowed year | Out-of-cohort rejected; 14 approved slices pass | Protocol cohort strata/admissible years/exclusions and manifest validation enforced; fixtures reject `GOOGLUSUSD`, undeclared year and extra manifest slice before extraction | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V08 | P2 / AUD-09 | Non-overlap count uses one window per matched pair | Paired fixture and 49/50 threshold tests | Count is pair positions, not rows | `non_overlapping_pair_count` counts one key per pair; `matched_non_overlap_threshold_is_counted_in_pairs` fails 49 pair windows and passes 50 | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V09 | P3 / AUD-01 | Valid randomization null calibrated against synthetic null/alternative | Calibration tests + Quant Validator record | Rejection near alpha under null; strong effect rejects; no `p == 1` invariant test | Block wild sign-flip null rejects constant positive effect (p<0.05) and null calibration gives 16/300 iid and 15/300 block at alpha 0.05; deterministic | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V10 | P3 / AUD-02 | Dependence-aware estimator, sensitivity, and all-offset reporting | Synthetic overlapping-series coverage + sensitivity output | Coverage/calibration acceptable; all offsets reported | HAC/bootstrap coverage 0.943 each (nominal 95%); 3 scales and all offsets emitted; Bartlett formula fixture and deterministic controls pass | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V11 | P3 / AUD-07 | Singleton-stratum input fails closed | Mixed singleton/multi-cluster fixture | No contrast returned; no silent omission | `SeriesSet::from_extracted` returns explicit error for a stratum with one observation time (`inference_fails_closed_on_singleton_stratum` passes) | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V12 | P4 / AUD-03 | Per-stratum preflight/power stops any failing cell before outcomes | B-RANGE-like count fixture + MDE fixture | `underpowered`; no effect fields; pair/group counts used | Declared strata each gated; `preflight_per_stratum_cannot_be_rescued_by_other_strata` yields `underpowered`/no effect; `matched_mde_uses_pair_count_and_frozen_variance` matches formula | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V13 | P4 / integration | v2 runner reports per-stratum counts, sensitivity, controls, and verdicts without changing v1 | CLI fixture + result schema test | v2 result complete; v1 output unaffected | `model-characterization-v2` writes `characterization-v2.json` with per-stratum preflight/power, 3 HAC/bootstrap/randomization scales, all offsets, five-group report, criteria and verdict; CLI test passes and no v1 output path exists | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V14 | P5 / tests+calibration | Targeted and synthetic calibration suite pass deterministically | `cargo test -p quantrule-governance improvement::model_characterization` + new v2 tests | All tests pass; same seed/input same output | 43 tests pass (23 v1 + 20 v2); calibration tests pass with fixed seeds (16/300, 15/300 null; 0.943/0.943 coverage) | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V15 | P5 / quality gate | Workspace fmt, clippy, tests, rustdoc, and governance pass | `tools/gate.sh`; `qr-governance check --all` | Clean pass | `tools/gate.sh` passed full (workspace fmt/clippy/tests/doc, checkers, Bun 335 tests/build); `qr-governance check --all` ok | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V16 | P5 / Quant Validator | Independent reproduction/methodology review record present | Validation report link in plan/AI log | Present; covers all findings; independence limit disclosed if sequential | [`rvol-evaluator-v2-validation.md`](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) present; all findings mapped; sequential same-agent limitation disclosed | Pass | Sequential Quant Validator (same-agent) | 2026-12-16 | Not independent external review |
| V17 | P6 / evidence advisory | Append-only advisory records invalid controls/unmet gates; no claim or baseline upgraded; frozen artifacts unchanged | Advisory file + artifact hashes + registry diff | Advisory present; no claim upgrades; hashes same | Advisory `docs/reports/2026-12-17/rvol-characterization-methodology-advisory.md` added and linked in `docs/improvement/INVALIDATIONS.md` and `docs/improvement/programmes.md`; frozen RVOL reports/JSON/closeout and registry unchanged (`git diff 247bb42c -- ...` empty) | Pass | Sequential Quant Validator (same-agent) | 2026-12-17 | Not independent external review |
| V18 | P6 / docs+records | Evaluator docs, changelog, and AI log match implemented behavior | `qr-governance check --all`; file review | Current and linked | V2 contract `docs/config/2026-12-17/rvol-evaluator-v2.md` added; v1 contract marked historical; changelog and AI log updated; `qr-governance check --all` ok | Pass | Sequential Quant Validator (same-agent) | 2026-12-17 | Not independent external review |
| V19 | P7 / review | Code and methodology review complete before merge | Reviewer record in validation report/PR | No unresolved Critical/Major review finding | PR #1702 checks green (plan_and_check, sync, rust, Gate); review record in validation report; sequential same-agent review disclosed | Pass | Sequential Quant Validator (same-agent) | 2026-12-17 | Not independent external review |
| V20 | P7 / closure | PR merged; findings Fixed/Verified; verifier checks closure; worktree/branches clean | PR, audit table, `qr-governance worktree check`, `git worktree list`, `git branch -a` | Merged; Verified; cleanup complete | PR #1702 merged at `9492e944`; merged-tree verifier: 43 tests pass, check --all ok, frozen artifact diff 0; audit findings Verified; plan Verified; source worktrees/branches cleaned, closure worktree/branch removed after closure PR merge | Pass | Sequential Improvement Verifier (same-agent) | 2026-12-17 | Not independent external review |

## 9. Traceability

| Finding | Phase(s) | Issue/sub-issue | PR | Verification rows |
|---|---|---|---|---|
| AUD-2026-12-16-01 | P1, P3, P5 | none (plan-tracked) | TBD | V01, V09, V14, V16, V20 |
| AUD-2026-12-16-02 | P1, P3, P5 | none (plan-tracked) | TBD | V01, V10, V16, V20 |
| AUD-2026-12-16-03 | P1, P4, P5 | none (plan-tracked) | TBD | V01, V12, V16, V20 |
| AUD-2026-12-16-04 | P1, P2, P4 | none (plan-tracked) | TBD | V04, V13, V16, V20 |
| AUD-2026-12-16-05 | P1, P2, P3 | none (plan-tracked) | TBD | V05, V10, V16, V20 |
| AUD-2026-12-16-06 | P1, P2 | none (plan-tracked) | TBD | V06, V16, V20 |
| AUD-2026-12-16-07 | P1, P3 | none (plan-tracked) | TBD | V11, V16, V20 |
| AUD-2026-12-16-08 | P1, P2 | none (plan-tracked) | TBD | V07, V16, V20 |
| AUD-2026-12-16-09 | P1, P2 | none (plan-tracked) | TBD | V08, V16, V20 |

## 10. Risks and recovery

- **Methodology changes verdicts:** a valid null, dependence estimator, or
  per-stratum gate can change old decisions. Control: preserve v1 and frozen
  artifacts, freeze v2 methods before outcomes, add synthetic calibration, and
  record an append-only advisory. Any new research rerun needs a new human-
  approved protocol.
- **Statistical method uncertainty:** a wrong HAC/block/permutation choice could
  replace one invalid test with another. Control: P1 must state the
  exchangeability/coverage justification and all sensitivity checks; Quant
  Validator independently reviews before code; if no sound null exists, remove
  that gate by explicit human contract decision rather than inventing one.
- **Scope creep:** fixing the evaluator could drift into new RVOL hypotheses,
  absorption research, or data access. Control: exclusions above; those need a
  separate charter and human approval.
- **Existing evidence confusion:** old reports could be mistaken for v2-normalized
  results. Control: append-only advisory and explicit advisory labels on any
  references; no historical report/JSON edits.
- **Performance/complexity:** HAC/moving-block bootstrap and calibration suites
  could increase runtime or require new dependencies. Control: benchmark the
  evaluator if affected; any new crate stops for approval.
- **Environment and branch stacking:** the plan builds on the unmerged audit
  branch; audit and plan worktrees must not share Cargo targets. Merge the audit
  record before or with the plan delivery as the human directs, and run
  `qr-governance worktree check` before cleanup.

## 11. Stop conditions

- P1 methodology addendum is not approved, or a requested method changes the
  approved charter/scope or adds a new claim/candidate.
- A fix changes live model readings/events, the accepted baseline, claim status,
  data admission, or requires a new dependency/schema migration outside the plan.
- Any request to open `model_confirmation` (2023), rerun old claims as
  confirmation, or start absorption/strategy research before evaluator v2 is
  verified.
- A verification row fails and the correction would expand scope; leave it
  visible rather than weakening tests or silently changing criteria.
- A required review or Quant Validator record cannot be produced independently;
  disclose the limitation and stop for human direction rather than claiming
  independent verification.
