# Opening-Range Model Promotion — AI Transparency Log

- Date: 2026-12-13 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/execution-plans/2026-12-13/opening-range-model.md`
- Claim type: Behaviour Claim

## Intent and boundary

The human approved promoting the existing London opening-range breakout and
fade from spec-only diagnostics to coupled `signal` events, and directed the
implementation to proceed. The agent inspected the model, spec, timeframe,
strategy-boundary, registry, and config paths, wrote the execution plan, and
implemented the coupled computation, registry role/claim changes, identity
update, tests, and documentation.

The change does not add an indicator formula, event code, or source. It does not
claim an edge, change a strategy, or alter execution or portfolio behavior.
`level.opening_range_break` (143) was initially in scope and was narrowed out
during implementation because its coupled row fixture is absent; the plan records
the reduction.

## Verification and evidence

- `cargo test -p quantrule-model` passed after the coupled session test and the
  retention/hardening count updates.
- `cargo test -p quantrule-app` passed after the example-config identity update.
- `cargo test -p quantrule-backtest` passed after adding the strategy-boundary
  test for 133/134 versus the diagnostic 144.
- `qr-governance check --checker registry`, `--checker validation`, and
  `--checker verification` passed after regenerating `indicators.md`.
- `tools/gate.sh` passed with `gate passed: full`.
- A local exploratory model cell on the new code found no robust opening-range
  edge: the 2018 Q1 fade short at 24h netted +1.61% on 15m and +1.71% on 1h, but
  the 2019 Q2 fade short netted -1.80% and -2.25%; the breakout long was positive
  in Q2 only as market beta (negative edge against the direction baseline). No
  edge claim is made.

## Learning

- The spec path already computes the session batch; putting promoted events only
  in `all_events` avoids a duplicate spec batch.
- The opening-range level break (143) has no positive coupled row fixture, so
  promoting it would weaken the evidence chain. Narrowing to the two signal
  events is the honest scope.
- The model identity is referenced broadly in tests and docs. The implementation
  updates the current config examples and current model/architecture docs, while
  historical test fixtures keep their old label; a future cleanup can normalize
  those fixtures deliberately.
