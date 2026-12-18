# Coupled Research-Probe Execution — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Research
- Plan and AI log: `docs/execution-plans/2026-12-18/probe-coupled-execution.md`, `docs/ai-transparency-log/2026-12-18/probe-coupled-execution.md`

## 1. Intent

Execute a frozen research probe through the coupled model-tier pipeline path and record diagnostic-only evidence, restricted to `model_dev` with no confirmation access, no claim acceptance, and no production strategy selectability.

## 2. Scope

- Add `quantrule.probe-execution/v1` `ProbeExecutionResult` with diagnostic-only flags and API tests.
- Add `POST /research/governance/probes/{probe_id}/execute` in evidence service: load/verify frozen probe hash, require research-only/non-selectable, validate coupled config and matching candidate `model_id`, enforce the `model_dev` partition window, submit through the coupled pipeline run path, validate/append one diagnostic `coupled_probe_execution` experiment-ledger entry, and return the diagnostic result.
- Add tests for execution, idempotent replay, model mismatch rejection, confirmation-window rejection, and absence of evidence/validator/acceptance rows.
- Update governance/contract docs, changelog, and plan/AI log.

## 3. Verification

`cargo test -q -p quantrule-evidence-service --test governance`, `cargo test -q -p quantrule-api model_contract`, `cargo test -q -p quantrule-app --lib config::strategy`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| PE-01 | Probe API type | Diagnostic result validates and rejects acceptance/selectability flags | api model_contract test | Pass | 9 model_contract tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| PE-02 | Coupled execution and access audit | Execute creates model-tier run + diagnostic ledger entry; confirmation windows and model mismatch rejected; no acceptance rows | evidence governance tests | Pass | 3 governance probe tests passed (incl. access audit) | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| PE-03 | Production rejection | Strategy config rejects probe/unaccepted references | app strategy tests | Pass | 36 strategy tests + probe rejection test passed | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| PE-04 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full (335 web tests) | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
