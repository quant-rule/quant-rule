# Evaluator Correctness Remediation for ASSESS-2026-12-14-01

- Date: 2026-12-15 (UTC)
- Status: Proposed
- Approved: pending human approval
- Claim type: Behaviour Claim
- Issue: none assigned; descriptive branch slug `assess-2026-12-14-01-evaluator-remediation`
- AI log: [`docs/ai-transparency-log/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md`](../../ai-transparency-log/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) + [Execution Plan](../../workflows/execution-plan.md)
- Source audit: [`docs/audits/2026-12-15/expert-assessment-evaluator-audit.md`](../../audits/2026-12-15/expert-assessment-evaluator-audit.md)
- Source diagnosis: [`ASSESS-2026-12-14-01`](../../assessments/diagnosis/ASSESS-2026-12-14-01.md)
- Baseline: `f3899c12` on `main`

## 1. Intent

Repair the typed-claim and model-prediction evaluators so their metrics,
partition handling, statistical inference, replication accounting, and event
voting match their contracts, before any further alpha experiment. The expert
diagnosis identified nine evaluator correctness findings; all nine were verified
read-only against the baseline and are recorded in the source audit as
`AUD-2026-12-15-01` through `AUD-2026-12-15-09`.

The outcome is a trustworthy research evaluator: a wrong metric, missing
timestamp, unknown claim metric, wrong contrast interval, incomplete risk
calibration, overstated replication, correlated vote, or gapped series fails or
is reported explicitly instead of silently producing a misleading verdict.

This is program/evaluator correctness work, not a trading hypothesis. It does
not add indicators, change market readings/events, accept a baseline, or claim
an edge.

## 2. Current state

- Baseline `f3899c12` is green on the fast gate and `main` is clean.
- `AUD-2026-12-15-01..09` are `Triaged` in the published audit; the findings
  are confirmed by code evidence in the audit document.
- Existing evaluator tests cover happy paths, determinism, zero ATR, and basic
  event/context dispatch, but do not cover the nine defects (`model_claim/tests.rs`,
  `model_prediction/tests.rs`).
- The source diagnosis also recommends broader research-program changes
  (acceptance-level redesign, strategy-first diagnostics, broader universe,
  realistic execution, strategy/portfolio validation). Those are out of scope
  for this correctness plan and remain human triage decisions.
- No code, test, issue, or PR has been changed for these findings yet; this is
  a `Proposed` plan.

## 3. Scope

Included:

- `AUD-2026-12-15-01`: separate, defined MFE/MAE outcome formulas and contract.
- `AUD-2026-12-15-02`: independent drawdown and tail-loss definitions/formulas.
- `AUD-2026-12-15-03`: fail-closed split validation for missing timestamps in
  both evaluators.
- `AUD-2026-12-15-04`: hard error for unknown/unsupported claim metrics with an
  explicit metric dispatch/validation table.
- `AUD-2026-12-15-05`: contrast-specific confidence bounds for magnitude
  high-versus-low and event-versus-baseline effects, respecting cluster
  dependence.
- `AUD-2026-12-15-06`: complete risk calibration/discrimination contract and
  verdict, including `target_coverage`, clustered inference, and stability.
- `AUD-2026-12-15-07`: instrument identity and independent-instrument
  replication separated from year/regime stability.
- `AUD-2026-12-15-08`: family/group-level vote deduplication with deterministic
  same-group conflict handling.
- `AUD-2026-12-15-09`: continuous timestamp and bar-sequence validation and an
  explicit gap policy in both evaluators.
- Regression tests (fail-before/pass-after where practical), contract/doc
  updates (`docs/model/2026-12-14/typed-claims.md`, model-spec docs where the
  vote contract changes), invalidation/advisory records for affected evidence,
  changelog, AI log, and Quant Validator record.

Excluded:

- New indicators/events, new data, new strategy or portfolio experiments, or
  any accepted model baseline/edge claim.
