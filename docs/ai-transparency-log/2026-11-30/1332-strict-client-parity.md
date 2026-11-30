# AI Transparency Log — 1332 Strict Client Parity Plan

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1332 and sub-issues #1333–#1343
- Plan: [`docs/execution-plans/2026-11-30/1332-strict-client-parity.md`](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

The agent reviewed the shell/browser contract and found that existing parity is command-name and test-id parity only. It proposed a strict bidirectional contract, five new commands, GUI option/output/addressability work, and cross-client journeys. The human approved the plan and full implementation on 2026-11-30.

The agent does not claim a model, strategy, edge, or profitability result. No model or strategy behavior is changed. The work is limited to the approved client, command, documentation, and verification scope.

## Verification and evidence

- Baseline: `main` at `56bd3ff9b6392518f1ee7c4b027b33dd33f16809`; working tree clean at plan approval.
- Baseline evidence: 62 commands in the shell help and browser capability table; 61/62 count drift in current docs.
- Planned evidence: client-surface checker, shell/browser tests, full gate, web checks, e2e, composed tier.
- Observed results are recorded in the plan verification table as work proceeds. No unrun check is recorded as a pass.

## Learning

- The existing test proves a control test id exists, not that the control invokes the command; this is the central parity weakness.
- The browser has server capabilities with no shell command: version, operations, series, mark deletion, stored check.
- The shell has options and fields the GUI omits; filters and optional fields are the largest recurring classes.
- A bidirectional surface contract with a waiver ratchet is needed to stop the same drift returning.
