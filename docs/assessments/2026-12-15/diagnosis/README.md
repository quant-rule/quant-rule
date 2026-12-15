# Diagnosis — 2026-12-15 assessments

Status: awaiting expert diagnosis for `ASSESS-2026-12-15-04` (all model evidence)
and `ASSESS-2026-12-15-05` (first post-baseline strategy development).

`ASSESS-2026-12-15-01` (ten-premise draft) and `ASSESS-2026-12-15-02`
(hundred-premise draft) were superseded by `ASSESS-2026-12-15-03`;
`ASSESS-2026-12-15-03` is now superseded by `ASSESS-2026-12-15-04`, which
includes the validated claims, the accepted baseline `MODEL-2026-12-15-01`, and
the subsequent strategy result context.

The active model dossier is
`docs/assessments/2026-12-15/dossier/ASSESS-2026-12-15-04.md` (Markdown) and
`.pdf`. The active strategy dossier is
`docs/assessments/2026-12-15/dossier/ASSESS-2026-12-15-05.md` (Markdown) and
`.pdf`. When the expert responds, store each authoritative Markdown at
`docs/assessments/2026-12-15/diagnosis/ASSESS-<id>.md` and render the PDF with:

```text
qr-governance assessment render \
  --md docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md \
  --pdf docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.pdf

qr-governance assessment render \
  --md docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-05.md \
  --pdf docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-05.pdf
```

Preserve the expert's technical content; add only the metadata header.
