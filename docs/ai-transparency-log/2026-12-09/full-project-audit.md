# AI Transparency Log — Full-Project Audit 2026-12-09

- Date: 2026-12-09 (UTC)
- Tool: OpenCode agent, DeepSeek V4.1 Flash 1017
- Work item: `docs/audits/2026-12-09/full-project-audit.md`
  (`AUDIT-2026-12-09-full-project`)
- Intent: perform a fresh, read-only audit of the whole repository at baseline
  `2b878480` (`main`, `v1.9.7`). Every finding is reproduced from the baseline
  code, a baseline document, or a command run in this tree; a recorded artifact
  size from the 2026-12-09 full-run audit is cited as such, not adopted as a
  finding.
- Boundary: read the current tree and contracts, run the full gate and the
  browser and composed tiers, reproduce findings from code and commands, and
  write only the audit document and this log. No code, test, issue, or pull
  request was modified.

## What was done

- Created the task worktree `../quant-rule--audit-v197` on branch
  `docs/audit-full-project-v197` at `2b878480`; the audit document is written
  there, not in the shared `main` tree.
- Ran `tools/gate.sh` to completion. Observed: format, clippy, 4,010 tests
  passed with 53 ignored, rustdoc, and `governance check ok`; 212 test suites.
- Ran `apps/web` `bun install --frozen-lockfile`, `bun run check`, `bun test`,
  `bun run build`, and `bun run e2e`. Observed: 0 type errors and 0 warnings,
  301 unit tests passed, the production build succeeded with one 869 kB chunk
  warning, and 167 E2E tests passed with 1 skipped (`accounts-live`, which
  needs a live accounts stack).
- Ran `tools/test_tiers.sh composed` against the running `v1.9.7` stack.
  Observed: `composed: gateway healthy, product 1.9.7, queue isolation
  verified, quorum/DLQ verified, v4 and v5 run parity verified`; 17 Postgres
  targets passed against a disposable database; the quorum/DLQ test passed. The
  v4/v5 runs were already present (`created=false`) and their 13 canonical
  artifacts were hashed and verified.
- Read the high-risk seams: the model-stage executor and worker cleanup, the
  shared model-bundle writer and its report-last contract, the shell download
  and text-body paths, the gateway profile/proxy boundary, the release-audit and
  current-release checkers, and the `v1.9.6`/`v1.9.7` release and full-run
  records.
- Reproduced the gate gaps with the built governance binary:
  `qr-governance check --checker release-audit`, `--checker current-release`,
  and `--checker file-size` all returned `governance check ok` while the tree
  contains the conditions recorded as AUD-2026-12-09-02, -04, and -06.
- Checked the source and document line counts with `wc -l`, the release and
  report values with `rg`, and the baseline with `git rev-parse`/`git status`.

## What was not done

- The published `v1.9.7` image was not pulled from GHCR; the host token lacks
  `read:packages`. The running stack is the local `v1.9.7` image from the
  recorded full run.
- Multi-host and HA Docker-in-Docker were not run; no HA claim is made.
- The browser E2E accounts-live test was skipped for the same reason as the
  recorded full run.
- The audit did not review every numerical indicator or event definition, nor
  every host-specific deployment descriptor. Those are listed as limitations in
  the audit.
- No independent human or second-agent review was performed. The audit is one
  sequential AI pass; the Planner and Improvement Verifier still own their
  stages.

## Verification and evidence

- `tools/gate.sh`: `gate passed: full`, exit 0; 4,010 passed, 0 failed, 53
  ignored.
- `apps/web`: 301 unit tests passed; 167 E2E passed, 1 skipped.
- `tools/test_tiers.sh composed`: the composed line and the Postgres/quorum
  output above.
- `qr-governance` checker runs: the three commands above returned exit 0.
- Code references and line numbers for every finding are in the audit's
  findings table and detail blocks.

## Learning

- The candidate finding that the simulation bundle's event catalog renders
  words in the model layer was checked against the service boundary and rejected:
  the published `EventView` is numeric and the simulation plane is the
  hindsight research plane, not the signal path. The catalog remains a
  research-plane presentation map.
- The tracked files under `deploy/v3/secrets/` were checked against their README:
  they are documented fake fixtures, not committed credentials, so they were
  not promoted to a security finding.
- The `Yaml::with` panic in `quantrule-deploy` is documented as a programming
  error on a renderer-only helper, not an input path; it was not promoted.
- The staged-file leak (audit finding 01) was found by tracing the ownership of
  the temporary directory created in the model executor, not by a failing test;
  the audit records the missing tests as part of its verification proposal.
- The release-gate finding (02) is a checker-scope defect: the documentation
  and the code disagree, and the gate is green. The audit ran the checker to
  prove the green result rather than inferring it.