- Implementing the expert's broader research-program redesign (three acceptance
  levels, strategy-first RVOL study, universe expansion, execution model,
  strategy/portfolio validation stages) in this plan.
- The expert's additional model implementation concerns outside the evaluator
  scope (volume-profile proxy, RVOL denominator, volatility-asymmetry
  interpretation, overnight asymmetry, opening-range fade/sweep semantics);
  these need separate Model Change/Research triage.
- Allowlist changes, dependencies, or changes to the published v2.1.1 release.

## 4. Assumptions and uncertainty

- Status is computed from recorded bundles; fixing the evaluator must not
  change the live model's published readings, events, or signal path. The vote
  grouping change in `crates/quantrule-model/src/spec/v2.rs` changes
  model-spec prediction/evaluation behavior, not the product model event
  publication; Quant Researcher/Developer/Validator still own it because it is
  in the model crate and changes research predictions.
- The exact metric definitions (MFE/MAE side convention, drawdown/tail-loss
  formulas, `target_coverage` meaning, vote group/conflict rule, and gap policy)
  are contract decisions; the recommendations below are proposals pending human
  and Quant roles approval. Implementation must not proceed until those
  decisions are recorded.
- Existing typed-claim pilot results may change under corrected formulas and
  inference. Historical reports are evidence and should receive a dated
  invalidation/advisory rather than silent edits; a re-run is a separate
  pre-registered research action.
- No new Rust dependency is expected. The contrast estimator can be built from
  existing deterministic `stats.rs`/`Random` primitives; if a new dependency is
  proposed, stop for approval.
- Full gate and CI remain required; the vote grouping and evaluator behavior
  changes require Quant Validator reproduction evidence.

## 5. Decisions

| ID | Decision | Options and consequence | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Outcome formulas for MFE/MAE and drawdown/tail-loss | A: explicit directional MFE/MAE and peak-to-trough drawdown + defined tail loss; B: rename current shared metrics as neutral adverse/excursion metrics; C: remove the ambiguous metrics | A, with formulas frozen in `typed-claims.md`; Quant Researcher owns exact long/short convention | Pending human + Quant Researcher |
| D2 | Split/continuity failure behavior | A: fail closed on missing timestamp and reject non-continuous bars/timestamps at load (gap-spanning outcome excluded or bundle rejected per policy); B: allow gaps only with explicit gap metadata/purge count; C: document gaps unsupported without evaluator checks | A for strict controlled bundles; use B only if legitimate exchange gaps must be supported. Missing timestamp is always fail closed | Pending human approval |
| D3 | Contrast uncertainty method | A: cluster-robust influence-function SE for high-low and conditional-baseline contrasts; B: deterministic seeded cluster bootstrap; C: suppress affected LCBs | A, cross-checked with B in tests; report method name in output | Pending Quant Validator |
| D4 | Risk calibration contract | A: implement full coverage/discrimination/stability verdict after defining `target_coverage`; B: descriptive-only risk report until contract complete; C: remove risk claims | A after Quant Researcher writes `target_coverage` semantics; B is interim if contract definition is unresolved | Pending human + Quant Researcher |
| D5 | Correlated-vote grouping | A: explicit registry/spec vote groups/families, one vote per `(bar, group)` with deterministic conflict rule; B: explicit dependency matrix; C: reject vote specs with more than one event per family | A using registered event family metadata as default where valid, with Quant Researcher-approved mapping and conflict rule; C interim guard | Pending human + Quant Researcher + Quant Validator |
| D6 | Affected evidence handling | A: add dated invalidation/advisory record and re-preregister any rerun after fixes; B: silently regenerate old report; C: leave old results unqualified | A; historical report/diagnosis are not rewritten; `docs/improvement/INVALIDATIONS.md` or dated report addendum records the impact | Pending human approval |

## 6. Acceptance criteria

