# CM0639 Course Compliance Remediation

- Status: Verified
- Date: 2027-01-01 (UTC)
- Issue: none — no issue number authorized or invented; this plan and PR #1871 are the traceability record
- Claim type: Behaviour Claim
- Owner: Orchestrator / Planner
- Workflow: [Execution Plan](../../workflows/execution-plan.md)

## Intent

Bring the CM0639 course submission package (`docs/course/`) to a complete,
current, and internally consistent state for Software Architectures and
Development Methodologies.

The work is documentation and submission-artifact remediation only. It does not
change product behavior, model values, strategy rules, schemas, commands, or
runtime code.

## Current state

`docs/course/` is frozen at v1.2.0 (2026-11-16): six services, desktop shell,
nine containers, 2,118 tests, 24 checkers. The repository is at v2.6.0: seven
services, browser + command shell, ten long-running containers plus one-shots,
and current gate evidence. The course package also lacks an electronic
architecture diagram, General Notes, a full test inventory, a security
self-check, and complete Checkpoint E CI/CD/release/recovery ownership. See
`docs/course/` and `docs/architecture/`.

## Scope

Included:

- `docs/course/architecture/src/*.md` and its README
- `docs/course/methodology/src/*.md`, new General Notes, security self-check,
  full test inventory, and its README
- `docs/course/README.md`
- Architecture and flow diagram assets and references
- `docs/course/**/deliverables/*.pdf` rebuilt from source
- `docs/README.md` and root `README.md` course pointer if needed
- `tools/course/build_pdfs.sh` only if resource-path support is needed
- This plan and the matching AI transparency log

Excluded:

- Product code, services, schemas, migrations, model/strategy/execution/portfolio
  behavior, commands, contracts, or data
- Releases, tags, deployments, and historical records
- Written exam preparation

## Assumptions and uncertainty

- Current release is v2.6.0 at plan time; refresh to the actual current release
  and commit at execution time.
- The exact CD boundary for a self-hosted product must be stated honestly.
- The test inventory is a complete generated inventory, not only examples.
- Diagrams must be electronic and visible in Markdown and PDF.
- The human must be able to explain every claim and artifact in their own words.
- No product/model/strategy behavior change is planned; no Quant Validator record
  is required unless scope changes.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Use `docs/execution-plans/2027-01-01/cm0639-course-compliance-remediation.md`; no invented issue number | No issue created; human accepted plan and PR #1871 as the traceability record | Approved 2027-01-01 |
| D2 | Refresh course package to current release at execution | Must re-sync if release changes before submission | Approved 2027-01-01 |
| D3 | Commit SVG diagram source plus PNG/PDF rendering, embed in Markdown and PDF | May require `tools/course/build_pdfs.sh` resource-path change and full gate | Approved 2027-01-01 |
| D4 | Complete test inventory in `docs/course/methodology/test-inventory.md` | Large file, referenced from Checkpoint C | Approved 2027-01-01 |
| D5 | Add `00-general-notes.md` before checkpoints | Explicit work split, contribution, AI summary, gaps | Approved 2027-01-01 |
| D6 | Add `security-self-check.md` linked from checkpoints | Satisfies L23 slide 30 visibly | Approved 2027-01-01 |
| D7 | Update build script only if needed for diagrams | Any `tools/**` touch requires full gate | Approved 2027-01-01 |
| D8 | No changelog entry; course docs only | Record reason in PR | Approved 2027-01-01 |
| D9 | No new ADR; record methodology choice in Checkpoint B and link existing ADRs | Avoids record noise | Approved 2027-01-01 |
| D10 | One worktree/branch for the course package | One verification table and PR | Approved 2027-01-01 |
| D11 | Accept the PDF page counts as a documented exception (course prescribes no page cap) | General Notes 3, A 2, B 3, C 3, D 5, E 5, security 6 retained with their evidence appendices | Approved 2027-01-01 |

## Acceptance criteria

- [x] Course source files describe current release/topology and contain no
      unintended stale v1.2.0, six-service, desktop, or old-count claims.
- [x] Kata, characteristics, architecture description, and methodology
      checkpoints use one consistent requirement set (current R1–R8) and one
      client/service/topology story.
- [x] Architecture description has working code references and ADR links.
- [x] Electronic architecture and run-flow diagrams exist and appear in PDFs.
- [x] General Notes cover work split, contribution, AI summary, run/reproduction,
      reading map, and known gaps.
