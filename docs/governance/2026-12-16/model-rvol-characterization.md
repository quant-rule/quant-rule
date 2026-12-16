# Model Change Research Charter — RVOL Magnitude Characterization

- Date: 2026-12-16 (UTC)
- Program ID: `PROGRAM-2026-12-16-01`
- Status: Proposed; awaiting human acceptance; no implementation, ingestion, run, or baseline change authorized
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
interface with immutable validated claim identities; implementation of that
interface, the registry migration, and the inference/data tooling is **not**
authorized by this charter. Those changes are separate governed workstreams and
must be implemented, verified, and frozen before any run uses them.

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
| Implementation prerequisites | Typed strategy consumption, immutable claim identity, inference/evidence tooling, and data lifecycle plans are separate and not yet implemented |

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
- `RVOL-CHAR-E-{A,B}-{ABS,RANGE}` — 4 claims (15m portability at 20h; 1h
  references are the A/B claims and are not duplicated in the count).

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

- Source: `signal.rvol_expansion` event bars versus matched non-event bars
  within the same instrument-year and the same fixed `rvol_fast` value group.
- Target metrics: `abs_return_atr` and `range_atr`, 1h, 20 forward bars.
- Effect: event-minus-matched-non-event contrast in ATR, controlling for the
  underlying reading level by construction. The event's own direction code is
  not used as a directional claim or side selector.
- Proposed minimum effects: `0.05 ATR` for `abs_return_atr`; `0.10 ATR` for
  `range_atr`.

### Experiment C — shared versus incremental information

**Claims:** `RVOL-CHAR-C-ABS`, `RVOL-CHAR-C-RANGE` (type `context` /
interaction).

- Source: a 2×2 contrast over event status and `rvol_fast` level within the
  event-eligible range (`rvol_fast >= 1.5` at the event bar; matched non-event
  bars in the same eligible range). The high/low reading split inside that range
  is frozen from 2018–2020 development data before outcomes (median split of
  `rvol_fast` over event and eligible non-event bars).
- Effect: the difference between the event-minus-non-event effect in the high
  reading stratum and that in the low reading stratum, for `abs_return_atr` and
  `range_atr`, 1h, 20 forward bars. A positive corrected lower bound indicates
  an incremental interaction; a null result supports shared rather than
  independent information and must be reported as such.
- Proposed minimum effects: `0.05 ATR` for `abs_return_atr`; `0.10 ATR` for
  `range_atr`.

### Experiment D — temporal behaviour

**Claims:** `RVOL-CHAR-D-A-{ABS,RANGE}-{1-5,6-10,11-20,21-40}` and
`RVOL-CHAR-D-B-{ABS,RANGE}-{1-5,6-10,11-20,21-40}` (16 claims).

- Four predefined forward intervals from the entry bar: bars `1–5`, `6–10`,
  `11–20`, and `21–40`, on 1h, each measured as the realized outcome over that
  disjoint segment; no segment is an outcome overlap for the same entry.
- A claims use the Experiment A high-minus-low reading contrast; B claims use
  the Experiment B event-versus-matched-non-event contrast. Each is reported for
  both `abs_return_atr` and `range_atr`.
- Proposed minimum effects: `0.02 ATR` for `abs_return_atr` and `0.05 ATR` for
  `range_atr` for the shorter interval cells; the claims addendum records the
  exact threshold per cell before outcomes.
- All four intervals are evaluated; a positive cumulative result does not imply
  every interval passes, and a failed interval is retired rather than pooled
  into a pass.

### Experiment E — timeframe portability

**Claims:** `RVOL-CHAR-E-{A,B}-{ABS,RANGE}` (4 claims).

- Timeframes in scope: `15m` and `1h` only; 4h is deferred.
- Comparable elapsed-time horizon: 20 hours, which is 20 bars on 1h and 80 bars
  on 15m. The 1h A/B claims are the frozen 1h reference; E tests the 15m A and
  B effects at the same 20h elapsed horizon so that 20 bars is not treated as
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

## 6. Statistical methodology

