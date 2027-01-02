# v2.7.0 Release Preparation

- Status: Verified
- Date: 2027-01-02 (UTC)
- Issue: none — no issue number authorized or invented; this plan and the release PR are the traceability record
- Claim type: Behaviour Claim
- Owner: Orchestrator / Release / Operations Verifier
- Workflow: [Release & Operations](../../workflows/release-operations.md) + [Execution Plan](../../workflows/execution-plan.md)
- Approved: Human instruction `aprove proceed` on 2027-01-02 (UTC), approving `Authorize v2.7.0 release prep`
- AI log: [`docs/ai-transparency-log/2027-01-02/v2-7-0-release.md`](../../ai-transparency-log/2027-01-02/v2-7-0-release.md)

## 1. Intent

Prepare the next minor release, `v2.7.0`, on `main` after the `v2.6.0` release.
The release records the two post-`v2.6.0` whole-project audit remediations
(PRs #1869 and #1870) and the verified CM0639 course-compliance package
(PRs #1871 and #1872). It aligns the product version and living release
markers, adds the matching changelog section and prepared release note, and
passes the full workspace gate before the annotated tag is created.

No product behavior, model, strategy, execution, portfolio, schema, migration,
dependency, command, or contract-shape change is part of this work.

## 2. Current state

- `main` is at `f8dd5205`; the current release tag is `v2.6.0` (2026-12-31).
- Ten commits follow `v2.6.0`: the two audit-remediation merges (`8e866a35`,
  `a4bc0d98` and their merges) and the CM0639 course-compliance merges
  (`d78df59c`, `487fa344` and their merges).
- The workspace version is `2.6.0`; no `v2.7.0` release note, changelog section,
  or release-index entry exists.
- The CM0639 course package is verified and pinned to its `v2.6.0` snapshot.

## 3. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Prepare release `v2.7.0` dated 2027-01-02 | Next minor tag after `v2.6.0` | Human instruction 2027-01-02 |
| D2 | Include the post-`v2.6.0` audit remediations and the CM0639 package in the release scope | Release note describes the complete `v2.6.0..main` delta | Human instruction 2027-01-02 |
| D3 | Keep the CM0639 course package at its verified `v2.6.0` snapshot; record that snapshot boundary in the release note | No course source/PDF regeneration in this release; course evidence remains the verified `v2.6.0` release note | Human instruction 2027-01-02 |
| D4 | Use the standard Prepared release note; fill commit, digest, SBOM, and CVE evidence in the post-release record | Tag workflow supplies supply-chain evidence | Release & Operations workflow |

## 4. Scope

Included:

- Version alignment to `2.7.0` in `Cargo.toml`, `Cargo.lock`,
  `apps/web/package.json`, `contracts/client-surface.json`, and the generated
  contract artifacts (client contract hash, generated TypeScript, parity
  fixtures, command tables).
- Living release markers in `AGENTS.md`, `README.md`, `docs/architecture/`,
  `docs/config/`, `docs/manual/`, `docs/tutorials/`, and the workflow template.
- `CHANGELOG.md` `## [Unreleased]` -> `## [2.7.0] - 2027-01-02` and
  `docs/releases/README.md` current release, tag map, and changelog alignment.
- New `docs/releases/2027-01-02/v2.7.0.md` note, this plan, and the AI log.
- Full gate, classified gate, release-note resolution, PR, merge, annotated
  tag, tag workflow verification, post-release evidence record, and cleanup.

Excluded:

- Product code or behavior changes; model/strategy/execution/portfolio edits;
  schema, migration, dependency, command, or contract-shape changes.
- CM0639 course source or PDF edits (D3).
- Moving, deleting, or reusing a published tag or editing historical releases.
- Deployment to an operator host; `v2.7.0` is published as image digest, SBOM,
  CVE report, and GitHub release assets.

## 5. Acceptance criteria

1. Version `2.7.0` is consistent across workspace, web package, contract, and
   generated contract artifacts.
2. Living release markers, `docs/releases/README.md`, `CHANGELOG.md`, and the
   release map name `v2.7.0` consistently; `release note --tag v2.7.0` resolves
   to `docs/releases/2027-01-02/v2.7.0.md`.
3. The release note records scope, verification, risks, rollback, tag, and
   changelog link, with `Status: Prepared` and pending supply-chain fields
   until the tag workflow supplies evidence.
4. `qr-governance check --all`, `qr-governance contract check`, classified gate,
   and `tools/gate.sh` full pass on the final release-prep tree; observed test
   counts are recorded.
5. Release PR merges to `main`; annotated `v2.7.0` tag is pushed from the merge
   commit; the release workflow succeeds and the post-release record marks the
   note `Released` with commit, image digest, SBOM, and CVE evidence.
6. Task worktree and local/remote task branches are removed after completion;
   no unrelated changes are present.

## 6. Work breakdown

| Phase | Work | Role | Paths / outputs |
|---|---|---|---|
| WP1 | Plan and approval record | Orchestrator | this plan |
| WP2 | Version alignment and contract regeneration | Release verifier + Implementer | `Cargo.toml`, `Cargo.lock`, `apps/web/package.json`, `contracts/client-surface.json`, generated contract artifacts |
| WP3 | Release records and living markers | Implementer + Release verifier | `CHANGELOG.md`, `docs/releases/2027-01-02/v2.7.0.md`, `docs/releases/README.md`, living docs, AI log |
| WP4 | Verification | Test Engineer + Code Reviewer + Release verifier (sequential disclosed passes) | verification table, gate evidence |
| WP5 | Release closure | Implementer + Human | PR, merge, annotated tag, release workflow, post-release evidence record, cleanup |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | WP2 / version | Workspace, web, contract, lockfile, generated artifacts are `2.7.0` | `cargo metadata --no-deps`, `qr-governance check --checker version`, `contract check` | All agree on `2.7.0`; generated artifacts current | `Cargo.toml`, `Cargo.lock`, `apps/web/package.json`, `contracts/client-surface.json`, generated contract hash/TypeScript updated; `contract check` ok; `check --all` ok | Pass | Sequential verifier (same agent) | 2027-01-02 | Contract hash `d4583825...`; model oracle hash regenerated for version string |
| V2 | WP3 / release records | Changelog, release note, release index, tag map, living markers are aligned | `qr-governance check --all`; `qr-governance release note --tag v2.7.0` | `governance check ok`; note resolves | `governance check ok`; `release note --tag v2.7.0` resolves `docs/releases/2027-01-02/v2.7.0.md`; changelog, index, map, and living markers updated | Pass | Sequential verifier (same agent) | 2027-01-02 |  |
| V3 | WP3 / release note | Scope, verification, risks, rollback, changelog, audit status, security reviews present | read note; `qr-governance check --checker releases`, `--checker release-audit` | Prepared note accepted; names audit and security reviews | Prepared note records scope, full-gate evidence, risks, rollback, changelog, audit baseline, and both security review paths; release checks pass | Pass | Sequential verifier (same agent) | 2027-01-02 | Supply-chain fields pending until tag workflow |
| V4 | WP4 / contract | Contract and generated surfaces current | `qr-governance contract check` | `contract ok` | `contract ok: 111 commands, 161 views, 51 errors` | Pass | Sequential verifier (same agent) | 2027-01-02 |  |
| V5 | WP4 / full gate | Full gate passes in worktree | `tools/gate.sh` | `gate passed: full`; counts recorded | `gate passed: full`; 248 test binaries, 5,390 passed, 0 failed, 70 ignored; 400 Bun tests pass; governance and tooling checks ok | Pass | Sequential verifier (same agent) | 2027-01-02 | Initial gate exposed the expected version-string model oracle hash; hash updated and full gate rerun green |
| V6 | WP4 / diff | Diff limited to release prep and no unintended files | `git diff --check`, `git diff --stat`, full review | Clean scoped diff | `git diff --check` clean; 49 modified files plus plan/log/note are version markers, contract artifacts, changelog, release records, model oracle hash, and README/make output; no product behavior change | Pass | Sequential verifier (same agent) | 2027-01-02 | Course package remains v2.6.0 snapshot by D3 |
| V7 | WP5 / PR and merge | PR merged to `main`; tagged merge commit | PR URL; `git rev-parse` | Merged release prep on `main` | PR #1873 merged as `913c207608def61a35920ce3d6e53e41e366aad6`; main CI run `53261502999` success | Pass | Sequential verifier (same agent) | 2027-01-02 |  |
| V8 | WP5 / tag and workflow | Annotated `v2.7.0` on `main`; release workflow success; evidence recorded | `git cat-file -t`, `gh release view`, release note update | Tag annotated, workflow success, note `Released` | Annotated `v2.7.0` tag points to `913c2076`; Release run `53262613447` success across Gate, Browser/tooling, CLI Linux/Windows, Image/SBOM/CVE gate, Publish; image digest `sha256:0be0612a...`, SBOM sha256 `ad88b21a...`, CVE scan sha256 `9e0eb1bf...` (0 Critical, 47 High, 34 Medium, 9 Low); GitHub release published; release note marked `Released` | Pass | Sequential verifier (same agent) | 2027-01-02 | Post-release evidence record updates the prepared note |
| V9 | WP5 / cleanup | Worktree check passes; task worktree and branches removed | `qr-governance worktree check <worktree>`; `git worktree list`; `git branch -a` | Cleanup complete | Release-prep worktree check clean; worktree and local/remote `chore/release-v2-7-0` branch removed; evidence worktree/branch removed after this evidence merge; tag retained | Pass | Sequential verifier (same agent) | 2027-01-02 | Sequential, not independent |

## 8. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Version marker drift | Use governance checkers and contract regeneration; update current markers only, leave history | Fix marker/regenerate and rerun gate |
| Release note/audit checker failure | Follow the release template; name the audit IDs and security review paths | Correct note and rerun checker |
| Generated contract drift | Run `qr-governance contract generate --write` and `contract check` | Re-run generator |
| Gate failure | Run full gate before PR; no test weakening | Fix within release scope or stop for human direction |
| Tag workflow failure (CVE/composed/etc.) | Tag only after main CI green; note Prepared pending evidence | Recover via `release.yml` `release_tag` dispatch; never move a published tag |
| Cleanup blocker | Run `qr-governance worktree check`; stop stack if reported | Archive local data if reported; do not remove until clean |

## 9. Stop conditions

- A product behavior, model, strategy, or contract-shape change is needed.
- A tag or release is published or the release workflow fails without a
  documented recovery path.
- A governance, audit, or full-gate check fails outside approved scope.
- The human has not confirmed acceptance of the release or its residual risks.