- [x] Checkpoints A–E satisfy their lecture and L23 requirements.
- [x] Security self-check covers threats/responses, allowed/denied tests and
      gaps, pipeline checks/owners, and residual-risk acceptance.
- [x] Full test inventory reconciles with gate evidence.
- [x] PDFs rebuild; required content and diagrams are present.
- [x] Governance checks and classified gate pass; full gate if tools touched.
- [x] AI transparency log and verification table are recorded.
- [x] Human acceptance, merge, and cleanup are completed.

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| 0 | Confirm filename/issue; inspect baseline; worktree already present; record baseline | Planner + Implementer | Approval | plan, worktree metadata | Baseline recorded | `git status`, `git worktree list` |
| 1 | Refresh architecture deliverables 01–05 | Implementer + Architect | Phase 0 | `docs/course/architecture/src/01`–`05` | Current architecture package | Content review, stale sweep |
| 2 | Create diagrams and embed | Implementer + Architect | Phase 1 | `docs/course/architecture/src/diagrams/**`, source Markdown, build script if needed | Diagrams in Markdown/PDF | PDF/image check; full gate if tools touched |
| 3 | Add General Notes and refresh Checkpoints A–C | Implementer + Requirements Analyst + Test Engineer | Phase 1 | `docs/course/methodology/src/**` | General Notes + A–C | L04/L08/L12 check |
| 4 | Refresh Checkpoints D–E and add security self-check | Implementer + Security + Release verifier | Phase 2/3 | `docs/course/methodology/src/**` | D–E + security self-check | L16/L20/L23 check |
| 5 | Produce full test inventory | Implementer + Test Engineer | Phase 0/3 | `docs/course/methodology/test-inventory.md`, checkpoint C | Complete test inventory | Count reconciliation |
| 6 | Update indexes, rebuild PDFs, stale sweep | Implementer | Phases 1–5 | course READMEs, docs indexes, PDFs | Rebuilt PDFs and indexes | `check --all`, PDF checks |
| 7 | Verify and review | Test Engineer + Code Reviewer + Security + Release verifier | Phases 0–6 | verification table, AI log, PR fields | Observed evidence; review records | No unresolved Fail/Blocked/Pending |
| 8 | PR, human acceptance, merge, cleanup | Implementer + Human | Phase 7 | PR, board, worktree metadata | Merged PR; clean worktree/branches | Git authorization; worktree check |

## Verification

| Check | Command | Expected |
|---|---|---|
| Worktree safety | `git status --short --branch`; `git worktree list` | Task worktree on task branch; project root stays on `main` |
| Stale sweep | `rg -n 'v1\.2\.0\|six services\|six binaries\|nine containers\|desktop shell\|desktop package\|2,118\|24 checkers\|apps/desktop-shell' docs/course` | Only intentional historical references, otherwise zero unintended hits |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Classified gate | `tools/gate.sh --changed <base>..<head>` | Correct mode; pass |
| Full gate if needed | `tools/gate.sh` | `gate passed: full`; observed counts recorded |
| Tooling | `bash tools/tooling-checks.sh` if tools touched | `tooling checks ok` |
| PDF build | `tools/course/build_pdfs.sh` | Exit 0; all PDFs rebuilt |
| PDF page counts | `pdfinfo docs/course/**/deliverables/*.pdf` | Approved page budgets |
| PDF content | `pdftotext` required strings; stale strings absent; diagram present | Current content and diagrams present |
| Test inventory | Re-run generation; compare counts with gate output | Full count matches; no partial sample |
| Diff | `git diff --check`; `git diff --stat`; full review | Only approved paths changed |
| Cleanup | `qr-governance worktree check <worktree>` | Cleanup passes; Done board item retained |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Stale content during edit | Pin baseline/release; refresh strings at Phase 6 | Update affected lines; rerun checks/PDFs |
| PDF/diagram failure | Test early; simple PNG/SVG; keep build script minimal | Fallback standalone diagram; record limitation/blocker |
| Full gate needed for tools change | Budget time; use worktree-local target | Run full gate; never skip |
| Inventory size | Generated grouped file; reconcile counts | Split sections; never partial sample |
| Out-of-scope change | Restrict to course docs; review diff | Revert and request new approval |
| Missing Git authorization | Stop at gate; do not commit/push/PR/merge without explicit authorization | Request authorization |
| Cleanup blocker | Run worktree check; stop stack; archive local data if reported | Preserve worktree and report blocker |

