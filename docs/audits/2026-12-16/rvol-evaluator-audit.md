# RVOL Characterization Evaluator Audit — 2026-12-16

- Date: 2026-12-16 (UTC)
- Baseline: commit `247bb42cce3621af45127334209c069587804fb2` on `main`; read-only inspection in a clean audit worktree
- Status: Published
- Source: expert diagnosis `ASSESS-2026-12-16-01` (`docs/assessments/2026-12-16/diagnosis/ASSESS-2026-12-16-01.md`)
- Remediation plan: [`docs/execution-plans/2026-12-16/rvol-evaluator-remediation.md`](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md) (`Verified`)
- Verification: all findings `Verified` 2026-12-17 after PR #1702 merged at `9492e944`; sequential same-agent Improvement Verifier pass, not independent external review; record in [`rvol-evaluator-v2-validation.md`](../../reports/2026-12-16/rvol-evaluator-v2-validation.md)
- Scope: `PROGRAM-2026-12-16-01` RVOL characterization extractor, inference helpers, gates, protocol validation, and tests; read-only verification against the frozen protocol, charter, and development evidence
- Method: read-only code and contract inspection, reproducible file:line evidence, recorded development output inspection, and the existing unit tests; no code, test, issue, or pull-request change was made while auditing
- Claim type: Behaviour Claim

## 1. Summary

The diagnosis identified a broken randomization null, an unjustified dependence
model, pooled preflight/power gates, incomplete Experiment A monotonicity,
matched-pair identity loss, and missing timestamp continuity. All are confirmed
in the current tree. The audit also confirms three related defects in the same
evaluator: singleton-stratum variance is silently omitted, the frozen
admissible-year amendment is not enforced, and matched-cell non-overlap counts
count observations rather than windows.

**3 Critical, 5 Major, 1 Minor** findings:

- Critical: randomization resamples observed labels instead of constructing a
  null; overlapping horizon blocks are treated as independent clusters; pooled
  preflight/power allowed outcome evaluation of cells that fail the charter's
  per-instrument-year gate.
- Major: Experiment A discards the three intermediate groups and omits the
  required monotonicity criterion; matched-pair control time identity is lost;
  timestamp cadence and gap continuity are not checked; singleton strata are
  silently omitted from the cluster SE; protocol admissible-year and excluded
  instrument rules are not parsed or enforced.
- Minor: matched-pair non-overlap counts count both observations of a pair.

The defects are in the research evaluator, not in the live model signal path.
The accepted model baseline `MODEL-2026-12-15-01` did not use this evaluator
and is unchanged. The recorded RVOL development outcomes are affected: the
closeout's `no_edge` is a historical programme decision, but the 12 failed
cells were not all evaluated under a sound protocol and the 14 underpowered
cells were not outcome-evaluated. No claim is upgraded by this audit.

The findings are verified against code, contracts, tests, and the recorded
development JSON/Markdown. The audit did not rerun the 26-cell development
evidence from raw bundles; those bundles are local profile data and are not in
the repository snapshot. Impact on recorded verdicts follows from the gate and
estimator logic and, for the per-stratum gate, from recorded pooled counts.

