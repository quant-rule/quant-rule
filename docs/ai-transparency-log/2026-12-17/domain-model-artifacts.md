# AI Transparency Log — Domain Model Artifacts

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `domain-model-artifacts`; no issue number assigned
- Record: `docs/execution-plans/2026-12-17/domain-model-artifacts.md`
- Branch: `feat/domain-model-artifacts`

## Intent and boundary

Extend closed domain artifact production from `trend`/`volatility` to 13
single-series candidate lines using existing registry readings and owned events.
`price-core`, accepted claims/baselines, and confirmation data remain
untouched; no new indicator or event is added.

## Verification

Observed 2026-12-17 in the worktree: `cargo test -p quantrule-model portfolio`
and `cargo test -p quantrule-app artifact::model_bundle` passed. The full gate
and governance check are run before merge and recorded in the PR table. No
outcome or evidence claim is made.

## Learning and rejected suggestions

- Adding progression/session columns to the legacy `readings.csv` would change
  the frozen `price-core` artifact bytes; the implementation keeps a separate
  domain-only column extension and tests the legacy header stays unchanged.
- `liquidity` has no active registry indicator and `cross-asset` requires panel
  inputs absent from the single-series run; both were left planned instead of
  publishing fabricated or partial artifacts.
