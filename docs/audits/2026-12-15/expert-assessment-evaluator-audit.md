# Expert-Assessment Evaluator Audit — 2026-12-15

- Date: 2026-12-15 (UTC)
- Baseline: commit `f3899c12` on `main`; `git status --short --branch` reported a clean tree
- Status: Published
- Source: accepted diagnosis [`ASSESS-2026-12-14-01`](../../assessments/2026-12-14/diagnosis/ASSESS-2026-12-14-01.md)
- Remediation plan: [`assess-2026-12-14-01-evaluator-remediation.md`](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md) (Verified)
- Scope: evaluator correctness findings raised by the expert diagnosis; read-only verification against the current Rust implementation and contracts
- Method: read-only code inspection and reproducible file:line evidence; no code, test, issue, or pull-request change was made while auditing
- Claim type: Behaviour Claim

## 1. Summary

The expert diagnosis identified eight evaluator defects and a ninth priority item
(continuous timestamp and bar-continuity checks). All nine are confirmed in the
current tree at `f3899c12`. The defects are in the research evaluator and model
spec prediction layer, not in the live model signal path, but they can make a
claim verdict or reported metric wrong without an error.

**5 Critical, 4 Major** findings:

- Critical: identical MFE/MAE formulas, identical drawdown/tail-loss formulas,
  fail-open split handling for missing timestamps, silent unknown-metric
  fallback, and a confidence bound computed for the wrong contrast.
- Major: incomplete risk calibration verdict, bundle-count replication
  overstating independent instruments, correlated events voting separately, and
  missing continuous timestamp/bar-continuity checks.

The findings are verified against code and existing tests; the expert's
statements about previous run outcomes are not independently reproduced here.
The remediation plan splits implementation into evaluator correctness,
contract/test work, invalidation review, and Quant Validator evidence.