## 2. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-16-01 | Critical | governance / statistics | Randomization test does not construct a null distribution | `model_characterization.rs:247-305,335-353` resamples blocks with each block's positive/negative sums and counts intact; `tests.rs:269-280` expects `p == 1.0` for a constant +10 contrast; charter §6 item 4 at `model-rvol-characterization.md:311-323` defines the same resampling | Every draw reproduces the observed labelled effect; p-values near 0.5 are structural, not evidence of no effect; the control gate cannot reject or calibrate | A: define a true design-specific label/sign-flip permutation null and calibrate it; B: use a justified block-permutation null with sensitive block length; C: remove randomization from the pass gate until validated and require a contract change | A, with Quant Researcher defining the null and exchangeability before new outcomes | Synthetic constant-effect fixture rejects near alpha, null fixtures have calibrated Type I error, and tests do not assert `p == 1` for an invariant positive effect | Verified | Diagnosis §1A; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |
| AUD-2026-12-16-02 | Critical | governance / statistics | Horizon-length blocks are treated as independent despite overlapping forward windows; non-overlap tests only one offset | `model_characterization.rs:64-73,282-305,444-471`; charter `:288-339`; `extract.rs:342-356` | Entries near a block end have windows across the next block; cluster SE, block bootstrap, randomization, shuffle, and one-offset non-overlap do not represent the dependence; LCBs and controls can be wrong | A: dependence-aware HAC or moving-block estimator with justified bandwidth/block length and sensitivity; B: retain blocks with a justified non-overlapping construction or padding; C: make a pre-registered non-overlap rule primary, report all fixed-offset sensitivities | A, with all-offset robustness and independent calibration | Synthetic overlapping-window series recovers calibrated coverage; block-length/bandwidth sensitivity is reported; all possible fixed offsets are reported while one primary rule stays frozen | Verified | Diagnosis §1B; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |
| AUD-2026-12-16-03 | Critical | governance / gates | Preflight and MDE pool strata and do not implement per-instrument-year minimums or design-appropriate power | `model_characterization.rs:604-645,649-675`; `runner.rs:184-204`; charter `:363-386`; `rvol-characterization-development.json` B-RANGE has 2,549 matched pairs over 14 admissible year-slices; 14 × 200 = 2,800 required | B-RANGE reached outcome evaluation and was retired as `fail` despite failing the charter count gate; a failing instrument-year can be rescued by other strata; MDE uses total entries, fixed sigma 1, and design effect 1, so power is understated for pairs/overlap | A: enforce per-stratum minima, stop the cell if any stratum fails, and compute MDE from the limiting stratum's actual group/pair counts and justified variance/dependence; B: keep pooling for descriptive reporting only under a pre-registered hierarchical model; C: define separate per-stratum claims with corrected alpha | A | Fixture with 2,549 pairs over 14 cells stops before outcomes; MDE fixture uses pair/group counts rather than doubled entries; a cell with any failing stratum never emits effect fields | Verified | Diagnosis §1C; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |
| AUD-2026-12-16-04 | Major | governance / evaluation | Experiment A discards groups 1–3 and does not test five-group monotonicity | `extract.rs:210-256` returns `None` for groups 1, 2, 3; `min_effect`/pass path `runner.rs:253-256` has no monotonicity check; charter `:138-145,398-399`; `rvol-characterization-development.json` publishes only high–low effects | A cell can satisfy the implemented pass rule without satisfying the charter's required monotonicity across five ordered groups; the implemented A claim is an extreme-group contrast, not value-group characterization | A: carry all five groups and implement the pre-registered monotonicity criterion alongside high–low; B: explicitly redefine A as extreme-group only with protocol/human amendment, not retroactively; C: use a pre-registered trend statistic over all five groups with sign consistency and a pass rule | A, with the exact monotonicity rule frozen before a new run | Non-monotone fixture with positive extreme contrast fails; monotone five-group fixture passes only when all other gates pass; intermediate-group counts are reported | Verified | Diagnosis §1D; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |
| AUD-2026-12-16-05 | Major | governance / evaluator | Matched-pair extraction overwrites the control's bar and block with the event's identity | `extract.rs:432-461` writes event `bar_index` and `block_id` on both rows; `tests.rs:557-579` asserts equality; `Observation` (`model_characterization.rs:32-45`) has no pair id or control time; charter `:288-294` only keys a pair by event bar | Temporal dependence is attributed only to the event's time; control windows from other calendar positions are ignored, weakening/invalidating cluster SE, bootstrap, and permutation inference for B/C/D-B/E-B | A: preserve event and control timestamps/blocks and use a pair-aware dependence estimator with explicit cluster identities; B: restrict matching to the same temporal block so the shared key is valid and report lost pairs; C: use an unpaired time-controlled control design with explicit covariance | A, with control-time and pair dependence defined in the revised statistical contract | Mixed-block pair fixture retains both `bar_index`/`block_id` values and produces the specified pair-aware SE; old equality assertion is replaced; count/coverage changes are reported | Verified | Diagnosis §1E; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |
| AUD-2026-12-16-06 | Major | data integrity / evaluator | Window continuity checks bar indices only; timestamp cadence and gaps are not enforced | `extract.rs:155-165` checks `bar.bar == entry_bar + offset`, not timestamp spacing; `:93-139` sorts by bar and checks duplicates only; `:342-352` checks only calendar year at window end; `is_purged` at `model_characterization.rs:473-487` is unused outside tests; charter `:244-247,340-343` defines a 20-hour 15m horizon and fail-closed gap purge | A merged weekend/holiday gap can turn 80 bars with fewer than 20 elapsed hours into a 20-hour outcome; non-monotonic timestamps pass; 15m portability is not elapsed-time comparable | A: enforce unique monotonic timestamps and exact declared cadence; purge windows crossing any recorded gap and define horizon by elapsed time; B: evaluate by elapsed timestamp deadline only when all required bars exist, otherwise purge and report coverage; C: reject any bundle containing a gap in a requested window rather than per-entry purge | A | Fixture with 79 consecutive 15m bar numbers across a weekend gap excludes/purges the window; non-monotonic timestamps error; a 20-hour horizon fixture across a gap never emits an outcome | Verified | Diagnosis §1E; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |
| AUD-2026-12-16-07 | Major | governance / statistics | Cluster-robust SE silently omits strata with one cluster | `model_characterization.rs:233-244`: any stratum with `j <= 1` is skipped while `defined` becomes true from other strata; `tests.rs:243-247` covers only an all-singleton input | A singleton stratum still contributes to the effect mean but contributes zero variance; SE is understated and LCB/control decisions can be wrong | A: fail closed and return no contrast when any contributing stratum has `J <= 1`; B: define and justify a finite-sample variance policy for singleton strata and include their contribution; C: require the per-stratum preflight to guarantee `J >= 2` before any estimator call | A | Mixed fixture with one singleton stratum and one multi-cluster stratum returns no contrast (or the explicitly approved variance); no stratum is silently dropped; all-`J >= 2` fixture still matches the formula | Verified | Audit finding; no diagnosis id; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |
| AUD-2026-12-16-08 | Major | governance / protocol | Frozen admissible-year, excluded-instrument, and development-cohort rules are not parsed or enforced | `protocol.rs` parses only cells/global thresholds; `rg -n "admissible|excluded_instruments|amendment|development_parameters" crates/quantrule-governance/src/improvement/model_characterization*` returns no matches; `protocol.json` records the amendment at `.amendment` | An excluded instrument or inadmissible instrument-year can be supplied and evaluated; the amended protocol is a record, not an evaluator precondition | A: parse the amendment's admissible-year map and excluded instruments and reject out-of-cohort observations/bundles before extraction; B: require a frozen cohort manifest passed to the evaluator and validate bundle labels one-to-one; C: enforce only upstream with a recorded attestation checked by the runner | A + B | Excluded `GOOGLUSUSD` or a non-admissible year errors before preflight; the 14 approved instrument-year slices pass; a protocol missing/contradicting the cohort map fails validation | Verified | Audit finding; no diagnosis id; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |
| AUD-2026-12-16-09 | Minor | governance / gates | Matched-cell non-overlap counts count both rows of each pair as separate windows | `model_characterization.rs:444-471,626` returns both event and control rows at a selected bar; `Preflight::count` uses `.len()`; `tests.rs:328-345` has 240 pairs and only checks `non_overlapping_windows >= 60` | A matched cell can satisfy `min_non_overlap >= 50` with as few as 25 non-overlapping pair positions, bypassing the intended window count | A: count distinct selected `(stratum, bar_index)` windows, one per matched pair, and set the threshold on that unit; B: define separate entry and pair thresholds in the protocol; C: drop non-overlap from matched cells if the matched-pair minimum is sufficient, with human protocol amendment | A | Paired fixture reports one non-overlap window per selected pair bar, not two; threshold failure/pass is tested against the intended unit | Verified | Audit finding; no diagnosis id; [Plan](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md), [Verification](../../reports/2026-12-16/rvol-evaluator-v2-validation.md) |

