# AI transparency log — whole-project independent audit

- Date: 2026-12-21 (UTC)
- Tool: OpenCode AI coding agent (DeepSeek V4.1 Flash 1214, opencode-go provider)
- Work item: audit record `docs/audits/2026-12-21/whole-project-independent-audit.md`

## Intent and boundary

The human asked for the Audit Workflow over the whole project without looking at
old audit documents. The work was read-only against code, tests, issues, and
PRs. Only this transparency log and the audit document under
`docs/audits/2026-12-21/` were created; no code, test, configuration, issue, or
PR change was made, nothing was committed, and prior audit/assessment records
were not consulted as evidence. The audit document carries `Status: Draft` and
all findings are `Open`.

## Verification and evidence

- Inspected the worktree and branch state with `git status --short --branch`
  and `git worktree list`; the task worktree is
  `quant-rule--whole-project-audit` on `docs/whole-project-audit`, based on
  `main` at `74b64d8a`.
- Located and read the Audit Workflow (`docs/workflows/audit-workflow.md`) and
  the audit format/severity rules (`docs/audits/README.md`).
- Used read-only `rg`, `sed`, and `nl` inspection across the workspace crates,
  services, shell, browser client, contracts, docs, and migrations to trace the
  findings to current file/line references and exact code paths.
- No build, test suite, gate, Compose/Swarm run, database migration, or browser
  E2E test was executed. The audit document's verification sections are
  proposed closure checks, not recorded test results. Evidence is static source
  inspection with reproducible `file:line` references and the `rg` commands
  listed in the findings table/detail blocks.

## Learning

- The initial suspicion that the standalone strategy/portfolio stage was missing
  bracket support was checked further: the strategy stage refuses the
  compression-bracket engine, so the execution-stage `UnsupportedBracket` path
  is not an independently reachable supported-workflow gap and was not recorded
  as a finding.
- A suspected post-decision mark-delete gap in the simulation route was
  corrected during review: the route does not check `is_decided`, but the
  Postgres `delete_mark` transaction enforces `SimulationStatus::Decided` and
  returns `StoreError::Locked`; it was rejected as a finding.
- A suspected stale/dead `run_message` link shape was checked and rejected as a
  user-facing finding because the function is unused by the current
  notification/report paths (they use `run_result_message`).
- The audit separated the research-baseline model-identity persistence defect
  from the missing documented `MODEL-2026-12-15-01` seed because they have
  different root causes and remediation options, while noting their combined
  effect on the v12 strategy gate.
