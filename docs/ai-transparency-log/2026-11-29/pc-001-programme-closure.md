# AI Transparency Log — PC-001 Programme Closure

- Date: 2026-11-29 (UTC)
- Tool: OpenCode, model DeepSeek V4.1 Flash 1017
- Work item: PC-001, programme closure at v1.6.3
- Plan: [`pc-001-programme-closure.md`](../../execution-plans/2026-11-29/pc-001-programme-closure.md)
- Claim type: ADR (Architecture Decision)

## Intent and boundary

The human asked to close the programme at the v1.6.2 boundary: research-only,
unsigned image, `Simulated HA`, 48-hour soak, single-host client, no Real HA, no
second machine, no 72-hour soak, no v3 rolling update, and no HTTP mTLS. The
agent was asked to check the board and the documentation, remove the pending
claims, and prepare a v1.6.3 tag.

The agent proposed and the human approved: annotate dated historical records
rather than rewriting them; make the unsigned release path supported; delete the
Real HA operator gate; add governance checks; and record the v3 profile as a
lab/reference profile because its descriptors still use fixture digests.

## Verification and evidence

- Board: project #1, 1,268 items, all `Done`; zero open issues and zero open
  pull requests. `Item type` was empty on all 1,268 items at inspection time.
- Repository: clean `main` at `680640c2`; `v1.6.2` latest at inspection time.
- Documentation and code references were enumerated with `rg`; the plan records
  the affected living documents, matrices, checkers, scripts, and workflow.
- Test commands and observed results are recorded in the plan's verification
  table. No result is claimed before it is run.

## Learning and corrections

- The agent initially proposed no new tag. The human overrode that decision and
  requested `v1.6.3`; the plan was updated.
- The agent rejected rewriting dated release notes because the project's
  recordkeeping and release rules make published history immutable and require
  honest evidence boundaries.
- The agent found that the v3 reference descriptors still use fixture digests;
  the accepted boundary therefore treats v3 as a lab/reference profile, not a
  production deployment.
- A one-off Python interpreter invocation was used to reformat one JSON record
  and a no-op probe. It created no `.py` file and is not part of the repository,
  but it is outside the no-Python convention and was not repeated.
