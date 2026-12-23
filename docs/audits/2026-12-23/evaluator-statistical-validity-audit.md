# Evaluator Statistical Validity Audit

- Date: 2026-12-23 (UTC)
- Status: Published — findings Verified under remediation execution plan Verified
- Owner: Audit Agent (execution), Planner (remediation planning)
- Source diagnosis: `ASSESS-2026-12-23-01` — internal AI-assisted diagnosis (ChatGPT (OpenAI)); external review pending
- Source approval: human approval of the diagnosis-closure and evaluator-audit-scope implementation plan, 2026-12-23 (UTC)
- Fixed baseline commit: `43813992e42d47cdb76b40784b0f371c40097849`
- Workflow: [`audit-workflow.md`](../../workflows/audit-workflow.md)
- Related contracts: [`claim-contract.md`](../../model/2026-12-17/claim-contract.md), [`model-research.md`](../../workflows/model-research.md)
- Claim type: Behaviour Claim / research-evaluation audit; no model, strategy, or edge claim

## 1. Purpose and boundary

This record registers the scope, acceptance criteria, read-only execution, and
findings for a bounded audit of the statistical validity of the QuantRule
evaluation process before any new predictive research is started. The audit has
been executed read-only; findings `AUD-2026-12-23-01`..`07` and Planner triage
are recorded below.

The audit, when separately approved and executed, is read-only. It may read
code, contracts, tests, and recorded evidence and may run deterministic
synthetic calibration commands. It must not modify code, tests, contracts,
claims, baselines, data, configurations, issues, or pull requests.

The 2026-12-23 20-premise-per-model exploratory screen remains exploratory.
No positive result from that screen may be used to tune the evaluator or its
controls, and no claim or baseline is accepted or rejected by this scope or by
the audit.

## 2. Questions the audit must answer

1. Are the typed-claim magnitude, risk, context, and structure evaluations and
   the directional model-prediction evaluation statistically calibrated under
   independent, dependent, clustered, overlapping-horizon, and regime-changing
   synthetic data?
2. Do reported confidence bounds, control p-values, and correction decisions
   have valid coverage and false-positive behavior under the declared null and
   dependence structure?
3. Is cross-instrument and cross-fold replication enforced consistently in
   every evaluable claim path?
4. Is Monte Carlo resolution disclosed and sufficient at the corrected
   significance thresholds used by the research programmes?
5. Are evaluator outputs deterministic and reproducible under repeated runs,
   input reordering, and changed concurrency/scheduling?

## 3. Fixed code and evidence surface

| Source | Audit responsibility |
|---|---|
| `crates/quantrule-governance/src/improvement/model_claim/stats.rs` | Temporal clustering, contrast standard errors, permutation and bootstrap procedures, risk lower bounds |
| `crates/quantrule-governance/src/improvement/model_claim.rs` | Magnitude evaluation, observation selection, contrast construction, replication argument handling, event/risk/structure paths |
| `crates/quantrule-governance/src/improvement/model_claim/interaction.rs` | Context/interaction evaluation, state gates, target-claim conditioning, confidence-bound construction |
| `crates/quantrule-governance/src/improvement/model_claim/outcomes.rs` | Forward outcome construction, elapsed/bar windows, overlapping windows, gap handling, metric formulas |
| `crates/quantrule-governance/src/improvement/model_prediction.rs` and `model_prediction/` helpers | Directional barrier evaluation, prediction controls, folds, replication, back-lag, temporal dependence |
| Synthetic calibration tests | Statistical validity under independent and dependent nulls and known alternatives; coverage, size, power, and resolution |
| `crates/quantrule-governance/src/improvement/model_claim/verdict.rs`, `state.rs`, `readers.rs`, `claim_loader.rs` | Verdict gates, state-filter enforcement, partition and input validation supporting the above claims |

The audit must also read and compare, without assuming applicability:

- `docs/audits/2026-12-15/expert-assessment-evaluator-audit.md`
- `docs/audits/2026-12-16/rvol-evaluator-audit.md`
- `docs/reports/2026-12-16/rvol-evaluator-v2-validation.md`
- `crates/quantrule-governance/src/improvement/model_characterization/v2/`
- `docs/model/2026-12-17/claim-contract.md`
- `docs/model/2026-12-14/typed-claims.md`
- `docs/registry/indicators.json` and `docs/registry/validation.json` (read-only; no claim status changes)

## 4. Known questions from the diagnosis (hypotheses, not findings)

The audit must test, not assume, the following concerns raised by the
diagnosis:

1. **Cluster boundary dependence.** `stats.rs` groups clusters with
   `entry.bar.div_euclid(horizon)`. Adjacent blocks can contain entries whose
   forward windows overlap, so within-block clustering may not account for
   cross-boundary dependence.
2. **Control nulls.** `random_p` samples outcomes from the evaluation
   population and `non_event_random_p` permutes outcomes across reading values.
   The audit must determine whether those nulls preserve the declared temporal
   and cross-sectional dependence, and whether the resulting p-values are
   calibrated.
