# Assessment Diagnoses

- Status: Current; approved 2026-12-14
- Workflow: [`expert-assessment.md`](../../workflows/expert-assessment.md)
- Claim type: record index; no model, strategy, or edge claim

This folder stores the external expert's diagnosis for each assessment. Both
Markdown and PDF are required and share the assessment ID.

## Contract

- The `.md` file is the authoritative transcription. Preserve the expert's
  technical content; add only a short metadata header (assessment ID, expert
  name/role when supplied, date received, source format).
- The `.pdf` is generated from the Markdown with
  `qr-governance assessment render --md <md> --pdf <pdf>`.
- The manifest status moves to `answered`; the diagnosis is then triaged into
  the owning workflow (Audit, Refactor, Requirements & Design, Model Research,
  Strategy Research, Portfolio Research, Data Lifecycle, or an ADR).
- This workflow creates no findings and changes no system behaviour.

## Current diagnoses

| Assessment | Expert | Received | Markdown | PDF |
|---|---|---|---|---|
| `ASSESS-2026-12-14-01` | not supplied | 2026-12-14 | [`ASSESS-2026-12-14-01.md`](ASSESS-2026-12-14-01.md) | [`ASSESS-2026-12-14-01.pdf`](ASSESS-2026-12-14-01.pdf) |
