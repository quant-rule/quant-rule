# Expert Assessment Workflow and First Self-Contained Dossier

- Status: Verified
- Approved: Human, 2026-12-14 (UTC)
- Date: 2026-12-14 (UTC)
- Issue: none assigned; descriptive branch slug `feat/expert-assessment-workflow`
- AI log: [`docs/ai-transparency-log/2026-12-14/expert-assessment-workflow.md`](../../ai-transparency-log/2026-12-14/expert-assessment-workflow.md)
- Claim type: `ADR (Architecture Decision)`
- Owner: Orchestrator (plan), Requirements Analyst + Architect (workflow), Implementation Agent (builder), Test Engineer (verification), Code Reviewer (review), Human (approval, expert handoff)
- Workflow: [Execution Plan](../../workflows/execution-plan.md), with [Requirements & Design](../../workflows/requirements-design.md) and [Recordkeeping](../../workflows/recordkeeping.md)
- Contract: `AGENTS.md` sections 2, 3, 4, 5, 6, 7, 9, 11, 12, 13, 14
- Related: [workflow index](../../workflows/README.md), [recordkeeping](../../workflows/recordkeeping.md), [docs index](../../README.md), [decision layers](../../architecture/decision-layers.md)

## 0. Workflow selection

| Work | Workflow | Why |
|---|---|---|
| Define the Expert Assessment workflow, record kind, and templates | Requirements & Design + Execution Plan | A new workflow, records kind, documentation layout, and approval gates are human-approved methodology changes |
| Add the Rust assessment builder and checker | Execution Plan | It is substantial developer tooling with deterministic output, filesystem and Git access, and tests |
| Archive the first dossier | Expert Assessment workflow (new) | It is the first application of the workflow; it packages the existing QuantRule model dossier |
| Add the expert diagnosis when received | Expert Assessment workflow | The diagnosis is an external expert record; it is stored in Markdown and PDF and routed to existing workflows |

This is one execution plan. The workflow document, builder, checker, and first dossier may be delivered in separate PRs if review benefits, but the plan remains the single record.

## 1. Intent

Create a repeatable **Expert Assessment Workflow** for AI coding agents to run
when the human asks for an external expert assessment. The workflow packages a
frozen system snapshot into one self-contained dossier, addressed to the expert,
with the system, architecture, subject, evidence, constraints, blockers,
options, and questions explained from first principles. It copies every needed
document, code file, test, config, registry, and report **in full**, not as
references, into one merged Markdown document and one PDF.

The workflow must also define how the expert's answer is stored: always as
Markdown and PDF under `docs/assessments/diagnosis`.

The workflow is **read-only on the system** and does not create findings or
changes. Expert recommendations are triaged into existing workflows (Audit,
Refactor, Requirements & Design, Model Research, Strategy Research, Portfolio
Research, Data Lifecycle, ADR, or stop/no-edge).

## 2. Current state

- The first QuantRule expert dossier was assembled manually on 2026-12-14:
  - source copies: `/home/zantgo/Proyectos/references/QuantRule` (103 files);
  - export: `/home/zantgo/Proyectos/references/export/QuantRule-Expert-Briefing-and-System-Dossier.pdf` (1,381 pages, 14 MB) and its HTML source;
  - the briefing is `EXPERT_BRIEFING.md`.
- There is no assessment workflow in `docs/workflows/`, no assessment record
  kind in `docs/README.md` or `docs/workflows/recordkeeping.md`, and no
  `docs/assessments/` tree.
- There is no Rust builder or checker. The first dossier was built with a
  one-off local script and LibreOffice. Python is not allowed in the repository,
  gate, CI, release, or product image.
- The repository already tracks PDFs in `docs/course/*/deliverables/`, so
  tracking assessment PDFs is consistent with repository practice.
- The workflow index rule says: “Do not add a workflow for every noun. Add one
  where the wrong route would contaminate evidence or violate a gate.” External
  assessment packaging is such a boundary: an assessment is not an audit, a
  refactor, or a research run, and its evidence must remain a frozen snapshot.

## 3. Scope

Included:

- New workflow `docs/workflows/expert-assessment.md` with stages, roles,
  artifacts, inclusion profiles, evidence rules, gates, stop conditions, and
  verification.
- Templates for the assessment briefing and manifest.
- Documentation layout and records:
  - `docs/assessments/README.md`
  - `docs/assessments/dossier/`
  - `docs/assessments/diagnosis/`
  - updates to `docs/README.md`, `docs/workflows/README.md`,
    `docs/workflows/recordkeeping.md`, and `AGENTS.md` sections 5 and 11.
- Rust tooling in `quantrule-governance`:
  - `qr-governance assessment build`
  - `qr-governance assessment render`
  - `qr-governance check --checker assessments`