## 3. Finding detail

### AUD-2026-12-16-01 — Randomization resamples the observed labels

- Expected invariant: a randomization p-value is the tail probability of the observed contrast under a null distribution that breaks the association between group labels and outcomes while preserving the declared dependence structure.
- Observed: `block_stats` stores each block's positive/negative sums and counts; `resampled_effect` draws blocks with replacement and reuses those labelled sums. For a constant positive effect (+10 vs 0), every draw returns 10; `randomization_p` therefore returns `(1 + draws)/(1 + draws) = 1.0`, which `tests.rs:270-277` asserts as expected. The frozen charter's §6 item 4 specifies this same block-resampling procedure, so the defect is in both the contract and implementation.
- Root cause: block bootstrap of the observed contrast was labelled a randomization null; no label permutation, sign flip, or other null-generating operation exists.
- Impact: the randomization p-values in the development evidence (approximately 0.496–0.501 for evaluated cells) are an artifact of the procedure, not evidence of no effect. Because effort requires both randomization and shuffle controls to pass, the control gate is structurally unable to validate a positive effect.
- Affected contracts/docs: `docs/governance/2026-12-16/model-rvol-characterization.md:311-325`; `docs/reports/2026-12-16/rvol-characterization-development.md:74-79`; frozen development result JSON.
- Dependencies: Quant Researcher must define the design-specific null/exchangeability rule before a new protocol; Quant Validator verifies calibration; Engineering then implements.
- Effort: medium; statistical design is the larger part.