1. **Randomization resolution.** Every randomization or shuffle control uses at
   least **100,000 deterministic draws**, with the method and seed recorded. The
   reported p-value is `(1 + extreme draws) / (1 + draws)`; the resolution floor
   `1 / 100,001` is reported explicitly, and no p-value is interpreted below the
   floor.
2. **Dependence-aware inference.** Primary evidence uses cluster-robust contrasts
   with clusters respecting instrument-year, temporal blocks, and the relevant
   forward horizon. Randomization and shuffle procedures must preserve temporal
   and instrument structure (within-instrument-year block permutation or
   equivalent); IID resampling across pooled observations is not accepted.
3. **Block bootstrap.** Sensitivity intervals use deterministic block bootstrap
   resampling within instrument-year strata, with block length at least the
   forward outcome horizon (and at least 40 bars for the D long interval) and a
   recorded seed. Bootstrap draws are at least 100,000 when used.
4. **Overlapping windows.** Primary cluster-robust evidence is accompanied by:
   - non-overlapping entry-sample sensitivity using a deterministic stride equal
     to the forward horizon per instrument-year-cell;
   - horizon-appropriate block bootstrap;
   - separate results by instrument, year, and pre-defined volatility/regime
     strata.
   A claim that changes sign or fails the corrected positive lower bound in the
   non-overlapping or block-bootstrap sensitivity is recorded as not robust and
   retired.
5. **Purging.** Forward outcomes are purged at partition, instrument-year, and
   recorded gap boundaries, preventing an outcome window from crossing into a
   different research partition or across missing data. The continuity and
   gap rules of the evaluator apply fail-closed.
6. **Stability reporting.** Every claim reports per-instrument, per-year, and
   per-regime effects, coverage, sample counts, clusters, rank/monotonicity
   where applicable, and corrected lower bounds. Pooling cannot hide a
   negative instrument or a failed regime.

## 7. Multiple testing and power

### 7.1 Correction

| Field | Value |
|---|---|
| Method | Bonferroni over the complete primary claim family |
| Primary cells | 26 |
| Family-wise alpha | `0.05` |
| Corrected alpha | `0.05 / 26 = 0.001923076923` |
| Contrast rule | Corrected two-sided cluster-robust lower confidence bound above zero; exact z recorded in the frozen protocol |
| Control rule | Applicable random/shuffle p-value at or below the corrected alpha, with at least 100,000 draws and reported resolution floor |
| No post-result changes | No cell, threshold, group, interval, timeframe, instrument, or correction change after any outcome is read |

### 7.2 Count-only power preflight

Before any outcome is computed, a count-only preflight runs by instrument, year,
timeframe, and claim cell. It reports eligible entries, clusters, non-overlapping
windows, and data coverage without computing hit rates, lift, controls, or
effect outcomes. Minimum thresholds are frozen in the protocol before the
preflight: **n ≥ 200 eligible entries, clusters ≥ 20, and non-overlapping windows
≥ 50 per primary instrument-year-cell**. If any declared primary
instrument-year-cell fails the preflight, the experiment stops as
**underpowered**; it must not be rescued by pooling across instruments or years
or by lowering the minimum after seeing counts.

## 8. Green criteria, retirement, and stop rule

A primary claim passes only when all of the following hold:

1. its count-only preflight passes for every declared primary
   instrument-year-cell;
2. its effect reaches the frozen minimum effect and the corrected cluster-robust
   lower confidence bound is above zero;
3. applicable randomization/shuffle controls are at or below the corrected alpha
   with at least 100,000 draws and the resolution floor is reported;
4. for Experiment A, the ordered value-group monotonicity is consistent with the
   declared direction; for B/C/D, the matched/incremental construction is
   respected; for E, the 15m result is consistent with the 1h reference;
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
| Technical prerequisites | Approve separate execution plans for typed strategy consumption, immutable claim registry, inference/evidence tooling, and data lifecycle |
| Data and partitions | Approve data admission and any new 2023+ validation partition change |
| Development result | Review every cell, promoted candidates, and retirement decisions |
| Validation access | Explicit separate one-shot approval after a candidate passes the development gate; **none is granted here** |
| Model baseline | Human acceptance only; this charter accepts no baseline |

## 11. Human approval

- Status: **Proposed** — not approved, not authorized to run.
- Approved by: pending human acceptance.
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
