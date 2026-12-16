# RVOL Characterization Evaluator v2 — Statistical Methodology

- Date: 2026-12-16 (UTC)
- Status: Approved (human, 2026-12-16; P1 gate; P2 implementation may start under the approved plan)
- Approved: Human, 2026-12-16 (UTC)
- Claim type: Behaviour Claim (research-evaluator contract; no model, strategy, or edge claim)
- Source audit: [`AUD-2026-12-16-01..09`](../../audits/2026-12-16/rvol-evaluator-audit.md)
- Source diagnosis: `ASSESS-2026-12-16-01` (`docs/assessments/2026-12-16/diagnosis/ASSESS-2026-12-16-01.md`)
- Remediation plan: [`rvol-evaluator-remediation.md`](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md) (Approved; P1)
- Existing charter: [`model-rvol-characterization.md`](model-rvol-characterization.md) (Revision 2; historical for v1)
- Existing protocol: `config/research/PROGRAM-2026-12-16-01/protocol.json` (v1; read-only historical input)
- Review: Quant Researcher pass followed by a sequential Quant Validator pass; not independent agents or independent model judgments. Human approval is required before P2 implementation.

## 1. Purpose and boundary

This addendum replaces the v1 characterization evaluator's invalid randomization
null, horizon-length independent blocks, pooled gates, incomplete Experiment A,
event-time-copied matched pairs, index-only windows, and unenforced cohort rules.
It freezes the v2 methodology before any v2 code or outcome is produced.

It does not change the model, data, accepted baseline `MODEL-2026-12-15-01`, or
the historical 26-cell RVOL artifacts. A v2 protocol and research run require a
separate human-approved research action after the evaluator is verified.

## 2. Versioning and v1 preservation

1. Add separate `quantrule.model-characterization/v2`,
   `quantrule.model-characterization-observations/v2`, and
   `quantrule.model-characterization-result/v2` schemas. V2 input is rejected
   by v1 and v1 input is rejected by v2.
2. Keep the v1 evaluator, protocol parser, observation parser, and output
   writers available for reproducing the frozen RVOL evidence. Do not change v1
   inputs, outputs, seeds, or result files. The historical 26-cell report/JSON
   and closeout hashes remain unchanged.
3. The v2 CLI accepts only v2 protocol/observation/result schemas. It reports
   the evaluator schema version, protocol hash, seed domains, observation count,
   declared cohort, and method metadata in the result.
4. A v2 result is deterministic: same inputs, protocol, seed, and bundle order
   produce byte-identical output, independent of filesystem order, hash-map
   iteration, thread scheduling, or wall-clock time.

## 3. Data model and declared cohort

### 3.1 Declared cohort

1. The v2 protocol must carry a frozen `cohort` block: declared
   `(instrument, year, timeframe)` strata, admissible years per instrument,
   excluded instruments, and any other declared stratum attribute. Missing,
   duplicate, or contradictory cohort entries make the protocol invalid.
2. The v2 runner must receive a frozen cohort manifest naming the exact
   instrument-year-timeframe bundle slices. Bundle arguments must match the
   manifest one-to-one; undeclared instruments, years, or timeframes fail before
   extraction and before any count or outcome is computed.
3. A stratum's year is the UTC calendar year of the entry timestamp. A window
   whose end timestamp leaves its entry year or declared partition is purged.
4. The historical RVOL cohort has 14 admitted instrument-year slices after
   excluding `GOOGLUSUSD`; this is evidence for v2 tests, not a new admission
   decision. Any future cohort requires the owning data lifecycle approval.

### 3.2 Observation records

Every v2 observation carries:

- stratum `(instrument, year, timeframe)`, entry timestamp, timeframe seconds,
  and UTC year;
- the entry bar's original bar index and timestamp;
- outcome-window start and end timestamps (the entry plus the declared elapsed
  horizon);
- the design group/ordinal code and its role in the contrast;
- for a matched pair, a deterministic `pair_id` plus the event and control
  records, each with its own bar index, timestamp, window end, outcome, and
  group code. No field may overwrite the control's time or block identity.