#### Options
A. Define a true design-specific null: permute group labels within justified blocks/strata for reading contrasts, and flip/permute event-control labels within pair-aware blocks for matched contrasts; implement and calibrate.
B. Replace randomization with an explicitly specified block-permutation test whose exchangeability is justified and checked across block-length sensitivity; retain bootstrap for intervals only.
C. Remove randomization from the pass gate until a calibrated null is independently validated, with a recorded human/Quant contract change.

#### Recommendation
A. A valid null must be defined before implementation; the constant-effect test should reject near alpha, not expect 1.0, and synthetic null/alternative fixtures must check Type I error and power.

#### Verification
Synthetic calibration suite: under generated null samples, rejection rate at the corrected alpha is within a declared Monte Carlo tolerance; under a strong constant effect, p is near the resolution floor; the paired and unpaired designs each have a fixture with known dependence and known answer. Determinism tests remain.

#### Links
Source: Diagnosis §1A.

### AUD-2026-12-16-02 — Overlapping horizon blocks are not independent clusters

- Expected invariant: the uncertainty/control method must account for every observation's forward-window overlap and the declared dependence structure.
- Observed: `block_len` uses `L = 20/40/80` equal to the forward horizon (or declared stride). A block labelled `floor(entry_bar / L)` contains entries whose forward windows extend up to the next block's entries; adjacent block windows overlap. `contrast_effect_se` sums influence per block and treats blocks as independent. `non_overlapping` selects the first eligible entry and then a fixed stride, so only one offset is tested. The same blocks feed `block_bootstrap_lcb`, `randomization_p`, and `shuffle_p`.
- Root cause: block boundaries were chosen from entry index with length equal to the horizon without accounting for window span across boundaries; dependence is asserted rather than shown.
- Impact: primary cluster SE, bootstrap LCB, randomization, shuffle, and non-overlap sensitivity can be miscalibrated. The diagnosis's concern is structural and applies to all evaluated cells, not only one metric.
- Affected contracts/docs: `docs/governance/2026-12-16/model-rvol-characterization.md:288-339`; evaluator module docs and `runner.rs:362-369` method labels.
- Dependencies: Quant Researcher selects the estimator (HAC/moving-block/other), block bandwidth, and sensitivity grid; Quant Validator independently verifies coverage/calibration on synthetic overlapping series.
- Effort: medium to large.

#### Options
A. Move primary uncertainty to a dependence-aware HAC estimator or moving-block bootstrap with an explicit bandwidth/block-length rule justified by forward-window overlap and sensitivity across choices.
B. Retain block clusters only with a construction that prevents windows from crossing cluster boundaries (for example block padding or non-overlapping selection), justified and tested; report block-length sensitivity.
C. Make a pre-registered non-overlapping selection the primary estimator and report all fixed-offset variants as robustness.

#### Recommendation
A, with B/C components: quantify sensitivity to block length/bandwidth and report every possible fixed non-overlap offset while retaining one pre-registered primary selection rule. Do not select the method after seeing RVOL outcomes.

#### Verification
Synthetic series with known autocorrelation/overlapping windows yields empirical coverage near the nominal level for the corrected lower bound; sensitivity table is emitted; all fixed offsets are enumerated deterministically. No dependence on hash iteration order or wall clock.

#### Links
Source: Diagnosis §1B.

### AUD-2026-12-16-03 — Pooled preflight and MDE bypass the charter's cell gates