## 2. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-15-01 | Critical | governance / evaluator | `mfe_atr` and `mae_atr` are mathematically identical | `crates/quantrule-governance/src/improvement/model_claim.rs:738-739` computes both as `max(max_high-close, close-min_low)/atr` with reversed order of the same two operands | Two separate magnitude metrics publish the same value; either metric cannot distinguish favorable from adverse excursion | A: define separate directional MFE/MAE formulas and contract; B: remove/rename the metrics until defined; C: keep one combined excursion metric | A | A fixture with a path that has unequal upside and downside excursions produces distinct MFE and MAE; golden/contract test passes | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |
| AUD-2026-12-15-02 | Critical | governance / evaluator | `drawdown_atr` and `tail_loss_atr` use the same entry-close-to-minimum-close formula | `crates/quantrule-governance/src/improvement/model_claim.rs:737` handles both names with `max(0, entry.close - min_close) / atr`; `docs/model/2026-12-14/typed-claims.md:63` lists them as distinct risk targets | A peak-to-trough drawdown and a tail-loss statistic are published as one entry-to-close-minimum number; the metric names overstate what is measured | A: define drawdown as peak-to-trough over the forward close path and tail loss as an adverse-close tail metric; B: rename the current metric to entry-to-min-close adverse excursion; C: remove one metric | A, with the explicit formulas added to the claim contract | A path with a first rise, then a peak, then a deeper trough produces `drawdown_atr` different from `tail_loss_atr`; a golden case matches both definitions | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |
| AUD-2026-12-15-03 | Critical | governance / data integrity | Missing timestamps pass split validation | `crates/quantrule-governance/src/improvement/model_claim.rs:744-748` uses `timestamp.is_none_or(...)`; the model-prediction evaluator has the same fail-open pattern for entry and exit timestamps at `crates/quantrule-governance/src/improvement/model_prediction.rs:508-521` and in base statistics at `crates/quantrule-governance/src/improvement/model_prediction/eval_body.inc:196-204` | An observation with a missing timestamp can be counted inside a validation partition; partition integrity is bypassed silently | A: fail closed and reject/skip untimestamped entries with a purge/rejection count; B: reject the entire bundle when a split is requested and a timestamp is missing; C: require timestamps in the bundle schema | A, with a regression test proving missing timestamps are never eligible | A bundle with missing timestamps and split bounds produces zero eligible entries (or an explicit error under B); a matching prediction-evaluator test passes | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |
| AUD-2026-12-15-04 | Critical | governance / evaluator | Unknown metrics silently fall back to absolute return divided by ATR | `crates/quantrule-governance/src/improvement/model_claim.rs:733-741`: the `_` arm returns `(exit - entry.close).abs() / atr` for any unknown metric | A misspelled/unsupported claim metric silently evaluates a different hypothesis and can produce a verdict | A: return a hard error for any unsupported metric at claim load/evaluation; B: require an explicit metric registry; C: log and skip | A, plus a contract validation test | A claim with an unknown metric returns an error naming the metric and writes no verdict; every registered metric is handled explicitly | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |
| AUD-2026-12-15-05 | Critical | governance / statistics | Magnitude confidence bounds use the full-sample mean standard error instead of the contrast standard error | `crates/quantrule-governance/src/improvement/model_claim.rs:806-822` computes `high-low` difference but subtracts `1.96 * mean_se(entries, horizon)`; the event branch at `:756-787` likewise uses the conditional-entry mean SE with a conditional-minus-baseline effect; `stats.rs:68-103` computes one-sample cluster SE only | The LCB does not represent uncertainty of the high-versus-low (or event-versus-baseline) contrast; a claim can pass or fail on the wrong standard error | A: compute a cluster-robust SE for the actual difference contrast (influence-function/covariance aware); B: use seeded paired cluster bootstrap for the contrast; C: suppress LCB until the contrast estimator is implemented | A, cross-checked against a seeded cluster-bootstrap fixture | A synthetic two-group fixture with known unequal variances/dependence produces the contrast SE, not the one-sample SE; event and magnitude LCB tests pass | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |
| AUD-2026-12-15-06 | Major | governance / risk | Risk calibration verdict does not enforce the declared calibration contract | `docs/model/2026-12-14/typed-claims.md:63` and `crates/quantrule-governance/src/checks/validation.rs:500-522` accept `target_coverage`, `min_rank_ic`, or `min_ratio`; `model_claim.rs:834-849` reads only `min_rank_ic` and `min_ratio`; `effect_for` at `:782-799` returns no coverage or interval for risk; `verdict_for` returns fail only on those two thresholds | `target_coverage` is accepted by the registry but ignored by the evaluator; risk claims lack inferential depth and calibration/discrimination verdict completeness promised by the contract | A: implement target coverage, clustered inference, stability metrics, and require all pre-registered criteria; B: restrict risk claims to descriptive reports until the contract is fixed; C: remove risk claims from evaluation | A after Quant Researcher fixes the `target_coverage` definition in the contract | A risk claim with declared `target_coverage` cannot pass when coverage is below target; `min_rank_ic`, `min_ratio`, coverage, stability, and clustered interval are reported; negative fixtures fail | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |
| AUD-2026-12-15-07 | Major | governance / replication | Instrument replication counts bundles, not independent instruments | `crates/quantrule-governance/src/improvement/model_prediction/eval_body.inc:357-359` counts each `BundleData` whose `instrument_metric` is positive; `instrument_metrics` at `:373-375` keys by bundle name; `evaluate_bundle` uses the passed label rather than provenance instrument at `model_prediction.rs:446-544` | Multiple years of BTCUSDT can satisfy the independent-instrument criterion; replication is overstated and conflates asset breadth with year stability | A: resolve each bundle’s instrument identity from provenance/metadata, count distinct instruments for replication, and report year/regime stability separately; B: require unique instrument labels and one bundle per instrument; C: drop replication from the gate | A, with a contract schema for instrument and regime labels | Two same-instrument year bundles count as one instrument; two distinct instruments count as two; year/regime stability reported separately and tested | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |
| AUD-2026-12-15-08 | Major | model / governance | Correlated event codes can contribute separate votes in the same bar | `crates/quantrule-model/src/spec/v2.rs:742-799` deduplicates only `(bar, event_code)` at `:775`; distinct codes from the same economic/reading family add separate long/short votes; no family/group dependency is consulted | Correlated events such as an EMA cross, MACD cross, and RSI transition can satisfy `min_votes` as if independent, violating the no-double-counting invariant | A: define vote groups/families and deduplicate per group/bar with an explicit same-group conflict rule; B: explicit dependency model in the spec; C: validate that a vote spec declares at most one event per family | A, with the family/group definition recorded in the model contract and approved by Quant Researcher/Validator | Two correlated family events in one bar contribute one grouped vote; independent-family events still contribute separately; conflicting same-family votes resolve deterministically; spec validation and tests pass | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |
| AUD-2026-12-15-09 | Major | governance / data integrity | Evaluators do not validate continuous timestamps or bar sequence | `crates/quantrule-governance/src/improvement/model_claim.rs:515-567` sorts rows by bar and parses timestamps optionally without checking step/continuity; `crates/quantrule-governance/src/improvement/model_prediction.rs:486-521` processes predictions/rows; `model_prediction/eval_body.inc:67-145` checks duplicate prediction bars at `:91-96` but does not validate monotonic timestamps, bar gaps, or timestamp spacing; outcomes index `index + horizon` without continuity checks at `model_claim.rs:709-741` and `model_prediction/eval_body.inc:150-185` | Gapped/non-continuous bars or mismatched timestamps are evaluated as a horizon window; a `horizon_bars` outcome can span a data gap, and exit-timestamp partition checks can be bypassed | A: validate strictly increasing bar/timestamp continuity (bar step 1, timestamp step `timeframe_secs`) at load and fail closed on gaps; B: allow gaps with explicit gap-spanning outcome exclusion and purge count; C: document gaps unsupported and reject non-contiguous bundles | A, with a documented gap policy and fixture tests | Missing/duplicate/out-of-order bar or timestamp, and a gap inside the outcome window, are rejected or excluded per the approved policy; tests cover each case in both evaluators | Verified | [Plan](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md), [Validation](../../reports/2026-12-15/evaluator-remediation-validation.md) |

