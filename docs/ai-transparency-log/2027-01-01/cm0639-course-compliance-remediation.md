# AI Transparency Log — CM0639 Course Compliance Remediation

- Date: 2027-01-01 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Work item: `docs/course/` course compliance remediation
- Plan: `docs/execution-plans/2027-01-01/cm0639-course-compliance-remediation.md`
- Claim type: Behaviour Claim

## Intent and boundary

The human approved the course compliance remediation plan after a read-only gap
analysis against the CM0639 Software Architectures and Development Methodologies
project requirements. The work brings the course package from the stale v1.2.0
snapshot to the current v2.6.0 repository state, adds electronic architecture
and run-flow diagrams, General Notes, a security self-check, a complete test
inventory, and updated Checkpoints A–E.

Boundary: documentation, diagrams, generated PDFs, and one course PDF build
script change only. No product code, service, schema, model, strategy,
execution, portfolio, command contract, release, tag, or data was changed. No
commit, push, PR, merge, release, or deployment was performed; the worktree
changes remain for human review and explicit Git authorization. No issue number
was invented; the plan records the issue as pending human confirmation.

## Proposed vs implemented

Implemented in the task worktree:

- Rewrote `docs/course/architecture/src/01-kata.md` through
  `05-deployment-and-operations.md` to the current v2.6.0 seven-service,
  browser + CLI, Postgres/MinIO/RabbitMQ, accounts/profiles, no-desktop story.
- Added `docs/course/architecture/src/diagrams/system-architecture.svg/.png`
  and `run-flow.svg/.png`; embedded them in the architecture description and
  Checkpoint D.
- Added `docs/course/methodology/src/00-general-notes.md` (work split, named
  contributor, AI summary, run map, reading map, gaps), rewrote
  `00-project-overview.md` and Checkpoints A–E, and added
  `security-self-check.md`.
- Added `docs/course/methodology/test-inventory.md`: 5,460 Rust test names
  (70 ignored separately), 400 Bun unit tests, and 250 Playwright e2e source
  titles; generation commands and limits are recorded in the file.
- Updated course READMEs, `docs/README.md`, and the root `README.md` pointer.
- Updated `tools/course/build_pdfs.sh`: date 2027-01-01 and `--resource-path`
  so embedded diagrams resolve in pandoc.
- Wrote the execution plan and this AI log.

No product behavior change was proposed or implemented.

## Verification and evidence

Observed on the task worktree at baseline `4cca5db3` (branch
`docs/cm0639-course-compliance`):

- `tools/course/build_pdfs.sh` → exit 0; 13 course PDFs rebuilt. Final page
  counts: kata 1, characteristics 6, architecture description 5, user journey
  3, deployment 4, General Notes 3, overview 1, Checkpoint A 2, B 3, C 3,
  D 5, E 5, security self-check 6. No course page cap is claimed; the kata
  fits one page and Checkpoint A's spoken script is 45–60 seconds.
- `pdfimages -list` confirmed the architecture image in
  `03-architecture-description.pdf` and both architecture/run-flow images in
  `checkpoint-d-architecture-changeability.pdf`.
- `pdftotext` across all course PDFs: required content present (v2.6.0, seven
  services, R1–R8, Q1/Q5, CI/CD, SLI/SLO, threat, 5,460, 400,
  reviewer-executed); no unintended stale v1.2.0, six-service, nine-container,
  2,118, 24-checkers, or desktop-shell hits.
- `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` → 5,460 test
  lines; `--list --ignored` → 70 ignored lines.
- `cd apps/web && bun install --frozen-lockfile` then `bun test --reporter=junit
  --reporter-outfile=/tmp/opencode/bun-tests.xml` → 400 pass, 0 fail across 66
  files.
- `bash tools/gate.sh` → exit 0; `gate passed: full`; 248 test binaries,
  5,390 passed, 0 failed, 70 ignored; governance check ok; 400 Bun tests pass;
  svelte-check 0 errors/0 warnings; Vite build passed; tooling checks ok.
  Full gate was required because `tools/course/build_pdfs.sh` changed
  (`tools/**` is full scope under `docs/workflows/change-scope.md`).
- `qr-governance check --all` → `governance check ok` after source edits and
  again after this log/plan metadata update (recorded in the plan table).
- `git diff --check` → exit 0; changed paths are limited to course docs/PDFs,
  README pointers, `tools/course/build_pdfs.sh`, the plan, and this log. No
  product/model/strategy code changed; no Quant Validator record required.

Limits: live composed, multi-host, HA, and DR tiers were not run for this
docs-only change; the v2.6.0 release note records the release workflow's tiers.
The e2e titles are source-declared, not a claim that every parameterized case
was executed on this machine. Cross-machine determinism remains
reviewer-executed. Commit, push, PR, merge, board transition, and cleanup remain
pending explicit Git authorization and human acceptance.

## Learning and rejected/corrected items

- Kept the course package aligned with living docs rather than copying stale
  v1.2.0 claims; used actual v2.6.0 release facts and current module-map paths.
- Rejected treating the pinned `quantrule-server` image name as a stale crate
  reference: it is the current image name in `docs/architecture/deployment.md`;
  only the old crate path was removed.
- Rejected claiming cross-machine determinism or hosted production
  availability; the documents state the reviewer-executed boundary and the
  self-hosted CD boundary explicitly.
- Corrected draft path typos in the execution-plan links, general-notes
  architecture links, and the checkpoint links before governance verification.
- Trimmed the kata twice to meet the one-page requirement after `pdfinfo`
  showed a two-page draft.
- Rejected using the full Playwright source list as proof of execution; the
  inventory states the extraction method and CI evidence boundary.
- Sequential role passes (Test Engineer, Code Reviewer, Security/Privacy
  Reviewer, Release/Operations Verifier) were performed by the same agent; they
  are disclosed as sequential, not independent review.
- No Quant Validator record is required because no model or strategy behavior
  changed.