The model reading and outcome remain separate fields. No labels, predictions,
or model formulas are added by this evaluator.

## 4. Timestamp, cadence, and horizon rules

1. Load readings as UTC timestamps. Within a stratum and timeframe, timestamps
   must be strictly increasing in bar order, must be unique, and must have a
   common phase: choose the stratum origin as its first timestamp and require
   `(timestamp - origin) % timeframe_secs == 0` for every bar. Non-monotonic,
   duplicate, or off-grid timestamps fail the bundle with an explicit error;
   they are never sorted into a synthetic window.
2. Define the elapsed-time horizon `H_secs` from the cell:
   `H_bars = H_secs / timeframe_secs` must be an exact positive integer
   (20h = 20 bars on 1h, 80 bars on 15m; D segments use their declared interval
   endpoints up to 40 bars). The required window for a cell ending at `b` bars is
   every timestamp `entry + k * timeframe_secs` for `k = 0..b`; an entry is
   eligible only when all of those timestamps exist and are consecutive in the
   loaded bar sequence.
3. A missing expected timestamp, a gap in the cadence, or any recorded gap
   marker crossing the window purges the entry and increments the purge count
   with reason `gap_or_missing_window`. The production extractor must call the
   gap/boundary check; leaving a helper unused is a defect.
4. The 15m Experiment E 20-hour horizon requires 80 elapsed 15m intervals, not
   merely 80 consecutive bar numbers. The same elapsed-cadence rule applies to
   1h, D segments, and any future timeframe.
5. Purged entries are reported by stratum and reason. No fill, forward-fill, or
   synthetic bar is created.

## 5. Estimands and design groups

1. **A / D-A / E-A (reading contrasts).** All five frozen RVOL groups are
   retained with ordinal codes 0..4. The primary contrast is group 4 minus
   group 0. Groups 1..3 are used for the five-group monotonicity report and
   gate, never discarded. Group cut points come from the protocol's frozen
   per-instrument/timeframe map.
2. **B / D-B / E-B (event vs matched control).** Each complete matched pair is
   one event and one control outcome, matched within the declared stratum and
   timeframe by the frozen reading tolerance. The estimand is mean
   event-minus-control outcome over complete pairs.
3. **C (interaction).** Within the event-eligible reading range, form high and
   low reading matched pairs separately. The estimand is the high-stratum
   paired mean difference minus the low-stratum paired mean difference; both
   conditional event effects are reported. C is an effect-modification measure,
   not independent evidence of an event increment.
4. **D (temporal intervals).** Segment metrics use the exact declared segment
   endpoints from the entry bar and the elapsed-bar rule in §4. Each of the four
   intervals remains a separate claim; no pooling across intervals.
5. **E (portability).** Native-timeframe 15m A/B claims use the same estimands
   on the 15m series at the 20-hour elapsed horizon; 1h reference claims use 1h.

## 6. Dependence model and uncertainty

### 6.1 Dependence scale

Let `H_dep` be the charter's dependence horizon in bars: 20 for 1h A/B/C,
40 for D, 80 for 15m E, and 20 for 1h E. Define the pre-registered scale set
`{H_dep, 2*H_dep, 3*H_dep}` bars. The primary scale is `L = 2*H_dep`; the other
two are pre-registered sensitivity scales, not optional alternatives. No
horizon-length block is treated as an independent cluster.

### 6.2 Calendar-time influence series

For each stratum, place every contributing observation at its own calendar bar
grid index `t = (timestamp_s - origin_s) / timeframe_secs`; gaps remain empty
grid positions (zero contribution), never compressed away. Define the v2
contrast weights `w_i` from the estimand:

- reading contrast: `+1/n4` for group 4, `-1/n0` for group 0, zero for other
  groups; `n4`, `n0` are the global group counts in the cell;
- paired contrast: for each group of `n` pairs, event weight `+1/n` and control
  weight `-1/n`;
- C interaction: high-pair event/control weights `(+1/n_h, -1/n_h)` and
  low-pair event/control weights `(-1/n_l, +1/n_l)` with `n_h`, `n_l` the high
  and low pair counts;