3. **Replication enforcement.** `min_instruments` is parsed in the typed-claim
   CLI and passed by the direction path, but the magnitude/risk reading path
   does not appear to require a minimum number of distinct positive
   instruments or folds. The audit must reproduce and scope the behavior.
4. **Monte Carlo resolution.** The audit must inspect whether the result and
   report disclose requested draws, effective draws, exceedance counts,
   minimum attainable p-value, and resolution-boundary status.
5. **Interaction bounds.** `interaction.rs` constructs its own contrast and
   corrected bounds; those bounds must be tested under overlapping horizons,
   dependent observations, and state-gate selection.
6. **Outcome construction and gaps.** `outcomes.rs` must be tested for whether
   bar-index windows can span time gaps or overlap improperly and whether the
   metric definitions match the frozen claim contract.
7. **Directional evaluation dependence.** `model_prediction` controls, folds,
   base-rate estimates, and cluster counts must be tested under dependent and
   overlapping series as well as independent series.

Finding IDs `AUD-2026-12-23-NN` are assigned only by the executed Audit Agent
with reproducible evidence; this record now contains the assigned findings.

## 5. Synthetic calibration design to freeze before execution

The audit must use deterministic seed-driven synthetic data-generating
processes (DGPs), with all seeds and replication counts recorded before
looking at results. Proposed minimum matrix:

| DGP / case | Purpose |
|---|---|
| IID Gaussian null returns with independent entries | Baseline false-positive calibration |
| AR(1) autocorrelated returns (moderate and strong persistence) | Dependence-aware standard errors and controls |
| Volatility clustering / regime-switching null (deterministic seeded) | Controls and uncertainty under time-varying variance |
| Overlapping forward horizons, entries every bar, `horizon = 20` | Adjacent-block and overlapping-window dependence, including bars 19 and 20 |
| Structural break / regime change | Stability of estimates, uncertainty, and folds |
| Known positive magnitude/event effect | Power and behavior of confidence bounds |
| Known positive directional barrier effect | Directional evaluation power, controls, and back-lag |
| Pooled-only instrument effect | Replication enforcement across distinct instruments and folds |

Proposed calibration settings to be frozen in the executed audit:

- At least 1,000 Monte Carlo replications per null/fixture where computationally feasible;
- series lengths sufficient to produce at least 20 temporal clusters per declared stratum;
- corrected-alpha thresholds `0.05/320` and `0.05/1207` for the multiple-testing
  resolution checks, plus nominal 0.05 for calibration comparisons;
- fixed deterministic seeds (seed 0 and explicit fixture seeds) and no
  wall-clock, unseeded randomness, or iteration-order dependence;
- record any fixture that is computationally reduced and report the limitation
  rather than silently changing the acceptance criterion.

## 6. Acceptance criteria

The audit must establish, with reproducible synthetic evidence:

1. **Confidence interval coverage.** Nominal 95% interval coverage is near
   nominal under the declared independent and dependent designs; one-sided
   corrected bounds have declared coverage within the pre-frozen Monte Carlo
   tolerance. Undercoverage in overlapping-horizon or dependent designs is a
   finding.
2. **False-positive rates.** Under independent and dependent null series,
   rejection rates at the declared corrected alpha are consistent with the
   declared alpha and do not systematically over-reject; family-wise error
   over a declared family respects the frozen budget within Monte Carlo
   tolerance.
3. **Overlapping forward horizons.** Adjacent and overlapping 20-bar outcome
   windows are treated with a justified dependence-aware procedure; results
   are not driven solely by hard `bar / horizon` cluster boundaries, and block
   length/offset sensitivity is reported.
4. **Permutation and bootstrap validity.** The declared null procedures are
   exchangeability-justified and calibrated: null fixtures are not
   anti-conservative, and a known constant positive effect is detected rather
   than producing a degenerate p-value near 1.0.
5. **Replication enforcement.** `--min-instruments` and declared fold/
   instrument replication are enforced in all claim paths, including magnitude
   and risk reading claims; a pooled effect concentrated in one instrument
   cannot pass; per-instrument and per-fold evidence is reported.
6. **Monte Carlo resolution.** Output records requested and effective draws,
   exceedance count, minimum attainable p-value, and a resolution-boundary
   flag. Decisions must not rely on an undisclosed floor; p-values at the
   resolution boundary must be reported explicitly.
7. **Determinism and reproducibility.** Repeated runs produce byte-identical
   or canonical-digest-identical outputs; input row/bundle reordering and
   scheduling do not alter results; no wall-clock or unseeded randomness enters
   evaluation.

## 7. Audit execution evidence

The read-only audit was executed on the fixed baseline commit
`43813992e42d47cdb76b40784b0f371c40097849`. No repository source, test,
contract, registry, data, or baseline file was modified.

