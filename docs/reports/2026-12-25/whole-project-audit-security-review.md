# Security Review — Whole-Project Audit Remediation 2026-12-25

- Date: 2026-12-25 (UTC)
- Tool: OpenCode agent, sequential Security and Privacy Reviewer pass (not an independent reviewer)
- Audit: [whole-project-audit.md](../../audits/2026-12-25/whole-project-audit.md)
- Plan: [whole-project-audit-remediation.md](../../execution-plans/2026-12-25/whole-project-audit-remediation.md)
- Boundary: read-only review of the retention, resource-bound, and temporary-workspace fixes in WP-05; no security trade-off was approved by this pass.

## Scope

- AUD-2026-12-25-14 — research sequence allocation before validation/rerun detection.
- AUD-2026-12-25-15 — object-deletion sweep race against a concurrent new blob owner.
- AUD-2026-12-25-39 — predictable/unswept backtest worker temporary workspaces.
- AUD-2026-12-25-40 — unbounded signal artifact read/registration memory exposure.

## Review findings

| Finding | Check | Result |
|---|---|---|
| AUD-14 | Sequence is allocated only after manifest validation and rerun lookup; the placeholder manifest uses a non-persisted ID; duplicate/malformed creates leave the sequence untouched. | Fixed; 99 malformed + 99 duplicate regression test passes. |
| AUD-15 | Per-object locks are acquired in deterministic sorted order for both sweeps and run/stage computed commits; the sweep rechecks ownership under the lock before deleting; missing run blobs fail closed instead of recording an artifact set; Postgres uses advisory locks and memory uses mutex guards. | Fixed in code and fast tests; the Postgres concurrency case is compiled as an opt-in test and requires a disposable database. Residual risk: compose-tier verification pending. |
| AUD-39 | Worker workspaces use randomized owner-only (`0700`) private directories with bounded collision retry; startup sweeps stale `quantrule-worker-*` directories older than one hour while preserving live ones. | Fixed; privacy/mode/sweep tests pass. |
| AUD-40 | Signal artifact paths enforce one explicit finite cap of 512 MiB (>64 MiB signal allowance), validate declared size before metadata registration, stream-hash without full-object reads, stage bounded responses to private temporary files, and refuse oversized strategy output before write. | Fixed; oversized metadata/object/streaming tests pass. Residual risk: the finite cap is a policy value recorded in code; a deployment needing larger signals must make a deliberate reviewed change. |

## Other security-relevant checks

- No new dependencies, no `unsafe`, and no client paths or credentials were added by this remediation.
- `cargo clippy --workspace --all-targets -- -D warnings`, workspace tests, and governance client/contract checks passed.
- Historical audit findings, released sections, and baseline records were not rewritten.

## Verdict

**Pass with noted residual risk** for the scoped WP-05 resource/retention fixes; Postgres-only concurrency verification remains opt-in for the composed tier.
