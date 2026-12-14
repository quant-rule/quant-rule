# Data Lifecycle — BTCUSDT Model-Dev Admission — AI Transparency Log

- Date: 2026-12-14 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/config/2026-12-14/data-change-BTCUSDT-MODEL-DEV-01.md`
- Claim type: data lifecycle; no model, strategy, or edge claim

## Intent and boundary

The human approved following the Phase 0 recommendation: resolve the data gate
before any model-amplification or strategy work. This change admits the
checksum-verified Binance BTCUSDT series to `model_dev` and `model_validation`
and records the model-tier exclusions. It does not change a candle, model,
event, strategy, execution, or portfolio rule, and it accepts no baseline.

## Evidence

- BTCUSDT source: 4,199,615 rows, 2018-01-01..2025-12-31, SHA-256
  `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1`,
  already admitted as `binance-spot-btcusdt-m1-2018-01-01_2025-12-31-v1`.
- Full 1h coverage: 99.201% (2018), 99.635% (2019), 99.727% (2020); the
  95% dense-source gate passes.
- BTCUSD full 1h coverage: 60.7%, 78.3%, 88.8%; it is removed from the
  model-tier partitions.
- EURUSD: 98.4% (2018), 97.3% (2019), 93.5% (2020) before holidays; 2018–2019
  are admitted, 2020 is excluded conservatively.
- XAUUSD: 91.7%, 87.1%, 93.3% before holidays; excluded from the model tier.
- ESANDP500: no declared session calendar; span coverage 24.1%, 23.8%, 49.5%;
  removed from the model tier.
- `qr-governance check --checker partitions` and `qr-governance check --all` are
  run after the partition edit. The Phase 0 rerun is recorded separately.

## Learning

- A dense source is not a repair of a sparse source. BTCUSDT is a separate
  USDT-quoted instrument; it is not spliced into BTCUSD.
- The model-tier partition can be narrowed without changing the later
  partitions. BTCUSD, XAUUSD, and ESANDP500 remain available to the strategy and
  portfolio partitions until a separate decision.
- The 95% gate is applied before the rerun, not after seeing a result. EURUSD
  2020 is excluded conservatively because its holiday calendar is not recorded.
- The review is a sequential same-agent pass, not an independent Quant Validator
  record. No baseline or edge is claimed.

## Phase 0 v2

- The rerun used BTCUSDT 2018–2020 and EURUSD 2018–2019: 38,394 hourly bars,
  222,871 signal-event records (214,441 directional).
- No family passes. The best family is `trend` at +0.51% lift with a -0.49%
  LCB; the all-signal aggregate is -0.36%. The event families are state-like:
  the all-signal aggregate fires on 85.9% of bars.
- `volume_profile` is the only taxonomy with a positive LCB (+0.48%) and both
  controls at 0.0010, but its back-lag lift (+6.92%) exceeds its own lift
  (+2.45%). The raw `poc_distance_atr` and `va_position` states are persistent
  for the same reason.
- `signal.profile_va_breakout` has +4.50% lift and +1.63% LCB but a +21.04%
  back-lag lift. `signal.profile_poc_cross` is the closest timing candidate:
  +1.75% lift, -1.12% back-lag, 557 clusters, but a -0.12% LCB and 0.2438
  shuffle p.
- The `context_code=1` gate has a +1.56% increment, but its LCB is -0.46% and
  its shuffle p is 0.0320. No context gate passes.
- Outcome: `information_missing` at the current event timing; route to Model
  Change/amplification. The first hypotheses are a POC cross with
  confirmation/retest, a value-area breakout with acceptance, and a
  volatility-term-structure filter. No strategy run and no baseline.
