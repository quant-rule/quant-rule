# AI-Assisted and Agentic Development

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`../ai-transparency-log/`](../ai-transparency-log/), [`../workflows/execution-plan.md`](../workflows/execution-plan.md), [`../../AGENTS.md`](../../AGENTS.md)
- Claim type: Behaviour Claim

## 1. Choose the approach by uncertainty and consequence

| Approach | Use when | Human control |
|---|---|---|
| Assistance | explain/suggest/edit one bounded task | human directs every step and reviews diff |
| Vibe coding | disposable exploration/prototype | inspect, test and own before reuse; never treat as product |
| Spec-driven | agreed behavior/constraints | write behavior and acceptance evidence before code |
| Agentic | bounded tools/actions with clear verification | permitted tools, worktree scope, independent checks, human merge/release gate |

AI-DLC (inception -> construction -> operations -> observation -> adaptation)
does not remove human judgment or the review/approval gates. Record where AI
helped and what the human accepted, corrected or rejected in
`docs/ai-transparency-log/` using
[`../workflows/templates/ai-transparency-log.md`](../workflows/templates/ai-transparency-log.md);
new logs are checked prospectively for the task contract, permissions, oracle,
rejected/corrected output and limits.

## 2. Task contract

Every agent task states:

- **Outcome:** what user/operator can do or what evidence is produced.
- **Context:** relevant files, contracts, plan/issue, approved limits.
- **Boundary:** what may and may not change (for QuantRule: no signal-path
  changes, no new dependency/schema/command unless approved).
- **Evidence:** checks, oracle, stop condition, and expected observed result.

An oracle is an independent rule/contract/golden fixture; agreement with
another model is not independent evidence. AI-generated code and tests must not
share the same wrong rule.

## 3. Permissions and environment

Permissions are separate from prompts: scope the agent to a task worktree,
allow local reads/builds/tests, deny secrets/credentials, package installs
without approval, deployment, external services and destructive Git operations.
Never place secrets or private data in prompts or logs. MCP/tool reach expands
the attack surface: log tools used, use least privilege, and review the diff.
No autonomous agent may accept a baseline, approve residual risk, merge without
authorization, create a release/tag, or bypass a red gate.

## 4. Build, review, repair and stop

Use one increment, one check, one decision: clarify before coding; plan small;
implement the smallest working slice; inspect the diff and actual command output;
never trust a "done" claim. Repair closure: reproduce exact input -> inspect the
narrow diff -> recheck the failing and earlier checks -> decide accept with
limits or stop. Never change the expected result to get green.

Record scope, actions, verification evidence, limitations, corrections and
learning in the AI transparency log. Track clarification/generation/review/
repair time and rejected output where material; code volume is not a measure of
success. A local prototype is not a shared product: no cross-profile/tenant
claim, durable guarantee or production claim without the full implementation
and evidence.

## 5. Security and accountability

AI risks are explicit: **author** (plausible insecure code/misplaced
confidence), **supplier** (invented packages/slopsquatting), **agent**
(over-permissioned actions), and **channel** (data out/instructions in,
prompt injection/excessive agency). Rules: least privilege, human review,
verify package names/lockfiles, no secrets in prompts, independent tests, and
explicit security acceptance criteria for agent-touched boundaries. The human
remains accountable for every submitted claim and must be able to explain it.
