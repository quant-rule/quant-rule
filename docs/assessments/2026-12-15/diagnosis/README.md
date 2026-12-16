# Diagnosis — 2026-12-15 assessments

Status: `ASSESS-2026-12-15-04` is **answered** (AI-assisted diagnosis supplied
and designated authoritative by the human on 2026-12-16; not an independent
external quantitative review). `ASSESS-2026-12-15-05` is awaiting its separate
diagnosis.

`ASSESS-2026-12-15-01` (ten-premise draft) and `ASSESS-2026-12-15-02`
(hundred-premise draft) were superseded by `ASSESS-2026-12-15-03`;
`ASSESS-2026-12-15-03` is superseded by `ASSESS-2026-12-15-04`.

## Answered

- `docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md`
- `docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.pdf`

The model dossier is `docs/assessments/2026-12-15/dossier/ASSESS-2026-12-15-04.md`
and `.pdf`. Its manifest status is `answered`.

## Pending

The strategy dossier is
`docs/assessments/2026-12-15/dossier/ASSESS-2026-12-15-05.md` (Markdown) and
`.pdf`; its manifest status remains `draft` awaiting a separate diagnosis. When
the diagnosis arrives, store the authoritative Markdown at
`docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-05.md` and render the
PDF with:

```text
qr-governance assessment render \
  --md docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-05.md \
  --pdf docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-05.pdf
```

Preserve the diagnosis's technical content; add only the metadata header.