- Expected invariant: the count preflight is evaluated per primary instrument-year cell; any failing cell stops the cell as underpowered before outcomes; power/MDE uses the actual design sample size, variance source, and dependence adjustment.
- Observed: `Preflight::count` aggregates all observations and `passes` compares pooled entries, clusters, non-overlap, and matched pairs to global minima. `extract` builds observations across all supplied bundles; `runner.rs:184-204` never partitions counts by `stratum`. `mde` receives `preflight.entries`, the protocol's fixed `variance_sigma = 1.0`, and `design_effect = 1.0`; matched pairs are represented as two rows per pair, doubling the count.
- Recorded effect: `rvol-characterization-development.json` reports B-RANGE with `matched_pairs: 2549` and `passes: true`. The data-quality report lists 14 admissible development instrument-years (EURUSD 3, XAUUSD 3, XAGUSD 1, ESANDP500 1, AAPL 2, NVDA 2, TSLA 2); the charter requires 200 matched pairs in each, which would require at least 2,800 total. B-RANGE therefore could not satisfy every per-cell minimum, yet was evaluated and retired as `fail` (development report line 42; closeout lines 23-27).
- Root cause: the implementation treats strata as pooled rows while the charter defines them as separate feasibility units; MDE was a single pooled normal approximation using pre-set convenience inputs.
- Impact: cells presumed underpowered can reach outcomes and be failed/retired; a weak instrument-year can be hidden by a strong one; understated MDE makes the power gate easier to pass; claim dispositions are not those required by the charter.
- Affected contracts/docs: `docs/governance/2026-12-16/model-rvol-characterization.md:363-386`; `docs/reports/2026-12-16/rvol-characterization-development.md`; `rvol-characterization-closeout.md`; claim statuses in `docs/registry/validation.json` require an append-only methodology review, not rewriting history.
- Dependencies: Quant Researcher defines the limiting-stratum power/variance convention; Quant Validator reproduces the gate; Data Steward confirms 14 admissible instrument-years.
- Effort: medium.

#### Options
A. Enforce per-stratum count minima before outcomes; report each stratum's entries/clusters/windows/pairs; stop the whole cell as underpowered if any declared stratum fails; compute MDE using actual group/pair counts from the limiting stratum, a pre-outcome variance assumption, and dependence adjustment.
B. Keep pooled statistics as descriptive only; require an approved pre-registered hierarchical/partial-pooling model for any inferential pass (a methodology change, not a rescue rule).
C. Re-express the family as separate per-stratum claims with a corresponding correction; explicitly account for the larger family.

#### Recommendation
A. The charter already defines per-instrument-year minimums and forbids pooled rescue. The only additional decision is the variance/dependence source for MDE, which must be frozen before outcomes and verified by Quant Validator.

#### Verification
B-RANGE fixture with the recorded 2,549 pairs across 14 cells produces `underpowered` with no effect/LCB/p-value fields; any single failing stratum does the same; a fixture where all 14 cells satisfy the minima proceeds; MDE uses pair/group counts and the declared variance source; tests cover each branch.

#### Links
Source: Diagnosis §1C; [Development report](../../reports/2026-12-16/rvol-characterization-development.md); [Closeout](../../reports/2026-12-16/rvol-characterization-closeout.md).

### AUD-2026-12-16-04 — Experiment A is an extreme-group contrast, not five-group monotonicity

- Expected invariant: Experiment A uses the five frozen RVOL groups and a pass requires both a positive high-minus-low lower bound and monotone ordering in the declared direction.
- Observed: `a_observation` classifies each reading into groups 0–4 but returns an observation only for group 4 (`positive=true`) or group 0 (`positive=false`); groups 1–3 return `None` at `extract.rs:237-241`. The runner has no monotonicity statistic or criterion (search for `monotonic` in the evaluator returns no implementation). The extractor test only asserts the high and low groups (`tests.rs:532-555`).
- Root cause: the observation schema has only a binary positive/negative group and no group ordinal; the outcome evaluator was written for a two-group contrast.
- Impact: the implemented A experiment tests only the tails; a non-monotone relationship with a large tail difference can pass the implemented rule, and the charter's five-group characterization claim is not implemented.
- Affected contracts/docs: `docs/governance/2026-12-16/model-rvol-characterization.md:131-147,398-399`; `Observation` schema; development result table.
- Dependencies: Quant Researcher must define the exact monotonicity statistic/criterion and error control before a new protocol; Quant Validator verifies.
- Effort: medium.

#### Options
A. Retain all five groups and implement the pre-registered monotonicity criterion alongside high–low; both must pass.
B. Redefine the claims explicitly as extreme-group contrasts, with a new protocol/human amendment and no retroactive change to the old claims.
C. Use a pre-registered ordered trend test over all five groups with a sign/direction requirement and corrected inference.

