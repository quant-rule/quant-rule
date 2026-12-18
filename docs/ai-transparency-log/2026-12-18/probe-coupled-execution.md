# AI Transparency Log — Coupled Research-Probe Execution

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `probe-coupled-execution`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-18/probe-coupled-execution.md`
- Branch: `feat/wp4-probe-execution`

## Intent and boundary

Execute frozen research probes through the real coupled model-tier pipeline path as diagnostic-only evidence, without confirmation/validation data access, claim acceptance, baseline acceptance, or production strategy eligibility.

## Implemented

- Added `ProbeExecutionResult` (`quantrule.probe-execution/v1`) with diagnostic-only invariants and contract tests.
- Added `/research/governance/probes/{probe_id}/execute` to verify the frozen probe hash, require a coupled config with matching candidate model, restrict the data window to `model_dev`, submit the normal coupled pipeline run, append a diagnostic `coupled_probe_execution` experiment-ledger entry, and return diagnostic-only flags.
- Added tests for successful execution/replay, model mismatch, confirmation-window rejection, no evidence/validator/acceptance rows, and preserved production probe rejection tests; updated docs/changelog.

## Verification

Observed 2026-12-18: targeted API, evidence governance, and strategy tests passed. `tools/gate.sh` passed full (workspace tests, clippy, rustdoc, governance, 335 browser tests).
