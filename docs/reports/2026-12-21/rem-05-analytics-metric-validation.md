# REM-05 Analytics Metric Correctness — Quant Validator Record

- Date: 2026-12-21 (UTC)
- Status: Verification record
- Role: Sequential same-agent Quant Researcher / Quant Developer / Quant Validator pass, disclosed as not independent
- Plan: [`docs/execution-plans/2026-12-21/whole-project-audit-remediation.md`](../../execution-plans/2026-12-21/whole-project-audit-remediation.md)
- Issue: [#1766](https://github.com/quant-rule/quant-rule/issues/1766)
- Findings: `AUD-2026-12-21-12`, `AUD-2026-12-21-13`
- Claim type: Behaviour Claim
- Scope: Evaluation metric arithmetic and attribution only; no signal-path or baseline change

## 1. Contract rulings and boundary

- **First monthly/yearly return (`AUD-2026-12-21-12`):**
  `monthly_returns` and `yearly_returns` now receive `costs.initial_cash` as the
  first prior equity, matching the portfolio ledger. A missing or non-positive
  initial cash returns `None` for the first period instead of falling back to
  peak equity; later periods still compare with the prior period-end equity.
- **Trade-to-regime attribution (`AUD-2026-12-21-13`):** a trade entry date
  maps to the first aligned benchmark/equity date index `i` and then to
  `series` offset `i - REGIME_WINDOW` only when `i >= REGIME_WINDOW` and the
  offset exists. The trailing 20-day benchmark regime is therefore the regime
  known on the entry date, with no future returns; entries during the 20-day
  warmup are excluded from regime trade counts and win rates.

The analytics module remains outside the signal path. No strategy, execution,
or portfolio rule changed, no golden fixture changed, and no claim, baseline, or
validation/confirmatory partition was accessed.

## 2. Reproduction evidence

Commands were run in worktree `fix/1766-analytics-metric-correctness`:

| Check | Command | Observed |
|---|---|---|
| Research suite | `cargo test -p quantrule-research` | 73 unit tests passed; 0 failed; 0 doc tests |
| Clippy | `cargo clippy -p quantrule-research --all-targets -- -D warnings` | passed |
| Formatting | `cargo fmt --all -- --check` | passed |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full`; web 337 tests passed; Postgres-only concurrency tests remain ignored without `QR_TEST_DATABASE_URL` |

New regression tests in `crates/quantrule-research/src/analysis/tests.rs`:

- `first_monthly_and_yearly_returns_use_initial_cash`: fixture with
  `initial_cash=10000`, January-end equity `11000` and peak `12000` expects
  `+10%` for the first month, `+10%` for February at `12100`, and `+21%` for
  the first year; derived `best_month`, `worst_month`, `best_year`, and
  `positive_month_share` match. With `initial_cash=0`, the first month and
  year are `None` while February still compares with January equity. The old
  peak-equity fallback would return `-8.33%` for January and `0%` for the year.
- `trade_regime_attribution_uses_the_entry_day_regime_and_skips_warmup`: a
  70-day fixture with a flat-then-rally-then-flat benchmark has trades at
  equity indices 5 (warmup), 25 (bull regime), and 60 (sideways regime). The
  test asserts bull `trades=1` with win rate `1.0`, sideways `trades=1` with
  win rate `0.0`, no bear row, and only the two post-warmup trades counted in
  trend and volatility regimes. The old offset mapping would attribute the
  index-25 trade to a future sideways regime and drop the index-60 trade.

## 3. Causality, determinism, and performance

- Monthly/yearly helpers iterate equity points in published order and use only
  the initial cash or a previously completed period's equity; no future point
  affects an earlier period.
- Regime attribution now uses the same trailing-window index as the day-level
  regime series; a trade only reads the regime computed from benchmark returns
  ending before its entry date.
- Both helpers are pure and deterministic; the existing determinism test
  (`the_same_input_gives_the_same_metrics`) continues to pass, and no
  unordered iteration was introduced.

## 4. Residual risks and limitations

- Independent review was not available; the Quant Researcher, Quant Developer,
  and Quant Validator passes were performed sequentially by the same agent and
  are not represented as independent review.
- First-period monthly/yearly returns change for runs whose first period peak
  exceeded initial cash, and regime trade attribution changes for runs with
  benchmark data; previously published derived analytics for those runs would
  change if recomputed. No accepted baseline was modified by this restoration.
- Postgres-only concurrency tests, composed, multi-host, HA, and Playwright
  tiers were not run for this work package.
