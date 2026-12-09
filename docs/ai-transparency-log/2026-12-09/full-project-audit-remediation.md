# AI Transparency Log — Full-Project Audit Remediation Plan 2026-12-09

- Date: 2026-12-09 (UTC)
- Tool: OpenCode agent, DeepSeek V4.1 Flash 1017
- Work item: `docs/execution-plans/2026-12-09/full-project-audit-remediation.md`
- Audit: `AUDIT-2026-12-09-full-project`
- Intent: perform the Planner stage of the Audit Workflow — verify the nine
  findings against the baseline, write the remediation plan, and publish the
  audit findings as `Triaged`. No implementation.
- Boundary: read the code and records, run the governance checker, and write
  only the plan, this log, and the audit status/plan link. No fix issue, branch
  beyond the existing audit worktree, commit, pull request, or code change.

## What was done

- Re-read the nine findings against `2b878480`: the stage executor/worker
  cleanup paths, the release-audit and current-release checkers, the shell text
  and download paths, the model-bundle writer, the web source counts, and the
  `v1.9.6`/`v1.9.7` release/full-run records.
- Ran `qr-governance check --checker release-audit`, `--checker current-release`,
  `--checker file-size`, and `check --all`; all returned `governance check ok`,
  which is the evidence for the checker-scope findings.
- Wrote the plan with the finding → proposed issue → proposed PR → regression
  guard → verification traceability, the D1–D8 decisions, the V01–V14
  verification table, risks, and stop conditions.
- Moved the audit document from `Draft` to `Published`, moved the findings from
  `Open` to `Triaged`, and added the plan link.
- Did not create fix issues, branches, commits, or pull requests; the plan is
  `Proposed` and awaits human approval.

## What was not done

- No fix was implemented, no test was added for a fix, and no issue or PR was
  created.
- The published `v1.9.7` image pull, multi-host, and HA tiers remain
  `UNVERIFIED` from the audit; the plan does not claim them.
- The residual-risk decision for the three 2026-12-09 full-run Major findings is
  left to the human. The plan does not record a `Won't fix` or a `Verified`
  status on the human's behalf.

## Verification and evidence

- `qr-governance check --all` after the audit and plan edits: `governance check ok`.
- The audit document links the plan; the plan links the audit.
- The plan's observed column is `Pending` throughout because no fix exists yet.

## Learning

- The release-gate finding cannot be closed by a checker change alone: the
  published `v1.9.7` note would become red, so the record correction and the
  human decision are part of the same work item.
- The model-bundle finding's production reachability is limited to the model
  service's private staging path; the plan keeps that path manifest-last and
  treats the shared writer as the defect.
- No Quant Validator record is required: the proposed fixes change stage
  cleanup, shell reads, checker scope, record text, and artifact publication,
  not a model or strategy value. This is a plan assumption, not a validation.

## Approval

The human approved the plan on 2026-12-09. The plan is `Approved`; the audit
findings are `Planned`. D6 remains open: the human must decide whether the three
2026-12-09 full-run Major findings are `Verified` or carry a dated human
`Won't fix`. The release-gate and record-correction work items are blocked on
that decision; the other seven work items are not. No code was implemented in
this Planner pass.

## Execution — AUD-2026-12-09-01

- Added `StagedDirectory` in the stage executor; `StageFileContent::File` holds
  a shared guard and removes the private directory when the last file drops.
- The model executor creates the guard immediately after the directory, so a
  failed `get_file`, a digest mismatch, or an executor error removes it.
- Added a startup sweep in `quantrule-runtime::temp`, called by the backtest
  and model services for their temp prefixes (one-hour age bound; `now` is a
  parameter).
- Added tests: failed second artifact, dropped output, cancelled worker with a
  staged file, and the sweep's age/prefix/missing-root rules.
- Verification: `cargo test` for runtime/backtest-service/model-service passed;
  full `tools/gate.sh` passed with 4,016 passed, 0 failed, 53 ignored, 212
  suites, rustdoc, and `governance check ok`; `qr-governance check --all`
  passed after the `CHANGELOG.md` entry.
- Committed as `88a0dd14` on
  `fix/audit-2026-12-09-stage-staging`; merged as PR
  [#1593](https://github.com/quant-rule/quant-rule/pull/1593) (merge
  `caa90d7e`), with the records in PR
  [#1592](https://github.com/quant-rule/quant-rule/pull/1592). The finding is
  `Fixed`; independent verification is pending.
