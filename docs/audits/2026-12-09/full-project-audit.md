# Full-Project Audit — 2026-12-09

- Date: 2026-12-09 (UTC)
- Audit ID: `AUDIT-2026-12-09-full-project`
- Status: Published; findings Planned (01 Fixed); remediation plan In Progress
- Baseline: `2b878480` (`main`, clean; release `v1.9.7`)
- Scope: the whole repository at the baseline — engines, application, services,
  clients, governance, tests, deployment files, and living documentation
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md)
- Plan: [`full-project-audit-remediation.md`](../../execution-plans/2026-12-09/full-project-audit-remediation.md)
- Auditor: Audit Agent (read-only pass; one sequential AI agent, not an
  independent human review)
- Claim type: Behaviour Claim; no model, strategy, or edge claim

## 1. Method

The audit read the baseline tree and the contracts it claims to implement. It
did not modify code, tests, issues, or pull requests. Prior audit documents were
read as history for orientation only; every finding below was reproduced from
the baseline code, the baseline document, or a command run in this tree. The
one recorded measurement taken from the 2026-12-09 full-run audit — the 470 MB
full-year `events.csv` — is identified in the finding that uses it. Docker was
available, so the running `v1.9.7` Compose stack was used for the composed tier;
the stack was not rebuilt or redeployed.

Verification actually executed:

