# <Plan Title>

- Status: Proposed | Approved | In Progress | In Review | Verified | Superseded
- Date: <YYYY-MM-DD> (UTC)
- Issue: <#issue>
- Claim type: Problem Claim | Behaviour Claim | Outcome Claim | ADR (Architecture Decision)
- Owner: <role>
- Workflow: [Execution Plan](../execution-plan.md)

## Intent

## Current state

## Scope

Included:

Excluded:

## Claim, evidence, and limit

- Claim:
- Evidence:
- Limit:

## Abuse cases and security acceptance

- Abuse cases:
- Security acceptance criteria / denied-path tests:

## Assumptions and uncertainty

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 |  |  |  |

## Acceptance criteria

- [ ] 

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| 1 |  |  |  |  |  |  |

## Verification

| Check | Command | Expected |
|---|---|---|
|  |  |  |

## Risk control matrix

| Risk | Control | Effort | Residual risk | Owner | Review point |
|---|---|---|---|---|---|
|  |  |  |  |  |  |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
|  |  |  |

## Review and decision

- Review point:
- Decision: approve | revise | narrow | seek context
- Owner:
- Essential vs accidental complexity: <essential domain complexity; accidental cost removed or recorded as a limit>

## Stop conditions

- 

## Verification table

At approval, fill `ID`, `Plan item`, `Acceptance criterion`, `Evidence /
command`, and `Expected`. The implementer fills `Observed`; the reviewer fills
`Status`, `Reviewer`, and `Date`. One row covers each work-breakdown phase,
acceptance criterion, and closure step.

Run the workspace gate with `tools/gate.sh`; it uses a target directory inside
the worktree. Do not share a Cargo target directory across worktrees; a cached
test binary can carry another worktree's absolute paths and fail a correct tree.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Phase 1 / <artifact> | <criterion> | `<command>` | <expected> |  |  |  |  |  |
| V2 | Closure / worktree and branch cleanup | Worktree and branches removed; the `Done` board item remains | `qr-governance worktree check <worktree>` | check passes; board item present |  |  |  |  |  |

## Related documents

- [`docs/workflows/execution-plan.md`](../execution-plan.md)
- [`AGENTS.md`](../../../AGENTS.md)