## 3. Finding detail

### AUD-2026-12-15-01 — MFE and MAE are the same calculation

- Expected invariant: `mfe_atr` is a favorable excursion and `mae_atr` is an adverse excursion, each with an explicit direction/sign convention and independent formula.
- Observed: `model_claim.rs:738` computes `((max_high - entry.close).max(entry.close - min_low)) / atr`; `:739` computes `((entry.close - min_low).max(max_high - entry.close)) / atr`. Both are the same maximum of the two magnitudes.
- Root cause: both match arms were implemented as an order-reversed pair of the same symmetric expression without a separate directional definition.
- Impact: magnitude claim reports publish identical MFE and MAE; neither metric identifies favorable versus adverse movement; any claim using one cannot be distinguished from the other.
- Affected contracts/docs: `docs/model/2026-12-14/typed-claims.md`, magnitude metric definitions, `docs/report`/claim Markdown if it renders both.
- Dependencies: Quant Researcher defines the long/short or direction-neutral convention; Quant Validator verifies the change and existing evidence impact.
- Effort: small.

#### Options
A. Define separate directional MFE and MAE formulas in the contract and implement them.
B. Remove the ambiguous pair and keep one named excursion metric.
C. Keep both names but document the identical behavior as an alias.

#### Recommendation
A. The expert diagnosis explicitly requires directional favorable/adverse excursions; aliasing or returning a symmetric maximum does not satisfy the metric names. The contract must state the entry side (or direction mapping) before code changes.

#### Verification
A fixture whose path has a large favorable high and a small adverse low (and the inverse) yields distinct `mfe_atr` and `mae_atr` values matching the contract; a property test asserts both are non-negative and finite.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis §6.

### AUD-2026-12-15-02 — Drawdown and tail loss are the same calculation

- Expected invariant: `drawdown_atr` measures a peak-to-trough capital/path decline over the outcome window; `tail_loss_atr` measures an independently defined adverse tail loss.
- Observed: `model_claim.rs:737` maps both metric names to `((entry.close - min_close).max(0.0)) / atr`. This is neither a peak-to-trough calculation nor an independent tail statistic.
- Root cause: one entry-close-to-minimum-close expression was shared by both names.
- Impact: risk claim metrics are misnamed and collapse two distinct risk characteristics; strategy sizing/risk interpretation is misleading; existing claims using these metrics must be revisited.
- Affected contracts/docs: `docs/model/2026-12-14/typed-claims.md`, risk metric definitions, `docs/registry/validation.json` risk claims `drawdown_atr`/`tail_loss_atr`, report evidence.
- Dependencies: Quant Researcher defines drawdown/tail-loss semantics; Quant Validator signs off; if historical reports are rewritten, add a dated addendum rather than altering published evidence.
- Effort: small to medium.