- [ ] Each of `AUD-2026-12-15-01..09` has an explicit code fix and a fail-before/pass-after regression test, or a written reason why fail-before is impossible.
- [ ] MFE and MAE, drawdown and tail loss, are distinct measured quantities under the approved contract formulas; no shared catch-all formula remains.
- [ ] Missing timestamps can never enter a split-restricted evaluation; timestamp/bar continuity and gap policy are enforced in both `model_claim` and `model_prediction`.
- [ ] Unknown claim metrics fail with a named error and produce no verdict.
- [ ] Magnitude/event confidence bounds use the contrast-specific cluster-robust uncertainty; tests prove the old full-sample SE path is gone.
- [ ] Risk claim verdicts enforce every declared calibration key, including `target_coverage`; risk output carries coverage, discrimination, stability, and clustered uncertainty.
- [ ] Instrument replication counts distinct instruments; year and regime stability are reported separately and never counted as independent instruments.
- [ ] Correlated event codes in one vote group contribute at most one grouped vote per bar; conflict handling is deterministic and tested for Vote/Direction prediction kinds.
- [ ] Contract/docs, changelog, AI log, and a Quant Validator record are updated; no existing published evidence is silently rewritten.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast`, rustdoc, and `tools/gate.sh` pass; audit findings move to `Fixed` after merge and `Verified` after independent verifier pass.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Gate |
|---|---|---|---|---|---|
| P0 | Approve plan and decisions D1-D6; create fix issues/sub-issues and tracker links | Planner + Human | Audit published | `docs/audits/2026-12-15/expert-assessment-evaluator-audit.md`, this plan | Human approval; findings move `Triaged` -> `Planned` |
| P1 | Freeze outcome metric contract and fix finding 01/02 | Quant Researcher + Quant Developer + Test Engineer | P0, D1 | `crates/quantrule-governance/src/improvement/model_claim.rs`, `model_claim/tests.rs`, `docs/model/2026-12-14/typed-claims.md`, related docs/fixtures | Regression tests; Quant Validator sign-off |
| P2 | Fail-closed split validation and continuous timestamp/bar checks for findings 03/09 | Quant Developer + Test Engineer | P0, D2 | `model_claim.rs`, `model_prediction.rs`, `model_prediction/eval_body.inc`, `model_claim/tests.rs`, `model_prediction/tests.rs`, bundle schema docs if required | Negative fixtures; Quant Validator sign-off |
| P3 | Metric dispatch/error and contrast confidence bounds for findings 04/05 | Quant Developer + Test Engineer | P0, D3 | `model_claim.rs`, `model_claim/stats.rs`, `model_claim/tests.rs`, output docs | Fail-before metric/interval tests; Quant Validator sign-off |
| P4 | Risk calibration contract and verdict for finding 06 | Quant Researcher + Quant Developer + Quant Validator | P0, D4 | `model_claim.rs`, `model_claim/stats.rs`, `model_claim/tests.rs`, `checks/validation.rs` if contract requires, `docs/model/2026-12-14/typed-claims.md`, `docs/registry/validation.json` if claims change | Calibration/coverage tests; Quant Validator record |
| P5 | Instrument replication and correlated-vote grouping for findings 07/08 | Quant Researcher + Quant Developer + Quant Validator | P0, D5 | `model_prediction/eval_body.inc`, `model_prediction.rs`, `model_prediction/output.rs`, `model_prediction/tests.rs`, `crates/quantrule-model/src/spec/v2.rs`, tests, possible event family docs/registry | Unit/model tests; Quant Validator record; no live signal change proof |
| P6 | Evidence impact, invalidation/advisory, docs, changelog, AI log | Technical Writer + Quant Validator + Orchestrator | P1-P5, D6 | `docs/improvement/INVALIDATIONS.md` or dated report addendum, `docs/model/2026-12-14/typed-claims.md`, `CHANGELOG.md`, AI log, plan verification table | Audit/document checks; no silent rewrite of published evidence |
| P7 | Full gate, PR, review, merge, cleanup | Implementation + Test Engineer + Code Reviewer + Human | P1-P6 | Branch/PR, plan table, audit finding statuses/links | `tools/gate.sh`; review; cleanup |

Every P1-P5 implementation PR carries a regression test that fails on baseline
`f3899c12` before the fix and passes after it. If any fix changes model/strategy
behavior instead of evaluator-only behavior, stop and route it through the
Model Change workflow with the Quant roles.

## 8. Verification

Expected evidence commands (run on the implementation worktree/branch after
approval; gate uses its own worktree target directory):

- `cargo test -p quantrule-governance improvement::model_claim` and
  `cargo test -p quantrule-governance improvement::model_prediction` — targeted
  regression tests.
- `cargo test -p quantrule-model spec::v2` — vote grouping/validation tests.
- `cargo test --workspace --no-fail-fast`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`.
- `tools/gate.sh` and `qr-governance check --all`.
- Quant Validator reproduction record with baseline-vs-fixed evidence for each
  finding; dated invalidation/advisory if existing pilot evidence changes.

