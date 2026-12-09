# AI Transparency Log — Stage Staging Cleanup 2026-12-09

- Date: 2026-12-09 (UTC)
- Tool: OpenCode agent, DeepSeek V4.1 Flash 1017
- Work item: `AUD-2026-12-09-01`; plan
  `docs/execution-plans/2026-12-09/full-project-audit-remediation.md`
- Intent: remove the model-stage private staging directory on failure,
  cancellation, and lease loss, and sweep stale directories at service
  startup.
- Boundary: implementation in the backtest service, model service, and runtime;
  no model, strategy, execution, or portfolio value changes.

## What was done

- Added a shared `StagedDirectory` guard to `StageFileContent::File`; the last
  dropped file removes the private directory.
- The model executor creates the guard immediately after the directory, so a
  failed `get_file`, a digest mismatch, or an executor error removes it.
- Added `quantrule_runtime::temp::sweep_stale_directories` and startup calls in
  the backtest and model services.
- Added regression tests for a failed second artifact, a dropped output, a
  cancelled worker with a staged file, and the sweep's age/prefix/missing-root
  rules; added the `CHANGELOG.md` entry.
- Ran the full gate and the governance check.

## What was not done

- No model, strategy, execution, or portfolio behavior change; no Quant
  Validator record is required.
- No merge, release, or published-record change in this work item.
- The staged-directory sweep is age-bounded at one hour; a directory from a
  process killed within the last hour remains until the next startup after the
  bound. The guard covers every ordinary exit.

## Verification and evidence

- `tools/gate.sh`: `gate passed: full`; 4,016 passed, 0 failed, 53 ignored,
  212 suites; rustdoc and `governance check ok`.
- `qr-governance check --all` after the changelog entry: `governance check ok`.
- Tests: `a_failed_download_leaves_no_staging_directory`,
  `dropping_the_output_removes_the_staging_directory`,
  `a_cancelled_stage_removes_its_staged_files`, and the three `temp` tests.

## Learning

- The cleanup guard must live at the point the directory is created, not in
  the publishing function; the worker can return before publishing on a
  cancellation or a lost lease.
- A process kill cannot run `Drop`; the startup sweep is the second line of
  defence, and its age bound must stay above the 900-second compute deadline.
