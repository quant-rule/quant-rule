# Frozen Probe Evaluation Route — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `everything one by one until all is done`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Research
- Plan and AI log: `docs/execution-plans/2026-12-17/probe-evaluation-route.md`, `docs/ai-transparency-log/2026-12-17/probe-evaluation-route.md`

## 1. Intent

Expose the frozen research probe through the evidence service so a stored, hash-verified probe can be evaluated on a synthetic/designated fixture over HTTP, returning a diagnostic result that never creates claim acceptance or production strategy eligibility.

## 2. Scope

- Add `POST /research/governance/probes/{probe_id}/evaluate` accepting `{ "observations": [..] }`.
- Load the frozen probe in the caller profile, verify/decode it as `ResearchProbe`, run `evaluate_fixture`, and return `ProbeResult` with both acceptance and strategy-eligibility flags false.
- Return 404 for unknown probes and 400 for empty/invalid fixture observations; derive serde support for `ProbeResult`.
- Add route tests for valid and empty fixtures.

## 3. Verification

`cargo test -q -p quantrule-evidence-service --test governance`, `cargo test -q -p quantrule-research -p quantrule-api`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|
| PE-01 | Evaluate route | Valid frozen probe fixture returns diagnostic result with no acceptance/selectability | `cargo test -q -p quantrule-evidence-service --test governance` | Pass | 4 passed | Pass | Sequential same-agent verifier | 2026-12-17 | Not independent |
| PE-02 | Rejection | Empty fixture and unknown probe return errors | same tests | Pass | 4 passed | Pass | Sequential same-agent verifier | 2026-12-17 | |
| PE-03 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent, not independent |
