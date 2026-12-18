# Relationship Evidence Dependence Scope — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APORVED CONTINUE`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Research
- Plan and AI log: `docs/execution-plans/2026-12-18/relationship-evidence-scope.md`, `docs/ai-transparency-log/2026-12-18/relationship-evidence-scope.md`

## 1. Intent

Close the empty empirical relationship field structurally without fabricating evidence: every claim relationship now records an explicit structured `evidence_dependence` scope, either a future evidence link or a truthful `pending:no-accepted-evidence-recorded:<claim_id>` marker until research evidence exists. The checker requires every relationship to carry a scoped evidence entry.

## 2. Scope

- Populate `evidence_dependence` for all 300 claim relationship records with explicit pending evidence scopes.
- Extend `model-contracts` checker to reject empty or unscoped `evidence_dependence` entries.
- Update claim-contract documentation and changelog.

## 3. Verification

`cargo test -q -p quantrule-governance --lib model_contracts`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| RE-01 | Relationship scope | All 300 relationship records carry explicit scoped evidence_dependence | registry audit; `qr-governance check --all` | Pass | 300 updated; governance check ok | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| RE-02 | Checker enforcement | Empty/unscoped evidence_dependence rejected | governance model_contracts test; check --all | Pass | 1 model_contracts test passed | Pass | Sequential same-agent verifier | 2026-12-18 | |
| RE-03 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