- the effect is `theta = sum_i w_i * y_i`.

For each observation define the group-centered influence contribution
`u_i = w_i * (y_i - mean_of_its_contrast_group)` (group means are the four/six
design group means: reading groups 0 and 4, paired event/control groups, or C
event/control within high/low). Sum `u_i` at each calendar grid index to form
`u_s(t)`. Both event and control observations enter at their own times; the
pair ID is not used to copy the event time onto the control.

### 6.3 HAC lower confidence bound

For each stratum `s`, bandwidth `B` (a bar count), and Bartlett kernel weight
`k_B(l) = 1 - |l| / (B + 1)` for `|l| <= B` (zero otherwise), compute

```text
V_s(B) = sum_{l=-B..B} k_B(l) * sum_t u_s(t) * u_s(t+l)
V(B)   = sum_s V_s(B)
SE(B)  = sqrt(V(B))
LCB(B) = theta - z_(1 - alpha_corr/2) * SE(B)
```

Only lags with both grid positions inside the stratum are used. If any
contributing stratum has fewer than two defined temporal positions/blocks or
`V(B)` is not finite or positive, the contrast is undefined and the cell does
not pass; no stratum may be silently skipped. `z` is the v2 protocol's
Bonferroni-corrected normal critical value.

### 6.4 Moving-block bootstrap sensitivity

For each stratum, take the calendar-grid influence series `u_s(t)` of length
`T_s` and use a circular moving-block bootstrap of block length `L` bars. For
each deterministic draw, sample block starts uniformly from all `T_s` grid
positions (with replacement), concatenate `L`-bar blocks with circular wrap,
truncate to `T_s` positions, and sum the selected `u_s` values; sum across
strata to obtain a bootstrap deviation. Add the observed `theta` and take the
empirical `alpha_corr / 2` quantile as `LCB_boot(L)`. Use the same seed domain
separation as the protocol (`seed + 2`, modulo 2^64) and at least 100,000
draws. Both event and control times are represented in the grid, so matched
pairs are not collapsed to event blocks.

### 6.5 Non-overlapping sensitivity and all offsets

Let `S` be the declared forward stride (`H_bars` for A/B/C/E; 40 bars for D).
For every fixed offset `r = 0..S-1` within each stratum (with `r=0` meaning the
first eligible entry and thereafter `bar_index >= previous + S`), select
eligible analysis units (a pair counts as one unit) and compute `theta`,
HAC `LCB(2*H_dep)`, and the pooled contrast. Report all `S` offset results,
selected counts, and signs. The pre-registered primary rule is the earliest
eligible entry then stride `S`; the claim must not choose the best offset.

### 6.6 Dependence pass rule

A cell passes the dependence gate only if, at every pre-registered scale
`B = L in {H_dep, 2*H_dep, 3*H_dep}` and block length `L in {H_dep, 2*H_dep,
3*H_dep}`:

- HAC `LCB(B) > 0`;
- moving-block bootstrap `LCB_boot(L) > 0`; and
- every fixed-offset non-overlap selection has positive effect and positive
  corrected lower bound.

This intersection-union rule is deliberately conservative and avoids selecting
a favorable block length or offset after outcomes. Sensitivity table values
are always reported even when a cell fails.

## 7. Randomization null

### 7.1 Null construction

The v1 procedure that resampled blocks with their positive/negative labels and
sums intact is repealed; it constructs no null of no effect. The v2 procedure
is a stratified block wild sign-flip test:

1. For each stratum and design group, compute the group-centered residual
   `r_i = y_i - mean_of_its_group` using the same design groups as §6.2. This
   imposes the null of no contrast while retaining group-specific residual
   dispersion.
2. Partition each stratum's calendar bar grid into contiguous blocks of length
   `L` bars aligned from the stratum origin (empty grid positions are allowed).
   For each draw, independently assign a Rademacher sign (`+1` or `-1`, using
   `Random::randbelow(2)`) to each block, shared by all observations whose own
   timestamp falls in that block.