Limitations: this plan verifies evaluator correctness with fixtures and
code-level regressions, not profitability; it does not rerun an alpha
experiment. The existing diagnosis findings remain external expert claims until
the verifier confirms closure.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 | Plan approved and decisions D1-D6 recorded; audit findings move to Planned | Human approval + audit links | Approved |  | Pending |  |  |  |
| V02 | P0 / issue tracking | Fix issues/sub-issues created with one claim type after approval | Project board | Created/linked |  | Pending |  |  |  |
| V03 | P1 / AUD-01 | MFE and MAE are distinct directional quantities | `cargo test -p quantrule-governance improvement::model_claim`; contract review | Distinct positive-path fixture; fail-before test |  | Pending |  |  |  |
| V04 | P1 / AUD-02 | Drawdown and tail loss have independent definitions and values | `cargo test -p quantrule-governance improvement::model_claim`; contract review | Peak-to-trough vs tail fixture; fail-before test |  | Pending |  |  |  |
| V05 | P2 / AUD-03 | Missing timestamps never pass split validation in both evaluators | Regression fixture for `model_claim` and `model_prediction` | Zero eligible entries or explicit error; adjusted entries purged |  | Pending |  |  |  |
| V06 | P2 / AUD-09 | Continuous timestamps/bars and gap policy enforced in both evaluators | Continuity fixtures: duplicate, missing, out-of-order, wrong spacing, gap-spanning outcome | Reject/exclude per D2; continuous fixture passes |  | Pending |  |  |  |
| V07 | P3 / AUD-04 | Unknown metrics hard-error; supported metrics dispatch explicitly | Negative metric fixture + registry metric cross-check | Error names metric; no claim verdict file |  | Pending |  |  |  |
| V08 | P3 / AUD-05 | Magnitude/event LCB uses contrast-specific clustered uncertainty | Analytic fixture + seeded bootstrap cross-check; output method field | Correct contrast SE; old one-sample shortcut absent |  | Pending |  |  |  |
| V09 | P4 / AUD-06 | Risk verdict enforces all declared calibration keys including `target_coverage` | Coverage/rank/ratio/stability fixtures + negative cases | Below coverage fails; full-criteria fixture passes; output fields present |  | Pending |  |  |  |
| V10 | P5 / AUD-07 | Replication counts distinct instruments; year/regime stability separate | Two-year same-instrument fixture + two-instrument fixture | Same instrument counts 1; distinct counts 2; separate fold fields |  | Pending |  |  |  |
| V11 | P5 / AUD-08 | Correlated event codes collapse to one grouped vote; conflict deterministic | `cargo test -p quantrule-model spec::v2` + prediction tests | Same-group events one vote; independent groups separate; deterministic conflict |  | Pending |  |  |  |
| V12 | P1-P5 / contracts | `typed-claims.md` and model-spec/vote contract match implementation | Doc review + `qr-governance check --all` | No stale/missing definition |  | Pending |  |  |  |
| V13 | P6 / evidence impact | Affected evidence has dated invalidation/advisory; no silent rewrite | Read `docs/improvement/INVALIDATIONS.md` or dated addendum | Recorded impact and rerun requirement |  | Pending |  |  |  |
| V14 | P6 / changelog + AI log | Release-unreleased entry and AI transparency log updated | `qr-governance check --checker changelog`; file read | Entry and log present |  | Pending |  |  |  |
| V15 | Verification / tests | Targeted tests and workspace tests pass | `cargo test --workspace --no-fail-fast`; targeted commands | Pass |  | Pending |  |  |  |
| V16 | Verification / lint+fmt | Formatting, clippy, rustdoc clean | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | Clean |  | Pending |  |  |  |
| V17 | Verification / gate | Full gate and governance pass | `tools/gate.sh`; `qr-governance check --all` | Pass |  | Pending |  |  |  |
| V18 | Verification / Quant Validator | Independent Quant Validator record covers D1-D5 findings and baseline-vs-fixed tests | Validator record link | Present; no self-validation |  | Pending |  |  |  |
| V19 | Closure / PR+merge | PR merged; findings move to Fixed with implementation evidence | PR and audit table | Merged; links recorded |  | Pending |  |  |  |
| V20 | Closure / verification+cleanup | Improvement Verifier checks closure; worktree/branches removed | Audit status `Verified`; `qr-governance worktree check`; `git worktree list`; `git branch -a` | Verified; clean |  | Pending |  |  |  |