| Command / probe | Observed |
|---|---|
| `cargo test -p quantrule-governance --lib model_claim` | 40 passed, 0 failed |
| `cargo test -p quantrule-governance --lib model_prediction` | 17 passed, 0 failed |
| `cargo test -p quantrule-governance --lib calibration` | 2 passed; tests are in `model_characterization::v2`, not in `model_claim` or `model_prediction` |
| Synthetic replication probe `/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/replication-probe/` | `--min-instruments 2` with two bundles: `verdict=pass`, `campaign_verdict=pass`; instrument rank ICs `1.0` and `0.0256767`; pooled effect `+0.5846`, corrected LCB `+0.2777` |
| Synthetic permutation probe `/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/calibration-probe/permutation_probe.py` | IID null rejection `15/300 = 0.0500`; independent AR(1) reading and outcome at phi 0.8: `51/300 = 0.1700` at nominal alpha 0.05 |
| Synthetic block-coverage probe `/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/calibration-probe/block_coverage_probe.py` | Nominal 95% interval coverage: IID `0.9467`; AR(1) phi 0.8 reading/outcome with overlapping 20-bar windows `0.9300`; phi 0.95 `0.8500` |
| Evaluator output inspection | `model_claim` output contains `random_draws` / `random_draws_requested` only; `model_prediction` contains random/shuffle draw counts only; neither emits exceedance count, minimum attainable p, or resolution-boundary flag |

The synthetic probes are external deterministic calibration diagnostics, not
market evidence and not repository test changes. They reproduce the evaluator
formulas on synthetic data to test the registered acceptance criteria; they do
not use the 2026-12-23 participation outcomes to tune any estimator.

