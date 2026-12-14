# Assessments

- Status: Current; approved 2026-12-14
- Workflow: [`expert-assessment.md`](../workflows/expert-assessment.md)
- Contract: [`AGENTS.md`](../../AGENTS.md) section 5
- Claim type: record index; no model, strategy, or edge claim

This folder holds self-contained expert assessment dossiers and the experts'
diagnoses. Both are always stored in Markdown and PDF. The Markdown is the
authoritative text; the PDF is generated from it by
`qr-governance assessment build` or `render`.

## Layout

```text
docs/assessments/
  dossier/
    ASSESS-YYYY-MM-DD-NN.briefing.md
    ASSESS-YYYY-MM-DD-NN.manifest.json
    ASSESS-YYYY-MM-DD-NN.md
    ASSESS-YYYY-MM-DD-NN.pdf
  diagnosis/
    ASSESS-YYYY-MM-DD-NN.md
    ASSESS-YYYY-MM-DD-NN.pdf
```

A dossier is a frozen snapshot. It copies every included document, code file,
test, config, registry, and report in full into one merged Markdown and PDF;
references are not a substitute. The manifest records the snapshot commit,
included files and hashes, exclusions, and output paths.

## Assessments

| ID | Subject | Audience | Snapshot commit | Dossier | Diagnosis |
|---|---|---|---|---|---|
| `ASSESS-2026-12-14-01` | `model:price-core@2026-12-13` | `quant` | `241fc16dd1da290f946c470c0a8b5d9e52cf61a5` | `dossier/ASSESS-2026-12-14-01.md` / `.pdf` | answered: `diagnosis/ASSESS-2026-12-14-01.md` / `.pdf` |

## Records

| Field | Rule |
|---|---|
| ID | `ASSESS-YYYY-MM-DD-NN`; assigned once, never reused |
| Dossier | `docs/assessments/dossier/ASSESS-<id>.*` |
| Diagnosis | `docs/assessments/diagnosis/ASSESS-<id>.*` |
| Status | `draft`, `sent`, `answered`, `closed`, `superseded` |
| Verification | `qr-governance check --checker assessments` |