3. Compute the null contrast `theta* = sum_i w_i * sign_block(i) * r_i`.
   Both event and control observations receive the sign of their own calendar
   block; no block sum is resampled as the observed effect, and no labels are
   copied to the control.
4. With `draws >= 100_000`, the upper-tail p-value is
   `p = (1 + count(theta* >= theta)) / (1 + draws)`. Report the resolution floor
   `1 / (draws + 1)` and never interpret below it. If no valid sign draw exists
   or the block count is zero, the control is undefined and the cell does not
   pass.

The primary block length is `2*H_dep`; the null is also run at `H_dep` and
`3*H_dep` as pre-registered sensitivity. A cell passes the randomization gate
only when all three pre-registered p-values are at or below `alpha_corr`. The
old separate chunk-shuffle gate is retired for v2 because a second p-value
built from the same dependence blocks had no independent exchangeability
justification; moving-block bootstrap and scale sensitivity replace its role.
This retirement is explicitly subject to human approval of this addendum.

### 7.2 Calibration requirement

The null must be calibrated before use, not merely deterministic. The
validation suite must include synthetic data with: no effect under independent
and serially dependent outcomes; strong overlap and volatility clustering;
different group variances; matched pairs with controls in different temporal
locations; and a constant positive effect. Under generated nulls the observed
rejection rate at the declared alpha must lie within the pre-registered Monte
Carlo tolerance, and a strong constant effect must reject near the resolution
floor, never produce `p == 1`. The test suite must replace the v1 test that
asserted `p == 1.0` for an invariant contrast. Seeds and replicate counts are
fixed and recorded; a sequential same-agent calibration is disclosed as not
independent external validation.

## 8. Preflight and power gates

### 8.1 Per-stratum count preflight

Counts are evaluated separately for every declared
`(instrument, year, timeframe)` stratum and the claim stops before outcomes if
any declared stratum fails. No pooled count rescues a failing stratum.

Analysis units are:

- reading cells: one eligible entry bar (all five A groups are eligible for the
  cell; all five group counts must be non-zero in each A stratum);
- matched cells: one complete event-control pair (not two rows); report total
  pairs and, for C, high/low pair counts separately.

For every stratum report: eligible entries/units, matched pairs, distinct
influence-bearing time blocks at `L=2*H_dep`, non-overlapping windows under the
primary offset, and per-group counts. Apply the frozen protocol minima per
stratum (v1 values were `n >= 200`, time blocks `>= 20`, non-overlapping
windows `>= 50`, and matched pairs `>= 200` for matched cells; any change is a
new protocol decision, not a post-result rescue). A matched cell's non-overlap
count is one window per selected pair position, never two observations.

### 8.2 Power and MDE

The protocol must declare, for every cell and stratum, an explicit pre-outcome
variance assumption and design-effect convention with a documented source
(independent development variance, documented conservative bound, or approved
simulation). Hard-coded `sigma = 1` or `design_effect = 1` without a recorded
rationale is invalid in v2; no implicit global default is allowed.

Using the corrected two-sided alpha and 80% power, compute at the limiting
stratum with actual counts:

```text
unpaired:       SE0^2 = sigma^2 * DE * (1/n_positive + 1/n_negative)
matched pair:   SE0^2 = sigma_D^2 * DE / n_pairs
C interaction:  SE0^2 = DE * (sigma_D_high^2/n_high + sigma_D_low^2/n_low)
MDE = (z_(1-alpha_corr/2) + z_0.80) * sqrt(SE0^2)
```

Matched pairs use the number of pairs, not twice the pair count as independent
observations. `DE` and variance inputs are frozen before outcome access and
must be positive and finite. A cell passes power only when `MDE <= min_effect`
in every declared stratum; the largest stratum MDE is reported. If any stratum
fails count or power, the cell status is `underpowered` with no outcome fields.

## 9. Experiment A five-group monotonicity

1. Retain all five ordinal groups and report each group's count, mean, and
   adjacent difference, pooled and per stratum. The primary high-minus-low
   estimate and LCB remain the group 4 minus group 0 contrast.