## 8. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-23-01 | Critical | governance / statistics | Typed-claim cluster inference treats adjacent overlapping forward windows as independent | `model_claim/stats.rs:170-208` groups by `bar.div_euclid(horizon)` and has no cross-block covariance; `stats.rs:210-254` uses same blocks for risk bootstrap; `model_claim/interaction.rs:133-137`; `model_claim/outcomes.rs:40-44` builds 20-bar windows. Bars 19 and 20 map to blocks 0 and 1 while their windows share 19 of 20 bars. `block_coverage_probe.py` observed nominal 95% coverage 0.93 at AR(1) phi 0.8 and 0.85 at phi 0.95 | Standard errors can be too narrow; LCBs and pass/fail verdicts can be silently optimistic or wrong under overlap/autocorrelation | A: replace fixed-block SE/bootstrap with a pre-registered dependence-aware method (HAC/moving-block/overlap-aware); B: cluster by all overlapping windows plus report block/offset sensitivity; C: suppress inferential passes until validated | A with B sensitivity and C fallback | Synthetic coverage near nominal across the frozen DGP grid; adjacent-block overlap fixture and block-length sensitivity tests; output records method/bandwidth | Verified | [Plan](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md), [Validation](../../reports/2026-12-23/evaluator-statistical-validity-validation.md) |
| AUD-2026-12-23-02 | Major | governance / statistics | Randomization controls destroy temporal dependence and assume unconditional exchangeability | `stats.rs:24-59` resamples all outcomes uniformly; `stats.rs:67-125` permutes outcomes across reading positions; `model_prediction/eval_metrics.rs:124-169` samples base indices uniformly; `eval_metrics.rs:171-197` shuffles directions within bundle. `permutation_probe.py`: independent AR(1) reading/outcome phi 0.8 produced 17% false positives at nominal 5% (51/300) versus 5% (15/300) IID | Control p-values can be invalid under autocorrelation, volatility clustering, or overlapping horizons; verdicts can be wrong | A: define and calibrate dependence-preserving nulls (block permutation/sign-flip/moving-block) for each estimand; B: use bootstrap only for intervals and remove unvalidated randomization from pass gates; C: fail closed/no control pass until a valid null is defined | A with calibration and constant-effect rejection test | Null rejection rates within pre-frozen Monte Carlo tolerance across DGP grid; constant-effect synthetic rejects; deterministic seeds; control metadata disclosed | Verified | [Plan](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md), [Validation](../../reports/2026-12-23/evaluator-statistical-validity-validation.md) |
| AUD-2026-12-23-03 | Major | governance / statistics | Directional/prediction cluster SE silently drops singleton bundles and falls back to independence-based Wilson bound | `research/eval.rs:21-80` `cluster_stats` skips `if j <= 1 { singleton += 1; continue; }` at lines 60-62; `model_prediction/eval_metrics.rs:39-49` uses Wilson fallback when `stats.se` is None; `model_prediction/tests.rs` has no singleton fail-closed test; the v2 characterization audit fixed the analogous finding only for `model_characterization/v2` | A contributing bundle with one cluster contributes to numerator/mean but not variance; SE can be understated; fallback assumes independent observations | A: fail closed / return no contrast when any contributing bundle has fewer than two clusters, matching AUD-2026-12-16-07 policy; B: define a pre-registered finite-sample variance rule; C: require per-bundle cluster minimum in preflight | A | Mixed singleton/multi-cluster fixture returns no bound or explicit error; no Wilson fallback for clustered dependence; regression test fails before fix | Verified | [Plan](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md); related prior AUD-2026-12-16-07, [Validation](../../reports/2026-12-23/evaluator-statistical-validity-validation.md) |
| AUD-2026-12-23-04 | Major | governance / replication | `--min-instruments` is accepted but not enforced on typed-claim magnitude/risk/structure claims | `model_claim.rs:42,163,224,259` parses/stores `min_instruments`; grep shows no read in `evaluate_reading_claim`, `effect_for`, or `verdict_for_campaign`; only `model_claim/direction.rs:47-48` forwards it to `model_prediction`. Probe in `replication-probe/out-probe/claim.json`: two bundles, `--min-instruments 2`, rank ICs `1.0` and `0.0257`, pooled `verdict=pass` and `campaign_verdict=pass` | A single-instrument or near-zero second-instrument effect can pass a claim that contracts require to replicate across distinct instruments; pooled evidence overstates independent support | A: enforce distinct-instrument positive effect count in all reading-claim verdict paths using canonical instrument identity; B: require per-instrument effect output and fail closed if unavailable; C: disable reading-claim pass until implemented | A + B | Two-instrument probe fails when second instrument is zero/opposite; two positive distinct instruments pass; year-suffix bundles for one instrument count once; regression tests | Verified | [Plan](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md), [Validation](../../reports/2026-12-23/evaluator-statistical-validity-validation.md) |
| AUD-2026-12-23-05 | Major | governance / reporting | Monte Carlo resolution is not sufficiently disclosed for decision-grade p-values | `model_claim.rs:559-571` adds only effective/requested draws; `stats.rs:24-59` returns p without exceedance count/min p/boundary flag; `model_prediction.rs:441-446` records only random/shuffle draw counts; `research/eval.rs:117-124` discards exceedance count after computing p. Existing 2026-12-23 result p-values equal `1/(draws+1)` resolution floor without a boundary flag | Readers cannot distinguish an exact p-value from a Monte Carlo resolution floor; borderline corrected-alpha decisions are not auditable | A: emit requested/effective draws, exceedance count, minimum attainable p, and resolution-boundary flag for random and shuffle controls in both evaluators; B: persist control summary/digest in claim artifact while keeping schema versioned; C: fail closed on resolution-boundary p for pass decisions until resolved | A, with B documentation extension | Output fields present and tested in both evaluators; boundary fixtures mark `at_resolution=true`; deterministic values reproduce | Verified | [Plan](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md), [Validation](../../reports/2026-12-23/evaluator-statistical-validity-validation.md) |
| AUD-2026-12-23-06 | Major | governance / test gap | No synthetic calibration suite covers the typed-claim or directional/prediction evaluators | `model_claim/tests.rs` (40 passing tests) and `model_prediction/tests.rs` (17 passing tests) cover fixtures, parsing, determinism and correctness; `model_characterization/v2/calibration_tests.rs` contains the only `calibration` tests (2 passing). Greps find no coverage/false-positive/overlap calibration in `model_claim` or `model_prediction` | The registered acceptance criteria for coverage, false-positive control, overlap, controls, and replication cannot be demonstrated; defects 01–03 are unguarded | A: add deterministic shared calibration harness and DGP matrix for both evaluators; B: add per-evaluator regression calibration tests while full matrix remains in governance; C: keep affected claim paths fail-closed until calibrated | A | Synthetic calibration tests run deterministically across IID, AR(1), volatility clustering, overlapping horizons, and regime shifts; results within pre-frozen tolerances; tests fail on the current defects before remediation | Verified | [Plan](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md), [Validation](../../reports/2026-12-23/evaluator-statistical-validity-validation.md) |
| AUD-2026-12-23-07 | Minor | governance / CLI contract | `--shuffle-draws` is accepted by `model-claim` but ignored for magnitude/risk/structure reading claims | `model_claim.rs:41,162,219,258` parses/stores `shuffle_draws`; `model_claim/direction.rs:46` is the only consumer; no reading-claim use; no shuffle control appears in reading claim output | CLI users may believe a shuffle control was evaluated when it was silently discarded; control behavior differs by claim type without disclosure | A: document and reject `--shuffle-draws` for reading claim types, or implement a validated shuffle control uniformly; B: implement uniform control output; C: remove the argument for non-direction claim paths | A then B if contract requires it | CLI test rejects/annotates ignored flag or emits validated shuffle control for reading claims; output matches contract | Verified | [Plan](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md), [Validation](../../reports/2026-12-23/evaluator-statistical-validity-validation.md) |

## 9. Finding detail

### AUD-2026-12-23-01 — Adjacent overlapping windows treated as independent clusters

