# AI Transparency Log — Trend and Volatility NEW Indicators

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `trend-volatility-indicators`; no issue number assigned
- Record: `docs/execution-plans/2026-12-17/trend-volatility-indicators.md`
- Branch: `feat/trend-volatility-indicators`

## Intent and boundary

Implement the four wave-one `NEW` indicators required by approved premises
`PROGRAM-2026-12-17-01` (`trend` TR-09/TR-10; `volatility` VO-09/VO-10):
`supertrend` + `signal.supertrend_flip`, `ichimoku` +
`signal.ichimoku_cloud_break`, `bollinger_bands` MAD envelope +
`signal.bollinger_breakout`, and `chaikin_volatility`. Registry, source codes,
fixed parameters, validation claims (pending), tests, fixtures, domain columns,
and verification evidence are updated. No outcome, claim acceptance, baseline,
confirmation data, or production migration is included.

## Verification

Observed 2026-12-17 in the worktree: `cargo test -p quantrule-model` passed
579 unit tests plus integration/doctests; `cargo test -p quantrule-app
artifact::model_bundle` passed 23 tests; `qr-governance verification build`
wrote 56 indicators / 157 active events; `qr-governance check --all` passed.
Full gate result is recorded in the PR table. The Quant Validator pass is a
sequential same-agent implementation check, not independent review.

## Learning and rejected suggestions

- The strict signal-path arithmetic set excludes square root. Classic
  standard-deviation Bollinger Bands were rejected in favor of the accepted
  MAD ADR (`SMA ± 2 * mean(abs(close - SMA))`); the contract and ADR state the
  deviation.
- New columns were added only through the domain-artifact CSV extension so the
  legacy `price-core` readings header stays unchanged. The additive readings
  and events are also gated off for `model:price-core@...` in the run pipeline
  and enabled for candidate domain identities, preserving the frozen legacy
  surface; a domain test asserts the gate.
- Golden fixtures were regenerated deliberately after extending the render and
  header; causality, determinism, edge, and row-contract tests are separate.
