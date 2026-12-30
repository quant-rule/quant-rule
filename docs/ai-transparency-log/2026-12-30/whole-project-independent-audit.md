# AI transparency log — whole-project independent audit 2026-12-30

- Date: 2026-12-30 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214) with read-only shell and file inspection tools
- Work item: whole-project independent audit (Audit Workflow stage 1), baseline `main` at `e1040655`
- Audit document: [`docs/audits/2026-12-30/whole-project-independent-audit.md`](../../audits/2026-12-30/whole-project-independent-audit.md)

## Intent and boundary

The intent was to run a new, read-only audit across the whole repository: README, living
documentation, contracts, registry, tests, Rust and browser code, tooling, and workflow gates. The
boundary was the Audit Agent role: no code, test, issue, PR, branch cleanup, or configuration
change was made; only this audit record and its transparency log were created in the task worktree.
The prior audit documents under `docs/audits/` were not read, as requested.

## Verification and evidence

- Ran `tools/gate.sh` in the audit worktree with its isolated target directory: exit 0,
  `gate passed: full`, 5,296 Rust tests passed, 0 failed, 70 ignored; governance check ok;
  `svelte-check` 0 errors/0 warnings; Bun 394 passed; Vite build succeeded; tooling checks ok.
- Cross-checked `contracts/client-surface.json` counts (111 commands, 161 views, 51 errors) and
  registry counts (88 indicators, 187 active events, 464 validation claims, 166 parameters).
- Inspected the cited model-event code, registry formulas, evolving/historical model contract
  documents, gateway auth/proxy source, and operator scripts. The symlink behavior of
  `tools/token.sh --out` was reproduced in `/tmp/opencode` with a disposable symlink and target;
  the target was overwritten with a token and changed to mode 600, and the temporary directory was
  removed after observation.
- At the audit stage no finding was marked `Fixed` or `Verified`; all six findings were `Open` in
  the initial audit document. The later remediation, model validation, and current finding status
  are recorded in the remediation AI log and the audit document.
- Limitations: the full gate does not run the opt-in composed/HA/live-browser/Mailpit tiers, and
  the 70 ignored database-backed tests require a disposable Postgres URL that was not configured.
  No claim is made that those tiers passed.

## Learning, rejected and corrected suggestions

- The initial scan found no failing workspace checks; the findings came from reading contract and
  implementation boundary conditions rather than from test failures.
- A candidate finding about the high-activity rejection's reference value was not included because
  the current registry and model contract do not define that event's reference value; it remains a
  hypothesis for the Planner, not a confirmed defect.
- A candidate finding about a stale migration inventory was checked against the current README and
  migrations directory and discarded because the current tree already lists migrations 0043-0047.
- The `level.vwap_cross` and sign-change findings were cross-checked against the shared strict
  crossing helpers and the already-correct MACD slope-flip implementation before being recorded.