#### Options
A. Define drawdown as the maximum peak-to-trough decline of the forward close path (starting peak includes entry close) and tail loss as an adverse-close or lower-tail excursion, both normalized by ATR at entry.
B. Keep the current calculation under a neutral name (`min_close_adverse_atr`) and limit `drawdown_atr`/`tail_loss_atr` to explanatory aliases.
C. Remove one or both metrics from the claim contract until a full risk model exists.

#### Recommendation
A. It preserves the metric names promised by the claim contract while making the calculations independently checkable. Tail-loss semantics should be explicitly specified rather than left to a ranking proxy.

#### Verification
A path with rise-then-peak-then-trough has drawdown greater than the entry-close-to-minimum-close loss; a path with a shallow trough but deep close loss distinguishes tail loss; golden fixture and risk-claim evaluation tests pass.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis §6.

### AUD-2026-12-15-03 — Missing timestamps fail open in split validation

- Expected invariant: a split boundary can only be evaluated with a known timestamp; missing timestamp is not eligible for a validation partition and is rejected/counted.
- Observed: `within_split` (`model_claim.rs:744-748`) returns `true` when `timestamp` is `None`; it is called from indicator entries `:595`, all-bar entries `:621`, and event entries `:695`. In `model_prediction.rs`, `evaluate_bundle` only purges when `timestamp` is `Some` (`:508-521`), and `base_statistics` similarly checks only `if let Some(timestamp)` (`model_prediction/eval_body.inc:196-204`); `read_predictions` parses timestamps optionally and sorts by bar (`eval_body.inc:67-98`), while `read_readings` does the same (`eval_body.inc:100-145`).
- Root cause: optional timestamp represented as `None` was treated as “unbounded” instead of “unverifiable/fail closed”.
- Impact: partition enforcement is bypassable by missing timestamps; observations can be counted in restricted validation windows without proof they belong there.
- Affected contracts/docs: `docs/workflows/model-research.md`, `docs/model/2026-12-14/typed-claims.md`, evaluator outputs/limitations.
- Dependencies: none; test fixtures must include timestamped and untimestamped rows.
- Effort: small.

#### Options
A. Fail closed per row (reject/skip and report rejected count) whenever a split is active and timestamp is missing.
B. Reject the entire bundle/evaluation with an explicit error when a split is active and any required timestamp is missing.
C. Require a timestamp column and non-null values in the bundle schema at load time (strongest validation) while also failing closed in filtering.

#### Recommendation
A + C: reject malformed dataset rows at load where the evaluator requires timestamps, and ensure no missing timestamp can pass a split filter. B is acceptable when the evaluator is run on a controlled validation partition and the operator prefers immediate failure.

#### Verification
A fixture with rows lacking timestamps and a split window produces zero eligible entries (or the chosen load error) with a reported rejection; the same test covers both `model_claim` and `model_prediction` split paths.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis §6.

### AUD-2026-12-15-04 — Unknown metrics fall back to `abs_return_atr`

- Expected invariant: every evaluated metric is a registered/supported metric; an unrecognized metric is an error, not a silent substitution.
- Observed: `outcome_for` (`model_claim.rs:733-741`) has only explicit arms for six metrics and `_ => Some((exit - entry.close).abs() / atr)`. `load_claim` (`model_claim.rs:235-273`) does not validate `metric`; `verdict_for` still evaluates it.
- Root cause: default match arm was used as a catch-all fallback.
- Impact: misspelled or unsupported metric names silently evaluate absolute return / ATR and can report a pass/fail under the wrong hypothesis; contradiction with research integrity.
- Affected contracts/docs: `docs/registry/validation.json` metric allowlist, `docs/model/2026-12-14/typed-claims.md`, evaluator CLI error behavior.
- Dependencies: none, but existing registry claims must be checked against the explicit metric set.
- Effort: small.

#### Options
A. Return a hard error from claim loading/evaluation when `metric` is not in the supported explicit set; keep the supported set in one shared function tested against the registry.
B. Add a registry-driven metric dispatch table and fail unknown values at load.
C. Warn and skip unknown-metric claims.

#### Recommendation
A/B combined: single explicit metric dispatcher or validation table, fail with the metric name and supported list; add a negative test.

