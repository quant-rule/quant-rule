# Expert Assessment Workflow — AI Transparency Log

- Date: 2026-12-14 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/execution-plans/2026-12-14/expert-assessment-workflow.md`
- Claim type: ADR (Architecture Decision)

## Intent and boundary

The human approved an Expert Assessment workflow that packages a frozen,
self-contained dossier for an external expert, stores it in the repository in
Markdown and PDF, and records the expert's diagnosis in the same two formats.
This work adds the workflow, templates, documentation layout, a Rust builder and
checker, and the first dossier archive. It does not change model, strategy,
execution, portfolio, data, or runtime behaviour.

## Planned and implemented work

- Plan of record: `docs/execution-plans/2026-12-14/expert-assessment-workflow.md`.
- Workflow, templates, ADR, docs layout, record map, and AGENTS updates.
- Rust `qr-governance assessment build|render` and `--checker assessments`.
- First dossier `ASSESS-2026-12-14-01` from snapshot `241fc16dd1da290f946c470c0a8b5d9e52cf61a5`.
- Diagnosis directory and first-diagnosis contract; the actual expert answer is
  added when the human supplies it.

## Verification and evidence

Verified on 2026-12-14 in the task worktree:

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace --no-fail-fast`, and `RUSTDOCFLAGS="-D
  warnings" cargo doc --workspace --no-deps` passed.
- `tools/gate.sh` passed the full gate, including `qr-governance check --all`,
  Bun check, 335 Bun tests, and the browser production build.
- `cargo test -p quantrule-governance assessment::tests` passed 12 tests
  covering manifest validation, snapshot reads, exclusions, deterministic
  Markdown assembly, HTML rendering, diagnosis pairing, and refusal cases.
- The archived dossier `ASSESS-2026-12-14-01` contains 103 full-file sections
  (the briefing plus 102 files from snapshot `241fc16d`); every included-file
  hash matches the reference copy at `/home/zantgo/Proyectos/references/QuantRule`
  (102/102), `cmp` confirms the briefing is byte-identical, and the generated
  PDF has 1,283 pages with text extraction confirming the evidence part and file
  markers. The layout/searchable text was checked; visual page rendering was
  not independently inspected page by page.
- `qr-governance assessment render` was exercised on a one-page diagnosis
  fixture; Markdown/HTML output is deterministic, while LibreOffice PDF metadata
  timestamps changed the file hash between rebuilds as documented in the plan.
- The first full gate exposed two expected follow-ups: the checker-registry count
  test needed 41 after registering `assessments`, and the model-service
  regression oracle hash moved solely because the package version string became
  `2.1.0`; both were corrected and the full gate then passed.
- Role review was a sequential self-review pass in one session, not an
  independent agent or independent model judgment. No model, strategy,
  execution, portfolio, or runtime behaviour change is claimed.

## Learning

- The first dossier was assembled manually with a one-off local script. The
  repository workflow uses Rust and LibreOffice only, preserving the no-Python
  rule.
- A dossier must be a frozen snapshot: reading included files from
  `git show <snapshot_commit>:<path>` prevents later repository edits from
  silently changing a historical package.
- Repository-relative Markdown links inside the dossier would resolve against
  the dossier directory and fail the links checker; the builder therefore
  flattens local links to their visible text while preserving external URLs and
  leaving fenced and inline code untouched.
- LibreOffice PDF output is content-stable but metadata timestamps can change
  its byte hash on rebuild; the manifest records the exact archived PDF hash at
  build time.
