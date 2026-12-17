# Claim Decision Bridge — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `continue until all is done and no action remains`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Research
- Plan and AI log: `docs/execution-plans/2026-12-17/claim-decision-bridge.md`, `docs/ai-transparency-log/2026-12-17/claim-decision-bridge.md`

## 1. Intent

Provide the deterministic acceptance-to-registry bridge between an immutable governance decision and the claim history that strategy compilation reads. The command never edits a claim definition or hash and validates every transition with the existing fail-closed claim registry parser.

## 2. Scope

- Add `qr-governance improvement claim-decision --claim-id <id> --event <event> --date <date> --actor <actor> --predictive-status <status> [--trust-grade <A-E>] [--acceptance-status <status>] [--note <text>] [--evidence-id <id>] [--validator-id <id>] --registry <path> --write`.
- Append only immutable history events with matching `definition_sha256` and sequence numbers; reject invalid transitions and accepted claims without A/B pass evidence.
- Document the bridge and tool usage; add positive and negative tests against a temporary registry fixture.

## 3. Verification

`cargo test -q -p quantrule-governance --lib claim_decision`, `cargo run -q -p quantrule-governance -- check --all`, `tools/gate.sh`.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| CD-01 | CLI bridge | Valid accepted decision appends history and makes claim eligible without changing definition | `cargo test -q -p quantrule-governance --lib claim_decision` | Pass | 2 passed | Pass | Sequential same-agent verifier | 2026-12-17 | Not independent |
| CD-02 | Fail-closed validation | Invalid acceptance without pass/A-B grade is rejected and file unchanged | same test | Pass | 2 passed | Pass | Sequential same-agent verifier | 2026-12-17 | |
| CD-03 | Full gate | Workspace checks pass | `tools/gate.sh` | Pass | `tools/gate.sh` passed full (workspace tests, fmt, clippy, rustdoc, governance, web 335, vite build) | Pass | Sequential same-agent verifier | 2026-12-17 | Sequential same-agent, not independent |
