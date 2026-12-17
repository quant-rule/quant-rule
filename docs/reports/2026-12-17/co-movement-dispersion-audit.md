# Co-movement and Dispersion Statistical-Equivalence Audit

- Date: 2026-12-17 (UTC)
- Status: Complete source-level audit (no confirmation data read)
- Claim type: Behaviour Claim / construct audit
- Scope: `crates/quantrule-model/src/panel.rs`, `events/panel.rs`, registry entries `co_movement`, `dispersion`, `signal.co_movement_cross`, `signal.dispersion_cross`

## 1. Question

Do `co_movement` and `dispersion` bypass the statistical-correlation
prohibition through an equivalent calculation, and must they be retired from
signal-path claims?

## 2. Source evidence

- `co_movement` is the fraction of the trailing 20 common-panel bars where an
  instrument's ATR-normalized return has the same sign as the equal-weight
  basket return: `same / total`. It computes no covariance, correlation
  coefficient, regression, standard deviation, p-value, or fitted coefficient.
  Panel timestamps are aligned by exact timestamp equality; missing timestamps
  are never forward-filled.
- `dispersion` is the cross-sectional range `max(return_i) - min(relative
  strength/return_i)` across at least two instruments on the same common
  timestamp: `high - low` of ATR-normalized returns. It computes no
  standard deviation or regression.
- Both are registered as **diagnostic** roles, so the strategy parser rejects
  them; their events are diagnostic and cannot enter a strategy decision.
- Both calculations use only addition, subtraction, division, comparison, and
  sign over deterministic aligned closed OHLCV bars.

## 3. Verdict

Verified not equivalent to a forbidden statistical/correlation operation. No
renaming or removal from the signal path is required because neither is on the
signal path: they remain diagnostic descriptions of sign agreement and
cross-sectional range. Any future promotion to `signal` or `context` requires a
new Model Change contract and an explicit narrow review of the claimed
statistic. The existing validation claims remain pending and do not accept
either diagnostic as a tradeable baseline.