- Expected invariant: a confidence bound or corrected bound for a forward outcome must account for dependence between every pair of observations whose outcome windows overlap or whose underlying series is temporally dependent.
- Observed: `contrast_se` maps each entry to `bar.div_euclid(horizon)` and sums influence within each block only (`model_claim/stats.rs:179-207`); `risk_lcbs` resamples those same blocks (`stats.rs:224-254`). An entry at bar 19 has outcome window `20..=39`; an entry at bar 20 has `21..=40`; they share 19 of 20 bars but are in different blocks `0` and `1`. No cross-block covariance is included. `interaction.rs:133-137` reuses `contrast_se`. The deterministic probe observed nominal 95% coverage 0.9300 at AR(1) phi 0.8 and 0.8500 at phi 0.95 under independent reading and outcome processes with overlapping forward windows.
- Root cause: fixed non-overlapping block division was used as a generic dependency cluster; the horizon window crosses the block boundary.
- Impact: undercoverage, overoptimistic corrected LCBs/UCB, false positives in magnitude/risk/context claims; can silently turn a failed claim into a pass.
- Affected contracts/docs: `docs/model/2026-12-14/typed-claims.md` §§5.2–5.3; `docs/model/2026-12-17/claim-contract.md` §6; `docs/model/2026-12-17/model-research-governance.md`; audit acceptance criteria 1 and 3.
- Dependencies: Quant Researcher must freeze the dependence model/bandwidth/block rule before implementation; Quant Validator verifies synthetic coverage; Engineering implements after plan approval.
- Effort: medium to large.

#### Options
A. Use a pre-registered dependence-aware estimator (e.g. HAC or moving-block bootstrap with explicit bandwidth/block rule justified by forward-window overlap), with sensitivity across block lengths.
B. Construct clusters as the transitive overlap groups of 20-bar windows (no overlapping outcome can cross a cluster boundary) and report offset sensitivity; include a conservative estimator for block-edge effects.
C. Suppress corrected/inferential pass bounds for typed claims until a validated dependence procedure is implemented.

#### Recommendation
A, with B-style overlap-aware clustering/sensitivity and C as the fail-closed interim policy.

#### Verification
Synthetic coverage near nominal under the frozen DGP grid; a hand fixture with adjacent bars 19/20 reports correct overlap clustering; sensitivity table; no pass on undercovered synthetic nulls.

#### Links
Source diagnosis `ASSESS-2026-12-23-01` §5.1; probe `block_coverage_probe.py` under `/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/calibration-probe/`.

### AUD-2026-12-23-02 — Randomization controls ignore temporal dependence

- Expected invariant: a p-value for a control must compare the observed statistic with a null distribution that preserves the declared temporal and cross-sectional dependence structure.
- Observed: `random_p` draws a uniform random sample of outcome positions from all entries (`stats.rs:24-59`); `non_event_random_p` permutes outcomes across reading positions (`stats.rs:67-125`); `random_control` uniformly samples base valid indices (`model_prediction/eval_metrics.rs:124-169`); `shuffle_control` shuffles directions inside each bundle without time blocks (`eval_metrics.rs:171-197`). The deterministic AR(1) probe with independent reading and outcome series at phi 0.8 rejected 51/300 (17.0%) at nominal alpha 0.05 versus 15/300 (5.0%) IID.
- Root cause: unconditional exchangeability was assumed; no time block/overlap structure enters the null.
- Impact: control p-values and campaign verdicts can be invalid under financial time-series dependence; reported significance can be overstated.
- Affected contracts/docs: typed-claims §5; claim-contract §6; audit acceptance criterion 4.
- Dependencies: Quant Researcher defines null/exchangeability and block rule for each estimand; Quant Validator checks calibration; Engineering implements after plan approval.
- Effort: medium.

#### Options
A. Define and calibrate dependence-preserving nulls (block permutations/sign-flip/moving-block) for each claim/control type; B. Use bootstrap only for uncertainty and remove invalid randomization from pass gates until valid; C. fail-closed/no control pass until a valid null exists.

#### Recommendation
A; document exchangeability and block-length sensitivity; C as interim if any path cannot be calibrated before promotion.

#### Verification
Null rejection rates within pre-frozen Monte Carlo tolerance across the DGP matrix; constant positive effect rejects near resolution; deterministic seeds; output records method.

#### Links
Source diagnosis §5.2; probe `permutation_probe.py`.

### AUD-2026-12-23-03 — Singleton clusters silently dropped in directional cluster variance

- Expected invariant: every entry contributing to the contrast contributes its cluster influence to the standard error, or the estimator fails closed when a cluster variance is undefined.
- Observed: `research/eval.rs:42-71` iterates groups per bundle; `if j <= 1 { singleton += 1; continue; }` skips a whole bundle from variance; `model_prediction/eval_metrics.rs:39-49` falls back to a Wilson interval when `stats.se` is `None`, ignoring clustering. `cluster_stats` counts singleton clusters in `clusters` while omitting their variance.
- Root cause: cluster-stat helper inherited the same singleton-skipping pattern previously found in `model_characterization` v2 (`AUD-2026-12-16-07`), and the evaluator added an independence-based fallback.
- Impact: understated SE/LCB for directional/context claims; a pooled multi-bundle result can be driven by a bundle excluded from variance.
- Affected contracts/docs: typed-claims §5; `docs/model/2026-12-17/claim-contract.md`; audit criteria 1 and 5.
- Dependencies: Quant Researcher/Validator define single-bundle policy; Engineering implements fail-closed/measurement; tests align with v2 finding.
- Effort: small to medium.