- First archived dossier:
  - `docs/assessments/dossier/ASSESS-2026-12-14-01.briefing.md`
  - `docs/assessments/dossier/ASSESS-2026-12-14-01.manifest.json`
  - `docs/assessments/dossier/ASSESS-2026-12-14-01.md`
  - `docs/assessments/dossier/ASSESS-2026-12-14-01.pdf`
- Diagnosis storage contract and directory:
  - `docs/assessments/diagnosis/README.md`
  - when the expert answers:
    - `docs/assessments/diagnosis/ASSESS-2026-12-14-01.md`
    - `docs/assessments/diagnosis/ASSESS-2026-12-14-01.pdf`

Excluded:

- Any change to model, strategy, execution, portfolio, data, or runtime
  behaviour.
- New research runs, new evidence claims, new baselines, or any edge/EV claim.
- Running new backtests or model research as part of dossier assembly.
- Sending the dossier to the expert (human action).
- Inventing or paraphrasing the expert's diagnosis; the workflow records the
  response as provided, with a minimal metadata header.
- Shipping raw candle CSVs, secrets, private keys, credentials, local scratch,
  `target/`, or `node_modules/` in a dossier.
- Git LFS or a new dependency; PNG/PDF already exist in the repository.
- Product client parity; the builder is developer/governance tooling, not a
  product command.

## 4. Assumptions and uncertainty

- `git show <snapshot_commit>:<path>` is available in the agent environment and
  can read every included text file from the recorded snapshot without checking
  out the commit. This makes the dossier reproducible from the snapshot commit
  and the new manifest/briefing files.
- `libreoffice --headless --convert-to pdf` is available on the machine that
  builds the dossier. It is not a product or CI dependency; unit tests stop at
  Markdown/HTML. The workflow records the PDF build command and page count.