#### Recommendation
A. Preserve the charter's stated claim; B would narrow the question and cannot repair the historical claim. The exact criterion must be frozen before new outcomes and must not be chosen from the old data.

#### Verification
A fixture with a large positive high–low contrast but non-monotone intermediate means fails; a monotone five-group fixture passes only with all other gates; all five group counts/means and the monotonicity result are emitted.

#### Links
Source: Diagnosis §1D.

### AUD-2026-12-16-05 — Matched-pair extraction loses control time identity

- Expected invariant: a matched pair must retain both the event and control time identities needed by the dependence estimator; control observations remain real observations at their own bar positions.
- Observed: for B/C/D-B/E-B, the extractor builds an event observation then writes two rows using the event's `entry_bar` for both, the event's `year`, and `block_id(entry_bar, ...)` for both at `extract.rs:432-461`. For C, `extract.rs:406-430` creates one difference row per pair using the event's block. `Observation` has only stratum/block/bar/positive/value; there is no pair id and no control bar/timestamp/block. `tests.rs:575-576` explicitly asserts `event.bar_index == control.bar_index` and equal block IDs. The charter keys a matched pair by event bar (`:293-294`) but does not define how the control's own window dependence is represented.
- Root cause: the internal `Observation` shape was reused for paired data by copying the event metadata to both rows instead of defining a pair-aware record.
- Impact: control outcomes are assigned dependence at the event's time; matched pairs from different calendar locations are correlated by construction but the estimator cannot see their true blocks. Cluster SE, bootstrap, and permutation p-values for matched cells are not trustworthy.
- Affected contracts/docs: `docs/governance/2026-12-16/model-rvol-characterization.md:288-303`; `Observation` API; extractor tests; B/C/D-B/E-B outputs.
- Dependencies: Quant Researcher defines pair-aware dependence/cluster construction; Quant Validator verifies synthetic pair cases; Engineering changes extractor and estimation.
- Effort: medium to large.