#### Options
A. Return `None`/error whenever any contributing bundle has fewer than two clusters, matching v2 policy; B. define and justify a finite-sample variance policy and include its contribution; C. enforce per-bundle cluster minimum in preflight.

#### Recommendation
A with C preflight; do not use Wilson fallback when clustered dependence is the declared method.

#### Verification
Mixed singleton/multi-cluster fixture returns no bound/error; no Wilson fallback for cluster path; regression test fails on current code; all valid multi-cluster fixtures match hand calculation.

#### Links
Source diagnosis §5; related prior finding `AUD-2026-12-16-07`; `crates/quantrule-governance/src/improvement/model_prediction/tests.rs`.

### AUD-2026-12-23-04 — `min_instruments` not enforced for reading claims

- Expected invariant: a claim requiring `min_instruments` distinct instruments must fail unless that many distinct instrument identities show the declared effect direction; year bundles of one instrument must not count separately.
- Observed: `model_claim.rs:42,163,224,259` parses and stores `min_instruments`; no read occurs in `evaluate_reading_claim`, `effect_for`, `verdict_for`, or `verdict_for_campaign`. Only `direction.rs:47-48` forwards it to `model_prediction`. The synthetic probe with bundles `instA` (rank IC 1.0) and `instB` (rank IC 0.0257) passed with `--min-instruments 2` (`verdict=pass`, `campaign_verdict=pass`).
- Root cause: replication support exists only in the direction/prediction path; the reading-claim path was never wired to it.
- Impact: magnitude/risk/structure claims can be promoted on pooled data dominated by one instrument or one positive year; violates typed-claims §5.3 and model-research green criteria.
- Affected contracts/docs: typed-claims §5.3; model-research.md green criteria; claim-contract.
- Dependencies: Quant Researcher/Validator confirm instrument-effect criterion; Engineering implements using canonical instrument identity resolution.
- Effort: medium.

#### Options
A. Enforce per-distinct-instrument effect direction and count in every reading-claim verdict; B. emit per-instrument effect fields and fail closed if identity/effect is missing; C. disable reading-claim pass until implemented.

#### Recommendation
A + B; reuse `model_prediction`’s provenance/instrument normalization (`resolve_instrument`, strip year suffix) rather than bundle labels.

#### Verification
The replication probe must fail at `min_instruments=2` when the second instrument is near-zero/opposite; a two-instrument positive fixture passes; two year bundles with one instrument count as one; tests cover magnitude, risk, structure, and interaction paths.

#### Links
Source diagnosis §5.3; `/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/replication-probe/`.

### AUD-2026-12-23-05 — Monte Carlo resolution disclosure incomplete

- Expected invariant: every control p-value exposed in an evidence artifact reports requested draws, effective draws, exceedance count, minimum attainable p, and whether the reported p is at the resolution boundary.
- Observed: `model_claim.rs:559-571` writes `random_draws` and `random_draws_requested` only; `control_p` in `research/eval.rs:117-124` returns only the p value; `model_prediction.rs:441-446` writes only random/shuffle draw counts; `model_claim/stats.rs:24-125` lacks exceedance/min-p/boundary fields. The 2026-12-23 probe output keys show no such fields, and observed pass p-values equal `1/(effective_draws+1)` (resolution floor).
- Root cause: output schema predates the resolution-disclosure requirement; p-value helper collapses counts.
- Impact: evidence near corrected alpha cannot distinguish exact measure from Monte Carlo floor; p-value reproducibility and decision audit are incomplete.
- Affected contracts/docs: typed-claims §5; audit acceptance criterion 6; governance run/report contracts.
- Dependencies: Quant Researcher/Validator define field schema; Engineering extends output without altering historical evidence; backwards compatibility/schema version decision needed.
- Effort: small to medium.

#### Options
A. Add all disclosure fields to both evaluator outputs and reports; B. preserve summary in a versioned report/artifact while keeping schema; C. fail closed on resolution-boundary pass decisions until disclosed.

#### Recommendation
A, with a versioned schema/backfill note; C as interim if a boundary p is about to support promotion.

#### Verification
Output fields present for random and shuffle controls in both evaluators; boundary fixture sets `at_resolution_boundary=true`; deterministic repeat matches; check tests reject missing fields.

#### Links
Source diagnosis §5.4; `crates/quantrule-governance/src/improvement/model_claim.rs:559-571`; `model_prediction.rs:441-446`.

### AUD-2026-12-23-06 — No synthetic calibration suite for typed/directional evaluators

