# ADR-2026-12-14: Expert Assessment Workflow

- Date: 2026-12-14 (UTC)
- Status: Accepted 2026-12-14
- Workflow: [`expert-assessment.md`](../../workflows/expert-assessment.md)
- Claim type: ADR (Architecture Decision)

## Context

The team needs a repeatable way to give an external expert enough context to
assess a blocked decision. The first QuantRule model dossier was assembled
manually: 103 files, 1,381 pages, 14 MB. That package proved the value, but the
process was ad hoc, used a one-off local script, and had no record kind, no
manifest, no checker, and no defined diagnosis record.

The repository already has Audit (defects), Refactor (structure), Requirements &
Design (new capability), and quant research workflows. None of them packages a
frozen, self-contained evidence dossier for an outside expert or records the
expert's response.

## Decision

Add an **Expert Assessment Workflow**. It is a read-only packaging and briefing
workflow with its own record kind:

- Dossier: `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-YYYY-MM-DD-NN.{briefing.md,manifest.json,md,pdf}`
- Diagnosis: `docs/assessments/<YYYY-MM-DD>/diagnosis/ASSESS-YYYY-MM-DD-NN.{md,pdf}`
- Both dossier and diagnosis are always saved in Markdown and PDF.
- A dossier copies every included document, code file, test, config, registry,
  and report in full into one merged document. References alone are not an
  entry.
- The manifest records the snapshot commit, included files and hashes, parts,
  exclusions, and output paths. The builder reads included files from the
  recorded commit, not the working tree.
- A Rust `qr-governance assessment build|render` command and an
  `assessments` checker make the package repeatable and gate-checked.
- The workflow creates no findings and changes no system behaviour. Expert
  advice is triaged into the existing workflows.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Reuse the Audit Workflow | Audit writes findings and remediation; an expert package is evidence for an external reader, not an internal finding |
| Keep the manual process | It was slow, used Python locally, and could miss files or include secrets |
| Ship references and a manifest only | The expert must receive a self-contained document with every evidence file in full |
| Store drafts only outside the repository | The user requires the dossier and diagnosis in the repository in MD and PDF |
| Generate PDFs with a product service | This is developer/governance tooling, not a product surface; no client parity is needed |

## Consequences

- `docs/assessments/` is a new documentation kind and record family. On
  2026-12-15 the human requested that each assessment live under its UTC date
  folder, with sibling `dossier/` and `diagnosis/` directories.
- `docs/workflows/expert-assessment.md` is indexed and added to workflow
  selection and recordkeeping.
- A Rust governance command and checker are added. LibreOffice is required
  locally for PDF conversion; CI tests stop at Markdown/HTML.
- Large PDFs are tracked in Git for high-value assessments. The manifest records
  page count and size; volume splitting is allowed if needed.
- Model, strategy, execution, portfolio, data, and runtime behaviour are
  unchanged. No Quant Validator record is required.

## Links

- [`expert-assessment.md`](../../workflows/expert-assessment.md)
- [`docs/assessments/README.md`](../../assessments/README.md)
- [`docs/workflows/recordkeeping.md`](../../workflows/recordkeeping.md)