2. Pre-register the monotonicity gate as the five pooled group means ordered in
   the declared direction: for the current positive direction,
   `m0 <= m1 <= m2 <= m3 <= m4` (equality allowed; a strict overall increase is
   still required by the positive high-low LCB). For a negative declared
   direction the inequalities reverse. A missing group mean or empty group
   fails the gate.
3. The high-low LCB/control gates regulate Type I error; monotonicity is a
   deterministic order-consistency gate, not a second multiplicity-bearing
   p-value. Per-stratum group means are reported to expose reversals but are
   not required to be monotone in every stratum; the separate replication
   criterion remains the charter's instrument/asset-class rule.
4. A non-monotone pooled vector fails the cell even if the extreme contrast is
   positive. No post-result change to this ordering rule is allowed.

## 10. Matched-pair identity and temporal treatment

1. A matched record keeps event and control bar indices, timestamps, window
   ends, outcomes, and group codes. `pair_id` is deterministic from stratum,
   event time, control time, and match order.
2. Both observations enter the calendar-time influence series at their own
   times. HAC, moving-block bootstrap, and block sign-flip all use those times.
   A pair whose event or control window fails the elapsed/gap rule is excluded
   before matching and reported.
3. Matching remains one-to-one without replacement within the declared
   instrument-year-timeframe and reading tolerance; ties break by earliest
   control timestamp/bar. The existing v1 test asserting event/control equal
   blocks is replaced by a test asserting the retained distinct identities and
   pair-aware inference; it is not weakened.

## 11. Fail-closed rules and verdict

1. A contrast is undefined if any contributing stratum has no defined variance
   (including one cluster/time position, non-positive HAC variance, or a
   singleton-only stratum). Never silently omit a stratum from variance; return
   no contrast/error with the offending stratum identified.
2. A cell stops as `underpowered` before outcomes if any declared stratum fails
   count, group-completeness, or power gates. Outcome fields are absent.
3. A cell passes only when all of the following hold: every stratum gate passes;
   the effect reaches `min_effect`; HAC LCB is positive at all three
   pre-registered scales; moving-block LCB is positive at all three scales;
   randomization p is at or below corrected alpha at all three scales; every
   non-overlap offset has positive effect and corrected LCB; for A the
   five-group monotonicity gate passes; and all declared cohort/timestamp/pair
   integrity checks pass. Otherwise it is `fail` (with the failing criteria
   recorded) or `inconclusive` if the contrast is undefined.
4. No pooled rescues, post-result threshold/scale/offset changes, claim upgrades,
   or sideways comparisons to a different cell are allowed.

## 12. Required result content

The v2 result reports per cell and stratum: protocol/schema version, cohort and
manifest identity, evaluator version, seed domains, purge counts by reason,
counts (entries/units, pairs, groups, time blocks, non-overlap windows),
power inputs/MDE, effect/SE/LCB for each scale and bootstrap, randomization p
and resolution floor for each scale, all fixed-offset non-overlap results,
five-group means for A, matched-pair identity counts for B/C, verdict
criteria, and deterministic hashes. No outcome fields are emitted for an
`underpowered` cell. V1 reports remain untouched.

## 13. Approval gate and known limitations

- This document was approved by the human on 2026-12-16 (UTC). P2 implementation
  may begin under the approved execution plan; this addendum does not by itself
  authorize a protocol, candidate run, data access, claim change, or research
  conclusion.
- Quant Validator sequential pass checked: all audit findings 01-09 map to a
  rule above; no rule uses labelled block resampling as a null; per-stratum and
  pair-count units are explicit; event/control times are retained; v1 is
  preserved; no post-result choice is allowed. This is not an independent
  external review.
- Residual uncertainty: the wild block sign-flip null and HAC/moving-block
  calibration must be verified on synthetic dependent data before use; if the
  calibration acceptance criteria fail, stop and return to Quant Researcher/
  Validator instead of weakening thresholds. The commercial data and real
  development bundles are not rerun by this addendum.
- No new dependency, model formula, data source, claim, or strategy decision is
  authorized. Any such need stops for human approval.