- Expected invariant: the evaluator paths used for claims must have deterministic synthetic tests measuring coverage, false-positive control, overlap/horizon behavior, control validity, replication, and resolution.
- Observed: `cargo test -p quantrule-governance --lib model_claim` passes 40 tests; `model_prediction` passes 17; `calibration` passes 2 tests in `model_characterization/v2`, not `model_claim`/`model_prediction`. No coverage/false-positive/overlap calibration tests exist for the typed/directional evaluator paths; defects 01–03 are unguarded.
- Root cause: the prior v2 calibration/remediation was scoped to `model_characterization`, while the typed-claim and directional evaluators continued to evolve separately.
- Impact: acceptance criteria cannot be demonstrated, and regressions in statistical validity are invisible to CI.
- Affected contracts/docs: audit scope §5; model-research.md test gates; model-change/reproducibility contract.
- Dependencies: Quant Researcher freezes DGP/acceptance tolerances; Test Engineer/Engineering add tests after plan approval.
- Effort: medium to large.

#### Options
A. Add a shared deterministic synthetic calibration harness for both evaluator paths with the full DGP grid; B. add per-evaluator regression calibration tests while full matrix remains in governance; C. keep affected claim paths fail-closed until calibrated.

#### Recommendation
A; keep probes fast enough for the ledger/gate and report exact deterministic tolerances.

#### Verification
Calibration tests cover IID, AR(1), volatility clustering, overlapping horizons, regime change, known positive effects, pooled-only replication; assertions fail on current defects before remediation and pass after.

#### Links
Source diagnosis §5; audit scope §6; `crates/quantrule-governance/src/improvement/model_characterization/v2/calibration_tests.rs`.

### AUD-2026-12-23-07 — Ignored `--shuffle-draws` on reading claims

- Expected invariant: every accepted CLI control flag has an observable, documented effect for the claim types that accept it; unsupported combinations fail explicitly.
- Observed: `model_claim.rs:41,162,219,258` accepts `--shuffle-draws`; only `model_claim/direction.rs:46` passes it into model prediction; `evaluate_reading_claim` never reads `args.shuffle_draws`, and reading output has no shuffle control fields.
- Root cause: shared CLI parser was wired only to the direction adapter.
- Impact: callers can believe a shuffle control ran when it was silently ignored; control methodology differs between claim types without disclosure.
- Affected contracts/docs: CLI contract / evaluator limitations; typed-claims evaluation table.
- Dependencies: Quant Researcher decides whether reading claims require a shuffle control; Engineering updates CLI/output or rejects flag.
- Effort: small.

#### Options
A. Reject or document `--shuffle-draws` on reading claim types; B. implement a validated shuffle control uniformly; C. remove flag from non-direction path.

#### Recommendation
A now; B if the claim contract is updated to require shuffle controls for magnitude/risk/structure.

#### Verification
CLI test observes explicit rejection/diagnostic or validated shuffle output; no flag silently ignored.

#### Links
Source diagnosis §5.2; `crates/quantrule-governance/src/improvement/model_claim.rs`.

## 10. Acceptance-criteria status

| Criterion | Status | Evidence / finding |
|---|---|---|
| Confidence interval coverage under known synthetic DGPs | Fail | AUD-2026-12-23-01; probe coverage 0.93/0.85 at phi 0.8/0.95 under overlap (nominal 0.95) |
| Correct false-positive rates under independent/dependent nulls | Fail | AUD-2026-12-23-02; probe 17% rejection at nominal 5% under independent AR(1) |
| Appropriate treatment of overlapping forward horizons | Fail | AUD-2026-12-23-01; fixed `bar.div_euclid(horizon)` blocks |
| Validity of permutation and bootstrap procedures | Fail | AUD-2026-12-23-01, -02; no dependence-preserving null; fixed-block bootstrap |
| Enforced replication across instruments/folds | Fail | AUD-2026-12-23-04; synthetic probe passes with one near-zero instrument at `--min-instruments 2` |
| Adequate Monte Carlo resolution disclosure | Fail | AUD-2026-12-23-05; missing exceedances/min-p/boundary fields |
| Deterministic and reproducible evaluation outputs | Partial | Existing 40+17 tests pass and repeated-run tests pass; statistical validity of outputs is not established; synthetic calibration suite missing (AUD-2026-12-23-06) |

## 11. Audit limitations and unexamined areas

- The synthetic probes use reduced deterministic DGPs external to the repository
  to demonstrate the identified mechanisms; they are not the full simulation
  matrix required after remediation.
- No external market data was re-executed and no claim/baseline was changed in
  this audit.
- The audit did not independently reproduce historical execution or portfolio
  P&L; it evaluated the evaluator paths and contracts named in the scope.
- Findings are recorded by the Audit Agent pass and remain `Open`; Planner
  verification, severity confirmation, remediation choices, and publication
  are separate actions. No evaluator code or tests were modified.

## 13. Required audit deliverables and gates

The audit was executed read-only and recorded findings `AUD-2026-12-23-01`..`07`
above with reproducible commands and `file:line` evidence. Findings remain
`Open` for the Planner triage stage. The Planner must verify each finding,
record stale/duplicate status, choose/confirm remediation options, and write a
remediation execution plan for human approval before any evaluator code or
test changes. Critical and Major findings have at least two remediation options
recorded above.