#### Verification
A claim with `metric: "abs_retrun_atr"` fails before producing `claim.json`/`claim.md`; every registered magnitude/risk metric resolves; tests cover fallback removal.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis §6.

### AUD-2026-12-15-05 — Confidence bounds do not match the tested contrast

- Expected invariant: the confidence bound for a difference/effect uses the sampling uncertainty of that contrast, respecting bundle/bar clustering.
- Observed: `effect_for` for magnitude computes high-half minus low-half (`model_claim.rs:806-818`) but uses `mean_se(entries, claim.horizon)` (`:819-822`), which is the cluster SE of the single sample mean (`stats.rs:68-103`), not the high/low contrast. The event branch (`:756-787`) uses `mean_se(entries, claim.horizon)` against `conditional - baseline` (the baseline mean and its dependence are ignored). Risk branch returns no LCB (`:782-799`).
- Root cause: one-sample cluster SE helper was reused for all effect types.
- Impact: LCB is statistically wrong for magnitude/event effects; claims can pass or fail the `effect_lcb > 0` gate for the wrong reason; reported intervals cannot be trusted.
- Affected contracts/docs: `docs/model/2026-12-14/typed-claims.md` evaluation method; output `effect_lcb`; existing claim reports using magnitude/event LCBs.
- Dependencies: Quant Researcher/Validator align on the estimator; deterministic seed if bootstrap; tests with dependence.
- Effort: medium.

#### Options
A. Implement cluster-robust variance for the difference of two means (bundle/bar blocks), returning the contrast SE for high-low and conditional-baseline effects.
B. Use a deterministic seeded cluster bootstrap of the contrast and report its percentile LCB, with deterministic tests.
C. Suppress `effect_lcb` for affected claims and fail closed on the LCB criterion until a valid estimator exists.

#### Recommendation
A, with B as an independent cross-check in tests. The estimator should state how overlapping outcome horizons and horizon gaps are clustered, matching the existing `mean_se` block definition or documenting a stronger one.

#### Verification
A deterministic fixture with two groups of different variance and within-cluster dependence yields the analytic contrast SE and a contrasting wrong one-sample value; LCB matches the contract; no test relies on the old `mean_se(entries)` shortcut; output includes the method name/version.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis §6.

### AUD-2026-12-15-06 — Risk calibration verdict ignores `target_coverage` and lacks inference

- Expected invariant: risk claims are judged on their declared calibration/discrimination/coverage contract; every accepted `calibration` key changes the verdict; interval/depth is reported.
- Observed: validation checker accepts `target_coverage`, `min_rank_ic`, or `min_ratio` (`crates/quantrule-governance/src/checks/validation.rs:500-522`); `verdict_for` (`model_claim.rs:834-849`) reads only `min_rank_ic` and `min_ratio`; `effect_for` for risk (`:782-799`) returns rank IC and top/bottom ratio only, with `value = rank_ic`, `lcb = None`; no coverage computation exists in `model_claim.rs` or `stats.rs` (grep `target_coverage` finds only docs/schema).
- Root cause: risk branch predates the typed-claim contract and was never extended to the full calibration contract.
- Impact: a risk claim with `target_coverage` can pass without coverage; risk outputs lack the inferential depth/calibration evidence promised by the contract; registry accepts fields the evaluator cannot enforce.
- Affected contracts/docs: `docs/model/2026-12-14/typed-claims.md`, `docs/registry/validation.json` risk claims, validation checker, risk claim output/report.
- Dependencies: Quant Researcher must define `target_coverage` semantics and the risk-specific test/target; Quant Validator verifies; may invalidate prior risk-pilot results.
- Effort: medium.

#### Options
A. Implement the full risk calibration contract (target coverage, discrimination/rank IC with clustered uncertainty, top/bottom ratio/monotonicity, stability by instrument/regime) and require all declared gates in `verdict_for`.
B. Keep risk claims descriptive-only until the contract and evaluator match; reject/disable risk passes.
C. Remove risk claims from the evaluable claim types.

#### Recommendation
A only after the `target_coverage` definition is written into `docs/model/2026-12-14/typed-claims.md`; B is the safe interim fallback if approval is delayed.

#### Verification
A risk claim fixture with coverage below `target_coverage` fails; one meeting all declared criteria passes; rank IC/coverage/stability and intervals are present in `claim.json`; negative fixtures cover each declared calibration key.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis §6.

