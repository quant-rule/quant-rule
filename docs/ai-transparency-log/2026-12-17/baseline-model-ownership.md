# AI Transparency Log — Baseline Model Ownership

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `baseline-model-ownership`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/baseline-model-ownership.md`
- Branch: `feat/baseline-model-owner`

## Intent and boundary

Give accepted baseline records an explicit optional model identity and enforce exact model-to-baseline ownership in strategy v12 selection/stage submission. No claim or baseline was accepted; legacy baseline records remain valid with a null model identity; no confirmation data was accessed.

## Implemented

- Added optional `model_version` to `BaselineRecord`, store validation, memory/postgres persistence, and migration `0038_baseline_model_version.sql` plus migration-ledger checksum.
- Selection and multi-model strategy stage submission now reject a baseline whose recorded model identity differs from the selected model (`model-baseline-mismatch`).
- Updated test fixtures with exact model identities and added mismatch regression coverage; updated model-portfolio contract documentation.

## Verification

Observed 2026-12-17: 120 evidence lib tests, 26 targeted evidence route tests, 5 migration-contract tests, and `tools/gate.sh` passed.