## Stop conditions

- Plan is not `Approved` by the human.
- A new course interpretation, dependency, contract, or product/code change is needed.
- PDF build cannot run and the submission cannot be produced.
- A verification row fails and the fix changes approved scope.
- Security or residual-risk acceptance needs the human.
- Commit, push, PR, merge, or destructive Git authorization is missing.
- Worktree/branch cleanup cannot be done safely.

## Verification table

At approval the implementation columns are blank. The Implementer fills
`Observed`; the Reviewer fills `Status`, `Reviewer`, and `Date`.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Phase 0 / baseline | Baseline commit, release, worktree and branch recorded | `git status --short --branch`; `git rev-parse HEAD`; `git worktree list` | Clean task worktree; baseline recorded | Branch `docs/cm0639-course-compliance` at `4cca5db3`, clean before edits; project root remains on `main`; worktree listed | Pass | Sequential verifier (same agent) | 2027-01-01 | Not independent; commit/PR not authorized |
| V2 | Phase 1 / `01-kata.md` | Four parts, one page, current users/constraints/non-goals, R1–R8 | Read file; `pdfinfo`; stale sweep | Current one-page kata | Rewritten to current v2.6.0 R1–R8/users/constraints; PDF 1 page; no stale v1.2.0/six-service hits | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V3 | Phase 1 / `02-architecture-characteristics.md` | Course characteristic selection with justified extras; SMART target/measurement/evidence; observed evidence | Read file; compare `docs/architecture/characteristics.md` | Consistent, measurable, sourced | 8 selected course-listed + 5 domain drivers + 4 deliberately not optimized; explicit counts; SMART targets with owner/when; observed evidence and limits; PDF 6 pages | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V4 | Phase 1 / `03-architecture-description.md` | Current seven services/planes/clients; code refs resolve; ADRs linked; no stale crate/app refs | `test -e` paths; `rg`; read diff | Valid references; current topology | Seven services/three planes/browser+shell; code/ADR links resolve; no `crates/quantrule-server` or `apps/desktop-shell`; PDF 5 pages | Pass | Sequential verifier (same agent) | 2027-01-01 | `quantrule-server` remains only as the real image name |
| V5 | Phase 1 / `04` and `05` | Current user journey/deployment/operations; no v1.2.0/desktop/nine-container claims | Read files; compare living docs | Current and consistent | v2.6.0 browser+shell, accounts/HTTPS, ten long-running containers, backup/rollback/release; PDFs 3/4 pages | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V6 | Phase 1 / consistency | R1–R8, service count, clients, characteristics and architecture agree | Cross-file fact check | No internal contradiction | R1–R8 and seven-service/client story consistent across architecture and methodology sources; stale sweep clean | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V7 | Phase 2 / diagrams | Architecture and flow diagrams exist, show required elements, embedded in Markdown/PDF | Source/PNG/PDF checks | Present and rendered | SVG+PNG diagrams exist; embedded in 03 and D; `pdfimages` shows architecture in 03 p2 and D p2/p3; required elements present | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V8 | Phase 3 / General Notes | Work split, named contributor, AI summary, how to run, reading map, gaps | Read file; link check | All items present | `00-general-notes.md`/PDF 3 pages: sole human contributor Santiago Rojas, contribution, AI summary, run map, reading map, gaps | Pass | Sequential verifier (same agent) | 2027-01-01 | Named contributor added in follow-up |
| V9 | Phase 3 / Checkpoint A | Problem, users, context, template claim, observation, limitation, current evidence | Read file; L04/L23 check | All explicit; current | Explicit problem/users/context; one-sentence template claim; observation/limitation; v2.6.0 evidence; PDF 2 pages | Pass | Sequential verifier (same agent) | 2027-01-01 | Spoken script 45–60 seconds |
| V10 | Phase 3 / Checkpoint B | SDLC choice/why, workflow/waits/feedback/change, observed/proposed/unknown, current evidence, lifecycle decision record fields | Read file; L08 check | Complete and current | All fields present incl. decision-record block and v2.6.0 evidence; PDF 3 pages | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V11 | Phase 3 / Checkpoint C | Five risks incl. non-test, effort matrix, behaviour evidence, review/AI/residual, current counts, inventory link | Read file; L12 check | Complete; counts match | Five risks incl. non-test control; Risk/Control/Effort/Residual; expected/observed/limit tests; review/AI/residual; inventory counts/link; PDF 3 pages | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V12 | Phase 4 / Checkpoint D | Current view, Q1–Q5, choices/trade-offs/unknowns/next change, diagram link | Read file; L16 check | Complete and current | Current seven-service view, Q1–Q5 answers, trade-offs/unknowns/next change, diagrams; PDF 5 pages | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V13 | Phase 4 / Checkpoint E | Reproducibility, CI/CD triggers/people/gates/owners, CD boundary, release signal/SLI/SLO/owner, recovery/state/effects, residual-risk owner/next check | Read file; L20/L23 check | Complete and accurate | Reproduce/Integrate/CD boundary/Release/SLI-SLO/Recover/Bound; owners, gates, recovery state/contracts/effects, residual owner/next check; PDF 5 pages | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V14 | Phase 4 / security self-check | Threats on diagram with responses; allowed/denied tests and gaps; CI/CD owners; residual-risk acceptance | Read file; security review pass | Complete and supported | 11 threat rows mapped to boundaries with response/evidence/residual; allowed/denied tests incl. SEC-08 gap; pipeline owners; human acceptance; PDF 6 pages | Pass | Sequential verifier (same agent) | 2027-01-01 | T2 test path corrected to `account_cases/signin.rs` in follow-up |
| V15 | Phase 5 / test inventory | Every Rust/Bun test listed incl. ignored; regeneration command; counts reconcile; referenced | Re-run generation; compare gate output | Full inventory; no partial sample | `test-inventory.md` (6,252 lines): 5,460 Rust (5,390 pass/70 ignored), 400 Bun pass, 250 e2e source titles; Rust and Bun names match current lists; e2e extraction command and 7 conditional skips documented | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V16 | Phase 6 / indexes | Course READMEs and docs index point to current artifacts, inventory, diagram, General Notes | Read files; link check | Findable and current | Course READMEs, `docs/README.md`, root `README.md` updated to v2.6.0 snapshot and new artifacts; governance link check ok | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V17 | Phase 6 / stale sweep | No unintended stale claims | `rg` command above | Zero unintended hits | Zero unintended v1.2.0/six-service/nine-container/2,118/24-checkers/apps/desktop-shell hits in source/PDF; only intentional "desktop distribution retired" statements | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V18 | Phase 6 / PDFs | All PDFs rebuild; page limits/content/diagrams present | `tools/course/build_pdfs.sh`; `pdfinfo`; `pdftotext`; `pdfimages -list` | Build pass; content pass | Build exit 0; 13 PDFs; page counts: kata 1, characteristics 6, architecture description 5, user journey 3, deployment 4, General Notes 3, overview 1, A 2, B 3, C 3, D 5, E 5, security self-check 6 (page exception D11); required terms and diagrams present; Santiago Rojas present in General Notes | Pass | Sequential verifier (same agent) | 2027-01-01 | Human-approved page exception 2027-01-01; detailed appendices retained |
| V19 | Phase 6 / governance | Links, terms, doc length, checkers pass | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` | `governance check ok` on the final follow-up tree including plan/log metadata edits | Pass | Sequential verifier (same agent) | 2027-01-01 | Final tree checked |
| V20 | Phase 6 / gate | Correct mode and observed result recorded; full gate if tools touched | `tools/gate.sh --explain`; `tools/gate.sh` | Pass in executed mode | `bash tools/gate.sh` exit 0: `gate passed: full`; 248 test binaries, 5,390 passed, 0 failed, 70 ignored; 400 Bun pass; governance/tooling checks ok | Pass | Sequential verifier (same agent) | 2027-01-01 | Full gate required because `tools/course/build_pdfs.sh` changed |
| V21 | Phase 7 / diff review | Only approved paths changed; no product/model/strategy changes | `git diff --check`; `git diff --stat`; full review | Clean, scoped diff | `git diff --check` exit 0; changed/new paths are course docs/PDFs/README pointers, build script, plan, AI log; no product/model/strategy code | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V22 | Phase 7 / specialist reviews | Test, code, security, release verifier passes recorded; limitations disclosed | Review notes | No unresolved finding | Same-agent sequential passes: Test Engineer commands/results, Code Reviewer diff/scope, Security/Privacy threats/claims vs security docs, Release/Operations deployment/CI-CD/recovery vs release/deployment/migrations docs | Pass | Sequential verifier (same agent) | 2027-01-01 | Sequential, not independent |
| V23 | Phase 7 / verification table | Observed evidence recorded; no unresolved Fail/Blocked/Pending | Read table | All Pass or Accepted risk | All verification rows Pass; human pre-submission actions recorded separately outside the verification table | Pass | Sequential verifier (same agent) | 2027-01-01 |  |
| V24 | Phase 7 / AI log and changelog | AI log complete; changelog decision and reason recorded | Read log; PR fields | Complete | `docs/ai-transparency-log/2027-01-01/cm0639-course-compliance-remediation.md` records scope/verification/learning and the merge/follow-up addendum; no changelog entry needed (course docs only) | Pass | Sequential verifier (same agent) | 2027-01-01 | Changelog reason recorded in PR #1871 |
| V25 | Phase 8 / PR and human acceptance | PR fields complete; human accepts/merges; board exception recorded; Done item retained | PR; board | Acceptance recorded | PR #1871 merged into `main` at `321d0b47` on 2027-01-01 17:00:54 UTC; human accepted; no issue exists or was created (PR body and plan record the exception); follow-up record corrections approved 2027-01-01 | Pass | Human acceptance via PR #1871 merge; sequential verifier | 2027-01-01 | No issue number authorized |
| V26 | Closure / cleanup | Worktree check passes; worktree and branches removed; board item retained | `qr-governance worktree check`; `git worktree list`; `git branch -a` | Cleanup complete | Original `docs/cm0639-course-compliance` worktree and local/remote branch removed; `git worktree list` and branch listing confirm no original worktree or branch remains | Pass | Sequential verifier (same agent) | 2027-01-01 | Follow-up record branch is separate |
| V27 | Closure / scope | No model/strategy behavior change; reason no Quant Validator required recorded | Diff; PR | Recorded | Only course docs/PDFs, README pointers, build script, plan, AI log changed; no Quant Validator required, reason recorded | Pass | Sequential verifier (same agent) | 2027-01-01 |  |

## Human pre-submission actions

These are human-owned hand-in checks, not repository verification rows. Santiago
Rojas owns them before submission; they are also recorded in
`docs/course/methodology/src/00-general-notes.md`.

- Confirm instructor read access and the full repository history.
- Confirm the Software Architectures and Development Methodologies deadlines and
  exam session.
- Confirm oral explanation readiness for every submitted claim and artifact.

## Closure addendum (2027-01-01)

A post-merge verification of the tree at `321d0b47` found record and
presentation gaps. Under the human's approval to proceed on 2027-01-01, the
following corrections were applied on branch
`docs/cm0639-course-compliance-followup`:

- Named contributor `Santiago Rojas` recorded in General Notes, project
  overview, Checkpoint B/E owners, and the security self-check owner.
- PDF page-count exception recorded (D11) in the methodology README and V18.
- Security self-check T2 test citation corrected to `account_cases/signin.rs`.
- Test inventory now states the exact 250-title e2e extraction command and the
  seven conditional skip guards; Rust and Bun names remain an exact match.
- Architecture characteristics state the exact selection counts (8
  course-listed, 5 domain-specific, 4 deliberately not optimized) and no longer
  use the unexplained `9+1+1` label.
- Plan and AI log updated with PR #1871 merge, branch/worktree cleanup, and the
  human-owned pre-submission actions moved out of the verification table.

Follow-up verification: `tools/course/build_pdfs.sh` exited 0 and rebuilt 13
PDFs; `pdfinfo` confirmed the page counts in V18; `pdftotext` found `Santiago
Rojas` in the General Notes PDF and the corrected citation in the security
self-check source; `pdfimages` still lists the architecture image in `03` and
both images in Checkpoint D; the e2e extraction command returns 250 titles; all
relative course links resolve; stale sweep leaves only the intentional
`desktop shell` retirement line; `qr-governance check --all` reports
`governance check ok`; `tools/gate.sh --changed main` reports
`gate passed: docs`; no product/model/strategy code changed.

## Related documents

- [`AGENTS.md`](../../../AGENTS.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/change-scope.md`](../../workflows/change-scope.md)
- [`docs/workflows/recordkeeping.md`](../../workflows/recordkeeping.md)
- [`docs/course/README.md`](../../course/README.md)
- [`docs/architecture/README.md`](../../architecture/README.md)
