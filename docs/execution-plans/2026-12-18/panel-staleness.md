# Panel As-Of Staleness Bound — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-18/panel-staleness.md`, `docs/ai-transparency-log/2026-12-18/panel-staleness.md`

## 1. Intent

Add the WP1 non-zero staleness policy to the model panel alignment: `PanelConfig.max_staleness_secs` defaults to zero (exact common timestamps) and supports an explicit as-of bound where each panel timestamp resolves the latest observation at or before it within the bound; beyond the bound the observation is unavailable and never forward-filled.

## 2. Scope

- Add `max_staleness_secs` to `PanelConfig` and resolve per-instrument bar indices against panel timestamps using exact match for zero and bounded as-of lookup for non-zero.
- Keep union panel timestamps only for non-zero staleness, preserving exact-intersection behavior and golden output for default zero.
- Add a test proving inclusion within bound, rejection beyond bound, and no fabricated stale reading.

## 3. Verification

`cargo test -q -p quantrule-model --lib panel`, `cargo test -q -p quantrule-model`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| PS-01 | Staleness bound | As-of observation used within bound, rejected beyond, default exact behavior unchanged | `cargo test -q -p quantrule-model --lib panel` | Pass | staleness test passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| PS-02 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
