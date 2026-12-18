# Wave-Two Oscillator Warm-Up and Session Extension — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `foix everything` (WP5 implementation blockers)
- Claim type: Behaviour Claim
- Workflow: Model Change + Execution Plan
- Plan and AI log: `docs/execution-plans/2026-12-18/wave-two-warmup-and-session-event.md`, `docs/ai-transparency-log/2026-12-18/wave-two-warmup-and-session-event.md`

## 1. Intent

Unblock the remaining 140 premise cells by fixing two implementation defects found while generating domain artifacts for the model portfolio: the shared extended EMA helper did not seed after leading null warm-up values, leaving `stochastic_d`, `tsi`, and `force_index` null for every real series (and suppressing their events), and the scoped session event path dropped the registered signal event `signal.opening_range_extension`.

## 2. Scope

Included:

1. Fix `ema_series` in `crates/quantrule-model/src/readings/extended/oscillators.rs` to seed at the first window of `period` consecutive available values, then propagate; keep null when no full window exists. Apply the `price-core` wave gate through a shared pipeline helper so the model-service and spec adapter paths keep the frozen legacy bytes.
2. Add focused tests proving `stochastic_d`, `tsi`, and `force_index` become available after warm-up, remain causal and deterministic, and handle empty/short inputs.
3. Include `signal.opening_range_extension` in the scoped session event filter and `owns_opening_range` scope check in `crates/quantrule-model/src/timeframe/scoped.rs`.
4. Add a scoped-artifact test that `session` publishes `signal.opening_range_extension` and does not alter other session outputs.
5. Refresh the affected golden fixtures (`extended_domain_readings_golden.csv`, `extended_events_golden.csv`) deliberately and record the reason.
6. Update `docs/model/2026-12-17/model-constructs.md` availability notes for the affected oscillators, `CHANGELOG.md`, and the AI transparency log.

Excluded:

- No formula, parameter, threshold, or event-definition change; `model:price-core@2026-12-13` disables the wave-one/wave-two extension gate and stays byte-identical.
- No claim acceptance, baseline change, or confirmation data access.

## 3. Decisions and assumptions

- Leading nulls are warm-up, not missing data. The EMA seed is the mean of the first `period` consecutive available values; a later null still stops propagation for that series (existing behavior) to avoid inventing values across a missing region.
- The scoped session filter publishes the registered signal event `signal.opening_range_extension` alongside the existing breakout/fade events; diagnostic/spec-only session events remain filtered as before.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| WO-01 | Oscillator warm-up | `stochastic_d`, `tsi`, and `force_index` seed after warm-up and are causal/deterministic | `cargo test -q -p quantrule-model per_row_extended_indicators` and new unit tests | Tests pass; nonzero values | 3 oscillator lib tests pass; 67 row-contract tests pass; `stochastic_d` 245, `tsi` 223, `force_index` 247 non-null fixture rows; model-service price-core oracle unchanged | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| WO-02 | Session extension | Scoped `session` artifact emits `signal.opening_range_extension`; other session outputs unchanged | `cargo test -q -p quantrule-model` and artifact check | Event present | `session_scope_events` passed; scoped session event batch contains code 178 and only opening-range events | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| WO-03 | Fixtures/docs | Golden fixtures refreshed deliberately; docs/changelog updated | diff review; `qr-governance check --all` | Only expected columns/events change | Fixtures refreshed for three oscillator columns and extended event rows; verification matrices regenerated; governance check ok | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| WO-04 | Full gate | Workspace gate and governance pass | `cargo fmt --all -- --check`, `tools/gate.sh` | All pass | `cargo fmt --all -- --check` passed; `governance check ok`; `tools/gate.sh` passed full; web 335 passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