## 9. Traceability

| Finding | Phase | Issue/sub-issue | PR | Verification rows |
|---|---|---|---|---|
| AUD-2026-12-15-01 | P1 | created after approval | pending | V03, V12, V18 |
| AUD-2026-12-15-02 | P1 | created after approval | pending | V04, V12, V18 |
| AUD-2026-12-15-03 | P2 | created after approval | pending | V05, V18 |
| AUD-2026-12-15-04 | P3 | created after approval | pending | V07, V18 |
| AUD-2026-12-15-05 | P3 | created after approval | pending | V08, V18 |
| AUD-2026-12-15-06 | P4 | created after approval | pending | V09, V12, V18 |
| AUD-2026-12-15-07 | P5 | created after approval | pending | V10, V18 |
| AUD-2026-12-15-08 | P5 | created after approval | pending | V11, V12, V18 |
| AUD-2026-12-15-09 | P2 | created after approval | pending | V06, V18 |

## 10. Risks and recovery

- **Changed verdicts/results:** corrected formulas, split handling, intervals,
  calibration, replication, and voting may change prior pilot results. Control:
  freeze baseline fixtures, add fail-before tests, record a dated invalidation
  or advisory, and require a new pre-registered experiment for any rerun.
- **Model-spec vote semantics:** finding 08 changes prediction voting. Control:
  explicit contract approval, Quant Researcher/Developer/Validator records, and
  proof that live model event publication is unchanged. Recovery is a focused
  revert of the vote-grouping commit; no data migration.
- **Gap policy conflict:** strict continuity may reject bundles with legitimate
  exchange gaps. Control: decide D2 before implementation; if gaps are allowed,
  use explicit exclusion/purge counts rather than silent index windows.
- **Risk calibration ambiguity:** `target_coverage` is not defined in code.
  Control: freeze its definition in the contract before implementing; use
  descriptive-only risk reporting if not approved.
- **Scope drift:** broad model implementation concerns and research-program
  redesign are excluded; route them separately after triage.
- **No new dependency:** any statistical helper requiring a new crate stops for
  human approval.

## 11. Stop conditions

- D1-D6 are not approved or a contract definition conflicts with the existing
  registry/model contract.
- A fix changes live model readings/events or strategy decisions beyond the
  approved evaluator/vote-spec scope.
- A new dependency, data source, or schema migration is required.
- Baseline evidence cannot be compared or an existing published report would
  need silent rewriting.
- Full gate, CI, Quant Validator reproduction, or a regression guard fails for
  a reason outside the approved scope.
- A fix requires an unapproved allowlist/security or release decision.
