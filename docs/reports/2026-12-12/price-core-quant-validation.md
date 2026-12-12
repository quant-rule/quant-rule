# price-core Quant Validation

- Date: 2026-12-12 (UTC)
- Scope: `model:price-core@2026-12-12`, registry `2026-12-12.1`
- Plan: [`#1633`](../../execution-plans/2026-12-12/1633-identity-and-model-families.md)
- Claim type: implementation validation; no edge claim

## 1. Boundary

This record covers the implementation of the three new measurement families and
the identity/report changes. It does not accept a model baseline, claim an edge,
or open the strategy or portfolio tier.

The Quant Researcher, Quant Developer, and Quant Validator passes were
performed sequentially by the same agent in one session. They are not
independent agents or independent model judgments. The human remains the final
authority.

## 2. Reproduced checks

| Check | Command | Observed |
|---|---|---|
| Formatting | `cargo fmt --all --check` | Clean |
| Lints | `cargo clippy --all-targets -- -D warnings` | Clean |
| Workspace tests | `cargo test --workspace` | Pass |
| Full gate | `tools/gate.sh` | `gate passed: full` |
| Governance | `qr-governance check --all` | `governance check ok` |
| Identity parser | `cargo test -p quantrule-api identity` | 11 passed |
| Config migration | `cargo test -p quantrule-app config` | Pass |
| Model readings | `cargo test -p quantrule-model readings` | Pass |
| Family events | `cargo test -p quantrule-model events::extended::families` | 4 passed |
| Event fixtures | `cargo test -p quantrule-model --test event_validation` | Pass |
| Extended readings fixture | `cargo test -p quantrule-model --test extended_readings_golden` | Pass |
| Port parity | `cargo test -p quantrule-simulation --test port_parity` | 6 passed |

## 3. Causality and availability

- `momentum` uses `close[t]`, `close[t-n]`, and `atr[t]`; the slope uses
  `momentum_atr[t-k]`. No later candle is read.
- `volatility_asymmetry` uses the last `n` close-to-close changes ending at `t`.
- `downside_risk` uses the last `n` adverse changes ending at `t` and `atr[t]`.
- The event detectors emit at `available_bar = occurred_bar = t`; no event is
  emitted before the reading is available.
- Prefix tests append and truncate bars and leave earlier readings/events
  unchanged.

## 4. Determinism

- Repeated computations are equal (`ReadingSeries` bit comparison).
- The workspace gate includes the model determinism, extended readings, event
  determinism, canonical digest, and scale-invariance tests.
- The model-service object digest test passes after the deliberate model change.

## 5. Edge cases

Tests cover empty input, one candle, input shorter than the window, missing or
zero ATR, flat closes with a zero denominator, equal highs/lows, gaps, zero
volume, and a positive ATR with a flat window (`downside_risk = 0.0`). A missing
measurement is `None`, never zero.

## 6. No look-ahead and no statistics

The new formulas use addition, subtraction, multiplication, division, `abs`, and
`sign`. No square root, logarithm, percentile, regression, fitted coefficient,
or machine-learning model enters the signal path. The registry roles are
`signal` for momentum and `context` for volatility/risk; a diagnostic never
enters a strategy.

## 7. Result

The implementation evidence passes. The predictive claims remain `pending`, the
context events are `not_applicable`, and no edge is claimed. The model baseline
is not accepted; the human decides whether to start a model-research programme.

## 8. Limitations

- No composed or multi-host stack was started; those tiers remain release gates.
- The port-parity fixture keeps the retired `M1.3` identity by design.
- The validation is a sequential same-agent pass, not independent review.
- No predictive backtest was run for the new families; that is model research,
  not implementation validation.

## 9. Remediation addendum

- Model identity: the model service now writes `model:price-core@2026-12-12`
  into the model bundle manifest and model object; the bundle schema is
  `quantrule.model-bundle/v2`, and a v1 artifact is rejected.
- Strategy boundary: an entry requires at least one `signal` event. A context
  event filters an entry but never chooses a side, and a context-only entry is
  rejected.
- Evidence: `cargo test --workspace` passed; property tests, the all-family
  event golden fixture, and edge coverage for all seven new reading columns
  passed. `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D
  warnings`, `cargo doc --workspace --no-deps`, and `qr-governance check --all`
  passed.
- No edge claim is made. The two-run composed digest ran on the fresh image
  `sha256:7bdf293b1180661772601c92e11ac0899c6c6ae94d293f4e8c9c04ae44b60683`;
  both runs produced
  `sha256:b2a814104f436762ba293a4d163b12f00a7c3652994a349806841f922ad8d343`
  over 13 artifacts and 3,875,377 bytes.
- This addendum is a sequential same-agent verification, not an independent
  model judgment.
