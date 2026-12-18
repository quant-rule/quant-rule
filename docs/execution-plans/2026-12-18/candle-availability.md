# Per-Series Candle Availability — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-18/candle-availability.md`, `docs/ai-transparency-log/2026-12-18/candle-availability.md`

## 1. Intent

Extend WP1 metadata propagation to every `TimeframeSeries` and expose explicit per-candle availability timestamps derived from each series timeframe and the declared open/close timestamp convention.

## 2. Scope

- Attach cloned canonical metadata to all timeframe series when attached to `TimeframeSet`.
- Add `TimeframeSeries::candle_available_at` and `TimeframeSet::candle_available_at`; add a test for M1/H1 availability differences.
- Update canonical OHLCV documentation and changelog.

## 3. Verification

`cargo test -q -p quantrule-data`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| CA-01 | Series availability | Each timeframe series exposes explicit candle available_at using its own interval and convention | `cargo test -q -p quantrule-data` | Pass | 144 tests + 2 doctests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| CA-02 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
