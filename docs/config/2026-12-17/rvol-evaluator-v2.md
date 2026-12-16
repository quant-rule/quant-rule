# RVOL Characterization Evaluator v2 Contract

- Date: 2026-12-17 (UTC)
- Status: Current for the separate v2 evaluator; v1 remains frozen for historical reproduction
- Schemas: `quantrule.model-characterization/v2`, `quantrule.model-characterization-cohort/v2`, `quantrule.model-characterization-result/v2`
- Command: `qr-governance improvement model-characterization-v2`
- Methodology: [`rvol-evaluator-v2-methodology.md`](../../governance/2026-12-16/rvol-evaluator-v2-methodology.md)
- Validation: [`rvol-evaluator-v2-validation.md`](../../reports/2026-12-16/rvol-evaluator-v2-validation.md)
- Audit source: [`AUD-2026-12-16-01..09`](../../audits/2026-12-16/rvol-evaluator-audit.md)
- Claim type: governance tooling; no RVOL outcome or edge claim

## 1. Boundary

The v2 evaluator is a separate research-correctness implementation addressing
the nine `AUD-2026-12-16` findings. It does not modify the v1 evaluator, v1
protocol/observations/output, the frozen 26-cell RVOL artifacts, accepted
baseline `MODEL-2026-12-15-01`, or any claim. Running a v2 research protocol
requires a separate human-approved research action.

## 2. Command

```text
qr-governance improvement model-characterization-v2 \
  --protocol <protocol-v2.json> \
  --manifest <cohort-manifest-v2.json> \
  --bundle INSTRUMENT=YEAR:DIR \
  [--bundle ...] \
  --out <directory>
```

The runner validates the protocol, the manifest, and every bundle against the
declared cohort before extraction. It writes `<directory>/characterization-v2.json`
with deterministic JSON key order and byte-identical output for the same
inputs. It never writes the v1 filename `characterization.json`.

## 3. Protocol v2

`protocol-v2.json` uses `quantrule.model-characterization/v2` and requires:

- Bonferroni correction over `primary_cells`, `family_alpha`, `draws >= 100000`,
  and a recorded domain `seed`;
- positive per-stratum minima `min_entries`, `min_clusters`,
  `min_non_overlap`, `min_matched_pairs`;
- `method` fields: `scale_multiples = [1, 2, 3]`, `primary_scale_multiple = 2`,
  `hac_kernel = "bartlett"`, `randomization = "block_wild_sign_flip"`,
  `non_overlap_offsets = "all"`, `shuffle_control = "retired"`;
- a `cohort` object with declared `(instrument, year, timeframe_secs)` strata,
  `admissible_years` per instrument, and `excluded_instruments`;
- cells with `claim_id`, `cell_id`, `experiment` A–E, metric, timeframe,
  elapsed horizon, `min_effect`, explicit `direction`, frozen cutpoints /
  tolerance / threshold / interval as applicable, and an explicit
  `power_assumption` with a positive variance input, positive `design_effect`,
  and non-empty `variance_source`.

Power inputs are design-specific: `sigma` for reading contrasts,
`sigma_difference` for matched pairs, and `sigma_difference_high` /
`sigma_difference_low` for C interaction. Hard-coded implicit defaults are
rejected; a future protocol must supply a justified pre-outcome variance source.

## 4. Cohort manifest and bundles

The manifest uses `quantrule.model-characterization-cohort/v2`:

```json
{
  "schema": "quantrule.model-characterization-cohort/v2",
  "slices": [
    {"instrument": "EURUSD", "year": 2023, "timeframes_secs": [900, 3600]}
  ]
}
```

Manifest slices must match the protocol cohort exactly. Bundle arguments must
match manifest slices one-to-one; undeclared instruments, years, timeframes, or
missing/extra bundles fail before extraction. Bundle rows require strictly
monotonic, unique timestamps and bars with common timeframe phase; extraction
uses exact elapsed timestamp cadence and purges windows crossing gaps or year
boundaries.

## 5. Evaluation summary

- Reading cells retain all five ordinal groups and report pooled/per-stratum
  means, adjacent differences, high-minus-low effect, and a monotonicity gate.
- Matched pairs retain separate event and control bar/timestamp/window/value
  identities and enter calendar-time inference at their own times.
- Per-stratum count preflight and design-correct MDE/power run before outcomes;
  any failing declared stratum stops the cell as `underpowered` with no effect
  fields.
- Inference uses calendar-grid influence series, Bartlett HAC variance/LCB, a
  circular moving-block bootstrap LCB, and a block wild sign-flip randomization
  null across scales `{H, 2H, 3H}`; all fixed non-overlap offsets are reported
  and required to pass. V2 emits deterministic counts, controls, criteria, and
  `pass`/`fail`/`underpowered`/`inconclusive` status.
- Contributing strata with fewer than two observation times fail closed rather
  than being silently dropped.

## 6. Tests and verification

The v2 module lives at
`crates/quantrule-governance/src/improvement/model_characterization/v2/`.
Targeted tests cover protocol/cohort rejection, five-group extraction,
separate pair times, timestamp/gap enforcement, non-overlap pair counting,
Bartlett HAC and moving-block/randomization primitives, per-stratum no-pooled
rescue, MDE pair counts, monotonicity, and the CLI separation from v1.
Deterministic synthetic calibration tests cover null rejection and HAC/bootstrap
coverage; observed results are in the validation record. Verification commands:

```text
cargo test -p quantrule-governance improvement::model_characterization
cargo test -p quantrule-governance v2::calibration_tests -- --nocapture
tools/gate.sh
qr-governance check --all
```

The historical v1 contract remains
[`inference-evidence-tooling.md`](../2026-12-16/inference-evidence-tooling.md);
its defensible output is retained for reproduction, not reused for future
acceptance gates.