### AUD-2026-12-15-07 — Instrument replication counts bundles, not instruments

- Expected invariant: replication counts independent instruments; years of the same instrument are stability folds, not independent replication.
- Observed: `positive_instruments` (`model_prediction/eval_body.inc:357-359`) iterates `bundles.len()` and counts each positive `instrument_metric`; `instrument_metrics` keys by `bundle.name` (`:373-375`); bundle labels come from `--bundle NAME=DIR` and are not resolved to provenance `instrument` (`model_prediction.rs:345` reads provenance only for `spec_id`/`family`; `evaluate_bundle` at `:420-566` uses the bundle label as `BundleData.name` at `:556-557`); `grade` uses `metrics.replication >= args.min_instruments` (`:604`).
- Root cause: bundle label was assumed to be an instrument identity; no separate instrument metadata or fold grouping exists in the metric set.
- Impact: BTCUSDT 2018 + BTCUSDT 2019 satisfies `min_instruments=2`; independent-instrument replication is overstated; baseline/strategy gates could pass on one asset.
- Affected contracts/docs: `docs/architecture/identity-and-naming.md`/bundle provenance schema, `docs/workflows/model-research.md`, model-prediction output/report schema, existing folded metrics (`folds` currently year-only).
- Dependencies: bundle provenance schema agreement for instrument/regime labels; Quant Researcher defines how regime labels are assigned; no new market data required for unit tests.
- Effort: medium.

#### Options
A. Resolve every bundle to an instrument identity from provenance/validated metadata; count distinct instruments for replication, and report year stability and regime stability as separate metrics/criteria.
B. Require `--bundle` labels to be unique instrument IDs and reject duplicate instrument IDs in one evaluation.
C. Drop replication from the grade until multi-instrument data is available.

#### Recommendation
A with B validation: reject an evaluation whose bundle metadata cannot establish distinct instrument identities; keep year folds and add regime folds explicitly. A uses existing provenance `instrument` where available; the plan should define the fallback when provenance lacks it.

#### Verification
Two bundles for the same provenance instrument count as one replicated instrument and fail `min_instruments=2`; two distinct provenance instruments count two; year stability differs from instrument replication in a fixture; output separates `instruments`, `year_folds`, and `regime_folds`.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis §6.

### AUD-2026-12-15-08 — Correlated event codes can add separate votes

- Expected invariant: correlated events/readings do not count as independent votes; one occurrence/information group contributes at most one vote per bar.
- Observed: `predict` (`crates/quantrule-model/src/spec/v2.rs:742-799`) builds `sides` by event code and deduplicates only `(bar, key)` at `:775`; there is no family/group mapping in `SpecPrediction` (`:85-99`) or validation (`:322-410`); event families exist as `FAMILIES` in `crates/quantrule-model/src/events/codes.rs:341-513` but are not consulted. `min_votes` therefore counts distinct correlated codes separately.
- Root cause: dedupe key stops at `(bar, event_code)`; the no-double-counting invariant is documented in `AGENTS.md` section 2 but not enforced in the prediction vote.
- Impact: an EMA cross, MACD cross, and RSI transition from the same price move may count as three independent votes; `min_votes` can be satisfied by correlated evidence; model-spec predictions can be overstated.
- Affected contracts/docs: `AGENTS.md` no-double-counting invariant, `docs/model/2026-12-14/typed-claims.md`/model spec contract, `docs/architecture/decision-layers.md` or model spec docs, spec validation tests.
- Dependencies: Quant Researcher defines vote groups/families and conflict resolution; Quant Developer implements; Quant Validator reproduces. This changes the model-spec prediction/vote behavior and needs the quant roles and an explicit model-change record.
- Effort: medium.

#### Options
A. Define explicit vote families/groups in the model spec or registry; count at most one vote per `(bar, group)` and define same-group long/short conflict behavior (e.g., net zero or invalidate).
B. Keep per-code votes but add an explicit dependency matrix and compute independent-group votes from it.
C. Validate that a vote spec selects at most one event per family and reject wider vote specs until a model exists.

#### Recommendation
A, using the registered event family/subtype metadata as the default group map where appropriate, with an explicit contract for same-group conflicts. The Quant Researcher must approve the grouping before implementation; C is the defensive interim guard.

