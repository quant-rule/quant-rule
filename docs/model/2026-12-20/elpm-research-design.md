# ELPM Research Design — Record A

- Date: 2026-12-20 (UTC)
- Status: Approved research design (`ELPM-RD-001`)
- Claim type: research methodology; no edge claim
- Model contract: [`elpm.md`](elpm.md)
- Confirmatory record: `ELPM-CPR-001` (incomplete; access not authorized)

## 1. Boundary

Record A is data-independent. It defines the claim template, controls,
statistics, correction, partition rules, and development authorization. It is
not a confirmatory preregistration. Record B supplies the actual instrument,
timeframe, grid, scale, cutoff, horizon, sample, effect, block length, seed, and
date values and is frozen before validation or confirmatory access.

The construct is directional estimated pressure share
`PressureShare(t,L,s,b) = R(t,L,s,b) / M(t)` when `M(t) > 0`. It is a research
variable, not actual leverage or probability of liquidation.

## 2. Claim template

An evaluation unit is `(instrument, timeframe, side, leverage, band)`. The claim
template is `2 sides * 5 scenarios * 6 forward bands (A-F) = 60` combinations per
registered instrument-timeframe pair. Band G is diagnostic-only. These are
templates, not 60 global primary claims.

For each unit, a development-frozen upper-quartile cutoff `Q75` defines:

```text
E(t,u) = 1 when PressureShare(t,u) >= Q75(u), else 0
```

The claim is the binary contrast: higher probability of the registered forward
directional price-region outcome for `E=1` than `E=0`, after adjustment and with
greater association than the distance-matched mirrored region. No continuous
monotonic relationship is claimed.

The primary outcome is whether the subsequent canonical OHLCV range within
horizon `H` intersects the ex-ante target interval defined from the completed
reference close. A future range entirely beyond a bounded interval does not
implicitly count as a trade through it.

## 3. Controls and hypothesis

Four controls are mandatory:

- **A — unshifted activity:** same-window activity without leverage shifting,
  included as a covariate.
- **B — mirrored price region:** opposite-side region at the same percentage
  distances; gives the specificity contrast.
- **C — distance-only base rate:** intercept-only outcome frequency and reported
  benchmark.
- **D — reference movement and volatility:** signed one-bar close return and
  trailing normalized candle range enter the adjusted model.

For each unit, two one-sided hypotheses are required:

```text
Delta_target  > delta_min(u)
Theta         = Delta_target - Delta_mirror > 0
```

The target and mirror outcomes are fitted with a logistic model containing the
frozen elevated classification, unshifted share, signed close return, and
trailing normalized range. The primary statistic is the standardized marginal
risk difference. The cell p-value is `max(p_target, p_specificity)`.

## 4. Dependence, correction, and precision

Successive outcomes can overlap the forward horizon. Inference uses a
non-circular moving-block bootstrap within each instrument-timeframe sequence,
resampling target and mirror rows together. Block length is at least `H`, chosen
on development only, and frozen. Ordinary independent-binomial inference is
prohibited.

The confirmatory family contains every instantiated cell:

```text
m = 60 * I * T    or    60 * U for explicit instrument-timeframe pairs
```

All cells remain in the family. Inconclusive cells receive a non-rejectable
`p = 1`. Holm-Bonferroni uses the conservative cell values. The total error
allocation is `0.05 = 0.049 (Holm) + 0.001 (Monte Carlo coverage)`.

Each component tail estimate uses a simultaneous one-sided Clopper-Pearson
upper bound with per-component error `0.001 / (2m)`. The replication floor is
`ceil(1000 * m / 0.049)`, targeting at least 1,000 expected exceedances at the
smallest Holm threshold. The 3.16% figure applies only to the raw tail
estimator's relative standard error at that threshold; the upper bound is the
operative conservative decision value.

Record B contains only configuration and pre-computable values. Observed
exceedance counts, bounds, ranks, decisions, and precision statuses belong to
the separate Confirmatory Results Record and never modify the frozen
preregistration.

## 5. Partitions and authorization

- **Development:** select instrument/timeframe configuration, lookback, horizon,
  grid, scale, cutoffs, block lengths, sample and effect minima.
- **Validation:** one descriptive execution of a frozen candidate. It checks
  technical and integrity conditions, not predictive significance. Confirmatory
  access follows automatically after those checks, regardless of effect size,
  direction, or significance.
- **Confirmatory:** untouched until Record B is frozen and authorized. It is the
  sole inferential evaluation.

If validation leads to any candidate change, those observations become
development evidence and the changed candidate needs a new version, Record B,
and fresh validation. Confirmatory data cannot select or modify a candidate.

After Record A and the indicator/mass contracts are approved, implementation is
authorized only to produce development research artifacts. Production
registration, baseline acceptance, strategy eligibility, and confirmatory access
remain separate gates.

## 6. Required Record B fields

Record B must identify the candidate version, instrument and timeframe universes,
grid indices and hashes, mass scale and limits, lookback and horizon, exact
cell count and family size, pressure cutoffs, block lengths, seed and bootstrap
implementation, minimum samples and effects, exact dates, and required result
schema. Its actual values are not invented in this record.
