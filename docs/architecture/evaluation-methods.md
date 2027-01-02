# Evaluation Methods (CM0546 Boundary)

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`decision-layers.md`](decision-layers.md), [`model-portfolio.md`](model-portfolio.md), [`data-authority.md`](data-authority.md)
- Claim type: Behaviour Claim

This document defines the evaluation-only probability/statistics utilities in
`crates/quantrule-research/src/evaluation/mod.rs`. They describe a sample, an
outcome distribution, or a pre-registered protocol. No field, value, or type
from this module is a model reading, event value, strategy input, or canonical
digest input; the boundary test in
`crates/quantrule-governance/tests/evaluation_boundary.rs` enforces that.

## 1. Distribution and uncertainty diagnostics

| Diagnostic | Definition | Limit |
|---|---|---|
| `summarize` | count/mean/population variance, min/max, p05/p50/p95 quantiles (linear interpolation), zero fraction, IQR, MAD, 10% trimmed mean, Tukey outlier fraction | Quantiles are sample descriptions, not prediction intervals |
| `empirical_cdf` / `empirical_survival` | fraction `<=` / `>` a threshold | Threshold is caller-selected; no data snooping protection |
| `zero_inflation_summary` / `mixture_summary` | zero fraction, positive/negative counts and conditional means | Separates signs/zeros; does not fit a formal mixture model |
| `bootstrap_mean_interval` | deterministic PCG32 bootstrap with explicit seed, confidence, and resample count; the input is canonicalized by value order before resampling | Requires a documented seed; resample count is part of the report; identical sample/seed/input order permutations produce the same interval |
| `clt_mean_interval` | mean plus fixed z critical value (`90/95/99`) times standard error | Normal approximation; invalid for small/heavy-tailed samples |
| `student_t_interval_95` | mean plus exact small-df t critical (df 1..30); for df > 30 uses the df-30 critical value 2.042 as a documented conservative bound | 95% only; wider than exact for large samples; use `clt_mean_interval` for the normal approximation |

Every resampling function takes an explicit seed and canonicalizes the sample
order, so the same sample/seed yields the same output regardless of input
iteration order. Missing seeds, zero resamples, empty samples, non-finite
values, and too-small samples return typed errors.

## 2. Multiple testing and pre-registration

`adjust_p_values` implements none, Bonferroni, and Holm–Bonferroni with
deterministic ordering. `StatisticalProtocol::validate` requires a test family,
primary metric, unique declared metric set containing it, family size, a
correction consistent with family size, an explicit seed, a minimum sample or
recorded power/precision rationale, and a stopping rule.

The governance checker `research-protocol` validates committed
`quantrule.research-protocol/v1` JSON records with those fields, rejects
malformed JSON, duplicate/ambiguous seed keys, non-integer/negative seeds,
non-array reported
metrics, and reported metrics outside the declared metric set. From the
2027-01-02 cutover, a new `config/research/*/program.json` must declare a
`statistical_protocol` object using that schema and a new `*-protocol.json`
must use that schema; older `quantrule.research-wave/v1` programmes and
protocols are left untouched. Historical records are never rewritten by this
check.

## 3. Process diagnostics

| Function | Output | Limit |
|---|---|---|
| `transition_diagnostics` | occupancy and row-stochastic empirical transition matrix (zero row for unvisited state) | Discrete observation; no hidden-state inference |
| `markov_diagnostics` | transition matrix, mean run/holding times, conditional jump probabilities (diagonal zero), stationary distribution via deterministic linear solve | Every declared state must be visited; an unvisited row returns `InvalidProbability`, a reducible/singular chain returns `SingularChain`; no smoothing |
| `poisson_dispersion_check` / `overdispersion_index` | variance/mean dispersion and `overdispersed` flag | A descriptive check, not a p-value or acceptance test |
| `interval_summary` | non-negative gap mean/median/p95 and fraction above twice the mean | Summary only; no survival model |
| `compound_count_summary` | count/mean/variance/min/max for counts in fixed intervals | Descriptive only |

Poisson thinning and superposition are interpreted through the dispersion and
compound-count diagnostics and a declared evaluation protocol; no fitted
probabilistic model or thinning/λ field exists in the signal path.

## 4. Boundary and tooling

- The module is library/report-only; no command, API contract, or UI surface
  exposes it. Client parity is therefore not applicable.
- `py-guard` rejects `.py`, `.R`, `.Rmd`, and interpreter references in
  repository source/tooling/CI; product images remain unchanged.
- The evaluation fixture is
  `crates/quantrule-research/tests/fixtures/evaluation-golden.json` checked by
  `crates/quantrule-research/tests/evaluation_golden.rs`; the t-interval,
  Markov-unvisited, and protocol checker boundaries are covered by unit/fixture
  tests.