| Check | Observed |
|---|---|
| `git rev-parse HEAD` | `2b87848065fb87a925062b43fd5b28baf576676e` (merged #1590, `v1.9.7`) |
| `git status --short --branch` | baseline `main` clean (`## main...origin/main`); the audit worktree contains only the two new documents |
| `tools/gate.sh` (full) | `gate passed: full`; 212 suites, 4,010 passed, 0 failed, 53 ignored; rustdoc and `governance check ok` |
| `cargo fmt` / `cargo clippy --all-targets` (inside the gate) | clean; no warnings |
| `bun install --frozen-lockfile` (`apps/web`) | 54 packages installed; lockfile unchanged |
| `bun run check` (`apps/web`) | 0 errors, 0 warnings |
| `bun test` (`apps/web`) | 301 passed, 0 failed (46 files) |
| `bun run build` (`apps/web`) | built; one 869 kB JS chunk warning |
| `bun run e2e` (`apps/web`) | 167 passed, 1 skipped (`accounts-live`, needs a live accounts stack) |
| `qr-governance check --checker release-audit` | `governance check ok`, exit 0 — see AUD-2026-12-09-02 |
| `qr-governance check --checker current-release` | `governance check ok`, exit 0 — see AUD-2026-12-09-04 |
| `qr-governance check --checker file-size` | `governance check ok`, exit 0 — see AUD-2026-12-09-06 |
| `wc -l apps/web/src/lib/SimulationChart.svelte apps/web/e2e/simulation-screens.e2e.ts` | 1183, 1071 |
| `docker ps` | ten `v1.9.7` containers healthy (seven services plus Postgres, RabbitMQ, MinIO) |
| `tools/test_tiers.sh composed` | `composed: gateway healthy, product 1.9.7, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified`; 17 Postgres targets passed against a disposable database; quorum message/DLQ test passed |

The audit inspected these high-risk seams in addition to the automated checks:
the stage worker and its staged-file ownership; the model-bundle writer and
publication order; the shell artifact download, retry, and text-body paths; the
gateway profile/proxy boundary; the governance checkers for audit, release, and
current-version records; and the release, full-run, and workflow records for
`v1.9.7`.

## 2. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-09-01 | Major | backtest / stage | The model stage creates a multi-gigabyte staging directory but removes it only on the `publish_artifact` path; an executor failure, a mid-download failure, a cancellation, or a lost lease leaves the directory behind | `crates/quantrule-backtest-service/src/stage/model.rs:156-189`; `stage/worker.rs:176-189,333-347`; `stage/executor.rs:41-62`; no `Drop` on `StageFile`/`StageOutput` | Every cancelled or failed full-year stage can leave gigabytes in `/tmp`; retries multiply the leak; the cancelled artifact data remains readable on disk | A: RAII staging guard covering every exit; B: unique directory per attempt plus a startup sweep; C: delete each file after its upload | A plus B | A test that cancels during `execute` and a test whose second `get_file` fails both assert that no `quantrule-stage-model-*` directory remains | Fixed | [#1591](https://github.com/quant-rule/quant-rule/issues/1591), [#1593](https://github.com/quant-rule/quant-rule/pull/1593), merge `caa90d7e` |
| AUD-2026-12-09-02 | Major | governance / release | `release-audit` only examines audits named by an `AUDIT-` token on an `- Audit status:` line; the 2026-12-09 audit has no `Audit ID:`, its findings use `AUD-…-F1` rather than the documented `AUD-…-NN`, and `v1.9.7` names it only in prose while its three Major findings are `Fixed`/`UNVERIFIED` | `crates/quantrule-governance/src/checks/release_audit.rs:67-116`; `docs/releases/2026-12-09/v1.9.7.md:16`; `docs/audits/2026-12-09/full-run-findings.md:1-8,15-21`; `docs/workflows/audit-workflow.md:103-112`; `docs/audits/README.md:14-18` | The documented "Fixed fails the release gate" rule is not enforced; a release can ship Major findings by omitting an audit ID from the status line | A: require `Audit ID:` in every audit and scan all audit documents; B: parse every `- Audit` line and every `AUD-` finding in the note; C: require the release note to enumerate every audit with a severe finding | A plus B | `release-audit` fails on the `v1.9.7` note until the 2026-12-09 audit is named and every Major finding is `Verified` or a dated human `Won't fix`; a fixture with an `- Audit note:` and a `Fixed` finding fails | Planned | [#1586](https://github.com/quant-rule/quant-rule/issues/1586) |
| AUD-2026-12-09-03 | Major | shell / stage | `stage events` and `stage explain` buffer the whole artifact through the 256 MB text cap; a full-year model stage's `events.csv` is 470 MB, so the command exhausts the cap and reports a generic transport failure after retrying | `crates/quantrule-shell/src/client.rs:36-41,115-160,444-455`; `crates/quantrule-shell/src/command/stage_commands.rs:226-240,355-373`; `docs/workflows/engine-execution.md:73`; `docs/audits/2026-12-09/full-run-findings.md:26`; `docs/execution-plans/2026-12-08/pipeline-capacity-fixes.md` D6/V8 | A supported full-year stage cannot be inspected with `stage events`; the error names neither the artifact nor its size, and the command retries a deterministic size failure | A: stream and filter the CSV by timeframe; B: reject over-cap artifacts with a clear `artifact_too_large`; C: add a server-side filtered-event endpoint | A | A >256 MB fixture returns a clear size error (not a transport error); a full-year stage's `stage events` succeeds or refuses explicitly | Planned | — |
| AUD-2026-12-09-04 | Minor | governance / docs | `AGENTS.md` and other living documents still name `v1.9.3` as the current release; `current-release` scans only `README.md`, `docs/config/README.md`, `docs/architecture/`, and `docs/manual/` | `AGENTS.md:74`; `docs/roles/README.md:10`; `docs/tutorials/2026-12-04/multi-user-local.md:4`; `docs/tutorials/2026-11-17/end-to-end-verification.md:4,45,103`; `docs/config/2026-12-04/accounts.md:3`; `docs/config/2026-11-25/support-and-licence.md:4,18,65`; `crates/quantrule-governance/src/checks/current_release.rs:53-66` | The normative root contract and current tutorials point at an old release; the checker gives false confidence because it omits those paths | A: update every living marker and extend the checker to `AGENTS.md`, `docs/roles/`, `docs/tutorials/`, and current config records; B: update the markers only; C: mark the stale documents historical | A | `rg` finds no stale current-version marker; a fixture `AGENTS.md` marker fails `current-release` | Planned | — |
| AUD-2026-12-09-05 | Minor | governance / workflow | The `Full-Run` workflow is indexed as `Current` but is absent from the normative workflow lists in `AGENTS.md` | `docs/workflows/README.md:53`; `AGENTS.md:200`; `AGENTS.md:911`; `AGENTS.md:1154-1158` | An agent following the normative contract is not routed to the workflow the index says is current; the two authorities disagree | A: add Full-Run to all three `AGENTS.md` lists and the selection table; B: remove Full-Run from the index; C: leave the index as the only authority | A | `rg "Full-Run" AGENTS.md` finds the workflow in the kind list, the selection table, and Stage 0; a checker or test asserts the index and `AGENTS.md` agree | Planned | — |
| AUD-2026-12-09-06 | Minor | structure / web | Two hand-maintained browser sources exceed the 1,000-line rule with no written justification; the `file-size` checker scans only `crates/` | `wc -l` = 1183 (`apps/web/src/lib/SimulationChart.svelte`) and 1071 (`apps/web/e2e/simulation-screens.e2e.ts`); `crates/quantrule-governance/src/checks/file_size.rs:11-15`; `docs/refactors/2026-12-06/whole-project-refactor.md:459` recorded 894; `git log edaefff9` grew the component | The rule is unenforced for the browser client; the component grew past the cap after the refactor assessment recorded it below the cap | A: extend the checker to `apps/web` with a generated-file exemption, then split the component and the E2E suite; B: record a written justification; C: split only | A | `wc -l` is at most 1,000 for both files; a fixture over-cap web file fails the checker | Planned | — |
| AUD-2026-12-09-07 | Minor | app / artifact | The shared model-bundle writer no longer writes `report.json` last and no longer removes partial output; a failed or killed write can leave a bundle whose availability marker exists | `crates/quantrule-app/src/artifact/model_bundle/bundle.rs:150-152,278-312,320-324`; `crates/quantrule-app/src/artifact/render_report/bundle.rs:1-6,119-130`; `git show 1dbea378` | The documented "available iff report.json exists" and "a failure removes partial output" contract is false for the model bundle; a retry hits `OutputNotEmpty`; the production model service stages privately, so the impact is limited to the shared writer, tests, and future callers | A: restore the shared writer; B: write `report.json` last, use atomic writes, and clean up on every failure; C: write to a temporary directory and rename on success | B or C | A test injects a failure after the first artifact and asserts no `report.json` and no bundle remains; `ensure_available` then allows a retry | Planned | — |
| AUD-2026-12-09-08 | Minor | shell / concurrency | `run fetch` and `stage fetch` use a deterministic `.<name>.part` path; two concurrent fetches to one directory can replace the path between the hash check and the rename, so the rename can publish the other process's bytes | `crates/quantrule-shell/src/client.rs:203-215,238-281` | A concurrent fetch can leave a target that does not match the run or stage record, or one process can fail after the other has replaced its part file | A: use an exclusive unique part name (`create_new` plus a per-process counter) and verify the renamed bytes; B: lock the target path; C: document that fetches must not overlap | A | A test starts two downloads to one target with different bodies; either one fails without touching the target or the target matches the record | Planned | — |
| AUD-2026-12-09-09 | Minor | records / release | The `v1.9.7` records name the wrong product for the composed tier and a stale report state | `docs/releases/2026-12-09/v1.9.7.md:58` says product 1.9.6; `docs/reports/2026-12-09/all-runs-verification-v1.9.7.md:84` says product 1.9.7; the audit's composed run printed `composed: gateway healthy, product 1.9.7`; `docs/reports/2026-12-09/all-runs-verification-v1.9.7.md:4` says "push and PR pending"; `docs/workflows/full-run.md:139` says 1.9.6 for the 2026-12-09 run | The release record contradicts the evidence it cites; a reader cannot tell which product the composed row verified; the report state is stale after commit `0f9c7185` | A: add a dated correction to the release note and report and update the living workflow; B: publish a new release note; C: leave the historical records and note the correction in the next release | A | The release note and report agree on 1.9.7; the report state is current; the workflow says "the release under test", not a hard-coded version | Planned | — |

## 3. Detail

### AUD-2026-12-09-01 — Staged model files leak on the non-publishing paths

- Expected invariant: a stage attempt that does not publish an artifact leaves no
  private artifact bytes behind, and a cancelled stage leaves no visible or
  private copy of the bundle.
- Observed: `load_artifacts` creates
  `/tmp/quantrule-stage-model-<stage>/<counter>` (`stage/model.rs:156-167`),
  returns an error on a failed `get_file` without removing it (`:176-181`), and
  removes it only on the digest-mismatch branch (`:182-188`). On success the
  files are returned; the worker creates `StagedFiles` inside `publish_artifact`
  (`worker.rs:333-347`), so the cleanup guard does not exist yet when
  `executor.execute` fails (`worker.rs:176-179`) or when the post-execute
  cancellation check returns (`worker.rs:181-189`). `StageFileContent::File`
  has no `Drop` (`executor.rs:41-62`), and the model service's own `Staging` is
  also `Drop`-only (`crates/quantrule-model-service/src/bundle.rs:333-353`), so a
  `SIGKILL` (including the OOM kills recorded in the full run) leaves that
  directory until the container filesystem is rebuilt.
- Root cause: the cleanup ownership was added inside `publish_artifact` rather
  than at the point the staging directory is created; the executor returns a
  plain vector, so an error return or an early worker return has no owner to run
  cleanup.
- Impact: the full-year model bundle is about 3.4 GB with a 1.6 GB largest
  artifact (`docs/execution-plans/2026-12-08/pipeline-capacity-fixes.md` V12).
  A cancelled full-year stage, a retry after a partial download, or a lost lease
  can leave that set in the container's temp directory; repeated attempts can
  exhaust the host disk, and the cancelled run's data remains on disk after the
  stage is cancelled.
- Affected contracts/docs: stage worker module doc
  (`crates/quantrule-backtest-service/src/stage/worker.rs:1-14`); the model
  stage module doc (`stage/model.rs:136-144`); the run/stage retention rule in
  `docs/architecture/history-retention.md`.
- Dependencies: none beyond the stage worker.
- Effort: small; introduce a staging guard at directory creation, hold it in
  `StageOutput`, and add a startup sweep for stale directories.
- Resolution: fixed in [#1593](https://github.com/quant-rule/quant-rule/pull/1593)
  (merge `caa90d7e`); the guard, startup sweep, and six regression tests are in
  `main`. Independent verification is still pending.

#### Options

A. Create an RAII `StagingDir` guard in `load_artifacts`, store it beside the
files, and drop it on every return path (including executor error and worker
cancellation).
B. Keep the current cleanup and add a startup sweep that removes
`quantrule-stage-model-*` directories older than a recorded age.
C. Remove each staged file immediately after its `put_file` succeeds, so fewer
files remain at any moment.

#### Recommendation

A, plus B for process-kill recovery. Option C alone still leaves the directory
and any files not yet uploaded, and does not cover the executor-error path.

#### Verification

Add two tests in `crates/quantrule-backtest-service`:

1. an executor that stages a file and cancels the stage during `execute`; after
   `process_stage` returns, assert no `quantrule-stage-model-*` directory exists;
2. a model executor whose second `get_file` fails; assert the directory created
   for the first artifact is gone and the stage is failed.

### AUD-2026-12-09-02 — The released audit closure gate can be bypassed

- Expected invariant: a release note dated 2026-12-03 or later that names an
  audit with a Critical or Major finding cannot pass while that finding is
  `Fixed`; it must be `Verified` or a dated human `Won't fix`
  (`docs/workflows/audit-workflow.md:103-112`).
- Observed: `release-audit` collects only lines beginning with
  `- Audit status:` (`release_audit.rs:67-77`) and only audits named by an
  `AUDIT-` token. The `v1.9.7` note names `AUDIT-2026-12-03-full-application`
  (all `Verified`) and mentions the 2026-12-09 findings only in prose
  (`docs/releases/2026-12-09/v1.9.7.md:16`). The 2026-12-09
  `full-run-findings.md` has no `Audit ID:` line, uses `AUD-2026-12-09-F1..F7`
  rather than the documented `AUD-<date>-<NN>`, and its three Major findings are
  `Fixed` with `UNVERIFIED` rows
  (`docs/audits/2026-12-09/full-run-findings.md:3-8,15-21`);
  the `v1.9.6` note uses a separate `- Audit note:` line for the 2026-12-08
  audit, which is also not parsed (`v1.9.6.md:17`). Running the checker on this
  tree returns `governance check ok` and exit 0.
- Root cause: the release gate trusts a single, optional status line and a
  naming convention that the audit documents themselves do not enforce; an
  audit can be mentioned, or omitted, without the gate seeing its severe
  findings.
- Impact: the documented release gate is not enforced. A release can ship with
  Major findings that remediation has not independently verified, which is
  exactly the state the rule exists to prevent. The human can still accept the
  risk, but the record must carry the dated `Won't fix` the rule requires.
  `audit-backlog` intentionally ignores `Fixed`, so the release gate is the only
  closure pressure; bypassing it leaves no gate that forces verification.
- Affected contracts/docs: `docs/workflows/audit-workflow.md` green criteria;
  `docs/audits/README.md` audit ID and status rules; every released note after
  2026-12-03.
- Dependencies: none.
- Effort: small checker change plus a record correction for the 2026-12-09
  audit and the `v1.9.7` note.

#### Options

A. Require an `Audit ID:` line in every audit document, and make
`release-audit` scan every audit whose date is on or after 2026-12-03 when a
release note exists.
B. Parse every `- Audit` line and every `AUD-` finding token in the note (not
just `- Audit status:`), and fail on a severe finding whose status is not
`Verified` or a dated human `Won't fix`.
C. Require the release note to list every audit with a severe finding in its
`- Audit status:` line, and fail when the list is incomplete.

#### Recommendation

A plus B. A makes the record self-identifying; B makes the gate robust to a
note that mentions an audit outside the status line. C alone still relies on the
author remembering every audit.

#### Verification

- `qr-governance check --checker release-audit` fails on the current `v1.9.7`
  note until the 2026-12-09 audit is named and its Major findings are `Verified`
  or a dated human `Won't fix`.
- A fixture note with `- Audit note: AUDIT-... Fixed` fails.
- A fixture audit without `Audit ID:` fails.

### AUD-2026-12-09-03 — `stage events` cannot read a full-year event artifact

- Expected invariant: a command that reads a stage artifact handles the
  documented maximum stage size or refuses with a specific, actionable error.
- Observed: `stage events` fetches `events.csv` and `report.json` with
  `stage_artifact_bytes`, which calls `client.get` (`stage_commands.rs:226-240,
  355-373`). `client.get` uses `exchange`, which truncates every body at
  `MAX_TEXT_BODY = 256 MB` (`client.rs:36-41,444-455`). A full-year model
  bundle's `events.csv` is 470 MB (`docs/audits/2026-12-09/full-run-findings.md:26`),
  and the shell comment itself says the cap was raised for "a full-year stage
  event table". The 2026-12-08 plan chose 256 MB (D6) but its V8 evidence
  records "no separate over-cap fixture; the cap is a constant".
- Root cause: the text path is sized from an estimate rather than the
  documented full-year artifact, and the read error is mapped to the generic
  retryable transport error.
- Impact: on a host that can produce a full-year stage, `stage events` fails
  with "transport failed after N attempts"; the user cannot tell that the
  artifact is too large, and the command retries a deterministic failure. The
  same path serves `stage explain`, whose decision file also grows with the run.
- Affected contracts/docs: `docs/workflows/engine-execution.md:73`;
  `docs/architecture/command-surface.md:103`; the command's documented error
  behavior.
- Dependencies: the stage artifact layout and the gateway artifact route.
- Effort: moderate if the CSV is filtered while streaming; small if the cap is
  raised with an explicit error.

#### Options

A. Stream the CSV, parse one row at a time, and filter to the requested
timeframe before building the view; the report stays a small JSON read.
B. Keep the buffered approach, raise the cap above the documented maximum, and
return a specific `artifact_too_large` error before reading.
C. Add a server-side filtered-events endpoint and have the shell request only
the timeframe.

#### Recommendation

A. It keeps memory bounded and fixes the full-year case rather than moving the
limit. B is an acceptable stopgap only with the explicit error.

#### Verification

- A shell test with a >256 MB body returns a clear size error, not
  `transport`.
- A full-year stage's `stage events --timeframe 5m` succeeds (or refuses with
  `artifact_too_large` if B is chosen) and prints only the requested timeframe.

### AUD-2026-12-09-04 — Living documents still name `v1.9.3`

- Expected invariant: every living document that names the current release
  names the workspace version (`Cargo.toml` = 1.9.7), and the checker covers the
  normative root.
- Observed: `AGENTS.md:74` says "the current release is v1.9.3";
  `docs/roles/README.md:10` says local paths "fail against v1.9.3"; the 2026-11-12
  and 2026-11-17 tutorials carry `Current in v1.9.3`; `docs/config/2026-12-04/accounts.md:3`,
  `docs/config/2026-11-25/support-and-licence.md:4,18,65`, and
  `docs/config/2026-11-24/registry.md:4` repeat the marker. The
  `current-release` checker only scans `README.md`, `docs/config/README.md`,
  `docs/architecture/`, and `docs/manual/`
  (`crates/quantrule-governance/src/checks/current_release.rs:53-66`), so it
  returns `governance check ok`.
- Root cause: the checker's living-document set predates the tutorials, roles,
  and dated config records, and the root contract was not updated when the
  release moved.
- Impact: an agent reading `AGENTS.md` learns the wrong release and may treat
  retired paths as current; the checker's green result suggests the marker set
  is consistent when it is not.
- Affected contracts/docs: `AGENTS.md` section 2; `docs/roles/README.md`;
  `docs/tutorials/`; current `docs/config/` records.
- Dependencies: none.
- Effort: small.

#### Options

A. Update every living marker and extend `current-release` to `AGENTS.md`,
`docs/roles/`, `docs/tutorials/`, and the current config records.
B. Update the markers only; leave the checker scope unchanged.
C. Mark the older tutorials/config records `Historical` instead of updating
them.

#### Recommendation

A. The checker must cover the files a reader treats as current; otherwise the
next release repeats the drift.

#### Verification

- `rg -n "v1\\.9\\.3|Current in v1\\.9\\.3"` finds no living marker.
- A fixture `AGENTS.md` with an old current-release marker fails
  `current-release`.

### AUD-2026-12-09-05 — The Full-Run workflow is indexed but not normative

- Expected invariant: the workflow index and the root `AGENTS.md` name the same
  workflow set.
- Observed: `docs/workflows/README.md:53` lists `full-run.md` as `Current` and
  the selection guide points to it (`:80`), but `AGENTS.md` omits Full-Run from
  the workflow kind list (`:200`), the selection table (`:911`), and the Stage 0
  intake list (`:1154-1158`).
- Root cause: the full-run document was added on 2026-12-09 without updating the
  root contract's duplicated lists.
- Impact: an agent that follows the root contract is not routed to the full-run
  workflow; the index and the normative document disagree, so the workflow's
  current status is not reliable.
- Affected contracts/docs: `AGENTS.md` sections 2, 5, and 13;
  `docs/workflows/README.md`.
- Dependencies: none.
- Effort: small.

#### Options

A. Add Full-Run to all three `AGENTS.md` lists and the selection table.
B. Remove Full-Run from the index and keep the root contract unchanged.
C. Leave the index as the only authority and note the duplication.

#### Recommendation

A. The workflow is already implemented and used by the 2026-12-09 full runs;
the root contract should route to it.

#### Verification

- `rg "Full-Run" AGENTS.md` finds the kind list, the selection table, and the
  Stage 0 intake list.
- A checker or test asserts the workflow index and `AGENTS.md` name the same
  set.

### AUD-2026-12-09-06 — The browser client exceeded the 1,000-line rule

- Expected invariant: a source file stays under 1,000 lines where practical
  (`AGENTS.md` section 3), and the gate checks the source tree.
- Observed: `wc -l apps/web/src/lib/SimulationChart.svelte` = 1183 and
  `wc -l apps/web/e2e/simulation-screens.e2e.ts` = 1071. `edaefff9` grew the
  component from 997 to 1183 after the 2026-12-06 refactor assessment recorded
  894. The `file-size` checker only collects `*.rs` under `crates/`
  (`crates/quantrule-governance/src/checks/file_size.rs:11-15`), so it passes.
  No written justification for the web files was found.
- Root cause: the rule and the checker were written for Rust sources; the
  browser client was not brought into the same check.
- Impact: the file-size rule is unenforced for the client that the 2026-12-06
  assessment measured; review cost grows and the structural baseline can drift
  without a gate signal.
- Affected contracts/docs: `AGENTS.md` section 3; the refactor assessment's
  browser section.
- Dependencies: none.
- Effort: small for the checker; moderate for the component split.

#### Options

A. Extend `file-size` to `apps/web`, exempt generated files, and split
`SimulationChart.svelte` and the E2E suite along their existing seams.
B. Record a written justification for both files and leave the checker
unchanged.
C. Split the files only; leave the checker unchanged.

#### Recommendation

A. The checker must see the files the rule covers, or the next growth is
invisible again.

#### Verification

- `wc -l` is at most 1,000 for both files.
- A fixture over-cap `apps/web` source fails `file-size`.

### AUD-2026-12-09-07 — The model-bundle writer bypasses the report-last contract

- Expected invariant: a bundle is available if and only if `report.json` exists;
  the writer writes it last and removes partial output on failure
  (`crates/quantrule-app/src/artifact/render_report/bundle.rs:1-6,119-130`).
- Observed: `model_bundle_with` writes `report.json` third
  (`crates/quantrule-app/src/artifact/model_bundle/bundle.rs:150-152`), writes
  `provenance.json` before the simulation files (`:278`), streams the
  simulation files afterwards (`:279-312`), and uses non-atomic
  `std::fs::write` (`:320-324`). It does not remove the bundle on failure. The
  production model service writes to a private `Staging` directory and publishes
  a manifest last, so the direct user impact is limited to the shared writer,
  tests, and any future direct caller; the contract drift is still real.
- Root cause: the streaming rewrite replaced `render_report::write_bundle`
  without preserving its marker ordering or cleanup.
- Impact: a failed or killed direct write leaves a bundle whose marker exists
  and whose contents are incomplete; `ensure_available` then refuses the retry
  with `OutputNotEmpty`. A reader that trusts the marker can consume a partial
  bundle.
- Affected contracts/docs: the `render_report` bundle module doc; the model
  bundle writer doc.
- Dependencies: none.
- Effort: small.

#### Options

A. Restore the shared `write_bundle` call for the in-memory artifacts and add a
  streaming path that keeps the marker last.
B. Write every file atomically to a temporary name, write `report.json` last,
  and remove the bundle on any failure.
C. Write into a temporary directory and rename it into place on success.

#### Recommendation

B or C. Both preserve the marker contract; C also gives atomic publication for
the direct caller. The production staging path can keep its manifest-last
publication.

#### Verification

- A test injects a write failure after the first artifact and asserts no
  `report.json` remains; `ensure_available` then permits a retry.
- A test fails the simulation writer after `report.json` would have been
  written and asserts the bundle is removed.

### AUD-2026-12-09-08 — Concurrent fetches share one part path

- Expected invariant: two fetches of the same immutable artifact either produce
  the verified bytes or fail without replacing a verified target.
- Observed: `download_once` builds the part path as
  `target.with_file_name(format!(".{file_name}.part"))`, removes any existing
  part, writes and hashes the open file, then removes the target and
  `fs::rename`s the part path (`client.rs:203-215,238-281`). The hash is over
  the open descriptor, but the rename uses the path; another process can
  replace the path after the hash check.
- Root cause: the part name is deterministic and not exclusive; the
  verification and the publication are not bound to the same directory entry.
- Impact: two shells or agents fetching the same run into the same directory
  can publish bytes that were never verified, or one can fail after the other
  replaced its part. The CLI is a multi-session interface, so this is a real
  supported concurrency.
- Affected contracts/docs: `run fetch` and `stage fetch` output behavior.
- Dependencies: none.
- Effort: small.

#### Options

A. Use an exclusive unique part name (`OpenOptions::create_new` plus a
  per-process counter), verify the file, and rename only when the path still
  names the verified inode.
B. Take an exclusive lock on the target path for the duration of the download.
C. Document that concurrent fetches into one directory are unsupported.

#### Recommendation

A. It removes the path race without a lock and keeps the single-fetch path
simple.

#### Verification

- A test starts two downloads to one target with different bodies; either one
  fails without touching the target or the target matches the record.
- A test replaces the part path between the hash check and the rename and
  asserts the download refuses rather than publishing the replacement.

### AUD-2026-12-09-09 — Release and full-run records name the wrong product

- Expected invariant: a release record and the report it cites agree on the
  product under test, and a report's status reflects its committed state.
- Observed: `docs/releases/2026-12-09/v1.9.7.md:58` says the composed tier
  reported "product 1.9.6", while
  `docs/reports/2026-12-09/all-runs-verification-v1.9.7.md:84` records "product
  1.9.7". The report's status line says "push and PR pending"
  (`:4`) after the report was committed in `0f9c7185`. The living workflow's
  expected table still says "`1.9.6` for the 2026-12-09 run"
  (`docs/workflows/full-run.md:139`), which the report already records as F6
  (`Open (workflow record)`).
- Root cause: the v1.9.7 records were copied from the v1.9.6 run and not fully
  updated; the workflow table hard-codes one run's version instead of naming the
  release under test.
- Impact: the release note contradicts the evidence it cites, and a reviewer
  cannot tell which product the composed row verified. The stale report status
  makes a completed record look pending.
- Affected contracts/docs: the v1.9.7 release note; the v1.9.7 full-run report;
  `docs/workflows/full-run.md`.
- Dependencies: none.
- Effort: small.

#### Options

A. Add a dated correction to the release note and the report (do not rewrite
  the published claim), and change the living workflow row to "the release under
  test".
B. Publish a new release note that supersedes the composed row.
C. Leave the historical records and record the correction in the next release.

#### Recommendation

A. The living workflow is corrected directly; the published records get a dated
  addendum, which preserves the audit trail.

#### Verification

- The release note and report agree on 1.9.7.
- The report's status is current.
- The workflow table names the release under test, not a fixed version.

## 4. Limitations

- The published `v1.9.7` image was not pulled from GHCR; the host token lacks
  `read:packages`. The running stack is the local `v1.9.7` image built from the
  release binaries. The published digest remains `UNVERIFIED` (the same
  limitation the 2026-12-09 full run recorded).
- The composed tier was run against the existing `v1.9.7` stack and reused the
  two existing `verify-mini` runs (`created=false`); it verified their 13
  canonical artifacts each and the v4/v5 canonical digests, but it did not
  submit a fresh run. The 17 Postgres targets and the quorum/DLQ test were run
  fresh. The v1.9.7 release note's composed row says product 1.9.6; this audit
  observed product 1.9.7 (AUD-2026-12-09-09).
- Multi-host and HA Docker-in-Docker were not run. No `Simulated HA` or
  `Real HA` claim is made.
- The host has 5.6 GiB of RAM and cannot complete the full-year coupled cell;
  the capacity limit is a property of this host, not a new model result.
- macOS is unsupported and was not tested.
- The browser E2E accounts-live test was skipped because it needs a live
  accounts stack.
- The audit is a sequential AI pass, not an independent human review. The
  Planner and Improvement Verifier must perform their own checks under the
  workflow.
- The audit did not review every line of every module. It concentrated on the
  contracts and the seams named in section 1; the unexamined areas are the
  numerical indicator definitions, the full event taxonomy, and the
  deployment-specific host configuration beyond the checked descriptors.

## 5. Next step

The audit is `Status: Published`; the findings are `Planned` under the approved
remediation plan:
[`full-project-audit-remediation.md`](../../execution-plans/2026-12-09/full-project-audit-remediation.md).
The plan's D6 stop condition is open: the human must decide whether the three
2026-12-09 full-run Major findings are `Verified` or carry a dated human
`Won't fix` before the release-gate and record-correction work items proceed.
The remaining seven work items have no D6 dependency.
