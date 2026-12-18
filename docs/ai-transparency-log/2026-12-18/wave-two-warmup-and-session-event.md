# AI Transparency Log — Wave-Two Oscillator Warm-Up and Session Extension

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `wave-two-warmup-and-session-event`; no issue assigned
- Plan: `docs/execution-plans/2026-12-18/wave-two-warmup-and-session-event.md`
- Branch: `fix/wave-two-oscillators`

## Intent and boundary

Fix two wave-two implementation defects that block WP5 premise evaluation:
null `stochastic_d`/`tsi`/`force_index` due to EMA warm-up handling, and the
missing scoped `signal.opening_range_extension` event. No formula, parameter,
claim, baseline, confirmation access, or `price-core` byte change.

## Observed findings

- BTCUSDT 2018 momentum artifact: `stochastic_d` 0/8690 non-null, `tsi`
  0/8690 non-null, and `signal.stochastic_cross`/`signal.tsi_cross` absent.
- BTCUSDT 2018 flow artifact: `force_index` 0/8690 non-null, and
  `signal.force_index_cross` absent.
- BTCUSDT 2018 session artifact: `opening_range_extension` has 2,892 non-null
  readings but `signal.opening_range_extension` code 178 is absent because the
  scoped session filter keeps only breakout/fade.
- Cause for the oscillators: `ema_series` returns all null if any of the first
  `period` input values is null, so leading warm-up nulls suppress the whole
  output.

## Implemented

- `ema_series` now skips leading null warm-up, seeds at the first `period` consecutive available values, and still stops at a later null.
- Added unit tests for warm-up seeding, non-null oscillator outputs, and causal/deterministic prefixes.
- Scoped session events include `signal.opening_range_extension`; added `session_scope_events` integration test.
- Refreshed `extended_domain_readings_golden.csv` for `stochastic_d`, `tsi`, and `force_index`; regenerated `extended_events_golden.csv`; regenerated verification matrices for the newly emitted events.
- Added shared `pipeline::apply_model_config_gates`/`model_config_for_run` so the model-service and spec adapter paths also keep `model:price-core@2026-12-13` on its frozen legacy gate; the model-service oracle hash remains `sha256:4e9fa155878c5133986e1581f34851a6e32768cae411e4bf2f330a988c894e2b`.

## Verification

- `cargo test -q -p quantrule-model` passed (including 3 oscillator tests, 67 extended row contracts, event fixtures, and `session_scope_events`).
- `cargo test -q -p quantrule-model-service --test model` passed with the legacy oracle unchanged.
- `cargo fmt --all -- --check` passed; `qr-governance check --all` returned `governance check ok`; `tools/gate.sh` passed full (335 web tests).
- Sequential same-agent diagnostic/model-change review, not independent Quant Validator.
