# v2.8.0 Release Preparation

- Status: In Progress
- Date: 2027-01-02 (UTC)
- Issue: none — no issue number authorized or invented; this plan and the release PR are the traceability record
- Claim type: Behaviour Claim
- Owner: Orchestrator / Release / Operations Verifier
- Workflow: [Release & Operations](../../workflows/release-operations.md) + [Execution Plan](../../workflows/execution-plan.md)
- Approved: Human instruction `aprove proceed` on 2027-01-02 (UTC) following the verified course-teachings closure, exercising the conditional instruction to tag the next minor release after the closure passed
- AI log: [`docs/ai-transparency-log/2027-01-02/v2-8-0-release.md`](../../ai-transparency-log/2027-01-02/v2-8-0-release.md)

## 1. Intent

Prepare the next minor release, `v2.8.0`, after the merge of the
course-teachings integration and verification closure on `2027-01-02`. The
release aligns the product version and living release markers, adds the
matching changelog section and Prepared release note, refreshes the course
package to name the current release, and passes the full workspace gate before
the annotated tag is created.

No product behavior, model, strategy, execution, portfolio, schema, migration,
dependency, command, or contract-shape change is part of this work.

## 2. Current state

- `main` is at `0675e3d0` (PR #1879 merged); the current release tag is `v2.7.0`
  (2027-01-02).
- Post-`v2.7.0` merged scope: course-teachings integration (`CM0474`/`CM0546`/
  `CM0631`/`CM0639`), gap closure, final correctness closure, closure records,
  and the verification closure that closed G1–G14. Full gate on the closure
  commit passed (5,481 passed, 0 failed, 70 ignored; Bun 404 pass).
- The workspace version is `2.7.0`; no `v2.8.0` release note, changelog section,
  or release-index entry exists.
- Course package inventory is current at 5,551 Rust names / 70 ignored / 404
  Bun / 250 e2e with 13 rebuilt PDFs; release refresh updates release markers
  and rebuilds PDFs without changing course evidence scope.

## 3. Scope

Included:

- Version alignment to `2.8.0` in `Cargo.toml`, `Cargo.lock`,
  `apps/web/package.json`, `contracts/client-surface.json`, and the generated
  contract artifacts (client contract hash, generated TypeScript, parity
  fixtures, command tables).
- Living release markers in `AGENTS.md`, `README.md`, `docs/architecture/`,
  `docs/config/`, `docs/manual/`, `docs/tutorials/`, `docs/workflows/templates/`,
  and `docs/README.md`; course package release markers and PDF refresh.
- `CHANGELOG.md` `## [Unreleased]` -> `## [2.8.0] - 2027-01-02` and
  `docs/releases/README.md` current release, tag table/map, and changelog
  alignment; new `docs/releases/2027-01-02/v2.8.0.md` Prepared note, this plan,
  and the AI log.
- Full gate, classified gate, release-note resolution, PR, merge, annotated tag,
  tag workflow verification, post-release evidence record, and cleanup.

Excluded:

- Product code or behavior changes; model/strategy/execution/portfolio edits;
  schema, migration, dependency, command, or contract-shape changes.
- Moving, deleting, or reusing a published tag or editing released notes.
- Deployment to an operator host; `v2.8.0` is published as image digest, SBOM,
  CVE report, and GitHub release assets.

## 4. Claim, evidence, and limit

- Claim: `v2.8.0` accurately identifies the verified post-`v2.7.0` tree and
  preserves the deterministic signal path, API contract, schema, and
  dependency set.
- Evidence: version/contract checks, release-index resolution, prepared release
  note, full gate, course inventory/PDF reconciliation, and release workflow
  evidence.
- Limit: no hosted production traffic, signed image, Real HA, or independent
  cross-machine verification is claimed; D5/D6 remain recorded residual risks.

## 5. Abuse cases and security acceptance

- Abuse cases: version-marker drift, generated contract drift, stale release
  note or changelog, unsupported OS claim, secret/unsafe artifact in release
  tree.
- Security acceptance: version/checkers agree; generated contract current;
  release note states unsigned boundary and residual risks; no secret or new
  privileged surface added; full gate and release workflow pass.

## 6. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Prepare release `v2.8.0` dated 2027-01-02 | Next minor tag after `v2.7.0` | Conditional human instruction + `aprove proceed` after closure |
| D2 | Include the merged course-teachings integration and verification closure in the release scope | Release note describes the complete `v2.7.0..main` delta | Human instruction |
| D3 | Refresh course package release markers to `v2.8.0` and rebuild the 13 PDFs while keeping the `v2.6.0` submission baseline identified | Course evidence stays coherent with the living release; no new evidence scope | Human instruction |
| D4 | Use the standard Prepared release note; fill commit, digest, SBOM, and CVE evidence in the post-release record | Tag workflow supplies supply-chain evidence | Release & Operations workflow |

## 7. Work breakdown

| Phase | Work | Role | Paths / outputs |
|---|---|---|---|
| WP1 | Plan and approval record | Orchestrator | this plan, AI log |
| WP2 | Version alignment and contract regeneration | Release verifier + Implementer | `Cargo.toml`, `Cargo.lock`, `apps/web/package.json`, `contracts/client-surface.json`, generated contract artifacts, model-service oracle hash |
| WP3 | Release records and living markers | Implementer + Release verifier | `CHANGELOG.md`, `docs/releases/2027-01-02/v2.8.0.md`, `docs/releases/README.md`, living docs, course markers/PDFs, README, AI log |
| WP4 | Verification | Test Engineer + Code Reviewer + Release verifier | targeted checks, full gate, inventory/PDF reconciliation |
| WP5 | Release closure | Release verifier + Human | PR, merge, annotated tag, release workflow, post-release evidence record, cleanup |

## 8. Risk control matrix

| Risk | Control | Effort | Residual risk | Owner | Review point |
|---|---|---|---|---|---|
| Version marker drift | Governance `version`/`current-release` checkers and contract regeneration; leave history | Medium | None if checker green | Release verifier | WP2/WP3 |
| Course package drift | Update markers, rebuild 13 PDFs, verify extents/counts | Low | PDF build requires Docker | Release verifier | WP3 |
| Release note/audit checker failure | Follow prepared note contract and release template; name audit/security paths | Low | Supply-chain fields pending until tag workflow | Release verifier | WP3/WP4 |
| Tag workflow failure | Tag only after main CI green; recover via `release_tag` dispatch; never move published tag | Medium | CI/CVE gate may require recovery | Release verifier | WP5 |
| Cleanup blocker | Run `qr-governance worktree check`; stop stack if reported | Low | Archive local data if reported | Release verifier | WP5 |

## 9. Stop conditions

- A product behavior, model, strategy, or contract-shape change is needed.
- A tag or release is published or the release workflow fails without a
  documented recovery path.
- A governance, audit, or full-gate check fails outside approved scope.
- Cleanup blocker or unresolved release risk.

## 10. Verification

| Check | Command | Expected |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | Clean |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | No warnings |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Contract | `cargo run -q -p quantrule-governance -- contract check` | `contract ok` |
| Release note resolution | `cargo run -q -p quantrule-governance -- release note --tag v2.8.0` | resolves v2.8.0 note |
| Full gate | `tools/gate.sh` | `gate passed: full`; counts recorded |
| Course PDFs | `tools/course/build_pdfs.sh`; `pdfinfo`; `pdftotext` | 13 PDFs rebuilt; current counts |
| Inventory | Re-run documented Rust/Bun/e2e extraction | Exact counts/names reconcile |
| Diff hygiene | `git diff --check`; `git diff --name-only` | Clean; release metadata only |
| Cleanup | `qr-governance worktree check <worktree>` | Clean after merge |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | WP2 version | Workspace, web, contract, lockfile, generated artifacts are `2.8.0` | `cargo metadata --no-deps`; `check --checker version`; `contract check` | All agree on `2.8.0`; generated artifacts current | `cargo metadata --no-deps` reports 2.8.0; `contract generate --write`; `contract check` -> `contract ok: 111 commands, 161 views, 51 errors`; `check --all` ok | Pass | Release verifier | 2027-01-02 | — |
| V2 | WP3 records | Changelog, release note, release index, tag map, living markers and course package aligned | `check --all`; `release note --tag v2.8.0`; PDF checks | `governance check ok`; note resolves; 13 PDFs current | `check --all` -> `governance check ok`; release note resolves `docs/releases/2027-01-02/v2.8.0.md`; 13 PDFs rebuilt, pages 1/6/5/3/4 and 3/1/2/3/3/5/5/6, refreshed sources/PDFs name v2.8.0; inventory 5,551 Rust / 70 ignored / 404 Bun / 250 e2e | Pass | Release verifier | 2027-01-02 | — |
| V3 | WP3 note | Prepared note records scope, verification, risks, rollback, changelog, audit and security reviews | read note; `check --all` | Prepared note accepted | Prepared note updated with actual gate/course evidence; `check --all` ok | Pass | Release verifier | 2027-01-02 | — |
| V4 | WP4 full gate | Full gate passes in release worktree | `tools/gate.sh` | `gate passed: full`; counts recorded | `gate passed: full with CARGO_TARGET_DIR=.../target/gate`; 5,481 passed, 0 failed, 70 ignored; 404 Bun pass; governance/tooling ok | Pass | Test Engineer | 2027-01-02 | — |
| V5 | WP4 diff | Diff limited to release metadata/docs/course PDFs and model oracle hash | `git diff --check`; `git diff --stat`; review | Clean scoped diff | `git diff --check` clean; diff limited to version/contract/generated artifacts, model oracle hash, release records/living markers, and course sources/13 PDFs | Pass | Code Reviewer | 2027-01-02 | — |
| V6 | WP5 PR and merge | Release PR merged to `main`; tagged merge commit | PR URL; `git rev-parse` | Merged release prep on `main` |  | Pending | Release verifier |  |  |
| V7 | WP5 tag and workflow | Annotated `v2.8.0` on `main`; release workflow success; evidence recorded | `git cat-file -t`; `gh release view`; release note update | Tag annotated, workflow success, note `Released` |  | Pending | Release verifier |  |  |
| V8 | WP5 cleanup | Worktree check passes; task worktree and branches removed | `qr-governance worktree check <worktree>`; `git worktree list`; `git branch -a` | Cleanup complete |  | Pending | Release verifier |  |  |

## Related documents

- [`AGENTS.md`](../../../AGENTS.md)
- [`docs/workflows/release-operations.md`](../../workflows/release-operations.md)
- [`docs/releases/README.md`](../../releases/README.md)
- [`course-teachings-verification-closure.md`](course-teachings-verification-closure.md)
