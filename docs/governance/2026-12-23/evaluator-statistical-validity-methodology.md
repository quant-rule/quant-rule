# Evaluator Statistical-Validity Remediation Methodology

- Date: 2026-12-23 (UTC)
- Status: Current; frozen for remediation verification
- Approval: Human approval of the remediation plan and decisions D1-D9, 2026-12-23 (UTC)
- Methodology pass: Quant Researcher and Quant Validator sequential same-agent pass, not independent
- Claim type: research methodology contract; evaluator correctness only; no model, strategy, or edge claim
- Related plan: [`evaluator-statistical-validity-remediation.md`](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md)
- Source audit: [`evaluator-statistical-validity-audit.md`](../../audits/2026-12-23/evaluator-statistical-validity-audit.md)
- Source diagnosis: [`ASSESS-2026-12-23-01`](../../assessments/2026-12-23/diagnosis/ASSESS-2026-12-23-01.md)

## 1. Dependence-aware inference (D1)

Typed-claim magnitude, event, structure, and context-interaction contrasts use a
Newey-West Bartlett HAC variance on per-bundle, per-bar influence series for
the exact tested contrast. For horizon `H = horizon_bars`, the primary bandwidth
is `3H` (60 bars at `H = 20`); lags `0..=3H` enter with Bartlett weight
`1 - lag/(3H + 1)`. The pre-implementation audit probe showed fixed hard
`bar / horizon` blocks undercovered (0.93 at AR(1) phi 0.8, 0.85 at phi 0.95),
and a primary bandwidth equal to `H` still undercovered under strong
persistence because Bartlett weights taper the covariance terms. The frozen
`3H` rule was selected before outcome evaluation; output reports the primary
bandwidth and sensitivity scales `H`, `2H`, `3H`, with `primary: true` on `3H`.

Indicator risk claims (`rank_ic` and top/bottom-ratio lower bounds) use a
deterministic circular moving-block bootstrap over each bundle's time-ordered
entries, with block length `H` and the declared seed/draw count.

The directional/context `model_prediction` path keeps contiguous
overlap-aware clusters separated by gaps of at least `H` bars. `cluster_stats`
fails closed when any contributing bundle has fewer than two clusters: it
returns no standard error, and the evaluator uses no independence-based Wilson
fallback. A singleton contributing bundle therefore cannot pass a lower-bound
gate.

## 2. Control nulls (D2)

- Typed-claim linear contrasts (non-event magnitude/structure and event
  magnitude/risk/structure) use a deterministic block wild sign-flip on centered
  influence block sums with block length `H` and the declared seed/draw count.
- Typed-claim indicator-risk controls use circular block permutation of
  time-ordered outcome blocks (`H` observations), preserving within-block
  temporal dependence while breaking association with reading values.
- Directional `random_control` uses a circular moving-block bootstrap of base
  outcome hits per bundle and direction (`H`), preserving local outcome
  dependence while resampling prediction timing.
- Directional `shuffle_control` permutes contiguous blocks of prediction
  directions (`H`) within each bundle after bar-order sorting.
- All controls are deterministic for fixed input and seed. A known constant
  positive effect must reject, never return the previous degenerate `p = 1.0`
  artifact.

## 3. Replication (D3, D4)

- `cluster_stats` returns `se: None` whenever `singleton_bundles > 0`.
- Reading and interaction claims resolve canonical instrument identity from
  bundle provenance (`instrument`, `spec.instrument`, `config.data.instrument`,
  or `config.instrument`) or from a label with a trailing `-YYYY`/`_YYYY`
  suffix removed. Bundles of the same instrument combine.
- A distinct instrument counts toward replication only when its effect follows
  the declared direction and meets the claim's declared practical threshold:
  conditional minus baseline for events, rank IC for indicator risk, high minus
  low for magnitude/structure, and in-state minus out-state for interaction
  claims. The threshold is `min_effect` when declared (and `min_rank_ic` when a
  risk claim declares it); with a zero or absent threshold a strict non-zero
  sign is required. A near-zero positive effect therefore does not count.
  Passing `verdict` or `campaign_verdict` is demoted to `fail` when
  `positive_instruments < min_instruments`. Output reports `replication`,
  `min_instruments`, and `instrument_effects`.

## 4. Monte Carlo resolution disclosure (D5)

Both evaluators expose requested/effective draw counts (existing fields) and
add valid draws, exceedance count, minimum attainable p-value
`1 / (valid_draws + 1)`, and resolution-boundary flag. The boundary flag is
`true` when exceedances are zero or equal to valid draws. The model-claim output
adds `random_valid_draws`, `random_exceedances`, `random_min_attainable_p`,
and `random_at_resolution_boundary`; prediction metrics add matching `random_*`
and `shuffle_*` fields. When no control was computed, the new disclosure fields
are `null` rather than a fabricated draw count. Additions are schema-additive;
historical artifacts remain readable and are not rewritten.

## 5. Calibration evidence (D6)

Deterministic tests use fixed seeds, no wall clock, no network, and no unseeded
randomness. The frozen tolerances and observed deterministic results are:

| Check | Design | Frozen tolerance | Observed |
|---|---|---|---|
| Typed linear-control null rejection | 120 reps, 300 draws, n=600, H=20 across IID, AR(1) phi 0.5/0.8/0.95, volatility-cluster, regime-change, overlapping-horizon | rate <= 0.13 | 0.025, 0.083, 0.092, 0.117, 0.042, 0.050, 0.100 |
| Typed HAC 95% coverage | 120 reps, n=1200, H=20, overlapping AR(1) phi 0/0.5/0.8/0.95 with independent reading | coverage in [0.88, 0.99] | 0.908, 0.908, 0.917, 0.925 |
| Known positive linear effect | deterministic constant-effect fixture | p <= 0.05 and deterministic repeat | passes |
| Risk moving-block bounds | deterministic fixture plus AR(1) phi 0.8 null, 60 reps, 120 draws | deterministic; null LCB false-positive rate <= 0.15 | passes |
| Directional null controls | 80 reps, 80 draws, n=160, H=5, phi 0/0.8/0.95, independent predictions | random and shuffle false-positive rates <= 0.15 | passes |
| Directional known positive effect | alternating trend fixture | random and shuffle p <= 0.05; boundary fields true; deterministic | passes |
| Singleton directional cluster | mixed singleton/multi-cluster fixture | no SE/bound; no Wilson fallback | passes |
| Resolution boundary | floor-configured summary and output fixtures | boundary flag true; fields present | passes |

The audit proposed at least 1,000 replications where computationally feasible;
these bounded gate fixtures trade replication count for deterministic runtime
and disclose that limitation. No 2026-12-23 outcome data was used to tune the
tests or methodology.

## 6. Compatibility and evidence handling (D7-D9)

- D7: output changes are additive; existing claim/prediction schema tokens are
  unchanged. No data or registry migration is introduced.
- D8: historical evidence, registry claims, `MODEL-2026-12-15-01`, and the
  2026-12-23 exploratory screen are not rewritten or invalidated by this
  methodology. The append-only advisory is
  [`evaluator-statistical-validity-advisory.md`](../../reports/2026-12-23/evaluator-statistical-validity-advisory.md).
  Any rerun requires a separate human-approved pre-registration.
- D9: `--shuffle-draws` is supported for direction and `lift_delta` context
  claims, which use the prediction evaluator's shuffle control. Reading claims
  and `interaction_delta` context claims reject an explicitly supplied
  `--shuffle-draws` with an explanatory error and use `--random-draws` where a
  control exists.
