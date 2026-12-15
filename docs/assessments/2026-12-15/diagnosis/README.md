# Diagnosis — 2026-12-15 assessments

Status: awaiting expert diagnosis for `ASSESS-2026-12-15-03`.

`ASSESS-2026-12-15-01` (ten-premise draft) and `ASSESS-2026-12-15-02`
(hundred-premise draft) are superseded by `ASSESS-2026-12-15-03` after the
candidate validation result. The active dossier is
`docs/assessments/2026-12-15/dossier/ASSESS-2026-12-15-03.md` (Markdown) and
`.pdf`. When the expert responds, store the authoritative Markdown at
`docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-03.md`, render the PDF
with:

```text
qr-governance assessment render \
  --md docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-03.md \
  --pdf docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-03.pdf
```

Preserve the expert's technical content; add only the metadata header.

Post-dossier update (2026-12-15): after `ASSESS-2026-12-15-03` was frozen, the
human accepted model baseline `MODEL-2026-12-15-01` and registered the two
magnitude claims. A first strategy hypothesis (`STRATEGY-2026-12-15-01`,
`signal.rvol_expansion` 1h follow) then failed its pre-registered `strategy_dev`
green criteria (pooled profit factor 0.8584, net -5.3549%) and was retired; no
strategy baseline or validation access was created. The expert diagnosis on
strategy/gate and next experiments is still welcome.
