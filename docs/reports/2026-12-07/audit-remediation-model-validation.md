# Audit Remediation — Model Validation

- Date: 2026-12-07 (UTC)
- Work item: full-project audit remediation, R3
- Tier: model correctness
- Changed: model readings and events
- Frozen: data, strategy, execution, portfolio, analytics
- Baseline: `c6d8aeee` (audit baseline); the remediation tree is uncommitted
- Plan: [`docs/execution-plans/2026-12-07/audit-remediation.md`](../../execution-plans/2026-12-07/audit-remediation.md)
- Audit: [`docs/audits/2026-12-07/full-project-audit.md`](../../audits/2026-12-07/full-project-audit.md)
- Verdict: **reproduced — correctness fixes only; no edge or profitability claim**
- Claim type: Behaviour Claim

## Intent and boundary

The pass independently reproduces the model changes in R3 and records what the
published numbers do differently. It is a sequential AI pass, not an independent
agent, an independent model judgment, or a second human reviewer. It makes no
edge, profitability, or strategy-validation claim and does not approve the
change; the human remains the final authority.

## Changed outputs

| Finding | Changed output |
|---|---|
| AUD-23 | An equal close contributes zero to OBV and zero direction; VWAP/flow/profile/participation/signal directions use the kernel `sign`; panel co-movement treats equal returns as the same sign by zero, not by `signum`. |
| AUD-24 | A zero slow volume leaves `rvol_ratio` null instead of `NaN`. |
| AUD-25 | `MarketStateConfig::default()` enables MACD; the default model publishes a line, signal, and histogram at the first available bar. |
| AUD-27 | An outside bar emits both `signal.extreme_new` directions rather than suppressing the low side. |
| AUD-29 | `level.profile_va_break` requires the previous close inside the value area, so a gap through the area emits nothing. |
| AUD-30 | Panel `breadth` is published from the cross-section even when the instrument's own return is unavailable. |
| AUD-31 | A zero-range bar leaves CMF and AD unavailable instead of contributing a fabricated zero. |
| AUD-32 | `set_readings`/`set_readings_default` rebuild the EMA pair settings, so a period override keeps `signal.ema_pair_cross`. |
| AUD-33 | The retest verification cites a row test that enables compression and checks causality, determinism, availability, and one occurrence. |

The divergence formula now names the implemented `p±w` window. The detector and
its output are unchanged; the registry, the generated verification matrix, and
the event-verification document now state the formula the code computes.

## Reproduction

| Command | Observed |
|---|---|
| `cargo test -p quantrule-model` | 497 lib tests and every integration target passed; the deliberately ignored fixture regenerators stayed ignored |
| `cargo test -p quantrule-model --test extended_readings_golden --test event_validation --test per_row_event_compression` | 9 + 4 + 4 passed; 1 ignored generator in each target |
| `cargo test -p quantrule-model a_zero_range_bar_leaves_money_flow_unavailable` | passed |
| `cargo test -p quantrule-model a_value_area_break_requires_a_previous_close_inside` | passed |
| `cargo test -p quantrule-model a_flat_instrument_still_gets_the_cross_section_breadth` | passed |
| `cargo test -p quantrule-model signal_breakout_retest_hold_row_contract` | passed |
| `cargo test -p quantrule-model obv_accumulates_signed_volume` | passed; the equal-close case leaves OBV unchanged |
| `cargo test -p quantrule-model an_unconfigured_timeframe_uses_the_default_readings` and `the_default_config_publishes_macd` | passed |
| `cargo test -p quantrule-app a_v2_fixture_rejects_extended_overrides` | passed |
| `cargo test -p quantrule-data a_signed_zero_volume_has_one_identity` | passed |

## Fixture change

Two checked-in fixtures changed deliberately:

- `extended_events_golden.csv`: 923 rows replaced and 921 rows added/removed in
  the diff (1,844 changed lines). The changed rows are the OBV/flow values and
  the events derived from them.
- `extended_readings_golden.csv`: 207 rows replaced. The changed fields are
  `rvol_ratio`, `obv`, `ad_line`, `cmf`, and dependent slopes.

The fixtures are regression locks generated from the implementation, not an
independent oracle. The generator commands were run once after the fixes; the
normal test run then compared every row and passed.

## Affected baselines

No model or strategy baseline was accepted for this tree during the audit
window. The changed `M1.3` measurements invalidate a comparison against any
pre-fix artifact produced from the same candles; no accepted baseline is
rewritten or claimed as unchanged. A future improvement run must start from the
fixed tree.

## Residual risk

- The Quant Validator pass is sequential AI review, not an independent agent or
  human. The human still accepts the behavior change.
- The Postgres tier and the full composed stack were not run. The model changes
  are covered by the fast engine tests and the fixture locks; the quorum
  integration test was run separately against a disposable broker.
- A signed-zero volume is normalized at candle construction and in the canonical
  line. The in-memory and Postgres catalog paths share that identity, but the
  Postgres migration itself is a release-tier check.

## Decision

The changes reproduce and are consistent with the audit's correctness claims.
No model or strategy edge claim is made. The human decides whether to accept the
behavior change and the regenerated fixtures.