#### Options
A. Preserve event and control timestamp/block in a pair record and use pair-aware dependence (pair IDs plus each side's temporal block, or an explicitly justified multiway/conservative cluster rule) for SE/bootstrap/permutation.
B. Restrict control matching to the same temporal block/adjacent bars so a shared key is valid; report reduced coverage and preflight impact.
C. Use an unpaired control design with time/volatility strata and explicit covariance, avoiding a false pair identity.

#### Recommendation
A. It preserves the charter's matched-pair design while making the temporal dependence estimable; the revised contract must state the exact estimator and pair cluster rule before implementation.

#### Verification
A fixture whose event and control lie in different blocks retains both original bar/timestamp/block values; a pair-aware SE matches an independent hand calculation; the existing equal-block assertion is replaced by an identity test; bootstrap/permutation fixtures cover mixed-block pairs.

#### Links
Source: Diagnosis §1E.

### AUD-2026-12-16-06 — Timestamp continuity and recorded gaps are not enforced

- Expected invariant: a forward window represents the declared elapsed horizon (20 hours for E, etc.) with contiguous bars at the declared timeframe; a recorded gap or non-monotonic/duplicate timestamp prevents the window from being used.
- Observed: `window` binary-searches the entry bar and checks only bar-index increments (`bar == entry_bar + offset`); `load_bars` sorts by `bar` and checks duplicates but never validates timestamps; the extractor checks only that entry and window-end years match. `is_purged` implements a gap/boundary check but is never called outside tests. `extract.rs` has no gap-list input or timestamp-delta check.
- Root cause: bar index is treated as time; gap handling exists only as an unused helper.
- Impact: on data with recorded market closures, 80 consecutive 15m bar numbers can span more/less than 20 elapsed hours; the 15m portability comparison is not an equal-time horizon and forward windows can cross gaps. Non-monotonic timestamps can enter a window.
- Affected contracts/docs: `docs/governance/2026-12-16/model-rvol-characterization.md:244-247,340-343`; `extract.rs` module doc claims gap-crossing purge; 15m E claim interpretation.
- Dependencies: Data Steward confirms gap representation in published bundles; Quant Researcher freezes timestamp-aware horizon/purge rule; Quant Validator verifies.
- Effort: medium.

#### Options
A. Validate unique monotonic timestamps at load; enforce exact declared cadence within each window; define the horizon in elapsed seconds and purge when a gap or missing expected timestamp occurs; wire the existing gap purge into extraction and report it.
B. Use elapsed timestamps as the horizon endpoint and allow only complete exact-cadence windows; otherwise purge with a coverage report.
C. Reject a bundle outright when any requested window contains a recorded gap, rather than per-entry purging.

#### Recommendation
A. It matches the charter's fail-closed gap rule and makes 15m/1h horizons elapsed-time comparable; the exact gap representation must be read from published data rather than inferred from bar number.

#### Verification
A fixture with 79 consecutive 15m bar numbers across a weekend timestamp jump produces no window for that entry and reports a purge; non-monotonic/duplicate timestamps error; an 80-bar exact-cadence 15m window still produces the expected 20-hour outcome; a gap-crossing test exercises the production extractor, not only `is_purged`.

#### Links
Source: Diagnosis §1E.

### AUD-2026-12-16-07 — Singleton strata are dropped from cluster variance

- Expected invariant: every observation contributing to the contrast must contribute its cluster influence to the standard error, or the estimator must fail closed when a cluster variance is not defined.
- Observed: `contrast_effect_se` adds mean influences to clusters, groups by stratum, then for each stratum `if j <= 1 { continue; }`; `defined` is set only for multi-cluster strata. A stratum with one cluster is silently omitted from `variance`, while its observations remain in the numerator means. The only test covers an input where every stratum has one cluster.
- Root cause: the `J/(J-1)` scaling cannot be computed for `J=1`, and the implementation chose to skip instead of reject or define a policy.
- Impact: with one singleton stratum plus other multi-cluster strata, the reported SE is understated; the corrected lower bound and control decisions can be wrong. This is reachable because the current pooled preflight does not require a minimum cluster count per stratum.
- Affected contracts/docs: `docs/governance/2026-12-16/model-rvol-characterization.md:288-303`; cluster SE contract/output.
- Dependencies: overlaps with AUD-2026-12-16-03; remediation should enforce both the per-stratum gate and a safe estimator.
- Effort: small.

#### Options
A. Return `None`/an explicit error whenever any contributing stratum has `J <= 1`; preflight also guarantees `J >= 2` per stratum.
B. Define a pre-registered finite-sample variance policy for singleton strata and include their contribution (not silently skip).
C. Pool singleton strata under an approved rule with explicit justification and tests.

#### Recommendation
A. Fail closed is consistent with the evaluator's other undefined-contrast behavior and no post-hoc pooling.

#### Verification
A mixed fixture with one singleton stratum and one multi-cluster stratum returns no contrast; a multi-stratum fixture with all `J >= 2` matches the hand-computed influence sum; the per-stratum preflight test rejects the singleton case.

#### Links
Audit finding; no diagnosis ID.

### AUD-2026-12-16-08 — Protocol amendment cohort is not parsed or enforced

- Expected invariant: a frozen protocol's admissible instrument-year cohort and excluded instruments are evaluator preconditions, not only descriptive metadata.
- Observed: `protocol.json` carries `.amendment.excluded_instruments` (`GOOGLUSUSD`) and `.amendment.development_parameters.admissible_years` (14 instrument-year slices), but `Protocol::parse` ignores both; a grep for `admissible`, `excluded_instruments`, `amendment`, or `development_parameters` in the evaluator returns no matches. The CLI accepts any `--bundle INSTRUMENT=DIR` labels and derives strata from supplied bundle years; `runner.rs` never checks the cohort.
- Root cause: protocol schema validation covers cells and statistical thresholds but not the amended data-cohort fields; the runner trusts operator-supplied bundles.
- Impact: an excluded instrument or inadmissible instrument-year can enter extraction, preflight, and outcomes; the data-quality gate is not enforced by the evaluator and results can mix eligible and ineligible data.
- Affected contracts/docs: `config/research/PROGRAM-2026-12-16-01/protocol.json`; `docs/reports/2026-12-16/rvol-development-data-quality.md`; protocol parser and runner docs.
- Dependencies: Data Steward confirms the authoritative admissible-year map; Engineering adds parsing/validation after methodology approval; no new data admission decision is made by this audit.
- Effort: small to medium.

#### Options
A. Parse the amendment's admissible-year map and excluded instruments in the protocol; validate/reject observations and bundle labels outside the cohort before extraction; include the map in protocol validation.
B. Require a separate frozen cohort manifest with exact instrument-year bundle identities and validate the runner's bundle arguments one-to-one.
C. Enforce only in upstream data preparation with a recorded attestation checked by the runner.

#### Recommendation
A + B. The evaluator should not rely on operator convention for a gate that determines which strata are admissible; a manifest makes the 14-slice mapping explicit and reproducible.

#### Verification
A fixture naming `GOOGLUSUSD` or a year outside the map fails before preflight; the 14 approved slices pass; a protocol missing the required amendment fields fails validation; no output file is written on cohort mismatch.

#### Links
Audit finding; no diagnosis ID.

### AUD-2026-12-16-09 — Non-overlap window count double-counts paired rows

- Expected invariant: `min_non_overlap` counts non-overlapping windows/pair positions, not arbitrary observation rows.
- Observed: `non_overlapping` selects all rows at an eligible bar and returns both positive/negative rows for a matched pair; `Preflight::count` uses `non_overlapping(...).len()`. A cell with 240 matched pairs is counted as at least 120 selected rows for 60 pair positions. The test at `tests.rs:342` asserts only `>= 60` and does not pin the unit.
- Root cause: a row-level helper is used for a window-level threshold without normalizing matched pairs.
- Impact: a matched cell needing 50 non-overlapping windows can pass with 25 pair positions, weakening the count gate.
- Affected contracts/docs: `docs/governance/2026-12-16/model-rvol-characterization.md:326-333,363-375`; `Preflight` output.
- Dependencies: none; should be fixed with per-stratum preflight work.
- Effort: small.

#### Options
A. Count distinct selected `(stratum, bar_index)` windows, one per matched pair, and apply the threshold to that unit.
B. Freeze separate thresholds for independent entries and matched-pair windows in the protocol.
C. Remove non-overlap from matched cells where the matched-pair minimum already applies, with a human-approved protocol amendment.

#### Recommendation
A. It preserves the intended preflight unit without changing the stated threshold.

#### Verification
A paired fixture with 60 selected pair positions reports 60 non-overlap windows, not 120; a 49-window fixture fails and a 50-window fixture passes under the corresponding other minima.

#### Links
Audit finding; no diagnosis ID.

## 4. Reproduction and limits

- Code evidence: `nl -ba crates/quantrule-governance/src/improvement/model_characterization.rs | sed -n '32-74,203-353,444-487,604-675p'` (the exact line ranges in the table); `nl -ba crates/quantrule-governance/src/improvement/model_characterization/extract.rs | sed -n '93-165,206-256,342-485p'`; `nl -ba crates/quantrule-governance/src/improvement/model_characterization/tests.rs | sed -n '243-280,328-345,532-579p'`.
- Contract evidence: `nl -ba docs/governance/2026-12-16/model-rvol-characterization.md | sed -n '131-147,244-247,288-343,363-399p'`.
- Recorded outcome evidence: `jq '.cells[] | select(.cell_id=="RVOL-CHAR-B-RANGE")' docs/reports/2026-12-16/rvol-characterization-development.json` reports `matched_pairs: 2549` and `passes: true`; `sed -n '17-26p' docs/reports/2026-12-16/rvol-development-data-quality.md` lists 14 admissible instrument-years; `sed -n '88-96p' docs/reports/2026-12-16/rvol-characterization-development.md` records B-RANGE as retired.
- Existing test run: `cargo test -p quantrule-governance model_characterization` passed 23 tests; the passing suite includes `a_paired_block_contrast_is_invariant_under_block_resampling` and `the_extractor_matches_event_and_control_readings_within_tolerance`, which codify the defective randomization and matched-pair identity behavior. Passing tests are not evidence that these defects are absent.
- Limits: the audit did not run the 26-cell evaluator against the local 14 model bundles or recompute every p-value/LCB from raw readings; those bundles are local data and not in the frozen snapshot. The audit did not audit the data-admission pipeline, the model indicator implementations, or the accepted `MODEL-2026-12-15-01` baseline. It did not modify code, tests, claims, registries, or published evidence.
- Disposition note for the Planner: this audit does not modify `docs/improvement/INVALIDATIONS.md` or claim records. Because no accepted baseline used these verdicts, no baseline invalidation is indicated; the Planner should route the RVOL development closeout and retired/pending claim statuses to an append-only methodology advisory under the owning workflow, without upgrading any claim.