## 14. Non-goals and prohibited actions

- Do not modify evaluator source, tests, contracts, or configuration as part of
  this audit record.
- Do not run or tune new predictive hypotheses on live or archived outcomes.
- Do not use the 2026-12-23 positive results to select or calibrate an
  estimator, control, bandwidth, or threshold.
- Do not accept or reject claims, baselines, models, strategies, or portfolios.
- Do not open validation or confirmation partitions or access restricted data.
- Do not change `docs/registry/indicators.json`, `docs/registry/validation.json`,
  baselines, data partitions, or production state.
- Do not create strategy, portfolio, migration, or release work.

## 15. Status and next gate

This audit record is `Status: Published` with all seven findings `Verified`
under the remediation execution plan (`Status: Verified`). PR #1830 merged to
`main` at `4553223f` after remote CI passed; a sequential same-agent
Improvement Verifier pass reran the merged-main targeted tests, governance
probe, and `qr-governance check --all`, and recorded closure in
[`evaluator-statistical-validity-validation.md`](../../reports/2026-12-23/evaluator-statistical-validity-validation.md).
The verifier pass was not independent-agent verification. The evaluator
acceptance criteria in section 10 remain the historical audit-time status; no
claim, baseline, or historical artifact was rewritten.

## 16. Planner triage — 2026-12-23

Planner verification reproduced the code paths and probes for all seven
findings against baseline `43813992e42d47cdb76b40784b0f371c40097849`; none is
stale or duplicate. `AUD-2026-12-23-03` is a recurrence of the singleton-variance
class previously recorded for `model_characterization` as
`AUD-2026-12-16-07` in a different evaluator path (`research/eval.rs` and
`model_prediction/eval_metrics.rs`). `AUD-2026-12-23-01`, `-02`, and `-04`
also affect separate evaluator paths not covered by the earlier remediation
records and are therefore retained as distinct findings.

| Finding | Planner disposition | Root-cause grouping | Plan phase | Plan verification rows |
|---|---|---|---|---|
| AUD-2026-12-23-01 | Triaged — confirmed | Typed-claim/inference dependence model | P2 | V03, V04, V18 |
| AUD-2026-12-23-02 | Triaged — confirmed | Control null/exchangeability | P2 | V05, V06, V18 |
| AUD-2026-12-23-03 | Triaged — confirmed recurrence (separate path) | Directional cluster variance | P2 | V07, V18 |
| AUD-2026-12-23-04 | Triaged — confirmed | Replication enforcement/config | P3 | V08, V09, V18 |
| AUD-2026-12-23-05 | Triaged — confirmed | Resolution disclosure/schema | P3 | V10, V11, V18 |
| AUD-2026-12-23-06 | Triaged — confirmed | Calibration test coverage | P4 | V12, V13, V18 |
| AUD-2026-12-23-07 | Triaged — confirmed | CLI contract | P3 | V14, V18 |

Remediation plan:
[`docs/execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md`](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md)
(Status `In progress`; see section 17 for the execution update and validation evidence).

## 17. Execution update — 2026-12-23

Under human approval of the remediation plan and D1-D9, the evaluator
remediation was implemented in worktree
`/home/zantgo/Proyectos/quant-rule--assess-2026-12-23-01` on branch
`docs/assess-2026-12-23-01`. Findings `AUD-2026-12-23-01`..`07` moved from
`Triaged` to `In progress`, then to `Verified` after PR #1830 merged to `main`
at `4553223f` and the sequential same-agent Improvement Verifier pass verified
the merged tree and cleanup. Evidence and limitations are recorded in the
validation report and methodology addendum linked from the finding table; the
persistent replication probe rerun at
`/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/replication-probe/out-probe-remediated/claim.json`
reports `replication=1 < min_instruments=2`, `verdict=fail`, and
`campaign_verdict=fail`.

## 18. Closure verification — 2026-12-23

- PR #1830 merged to `main` at `4553223f` after GitHub CI passed
  (`plan_and_check`, `rust`, `Gate`, `sync`). Human instruction
  `aproved proceeed` accepted the verified result and authorized merge.
- Sequential same-agent Improvement Verifier pass on merged `main`/closure
  branch: `model_claim` 58 passed, `model_prediction` 23 passed, governance lib
  461 passed, audit probe `verdict=fail` with `replication=1 < 2`,
  `qr-governance check --all` ok, `git diff --check` clean. This was not
  independent-agent verification.
- Generated blockers (`apps/web/dist`, `apps/web/node_modules`,
  `crates/quantrule-app/target`) were removed; `qr-governance worktree check`
  reported `status: clean`, empty blockers/local_data, and no containers. Task
  branch `docs/assess-2026-12-23-01` was deleted locally/remotely after merge;
  the task worktree and closure worktree/branch were removed before final
  report.
