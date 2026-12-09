# #1581 — Preview Rename and Full-Run Workflow

- Date: 2026-12-09 (UTC)
- Status: Verified
- Issue: [#1581](https://github.com/quant-rule/quant-rule/issues/1581)
- Branch: `refactor/1581-preview-rename`
- Claim type: Behaviour Claim
- Owner: Implementation (tooling/docs), Test Engineer (verification), Human (acceptance)

## 1. Intent

Remove the ambiguous tooling flag `--plan`, which collides with the development
Execution Plan, and replace it with `--preview`. Define what a full run means in
one indexed workflow document so a release-wide verification has a stable order,
evidence layout, expected values, and stop conditions.

The change is tooling and documentation only. It does not alter model, strategy,
execution, portfolio, or browser behavior.

## 2. Current state

- Current tooling accepts `--plan` in the HA, deploy, release, stateful,
  observability, queue, archive, soak, backup, accounts, and Patroni image tools.
- Several tools also accept `--dry-run` as a duplicate alias.
- `make release-plan` and `make observability-plan` expose the old term.
- The manual describes the modes but does not put preview, validate/render,
  Docker simulation, three-VM lab, and Real HA in one table.
- No workflow document defines a full run across every current surface.

## 3. Scope

Included:

- rename current tooling to `--preview`; refuse `--plan`;
- remove duplicate tooling `--dry-run` aliases;
- rename the two Make targets to `release-preview` and `observability-preview`;
- update current tests, help, output strings, and living documentation;
- add `docs/workflows/full-run.md` and index it;
- add the HA mode table, glossary terms, and records note;
- prepare and publish `v1.9.6`.

Explicit non-goals:

- do not rename or rewrite development Execution Plan documents, the Execution
  Plan workflow, or `docs/execution-plans/**`;
- do not rewrite historical audits, reports, AI logs, or released notes;
- do not change the product `history archive/erase --dry-run` contract;
- do not change a model, strategy, execution, portfolio, or browser behavior;
- do not claim Real HA.

## 4. Decisions

| Decision | Consequence |
|---|---|
| `--preview` is canonical | The old `--plan` spelling is refused; no hidden alias remains |
| `--confirm` remains the execution gate | Preview never executes a lab or deployment action |
| Preview output is not evidence | A preview row is `UNVERIFIED`, never a pass |
| Tooling `--dry-run` aliases are removed | One spelling for one mode; the product history command is untouched |
| Full-run evidence is dated | The 2026-12-09 run uses `evidence/2026-12-09/all-runs/` and `docs/reports/2026-12-09/all-runs-verification.md` |
| HA is simulated at most | Use the preview plus the single-host DIND lab when its preflight passes; otherwise record `UNVERIFIED` |

## 5. Acceptance criteria

- A current-tree scan finds no tooling `--plan`, `plan-only`, `release-plan`, or
  `observability-plan`.
- Every current preview tool accepts `--preview`, contacts no Docker, and
  refuses `--plan` with a message naming `--preview`.
- `make release-preview` and `make observability-preview` print previews.
- The full-run workflow is indexed and defines phases, evidence locations,
  expected values, checklist, and stop conditions.
- The full gate passes.
- The release is published as `v1.9.6`, the board is Done, and the task
  worktree and branches are removed.

## 6. Work breakdown

| Step | Work | Owner |
|---:|---|---|
| 1 | Rename scripts, Make targets, tests, and output strings | Implementation |
| 2 | Update living docs and add the HA mode table and glossary terms | Implementation |
| 3 | Add the full-run workflow and index it | Implementation |
| 4 | Add the regression guard for `--plan` refusal and Docker-free preview | Test Engineer |
| 5 | Run the deploy and governance tests and the full gate | Test Engineer |
| 6 | Commit, push, open the pull request, merge, and release `v1.9.6` | Implementation, Release |
| 7 | Move the board to Done, remove the worktree, and delete the branches | Implementation |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Current-tree flag scan | No current tool or living instruction advertises `--plan`; only the refusal test and the records describing the rename name it | `rg -n -- '--plan'` on current paths, excluding historical records, the release note, the plan, the log, and the refusal test | Only the intentional refusal and rename records remain | Only those intentional mentions remain | Pass | Test Engineer | 2026-12-09 | The old flag is absent from scripts, Makefile, tests other than the guard, and living docs |
| V02 | Old target scan | No current path names `plan-only`, `release-plan`, or `observability-plan` | `rg -n 'plan-only\|release-plan\|observability-plan'` on current paths | No match | No match | Pass | Test Engineer | 2026-12-09 | Historical records excluded |
| V03 | Preview regression | The guard proves `--plan` is refused and `--preview` is Docker-free | `cargo test -p quantrule-deploy --test preview_flag` | 2 passed | 2 passed | Pass | Test Engineer | 2026-12-09 | Marker Docker shim; no host or service contacted |
| V04 | Deploy suite | Every deploy test passes after the rename | `cargo test -p quantrule-deploy` | All passed | All passed | Pass | Test Engineer | 2026-12-09 | Includes the HA, chaos, DR, queue, archive, release, and backup suites |
| V05 | Governance soak | The soak preview and argument checks pass | `cargo test -p quantrule-governance --test soak_tool` | 3 passed | 3 passed | Pass | Test Engineer | 2026-12-09 | — |
| V06 | Duplicate aliases | Tooling no longer accepts `--dry-run` as a preview alias | `rg -n -- '--dry-run' tools deploy/v3 Makefile` | No tooling alias | No tooling alias | Pass | Test Engineer | 2026-12-09 | The product `history --dry-run` contract is separate |
| V07 | Make targets | The two preview targets print a preview | `make release-preview`; `make observability-preview` | Exit 0 with a preview | Exit 0 with a preview | Pass | Test Engineer | 2026-12-09 | Old target names removed |
| V08 | Full gate | The workspace gate passes on the release commit | `tools/gate.sh` | `gate passed: full` | `gate passed: full` (exit 0) | Pass | Test Engineer | 2026-12-09 | Includes fmt, clippy, tests, docs, and every checker |
| V09 | Release | `v1.9.6` is published with a digest and assets | `gh release view v1.9.6` | Published | [v1.9.6](https://github.com/quant-rule/quant-rule/releases/tag/v1.9.6) published; image digest `sha256:75686be7716792567387e62546d9f7318ee03fb9a61bf719af241154e49cfa7c`; SBOM and CVE assets verified | Pass | Release Verifier | 2026-12-09 | Release workflow 48191941366 succeeded |

## 8. Risks and recovery

- A caller that still uses `--plan` receives a usage error; the migration is the
  flag rename itself. No compatibility alias is kept on purpose.
- The version bump moves the model oracle hash because the version string is
  embedded in the bundle; the bytes and readings do not change. The test
  baseline is updated with the new hash.
- Rollback is the `v1.9.5` image. This change adds no schema or data migration.

## 9. Stop conditions

Stop and ask the human when:

- a current tool cannot refuse `--plan` without keeping the word in the
  interface;
- a product command would need to change;
- a historical record would need rewriting;
- the full gate fails for a reason outside the approved scope;
- the release workflow fails after the tag is published.
