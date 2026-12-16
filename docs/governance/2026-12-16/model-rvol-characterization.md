# Model Change Research Charter — RVOL Magnitude Characterization

- Date: 2026-12-16 (UTC)
- Program ID: `PROGRAM-2026-12-16-01`
- Revision: 2 — approved as research specification; prerequisite implementation plans pending
- Status: Approved research specification; no implementation, ingestion, run, or baseline change authorized by this charter
- Owner: human
- Coordinator: agent operator (sequential Quant Researcher / Quant Validator passes until independent review exists)
- Contract: [research-mandate.md](../2026-11-04/research-mandate.md), [program-charter-template.md](../2026-11-04/program-charter-template.md)
- Diagnosis: [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- Boundary: [decision-layers.md](../../architecture/decision-layers.md), [model-change.md](../../workflows/model-change.md), [model-research.md](../../workflows/model-research.md)
- Model baseline: [`MODEL-2026-12-15-01`](../../reports/2026-12-15/model-baseline-acceptance.md)
- Claim type: Behaviour Claim; model-tier measurement characterization, no edge claim

## 1. Premise and scope

**Primary question.** Does relative-volume expansion provide useful information
about the magnitude of future price movement, and how long does that
information persist?

The programme characterizes only the two measurements behind the accepted
magnitude baseline:

- `rvol_fast` — continuous relative-volume reading, accepted claim
  `rvol_fast` → `abs_return_atr`;
- `signal.rvol_expansion` — registered event when `rvol_fast` crosses above
  `1.5`, accepted claim `signal.rvol_expansion` → matched non-event `range_atr`.

The existing `rvol_fast` formula is preserved:

```text
RV5_t = V_t / SMA5(V)_t
```

where the five-bar average includes the current candle. The five-bar reference
window is therefore **75 minutes on 15m** and **5 hours on 1h**. Forward horizons
may be compared in elapsed time, but the RVOL lookback is native to the
timeframe; Experiment E measures native-timeframe portability, not
equivalent-lookback portability. A time-normalized RVOL experiment would require
a separate model change.

The purpose is to distinguish (a) a persistent activity/volatility regime,
(b) an event-timed transition, and (c) shared versus incremental information
between the reading and the event before any new measurement is proposed. The
programme introduces no new indicator, event, formula, parameter, or strategy
rule. It does not claim direction, profitability, or edge.

## 2. Versioning and frozen reference

`model:price-core@2026-12-13` and accepted baseline `MODEL-2026-12-15-01` are
immutable reference evidence. The characterization belongs to a separately
versioned candidate edition, `model:price-core@<freeze-date>`, assigned by the
human before any run; it must not overwrite, edit, or retrospectively reinterpret
`price-core@2026-12-13` or its accepted baseline claims. Any change to model
code, formula, parameter, event publication, registry, data, or evaluator is
outside this charter and requires its own approved plan.

The approved direction for strategy consumption is an explicit typed-measurement
interface with immutable validated claim identities. **Typed strategy
consumption is not a prerequisite for this model-only characterization**: the
experiment submits no positions or strategy decisions. The characterization does
require stable research claim identities, evaluator support for the new interval
measurements, correct inference/evidence tooling, and admitted datasets. The
typed strategy interface must be completed before strategies consume these
measurements, not before this model-tier experiment. None of those technical
implementations is authorized by this charter.

## 3. Tier, frozen inputs, and prior evidence

| Field | Value |
|---|---|
| Tier | `model` |
| Changed | RVOL characterization claim set on a new separately versioned candidate |
| Frozen | accepted model formulas and baseline `MODEL-2026-12-15-01`, strategy, execution, portfolio, analytics |
| Timeframes in scope | `15m` and `1h` only; `4h` is deferred and outside this charter |
| Costs | 0 bps; model-tier information test only, no strategy claim |
| Seed | Deterministic explicit seed recorded in the protocol; no clock or unseeded randomness |
| Baseline reference | `MODEL-2026-12-15-01`: `CELL-15` effect +0.1862 ATR (corrected LCB +0.1010), `CELL-57` effect +0.2760 ATR (corrected LCB +0.1396) |
| Implementation prerequisites | Stable research claim identities, evaluator interval metrics, inference/evidence tooling, and Data Lifecycle admission are separate and not yet implemented; typed strategy consumption is separate and not a prerequisite |

The prior evidence is included in the diagnosis and the model dossier
`ASSESS-2026-12-15-04`. The first strategy test using the magnitude baseline
failed (`-5.3549%` net, profit factor `0.8584`, 0/5 annual slices positive) and
is recorded separately in `ASSESS-2026-12-15-05`. This charter does not reopen,
retune, or replace that strategy hypothesis.

## 4. Data requirements and partitions

| Partition | Treatment |
|---|---|
| 2018–2020 | Existing exploratory/development evidence; usable for candidate screening with prior use disclosed |
| 2021–2022 | Previously accessed validation; historical comparison only, **not** untouched confirmation |
| 2023 onward | Candidate for a new independent validation partition, subject to Data Lifecycle admission and a separate governance change; not open under this charter |

Data requirements:

- Data versions are admitted through [Data Lifecycle](../../workflows/data-lifecycle.md)
  with provenance, coverage, gap, order, alignment, and volume-quality records.
- Target universe: **5–10 genuinely distinct, admissible liquid instruments**
  across asset classes where volume data is admissible. Distinctness is
  determined from instrument provenance, not bundle or file names; different
  BTC venues do not automatically count as independent asset replication.
- `15m` and `1h` series are built from admitted `1m` sources with the same
  deterministic ladder rules and no 4h extension.
- The exact admitted instrument list, asset-class labels, data versions,
  hashes, coverage windows, and frozen cut points are recorded in a claims
  addendum before any outcome is read. No instrument may be added after a
  result is seen.
- Purged boundaries: entries whose forward outcome window crosses a
  partition boundary, instrument-year boundary, or recorded market gap are
  excluded; forward windows cannot leak across research partitions.

The 2023+ partition and new data ingestion are not authorized by this charter.
If the Data Lifecycle prerequisites or the required admitted universe are not
available, the programme stops as a data blocker rather than substituting a
two-instrument universe quietly.

## 5. Experiments and primary claim family

All primary claims below are **magnitude** claims unless explicitly stated as a
**context/interaction** claim. They are frozen as one family before any outcome
is read. The family has **26 primary claim cells**:

- `RVOL-CHAR-A-{ABS,RANGE}` — 2 claims.
- `RVOL-CHAR-B-{ABS,RANGE}` — 2 claims.
- `RVOL-CHAR-C-{ABS,RANGE}` — 2 claims.
- `RVOL-CHAR-D-{A,B}-{ABS,RANGE}-{1-5,6-10,11-20,21-40}` — 16 claims.
- `RVOL-CHAR-E-{A,B}-{ABS,RANGE}` — 4 claims (15m native-timeframe portability
  at 20h; 1h references are the A/B claims and are not duplicated in the count).

### Experiment A — `rvol_fast` magnitude and value groups

**Claims:** `RVOL-CHAR-A-ABS`, `RVOL-CHAR-A-RANGE`.

- Source: `rvol_fast` reading at the entry bar, 1h, 20 forward bars (20h).
- Target metrics: `abs_return_atr` for `RVOL-CHAR-A-ABS`; `range_atr` for
  `RVOL-CHAR-A-RANGE`.
- Value groups: five fixed groups defined from the 2018–2020 development-period
  distribution of `rvol_fast`, with cut points frozen per instrument and
  timeframe in the addendum before any outcome is read. No outcome-driven
  binning is allowed.
- Effect: high-group minus low-group mean forward outcome in ATR, plus
  monotonicity across the ordered five groups. A pass requires both a positive
  high-minus-low corrected lower bound and monotone ordering consistent with the
  declared sign.
- Proposed minimum effects for human approval: `0.05 ATR` for
  `abs_return_atr`; `0.10 ATR` for `range_atr`.

### Experiment B — event increment beyond the reading

**Claims:** `RVOL-CHAR-B-ABS`, `RVOL-CHAR-B-RANGE`.

- Event definition: `signal.rvol_expansion` on the bar where
  `rvol_fast[t] > 1.5` and `rvol_fast[t-1] <= 1.5` (a new upward cross above
  `1.5`).
- Control definition: a bar with `rvol_fast >= 1.5` that is not a new upward
  cross (`cross_up` is false), matched on the **actual current `rvol_fast`
  value** within an additive tolerance `δ` frozen from the 2018–2020
  development data before outcomes. Matching must be within the same
  instrument-year and timeframe; broad value-group matching is not sufficient.
- Matching rule: within each instrument-year and timeframe, each event bar is
  matched one-to-one without replacement to the control bar with the nearest
  `rvol_fast` value inside the frozen tolerance; ties break by earliest
  `bar_index`. Unmatched events are reported and excluded from the matched
  contrast; the count-only preflight reports matched-pair coverage.
- Target metrics: `abs_return_atr` and `range_atr`, 1h, 20 forward bars.
- Effect: event-minus-matched-control contrast in ATR, controlling for the
  underlying reading level by construction. The event's own direction code is
  not used as a directional claim or side selector.
- Proposed minimum effects: `0.05 ATR` for `abs_return_atr`; `0.10 ATR` for
  `range_atr`.

### Experiment C — interaction / effect modification

**Claims:** `RVOL-CHAR-C-ABS`, `RVOL-CHAR-C-RANGE` (type `context` /
interaction).

- Experiment C measures **interaction or effect modification**, not an
  independent proof that the event has positive incremental information. A
  positive interaction does not establish positive incremental event
  information; that conclusion requires the conditional event effects to be
  examined alongside Experiment B.
- Source: within the event-eligible `rvol_fast >= 1.5` range, split event and
  matched-control readings at a high/low threshold frozen from the 2018–2020
  development data before outcomes (median of `rvol_fast` across eligible
  event and control readings). Apply the Experiment B matching rule separately
  within each high and low reading stratum, within the same instrument-year and
  timeframe.
- Effect: the difference between the event-minus-matched-control effect in the
  high reading stratum and that in the low reading stratum, for
  `abs_return_atr` and `range_atr`, 1h, 20 forward bars. Report both conditional
  event effects alongside the interaction result regardless of whether C passes.
- Proposed minimum effects: `0.05 ATR` for `abs_return_atr`; `0.10 ATR` for
  `range_atr`.
- Research interpretations, not automatic promotion rules:

| A | B | Interpretation |
|---|---|---|
| Pass | Pass | Reading and event both contain evidence of magnitude information. |
| Pass | Fail | No demonstrated incremental event information beyond the reading. |
| Fail | Pass | Event timing may provide information not captured by the reading alone. |
| Pass | Pass, C fails | Both provide evidence, but no demonstrated interaction. |
| Pass | Pass, C passes | Evidence of conditional interaction; disclose both conditional effects. |

### Experiment D — temporal behaviour

**Claims:** `RVOL-CHAR-D-A-{ABS,RANGE}-{1-5,6-10,11-20,21-40}` and
`RVOL-CHAR-D-B-{ABS,RANGE}-{1-5,6-10,11-20,21-40}` (16 claims).

- Four predefined disjoint forward intervals from the entry bar: bars `1–5`,
  `6–10`, `11–20`, and `21–40`, on 1h. For entry bar `t` with
  `ATR_t > 0`, the segment outcomes are:

```text
SegmentReturn_{a,b} = |C_{t+b} - C_{t+a-1}| / ATR_t
SegmentRange_{a,b}  = (max(H_{t+a:t+b}) - min(L_{t+a:t+b})) / ATR_t
```

  with `(a,b)` equal to `(1,5)`, `(6,10)`, `(11,20)`, and `(21,40)`. The
  entry-bar `ATR_t` is preserved and each segment measures movement within its
  own disjoint segment. These are evaluator metrics (`segment_return_atr` and
  `segment_range_atr`), **not** new model indicators.
- A claims use the Experiment A high-minus-low reading contrast; B claims use
  the Experiment B event-versus-matched-control contrast. D-ABS maps to
  `SegmentReturn_{a,b}` and D-RANGE maps to `SegmentRange_{a,b}`.
- For non-overlapping sensitivity, D uses a **minimum 40-bar stride**, because
  the longest prediction window extends to bar 40.
- Proposed minimum effects: `0.02 ATR` for `segment_return_atr` and `0.05 ATR`
  for `segment_range_atr`; the claims addendum records the exact threshold per
  cell before outcomes.
- All four intervals are evaluated; a positive cumulative result does not imply
  every interval passes, and a failed interval is retired rather than pooled
  into a pass.

### Experiment E — native-timeframe portability

**Claims:** `RVOL-CHAR-E-{A,B}-{ABS,RANGE}` (4 claims).

- Timeframes in scope: `15m` and `1h` only; 4h is deferred.
- The existing five-bar RVOL formula is preserved. The five-bar reference is
  **75 minutes on 15m** and **5 hours on 1h**; Experiment E is
  **native-timeframe portability**, not equivalent-lookback portability. A
  time-normalized RVOL experiment would require a separate Model Change.
- Forward horizon comparison: 20 hours, which is 20 bars on 1h and 80 bars on
  15m. The 1h A/B claims are the frozen 1h reference; E tests the 15m A and B
  effects at the same 20h elapsed forward horizon without treating 20 bars as
  equivalent across timeframe codes.
- Targets: `abs_return_atr` and `range_atr`. Effect definitions follow A and B;
  E passes only if the 15m corrected lower bound is positive and the direction
  is consistent with a positive 1h reference A/B claim. A timeframe-specific
  failure is reported as non-portable, not hidden by pooling.
- Proposed minimum effects: `0.05 ATR` for `abs_return_atr`; `0.10 ATR` for
  `range_atr`.

### Claim-family rules

- These 26 claims are the complete primary family. No post-result addition of
  cells, thresholds, intervals, instruments, timeframes, or parameter variations
  is allowed; adding one is a new programme and new human approval.
- Every claim has a stable claim identity, its own preregistration, formula/
  source version, data partition, validation results, and acceptance/retirement
  record. Replacing or re-labelling an old claim is forbidden.
- The 1h claims are not automatically dual-counted with the 15m portability
  claims; the frozen claims file records the exact cell list and baseline/reference
  links before the first outcome.

### Experiment A/B/C interpretation rule

The A/B/C results are reported jointly; no single cell alone establishes a
broader information claim. The interpretation table in Experiment C is a
research interpretation rule, not an automatic promotion or baseline rule.

## 6. Statistical methodology

1. **Randomization resolution.** Every randomization or shuffle control uses at
   least **100,000 deterministic draws**, with the method and seed recorded. The
   reported p-value is `(1 + extreme draws) / (1 + draws)`; the resolution floor
   `1 / (100,000 + 1) = 1 / 100,001` is reported explicitly, and no p-value is
   interpreted below the floor. All controls use the repository's deterministic
   CPython-compatible MT19937 generator (`Random::new(seed)`, with `randbelow`
   and Fisher-Yates `shuffle` exactly as in
   `crates/quantrule-governance/src/research/random.rs`) or a separately frozen
   version recorded before protocol approval. Domain seeds are fixed before any
   run: randomization seed = recorded seed, shuffle seed = recorded seed + 1,
   bootstrap seed = recorded seed + 2 (modulo 2^64). One PRNG stream is consumed
   in ascending `(provenance instrument id, year, timeframe)` stratum order; no
   parallel-order dependence is allowed.
2. **Cluster construction and confidence-bound convention.** Analysis strata
   are distinct `(provenance instrument id, calendar year, timeframe)` cells.
   Entry blocks use `block_id = floor(entry_bar_index / L)` with `L = 20` bars
   for 1h A/B/C, `L = 40` bars for all D cells, `L = 80` bars for 15m E, and
   `L = 20` bars for the 1h E reference. A reading-claim observation is one bar;
   a matched B/C/D-B/E-B observation is one event-control pair keyed by the
   event's `entry_bar_index`. Clusters are `(stratum, block_id)`. Primary
   cluster-robust contrast standard error uses the influence of each entry
   (`(y_i - mean_group)/n_group` for the positive group and
   `-(y_j - mean_group)/n_group` for the negative group) summed per cluster,
   finite-sample scaled `J/(J-1)` within each stratum with `J` defined clusters,
   and summed across strata. A two-sided corrected lower confidence bound is
   `effect - z_(1 - alpha_corr/2) * SE_cluster`, where
   `alpha_corr = 0.05 / 26` and `z` is the standard normal critical value
   (exact value recorded in the frozen protocol). A claim passes only when this
   lower bound is above zero. No unspecified cluster construction is allowed.
3. **Block bootstrap.** Sensitivity intervals use deterministic block bootstrap
   resampling within each stratum: blocks are the blocks from item 2; draw
   `K_s` blocks with replacement per draw, using the domain bootstrap seed and
   `Random::randbelow(K_s as u64)`, at least 100,000 draws. The block-bootstrap
   lower confidence bound is the empirical `alpha_corr / 2` quantile of the
   resampled contrast distribution. A claim is not robust and is retired if
   this lower bound is not positive.
4. **Randomization and shuffle controls.** Both controls operate on the same
   stratified blocks and never permute or resample across strata:
   - **Randomization null:** for each draw, within each stratum draw `K_s`
     blocks independently with replacement using `Random::randbelow`; concatenate
     drawn blocks and recompute the contrast. `p` is the fraction of valid draws
     with contrast at least the observed contrast, using the p resolution rule
     above.
   - **Shuffle null:** within each stratum, form contiguous outcome chunks from
     blocks in sorted `block_id` order; clone the chunk vector; apply the
     deterministic Fisher-Yates `Random::shuffle` to the chunk vector; concatenate
     the shuffled chunks and assign outcomes sequentially to the stratum's
     entries sorted by `bar_index`, holding reading values and event/control
     labels fixed; recompute the contrast. `p` uses the same resolution rule.
   A claim that reports an applicable random or shuffle control must pass both
   with at least 100,000 draws.
5. **Overlapping windows and non-overlapping sensitivity.** Primary
   cluster-robust evidence is accompanied by:
   - non-overlapping entry-sample sensitivity: within each stratum, sort
     eligible entries by `bar_index`, take the first eligible entry, then the
     next entry with `bar_index >= previous + S`, where `S = forward horizon`
     for 1h A/B/C and E (20 bars on 1h, 80 bars on 15m), and `S >= 40` bars for
     D because the longest D prediction window extends to bar 40;
   - horizon-appropriate block bootstrap from item 3;
   - separate results by instrument, year, and pre-defined volatility/regime
     strata (regime definitions frozen from 2018–2020 development data before
     outcomes).
   A claim that changes sign or fails the corrected positive lower bound in the
   non-overlapping or block-bootstrap sensitivity is recorded as not robust and
   retired.
6. **Purging.** Forward outcomes are purged at partition, instrument-year, and
   recorded gap boundaries, preventing an outcome window from crossing into a
   different research partition or across missing data. The continuity and
   gap rules of the evaluator apply fail-closed.
7. **Stability reporting.** Every claim reports per-instrument, per-year, and
   per-regime effects, coverage, sample counts, clusters, matched-pair counts,
   rank/monotonicity where applicable, and corrected lower bounds. Pooling
   cannot hide a negative instrument or a failed regime.

## 7. Multiple testing and power

### 7.1 Correction

| Field | Value |
|---|---|
| Method | Bonferroni over the complete primary claim family |
| Primary cells | 26 |
| Family-wise alpha | `0.05` |
| Corrected alpha | `0.05 / 26 = 0.001923076923` |
| Contrast rule | Two-sided cluster-robust lower confidence bound at `z_(1 - alpha_corr/2)` above zero; exact z recorded in the frozen protocol |
| Control rule | Applicable random/shuffle p-value at or below the corrected alpha, with at least 100,000 draws and reported resolution floor |
| No post-result changes | No cell, threshold, group, interval, timeframe, instrument, or correction change after any outcome is read |

### 7.2 Count-only feasibility and statistical power

**Count-only feasibility preflight.** Before any outcome is computed, a
count-only preflight runs by instrument, year, timeframe, and claim cell. It
reports eligible entries, clusters, non-overlapping windows, matched-pair
coverage, and data coverage without computing hit rates, lift, controls, or
effect outcomes. Minimum thresholds are frozen in the protocol before the
preflight: **n ≥ 200 eligible entries, clusters ≥ 20, non-overlapping windows
≥ 50 per primary instrument-year-cell**, and for matched B/C/D-B/E-B cells at
least **200 matched event-control pairs**. If any declared primary
instrument-year-cell fails the count-only preflight, the experiment stops as
**underpowered**; it must not be rescued by pooling across instruments or years
or by lowering the minimum after seeing counts.

**Statistical power.** Count-only feasibility does not establish statistical
power. Before outcomes are evaluated, a separate pre-outcome power analysis
must compute the minimum detectable effect (MDE) at the corrected two-sided
alpha for the frozen cluster/block design and a pre-outcome variance assumption
(2018–2020 development variance or a documented conservative variance bound),
requiring 80% power to detect the declared minimum effect. The variance source,
design-effect convention, and computation are frozen in the protocol before
any outcome is read. If the MDE exceeds the declared minimum effect for any
primary cell, that cell stops as underpowered before outcome evaluation; no
pooled pass is allowed.

## 8. Green criteria, retirement, and stop rule

A primary claim passes only when all of the following hold:

1. its count-only feasibility preflight and statistical power gate pass for
   every declared primary instrument-year-cell;
2. its effect reaches the frozen minimum effect and the corrected cluster-robust
   lower confidence bound is above zero;
3. applicable randomization/shuffle controls are at or below the corrected alpha
   with at least 100,000 draws and the resolution floor is reported;
4. for Experiment A, the ordered value-group monotonicity is consistent with the
   declared direction; for B/C/D, the matched/incremental construction is
   respected; for C, conditional event effects are disclosed alongside B and a
   positive interaction is not treated as independent positive incremental
   information; for E, the 15m result is consistent with the positive 1h
   reference A/B claim;
5. the non-overlapping sensitivity and block-bootstrap sensitivity remain
   positive and meet the corrected bound;
6. the result is positive in at least 75% of admitted distinct instruments and
   at least two admitted asset classes, with all instrument/year/regime tables
   disclosed; and
7. a deterministic rerun of the frozen cell produces byte-identical evidence.

A failed claim is retired and is not re-registered as a variant. An underpowered
claim remains unvalidated and stops before outcomes are read. A measurement
that predicts magnitude but not direction is retained only as magnitude
information, never as a directional signal. A measurement duplicating another
without incremental information is not promoted. No new indicators are introduced
by this programme; expanded OHLCV experiments that repeatedly fail are recorded
as no edge in the tested envelope rather than followed by indicator expansion.

## 9. Concurrency, ownership, and reproducibility

| Field | Value |
|---|---|
| Max parallel cells | 3 evaluator processes |
| Cell ownership | one output directory per cell; deterministic config and seed |
| Shared write policy | none; every cell writes only its own output directory |
| Reproducibility | same frozen cells/configs/data versions/seed produce byte-identical claim artifacts |
| Iteration cap | 1; no cell variant after a result |
| Coordinator boundary | may run the approved frozen matrix, rank results, and propose; may not add cells, promote, accept a baseline, or open validation |

## 10. Human gates and validation access

| Gate | Human action |
|---|---|
| Charter and claim family | Approve this charter and the frozen claims addendum before any run |
| Technical prerequisites | Approve separate execution plans for stable research claim identities, inference/evidence tooling, and data lifecycle; typed strategy consumption is separate and required before strategies consume these measurements, not for this model-only experiment |
| Data and partitions | Approve data admission and any new 2023+ validation partition change |
| Development result | Review every cell, promoted candidates, and retirement decisions |
| Validation access | Explicit separate one-shot approval after a candidate passes the development gate; **none is granted here** |
| Model baseline | Human acceptance only; this charter accepts no baseline |

## 11. Human approval

- Status: **Approved as research specification, Revision 2** (human, 2026-12-16,
  instruction `aproved proceed`). The research specification is accepted; no
  execution is authorized until the separate implementation plans and
  prerequisites are approved and verified.
- Approved by: human, 2026-12-16.
- Not authorized by this charter: model implementation or formula changes,
  registry migration, data ingestion, new 2023+ partition opening, research
  execution, claim promotion, validation access, or any accepted baseline change.

## 12. Closeout

A future approved run closes with `development_only`, `candidate`, `no_edge`, or
`underpowered`, as applicable. It records every cell and failure, the exact data
and config identities, the frozen protocol, and the human decision. A candidate
promotion requires separate human validation access and one-shot confirmation
on the new independent partition; a failed claim never opens the strategy or
portfolio tier.

## 13. Revision history

| Revision | Date (UTC) | Status | Change |
|---|---|---|---|
| 1 | 2026-12-16 | Superseded by Revision 2 | Initial proposed RVOL magnitude characterization charter with 26-cell family, 15m/1h scope, 100,000 draws, 2023+ validation candidate, and frozen baseline reference. |
| 2 | 2026-12-16 | Approved as research specification (human, 2026-12-16, instruction `aproved proceed`); prerequisite implementation plans pending | Targeted revision after review: stated RV5 native lookback (75m on 15m, 5h on 1h) and reframed E as native-timeframe portability; defined exact segment return/range formulas and 40-bar D stride; tightened B matching above 1.5 with frozen tolerance and recast C as interaction/effect modification with A/B interpretation table; froze cluster, block, permutation/shuffle, bootstrap, PRNG, and confidence-bound conventions; separated count-only feasibility from statistical power; removed typed strategy consumption as a prerequisite for model-only characterization. No scope expansion. Approved as a research specification only; no code, data, run, validation, or baseline change authorized until separate implementation plans are approved and verified. |