#### Verification
Two correlated events from the same group at the same bar produce one group vote; events from independent groups produce separate votes; conflicting same-group directions are deterministic per contract; spec validation rejects unknown/ambiguous groups; tests cover `PredictionKind::Vote` and `PredictionKind::Direction`.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis §6.

### AUD-2026-12-15-09 — No continuous timestamp/bar-continuity validation

- Expected invariant: evaluator inputs have strictly ordered, continuous bars and timestamps consistent with `timeframe_secs`; a horizon outcome cannot silently span a missing bar or gap, and split/exit boundaries use known timestamps.
- Observed: `model_claim.rs:515-567` reads rows and sorts by `bar` without requiring timestamps or checking duplicates/continuity; `outcome_for` uses vector indexes `index + 1..=index + horizon` (`:709-741`). `model_prediction.rs:77-122` defines optional timestamps; `model_prediction/eval_body.inc:67-145` reads predictions/readings with optional timestamps; `read_predictions` rejects duplicate prediction bars at `:91-96` but does not validate timestamp monotonicity or bar continuity; `outcome_for` uses `index + horizon`; `base_statistics`/`evaluate_bundle` skip timestamp checks when missing. `tests` fixtures use regular 3600s bars but no negative continuity test was found (`model_claim/tests.rs:10-50`).
- Root cause: evaluator assumes CSV row index increments equal consecutive bars; no load-time continuity invariant or gap handling was implemented.
- Impact: a gap or misaligned timestamp inside a horizon is treated as consecutive bars; exit timestamps can cross a split boundary or a missing bar; horizon/bar counts are not guaranteed to mean elapsed bars; same defect can hide malformed data from research reports.
- Affected contracts/docs: bundle/readings schema, model-research workflow preflight, evaluator limitations, tests.
- Dependencies: Data Steward/Quant Researcher agree on whether exchange gaps are invalid or explicitly excluded; no new data needed for unit tests.
- Effort: medium.

#### Options
A. Fail closed at load on missing/duplicate/out-of-order timestamps, non-unit bar steps, or timestamp spacing != `timeframe_secs * bar_step`; reject non-continuous bundles or exclude gap-spanning outcomes with a purge count.
B. Allow legitimate gaps only with explicit gap metadata; reject any entry whose outcome window spans a gap, and report gap counts/rejections.
C. Document gaps as unsupported and rely on data version validation; no evaluator change.

#### Recommendation
A for strict unit fixtures and controlled research bundles; if production data legitimately contains exchange gaps, use B with explicit gap handling rather than silent index windows. The plan should record the chosen gap policy before implementation.

#### Verification
Fixtures with missing bar, duplicate bar, out-of-order timestamp, wrong timestamp spacing, and a gap inside the outcome window fail/are excluded per policy; a continuous fixture passes; tests cover both evaluators and timestamp-less split cases.

#### Links
Plan: [assess-2026-12-14-01-evaluator-remediation.md](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md). Source: expert diagnosis Priority 1 item 9 and §6.

## 4. Closure verification

- Implementation PR [#1697](https://github.com/quant-rule/quant-rule/pull/1697) merged at `d40542fb9d11524061e23ef2fce669f2edb1af50`; the implementation worktree and local/remote branch `fix/assess-2026-12-14-01-evaluator-remediation` were removed after the worktree check reported clean.
- On merged `main`, targeted regression tests reran successfully: `model_claim` 20 passed, `model_prediction` 10 passed, `model_eval` 3 passed, `quantrule-model spec::v2` 17 passed; `qr-governance check --all` reported `governance check ok`.
- The merged closure check was a sequential same-agent verifier pass, not an independent verifier or independent model judgment. The human remains the decision owner and final acceptance gate.

## 5. Limitations and unexamined areas

- This audit is a static code/contract verification of the expert diagnosis's evaluator findings; it did not rerun the original OHLCV experiments or reproduce the reported pilot statistics.
- The expert's additional implementation concerns (volume-profile proxy, RVOL denominator, volatility-asymmetry interpretation, overnight asymmetry, opening-range fade/sweep semantics) were not included in this audit's scope; they remain in the diagnosis for separate triage/model review.
- No code, tests, issues, or pull requests were modified by this audit; the remediation plan is proposed for human approval.
- Role execution was a sequential self-review pass by one agent session, not an independent agent or model review.