- The existing dossier's 102 repository files are from main at commit
  `241fc16dd1da290f946c470c0a8b5d9e52cf61a5` (PR #1691 merge). The new
  assessment workflow changes documentation and governance code, not those 102
  source files; the snapshot remains valid and reproducible.
- A 14 MB/1,381-page PDF is acceptable in Git for a rare, high-value assessment.
  The workflow records page count and file size, allows volume splitting when a
  dossier becomes unwieldy, and never hides a large file from the manifest.
- The workflow is a packaging/record workflow, not a new decision authority.
  The expert's response is evidence; the human decides and routes it.
- The first diagnosis is not yet available. The diagnosis directory, contract,
  and template are delivered now; the first diagnosis files are added when the
  human supplies the expert's answer.

## 5. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Add an **Expert Assessment Workflow** as a read-only packaging and briefing workflow | It is distinct from Audit, Refactor, Requirements & Design, and research workflows | Human |
| D2 | Store assessment records under `docs/assessments/dossier` and `docs/assessments/diagnosis`, both always in `.md` and `.pdf` | The human has exact stable paths; the first dossier is `ASSESS-2026-12-14-01` | Human |
| D3 | A dossier copies every included file in full into one merged Markdown document and one PDF; references-only is forbidden | The expert receives a self-contained document; the manifest proves inclusion | Human |
| D4 | Track the dossier and diagnosis PDFs in Git | The evidence is durable and survives the local `references/` copy; repository size is recorded | Human |
| D5 | Add a Rust `qr-governance assessment build`/`render` and `--checker assessments`; no Python | Repeatable, deterministic, gate-checked packaging; LibreOffice is a local PDF converter only | Human |
| D6 | Manifest records `snapshot_commit`, briefing hash, included file paths/hashes, excluded paths/reasons, and parts order | Dossier content is reproducible from the snapshot commit; drift is visible | Human |
| D7 | The brief must include an explicit Evidence section and evidence reports in a dedicated part | The expert can see the complete evidence, including negative results and failed cells | Human |
| D8 | Diagnosis is saved as Markdown and PDF under `docs/assessments/diagnosis`, named with the same assessment ID | Expert response is durable, searchable, and linked to the dossier | Human |
| D9 | The assessment workflow creates no findings and changes no system code | Expert advice is triaged into existing workflows; no silent implementation | Human |
| D10 | No model/strategy behaviour change; no Quant Validator record required | This is documentation and governance tooling; model outputs and the signal path are unchanged | Architect + Reviewer |

## 6. Acceptance criteria

- [ ] `docs/workflows/expert-assessment.md` exists, is indexed in
  `docs/workflows/README.md`, and defines stages, roles, artifacts, profiles,
  evidence rules, gates, stop conditions, and verification.
- [ ] `docs/workflows/templates/expert-assessment.md` and
  `docs/workflows/templates/expert-assessment-manifest.json` exist.
- [ ] `docs/README.md`, `docs/workflows/recordkeeping.md`, and `AGENTS.md`
  sections 5 and 11 record the assessment kind, paths, IDs, statuses, and
  workflow-selection route.
- [ ] `docs/assessments/README.md` and `docs/assessments/diagnosis/README.md`
  exist and describe the naming, MD/PDF rule, and status lifecycle.
- [ ] `qr-governance assessment build --manifest <path>` validates the manifest,
  reads included files from the snapshot commit, verifies the briefing, refuses
  excluded/secret/raw paths, writes the merged Markdown, HTML, and PDF, and
  records the manifest/output hashes.
- [ ] `qr-governance assessment render --md <path> --pdf <path>` renders a
  diagnosis Markdown file to PDF through the same deterministic renderer.
- [ ] `qr-governance check --checker assessments` validates dossier and
  diagnosis presence, manifest structure, and file labels; it is registered in
  `check --all`.
- [ ] Unit and integration tests cover manifest validation, snapshot reads,
  exclusion of secrets/raw data/generated dirs, deterministic ordering, Markdown
  assembly, table/code rendering, diagnosis MD/PDF pairing, and refusal cases.
- [ ] The first dossier is archived at
  `docs/assessments/dossier/ASSESS-2026-12-14-01.{briefing.md,manifest.json,md,pdf}`
  and contains all 103 files (briefing + 102 snapshot files) in full.
- [ ] `docs/assessments/diagnosis/README.md` records the diagnosis contract and
  marks the first diagnosis as awaiting the expert response.
- [ ] All checks pass: `cargo fmt`, governance clippy, tests, `check --all`,
  `tools/gate.sh --changed main` (and full gate where practical).
- [ ] Changelog and AI transparency log are updated; no system behaviour changes.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| P0 | Preflight and approval: confirm `main`, clean tree, issue/slug, plan approval | Orchestrator + Human | — | `docs/execution-plans/2026-12-14/expert-assessment-workflow.md` | Approved plan | Human approval |
| P1 | Write the workflow contract, templates, ADR, and docs-layout/record updates | Requirements Analyst + Architect + Technical Writer | P0 | `docs/workflows/expert-assessment.md`, `docs/workflows/templates/expert-assessment*.md/json`, `docs/adr/2026-12-14/expert-assessment-workflow.md`, `docs/README.md`, `docs/workflows/README.md`, `docs/workflows/recordkeeping.md`, `docs/adr/README.md`, `AGENTS.md`, `docs/assessments/README.md`, `docs/assessments/diagnosis/README.md` | Workflow + templates PR | Link, term, workflow, doc-length checks |
| P2 | Implement the Rust manifest model, snapshot reader, exclusion filter, Markdown assembler, and deterministic HTML renderer | Implementation Agent | P1 merged | `crates/quantrule-governance/src/assessment.rs`, `assessment/manifest.rs`, `assessment/render.rs`, `assessment/markdown.rs`, `assessment.rs` CLI route, `lib.rs`, `main.rs`, `tools/README.md` | Builder PR, part 1 | Unit tests; `cargo test -p quantrule-governance` |
| P3 | Implement the LibreOffice PDF step, `render` subcommand, and tests that do not require LibreOffice | Implementation Agent + Test Engineer | P2 | `assessment/pdf.rs`, `assessment.rs`, `crates/quantrule-governance/tests/assessment.rs`, fixture files | Builder PR, part 2 | Unit/integration tests; `--md-only` in CI |
| P4 | Implement `check --checker assessments` and register it in the checker list | Implementation Agent + Test Engineer | P2 | `crates/quantrule-governance/src/checks/assessments.rs`, `checks/mod.rs` | Checker PR | `check --checker assessments`, `check --all` |
| P5 | Add the first dossier: briefing, manifest, and build outputs | Technical Writer + Implementation Agent | P1–P4 | `docs/assessments/dossier/ASSESS-2026-12-14-01.briefing.md`, `.manifest.json`, `.md`, `.pdf` | First archived dossier | Manifest/hash/evidence checks; PDF page-count check |
| P6 | Add diagnosis contract/directory (first diagnosis added when the expert answers) | Technical Writer + Human | P5 | `docs/assessments/diagnosis/README.md`; later `ASSESS-2026-12-14-01.md`/`.pdf` | Diagnosis-ready directory | Checker; human handoff |
| P7 | Add and verify the first diagnosis when the human supplies the expert answer | Technical Writer + Reviewer | P6 + human answer | `docs/assessments/diagnosis/ASSESS-2026-12-14-01.md`, `.pdf`; manifest status update | Diagnosis record | MD/PDF both present; content preserved; checker |
| P8 | Changelog, AI log, PRs, board, merge, cleanup | Orchestrator + Implementer | P1–P7 | `CHANGELOG.md`, `docs/ai-transparency-log/2026-12-14/expert-assessment-workflow.md` | Closed task | Full/scoped gate; PR checks; cleanup |

### 7.1 Delivery sequence

1. `docs`: P1 workflow, templates, layout, record map, ADR.
2. `feat`: P2–P4 builder, renderer, checker, tests, tooling docs.
3. `docs`: P5 first dossier archive.
4. Follow-up `docs`: P7 diagnosis when the expert returns the answer.

The first dossier is a snapshot of the existing QuantRule package, not a
regeneration from the new workflow's own files. Its manifest points at snapshot
commit `241fc16dd1da290f946c470c0a8b5d9e52cf61a5`; the briefing is the new
`ASSESS-2026-12-14-01.briefing.md`.

## 8. Detailed design

### 8.1 Workflow contract

`docs/workflows/expert-assessment.md` defines:

- **Purpose:** package a frozen, self-contained dossier for an external expert
  and preserve the answer.
- **When to use:** a fundamental question about model, strategy, execution,
  portfolio, data, platform/architecture, security, or the whole system needs
  independent expert advice; the evidence must be frozen and complete.
- **When not to use:** a known defect (Audit), a structural problem (Refactor),
  a new capability specification (Requirements & Design), a research experiment
  (Model/Strategy/Portfolio Research), a release (Release & Operations).
- **Stages:** request → freeze → briefing → manifest → build → verify → send →
  capture diagnosis → triage → close.
- **Roles:** Orchestrator, Technical Writer/Evidence Archivist, Architect (for
  framing), Test Engineer (verification), Code Reviewer (if code is included),
  Human (scope, approval, send, triage), External Expert (response).
- **Evidence rule:** the briefing must contain an explicit Evidence section;
  all reports, registry data, contracts, code, and tests needed to assess the
  question are included in full in a dedicated part; a reference is not a
  substitute.
- **No system changes:** read-only on code, tests, configs, model, and data.
- **Gates:** human approves scope/questions before build; human reviews the
  dossier before sending; human triages the diagnosis; no silent implementation.
- **Stop conditions:** missing snapshot file, dirty/inconsistent snapshot, a
  secret/raw data/generated path that cannot be excluded, a missing PDF
  converter, an incomplete manifest, a diagnosis supplied without its Markdown
  source, or a request to alter the expert's answer.
- **Green criteria:** manifest/file/hash checks pass; dossier Markdown and PDF
  exist and are complete; all evidence is included; no secrets/raw data; checker
  passes; human reviews.

### 8.2 Record layout and identity

```text
docs/assessments/
  README.md
  dossier/
    ASSESS-2026-12-14-01.briefing.md
    ASSESS-2026-12-14-01.manifest.json
    ASSESS-2026-12-14-01.md
    ASSESS-2026-12-14-01.pdf
  diagnosis/
    README.md
    ASSESS-2026-12-14-01.md       # added when the expert answers
    ASSESS-2026-12-14-01.pdf      # rendered from the Markdown
```

- ID: `ASSESS-YYYY-MM-DD-NN`; `NN` starts at `01`, assigned once, never reused.
- Status: `draft → sent → answered → closed`; `superseded` if replaced.
- Both the dossier and diagnosis are **always** present in `.md` and `.pdf`.
  The `.md` is the authoritative text; the `.pdf` is generated from it.
- The manifest records status, audience, subject, snapshot commit, release,
  model/registry/strategy identities when applicable, briefing path/hash,
  included parts/files/hashes, excluded paths/reasons, output paths/hashes, and
  diagnosis paths when present.
- The diagnosis Markdown keeps the expert's technical content verbatim. A short
  metadata header records assessment ID, expert name/role if supplied, date
  received, and source format. No technical editing; corrections are separate
  notes.

### 8.3 Manifest schema

`docs/workflows/templates/expert-assessment-manifest.json`:

```json
{
  "schema": "quantrule.assessment/v1",
  "id": "ASSESS-YYYY-MM-DD-NN",
  "date": "YYYY-MM-DD",
  "status": "draft|sent|answered|closed",
  "audience": "quant|cs|security|full",
  "subject": "model:price-core@2026-12-13",
  "title": "...",
  "briefing": "docs/assessments/dossier/ASSESS-...briefing.md",
  "snapshot": {
    "commit": "<40 hex>",
    "release": "v2.0.7",
    "model": "model:price-core@2026-12-13",
    "registry": "2026-12-13.1"
  },
  "parts": [
    {
      "title": "Part I — Product and Architecture",
      "files": ["README.md", "docs/architecture/README.md"]
    }
  ],
  "excluded": [
    {"path": "data/sources", "reason": "raw candle sources"},
    {"path": "secrets", "reason": "credentials"}
  ],
  "outputs": {
    "md": "docs/assessments/dossier/ASSESS-....md",
    "pdf": "docs/assessments/dossier/ASSESS-....pdf"
  }
}
```

- Every path is repo-relative, POSIX-style, and must be tracked at the snapshot
  commit. The briefing and manifest are new files tracked at HEAD; their hashes
  are recorded separately.
- The builder refuses a path under `secrets/`, `data/sources/`, `target/`,
  `node_modules/`, `.git/`, or a private-key/credential pattern, unless the
  manifest explicitly marks it excluded. A manifest that includes such a path is
  an error.
- Parts are ordered; files inside a part are sorted unless an explicit order is
  desired (the template records the order).
- Every included file is embedded in full. A file path alone is not an entry.

### 8.4 Builder commands

New governance CLI:

```text
qr-governance assessment build --manifest <path> [--md-only] [--no-pdf]
qr-governance assessment render --md <path> --pdf <path>
qr-governance check --checker assessments
```

`assessment build`:

1. Parses and validates the manifest schema/ID/date/status/paths.
2. Resolves `snapshot.commit`; verifies it is a commit in the repository.
3. Verifies each included file exists at `snapshot.commit`; reads bytes with
   `git show <commit>:<path>`; hashes SHA-256; rejects binary/unsupported files
   unless explicitly allowed (the first dossier is text).
4. Reads and hashes the briefing file from the working tree (must be tracked
   and clean at HEAD).
5. Checks exclusions and rejects secret/raw/generated paths.
6. Builds `dossier.md`:
   - cover metadata;
   - contents;
   - Part 0: briefing (rendered as Markdown);
   - each part: file sections with `## FILE: <path>` and full content;
   - for Markdown docs, inline content; for code/JSON/INC, a fenced code block
     with a language hint and enough backticks to avoid nesting collisions;
   - evidence part labels all reports and failed results.
7. Deterministically renders the Markdown to HTML with a small Rust renderer
   (headings, paragraphs, lists, tables, fenced code, inline code, links).
8. Invokes `libreoffice --headless --convert-to pdf` when PDF is requested. If
   `libreoffice` is absent, fails with a clear message unless `--no-pdf` or
   `--md-only` is set.
9. Writes the authored Markdown, HTML (optional), PDF, and updated manifest
   hashes/status metadata. Output paths come from the manifest.

`assessment render` is the diagnosis path: it takes an existing Markdown file
and renders its HTML/PDF with the same renderer. It refuses an output outside
`docs/assessments/diagnosis` unless explicitly allowed.

Determinism: sorted/declared part order; fixed newline normalization; no clock
inside the document body; the manifest records hashes. PDF metadata timestamps
may vary by LibreOffice; content must be identical.

### 8.5 Checker `assessments`

`crates/quantrule-governance/src/checks/assessments.rs`:

- `docs/assessments/README.md` and `docs/assessments/diagnosis/README.md` exist.
- Every `docs/assessments/dossier/ASSESS-*.manifest.json` has a valid schema, ID,
  date, status, snapshot commit, briefing, parts, and outputs.
- For every dossier, the `.briefing.md`, `.md`, and `.pdf` exist and are
  non-empty; the Markdown contains a `## FILE: <path>` marker for every file in
  the manifest parts; the output paths match the dossier ID.
- Every manifest included file is non-secret and not under an excluded path.
- For `answered`/`closed` status, the corresponding
  `docs/assessments/diagnosis/ASSESS-*.md` and `.pdf` exist and are non-empty.
- No dossier PDF is empty; no manifest points to a missing file.
- The checker is read-only and does not re-hash snapshot files against HEAD
  (the dossier is a historical snapshot; hashes are recorded at build time).

### 8.6 First archived dossier (`ASSESS-2026-12-14-01`)

- Snapshot commit: `241fc16dd1da290f946c470c0a8b5d9e52cf61a5`.
- Audience: `quant`; subject: `model:price-core@2026-12-13`.
- Briefing: copy `references/QuantRule/EXPERT_BRIEFING.md` to
  `docs/assessments/dossier/ASSESS-2026-12-14-01.briefing.md`.
- Parts:
  1. Product and Architecture: `README.md`, `docs/architecture/README.md`,
     `docs/architecture/kata.md`, `docs/architecture/decision-layers.md`.
  2. Model Contract and Claims: `docs/model/2026-12-13/price-core.md`,
     `docs/model/2026-12-14/typed-claims.md`.
  3. Registry: `docs/registry/indicators.json`,
     `docs/registry/validation.json`.
  4. Evidence and Pilot Reports: the four `docs/reports/2026-12-14/*` reports
     (`model-information-diagnosis-v2`, `model-amplification-campaign`,
     `cell-03-validation`, `typed-claim-pilot`).
  5. Workflow Gates: `docs/workflows/model-research.md`,
     `docs/workflows/model-change.md`,
     `docs/workflows/improvement-workflow.md`.
  6. Implementation: all 81 files under `crates/quantrule-model/src/`, the
     `crates/quantrule-governance/src/improvement/model_claim.rs` file, its
     `model_claim/` submodules, and the two supporting `model_prediction`
     files.
- Total: 102 repository files from the snapshot + the briefing. The builder must
  verify every file against the snapshot copy in
  `/home/zantgo/Proyectos/references/QuantRule` before writing the final archive.
- The dossier is built to `ASSESS-2026-12-14-01.md` and `.pdf`; the manifest
  records hashes, page count, and file size. The existing manual PDF may be
  replaced by the builder output after content-equivalence verification.

### 8.7 Diagnosis record

`docs/assessments/diagnosis/README.md` states:

- Diagnosis files are `ASSESS-<id>.md` and `ASSESS-<id>.pdf`.
- The `.md` is the authoritative text; `.pdf` is generated with
  `assessment render`.
- The expert's technical content is preserved; a short metadata header records
  assessment ID, expert, date received, and source.
- The manifest status moves to `answered`; the diagnosis is then triaged into
  existing workflows. The assessment itself creates no findings.

When the human provides the first answer, the follow-up adds
`ASSESS-2026-12-14-01.md`/`.pdf`, updates the manifest status/diagnosis paths,
and runs the checker.

## 9. Verification

| Check | Command | Expected |
|---|---|---|
| Format | `cargo fmt --all -- --check` | clean |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Tests | `cargo test --workspace --no-fail-fast` | pass |
| Docs | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | clean |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | ok |
| Workflows | `qr-governance check --checker workflows` | ok |
| Assessments | `qr-governance check --checker assessments` | ok |
| Links | `qr-governance check --checker links` | ok |
| Doc length | `qr-governance check --checker doc-length` | ok |
| Builder fixture | `cargo test -p quantrule-governance --test assessment` | pass; deterministic Markdown/HTML |
| Snapshot read | `git show 241fc16d:README.md` via builder | content matches references copy |
| Exclusions | fixture secret/raw path | build refused |
| First dossier MD | `test -s docs/assessments/dossier/ASSESS-2026-12-14-01.md` | non-empty; 103 labels |
| First dossier PDF | `pdfinfo ...` | pages > 0; text extraction includes key sections |
| Diagnosis contract | `test -s docs/assessments/diagnosis/README.md` | present; first diagnosis pending |
| Gate | `tools/gate.sh --changed main` | pass; full gate if practical |

Composed, multi-host, HA, and port-parity tiers are not applicable: no service,
queue, object store, deployment, or ported computation changes.

## 10. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Dossier misses a needed file or includes only a reference | Manifest lists every file; builder reads full content; checker verifies file labels; human reviews | Rebuild from manifest; add missing file and bump the assessment manifest |
| Dossier includes secrets/raw data/generated paths | Exclusion filter; manifest rejected; explicit excluded list; human review | Remove/rebuild; never commit the file; treat as security incident if exposed |
| PDF is too large or unreadable | Record page count/size; optional volume split; legibility check; bookmarks/TOC | Split into volumes under the same ID or generate a scoped dossier |
| Snapshot drifts from repo | Builder reads `snapshot_commit` via `git show`; hashes recorded; first dossier verified against references copies | New assessment ID; never silently edit an old dossier |
| Diagnosis is paraphrased or altered | Store the expert's content verbatim; metadata header only; reviewer check | Correct with a dated addendum, not an overwrite |
| New workflow duplicates Audit/Refactor | Explicit boundary; no findings; triage routes to owning workflow | Raise at review; revise workflow |
| LibreOffice absent | Unit/CI tests stop at Markdown/HTML; build fails clearly; workflow records local prerequisite | Install/use a host with LibreOffice; do not weaken the PDF requirement |
| New dependency is requested | Not allowed without approval | Stop and request a decision |
| Large PDFs in Git | Acceptance of tracked PDFs; record size; split if needed | Git history preserves; do not rewrite published history |
| Model/strategy behaviour changes accidentally | Read-only scope; no model code changes; no new runs | Stop; revert; route to Model Change/Research |

## 11. Stop conditions

- The human rejects the new workflow or the `docs/assessments` record kind.
- A needed file cannot be read from the snapshot commit or is binary/unsupported.
- The dossier would include secrets, raw data, private keys, or generated build
  artifacts that cannot be excluded.
- A new dependency is required.
- LibreOffice is unavailable on the dossier build host (unless the human accepts
  a Markdown/HTML-only draft; the final dossier still requires PDF).
- The first dossier's content cannot be verified against the reference copy.
- The expert diagnosis is supplied without an authoritative Markdown text or
  the human has not approved the transcription.
- A verification row fails and the fix changes the approved scope.
- The full/scoped gate fails for a reason outside the approved scope.

## Verification table

At approval, every row names the plan item, acceptance criterion, evidence or
command, and expected result. The implementer fills `Observed`; the reviewer
fills `Status`, `Reviewer`, and `Date`.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | P1 / workflow contract | `docs/workflows/expert-assessment.md` defines stages, roles, evidence rule, profiles, gates, stop conditions | `test -f docs/workflows/expert-assessment.md`; `qr-governance check --checker workflows` | file exists; index ok | `docs/workflows/expert-assessment.md` present; `check --checker workflows` ok | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V2 | P1 / templates | Briefing and manifest templates exist and match the workflow | `test -f docs/workflows/templates/expert-assessment.md`; `test -f docs/workflows/templates/expert-assessment-manifest.json` | present | Both templates present; `check --all` ok | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V3 | P1 / docs layout | `docs/README.md` lists Assessments; `docs/workflows/recordkeeping.md` records ID/status | `grep -n 'Assessments' docs/README.md`; `qr-governance check --checker links` | present; links ok | Assessments entry, record map, and docs links present; links ok | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V4 | P1 / AGENTS | `AGENTS.md` sections 5 and 11 include assessment kind and selection route | `grep -n 'assessments' AGENTS.md`; `qr-governance check --all` | present; check ok | `AGENTS.md` sections 5 and 11 updated; `check --all` ok | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V5 | P1 / ADR | ADR records the workflow, record kind, and alternatives | `test -f docs/adr/2026-12-14/expert-assessment-workflow.md`; doc-length | present; <=110 lines | ADR present; doc-length check ok | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V6 | P1 / assessments README | `docs/assessments/README.md` and `diagnosis/README.md` describe naming, MD/PDF, and statuses | `test -f ...`; `qr-governance check --checker links` | present | Both README files present; links/assessments checks ok | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V7 | P2 / manifest parser | Builder accepts a valid manifest and rejects unknown/missing fields, bad IDs, missing snapshot files | `cargo test -p quantrule-governance assessment::manifest` | pass | `assessment::tests`: 12 passed incl. bad ID/date/path/sensitive/duplicate rejection | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V8 | P2 / snapshot reader | Included files are read from `git show <snapshot_commit>:<path>` and hashed | fixture + `cargo test -p quantrule-governance assessment` | pass | Snapshot-read fixture passed; working-tree change absent from dossier | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V9 | P2 / exclusions | Secrets/raw data/target/node_modules are refused; excluded list is recorded | fixture test | refusal; manifest records reason | Excluded/secret/binary path fixtures refused; exclusions recorded | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V10 | P2 / Markdown assembly | Dossier md has cover, contents, briefing, parts, `## FILE: path`, full content, deterministic order | fixture test; line/bytes comparison | pass; deterministic | Fixture Markdown assembly deterministic across two builds; 103 file sections in archive | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V11 | P2 / HTML renderer | Tables, headings, lists, inline code, fenced code render; no raw HTML injection | fixture test | pass | HTML renderer test covers headings, table, bold, blockquote, code fences | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V12 | P3 / PDF step | `--no-pdf`/`--md-only` work without LibreOffice; PDF path calls LibreOffice when available | fixture test + manual build | pass; error clear if missing | `--md-only` skipped PDF in fixture; full build produced 1,283-page PDF via LibreOffice | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V13 | P3 / render command | Diagnosis Markdown renders to HTML/PDF through the same renderer | fixture + `assessment render --md ... --pdf ...` | pass | Render fixture produced 1-page PDF; outside-diagnosis and missing-md refusal tests pass | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V14 | P4 / checker | `check --checker assessments` validates manifest, dossier md/pdf, labels, diagnosis pairing | `qr-governance check --checker assessments`; negative fixture | ok; rejects missing md/pdf/label | Checker passed archive; negative fixtures caught missing marker, wrong name, unpaired diagnosis | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V15 | P4 / checker registration | Checker appears in `check --list` and `check --all` | `qr-governance check --list`; `check --all` | listed; ok | `check --list` lists assessments; `check --all` ok | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V16 | P5 / first briefing | `ASSESS-2026-12-14-01.briefing.md` matches `references/QuantRule/EXPERT_BRIEFING.md` | `cmp` | identical | `cmp` against `references/QuantRule/EXPERT_BRIEFING.md`: identical | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V17 | P5 / first manifest | Manifest lists 102 snapshot files + briefing, hashes, parts, exclusions, snapshot `241fc16d...` | `jq`/builder check | valid; complete | Manifest lists 102 snapshot files in 6 parts plus briefing; valid under parser/checker | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V18 | P5 / first dossier MD | `ASSESS-2026-12-14-01.md` contains all 103 files in full and evidence reports | builder label check; `grep -c '^## FILE:'` | 103 labels; evidence present | 103 `## FILE:` sections (102 files + briefing); evidence part and reports present | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V19 | P5 / first dossier PDF | PDF exists, non-empty, page count, text extraction contains key parts and evidence | `pdfinfo`; `pdftotext ... \| grep` | pages > 0; key sections | `pdfinfo`: 1,283 pages, 13,957,007 bytes; `pdftotext` finds Part IV and file markers | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V20 | P5 / reference equivalence | Every dossier file from snapshot matches the `references/QuantRule` copy by hash | builder/sha256 comparison | all match | 102/102 included-file SHA-256 values match `references/QuantRule`; 0 mismatches | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V21 | P6 / diagnosis contract | Diagnosis directory README and first-ID naming are present; no fake answer | `test -f docs/assessments/diagnosis/README.md`; `qr-governance check --checker assessments` | present; checker ok | Diagnosis README and directory present; checker ok; no fake diagnosis | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V22 | P7 / first diagnosis | Added only after human provides the answer; `.md` and `.pdf` exist; content preserved | `test -f`; `pdfinfo`; manifest status `answered` | present when supplied | First diagnosis received and archived as MD/PDF; transcript produced via `assessment render`; manifest status answered; checker ok | Pass | OpenCode sequential role pass | 2026-12-14 | Verified after merge/cleanup |
| V23 | Verification / fmt | Formatting clean | `cargo fmt --all -- --check` | clean | `cargo fmt --all -- --check` clean | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V24 | Verification / clippy | No warnings | `cargo clippy --workspace --all-targets -- -D warnings` | clean | `cargo clippy --workspace --all-targets -- -D warnings`: clean | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V25 | Verification / tests | Workspace tests pass | `cargo test --workspace --no-fail-fast` | pass | `cargo test --workspace --no-fail-fast`: passed | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V26 | Verification / rustdoc | Docs build without warnings | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | clean | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`: clean | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V27 | Verification / governance | All checkers pass | `qr-governance check --all` | ok | `qr-governance check --all`: ok | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V28 | Verification / gate | Scoped gate passes; full gate if practical | `tools/gate.sh --changed main`; `tools/gate.sh` | pass | `tools/gate.sh`: gate passed full | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V29 | Closure / changelog | Unreleased entry names the assessment workflow, builder, and first dossier | `qr-governance check --checker changelog` | ok | Changelog checker ok; `## [2.1.0] - 2026-12-14` present | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V30 | Closure / AI log | AI transparency log records intent, evidence, and learning | `test -f docs/ai-transparency-log/2026-12-14/expert-assessment-workflow.md` | present | AI transparency log present and updated with actual evidence | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V31 | Closure / PR | PR has summary, scope, workflow, records, verification, changelog, risks, claim type | GitHub PR review | complete | PR body includes summary, scope, workflow, records, verification, changelog, risks, claim type | Pass | OpenCode sequential role pass | 2026-12-14 | Sequential self-verification; no independent agent claim |
| V32 | Closure / merge | PR merged and main updated | `gh pr view` | merged | PR #1692 merged into main; subsequent release evidence merged at 81f0d8b9 | Pass | OpenCode sequential role pass | 2026-12-14 | Verified after merge/cleanup |
| V33 | Closure / cleanup | Worktree and local/remote branch removed; board item remains if one exists | `qr-governance worktree check`; `git worktree list`; `git branch -a` | clean; branches gone | Worktree and local/remote branch removed; main clean at 81f0d8b9 | Pass | OpenCode sequential role pass | 2026-12-14 | Verified after merge/cleanup |

## 12. Related documents

- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/requirements-design.md`](../../workflows/requirements-design.md)
- [`docs/workflows/README.md`](../../workflows/README.md)
- [`docs/workflows/recordkeeping.md`](../../workflows/recordkeeping.md)
- [`docs/README.md`](../../README.md)
- [`docs/architecture/decision-layers.md`](../../architecture/decision-layers.md)
- [`docs/model/2026-12-14/typed-claims.md`](../../model/2026-12-14/typed-claims.md)
- `AGENTS.md`
