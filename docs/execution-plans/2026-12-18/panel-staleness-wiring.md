# Panel Staleness Wiring — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-18/panel-staleness-wiring.md`, `docs/ai-transparency-log/2026-12-18/panel-staleness-wiring.md`

## 1. Intent

Connect the bounded panel as-of staleness policy to the model-spec v2 contract, compute and publish actual per-observation staleness in `PanelReadings`/`panel.csv`, and record the declared bound in provenance and bundle metadata without changing the default zero behavior.

## 2. Scope

- Add `panel_max_staleness_secs` to `ModelSpecV2`, validate a non-zero bound requires a declared panel, and pass it into `PanelConfig` in `SpecRun::compute`.
- Parse `panel.max_staleness_secs` in the v2 spec parser.
- Publish per-instrument `staleness_secs` in `PanelReadings` and `panel.csv`; record the bound/policy in provenance and canonical bundle input.
- Update documentation/changelog and add tests for validation, parser, run wiring, and staleness output.

## 3. Verification

`cargo test -q -p quantrule-model --lib spec::v2`, `cargo test -q -p quantrule-model --lib panel`, `cargo test -q -p quantrule-app --lib config::spec::v2`, `cargo test -q -p quantrule-app --lib artifact::model_bundle`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| PW-01 | Staleness wiring | Non-zero bound parsed, validated, and used; staleness published in readings/CSV/provenance | model/app tests | Pass | 18 spec v2, 30 panel, 10 parser, 31 model_bundle tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| PW-02 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
