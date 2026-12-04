# P6 Strategy and Risk Protocol

- Date: 2026-12-03 (UTC)
- Status: **Approved** (human, 2026-12-03); amended 2026-12-03 after the
  independent Quant Validator found the entry-gap and stop-gap paths. The human
  directed a complete fix rather than a residual acceptance.
- Plan: [`full-application-audit-remediation.md`](../../execution-plans/2026-12-03/full-application-audit-remediation.md)
- Findings: `AUD-2026-12-03-05`, `AUD-2026-12-03-06`
- Claim type: Behaviour Claim; no edge or profitability claim

## 1. Exit latch

`min_holding_bars` is a delay, not a suppression.

| Event | Behavior |
|---|---|
| A strategy exit fires before the minimum | Latch the first exit in runner state; emit no order |
| The position reaches the minimum | Emit the latched exit at the first eligible bar |
| A protective stop or target closes the position first | Discard the latched exit |
| A later exit fires while one is latched | Keep the first exit; do not replace it |
| `min_holding_bars = 0` | No latch; the exit is immediate |

The coupled fold and signal-mode replay use the same rule. The latched exit is
strategy state, not a market reading. The decision record keeps the original
condition bar and reason; the execution order uses the eligible bar.

## 2. Per-trade risk

`per_trade_risk` caps the worst-case loss at the protective stop, including the
costs the configured execution model charges and the fill the engine actually
gets.

| Stop | Behavior |
|---|---|
| ATR multiple | Size from the ATR distance plus configured entry and exit slippage, execution fees on both fills, and two operation commissions charged on the position's entry equity. The engine caps the quantity at the actual entry fill, so an entry gap cannot enlarge the loss beyond the budget. The commission reserve is subtracted from the risk budget before dividing by the per-unit loss. |
| Absolute price | Reject the entry when `per_trade_risk < 1` with `unbounded_price_stop`; the approved policy keeps absolute price stops out of the capped path. `per_trade_risk = 1` disables the cap and keeps the existing behavior. |
| Missing or invalid distance | Reject the entry rather than invent a stop distance |

### Gap convention

When `per_trade_risk < 1`, the protective stop is guaranteed at its trigger
price. A next-open gap through the stop fills at the stop plus the configured
exit slippage, not through it. The risk quantity is resolved from the actual
entry fill and bracket, so the entry gap is in the budget. When
`per_trade_risk = 1`, the normal gap-fill rule is unchanged. This is the gap
convention the cap promises; it is part of the execution contract, not a claim
that a real venue guarantees the stop.

The cap remains a cap, not a second sizing rule: the configured sizing is still
the primary quantity when it is smaller. Protective stops and targets remain
execution-owned.

## 3. Verification

- A one-bar event exit with `min_holding_bars = 3` exits at the first eligible
  bar in coupled and signal-mode fixtures; the current code never exits.
- A price-stop fixture with a next-open gap and `per_trade_risk < 1` is
  rejected with `unbounded_price_stop`; no position opens.
- An ATR-stop fixture with slippage, fees, and commission shows
  `(entry - stop) * quantity + costs <= equity * per_trade_risk` at the first
  stop fill.
- A next-open gap through the stop fills at the guaranteed stop and the realized
  loss, including fees and commission, stays within the budget.
- An entry gap is sized on the actual fill; the realized loss stays within the
  budget.
- A favorable mark before a stop gap does not enlarge the exit commission beyond
  the two-commission reserve, because both operations use the entry equity.
- The fill-resolved budget applies to both the market-entry and the two-sided
  bracket-entry paths.
- Causality, determinism, and golden tests cover the changed paths.
- The Quant Validator independently reproduces the fixtures and records the
  commands and results. Existing baselines are re-run and re-baselined where
  the corrected behavior changes results.

## 4. Out of scope

No new indicator, event, strategy hypothesis, fitted field, or profitability
claim. The change corrects the execution semantics of an existing policy.
