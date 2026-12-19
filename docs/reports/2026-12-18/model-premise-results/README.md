# Model Premise Results — Committed Evidence

- Date: 2026-12-18 (UTC; committed as repository evidence on 2026-12-19)
- Programme: `PROGRAM-2026-12-17-01`
- Status: Historical development evidence; no claim accepted, no baseline changed
- Claim type: research evidence record; no edge claim

This directory contains the committed evidence for the closed development
programme `PROGRAM-2026-12-17-01`:

- `CLM-xxxx` — the raw claim evaluation JSON for an evaluated premise or support
  claim (157 files).
- `CLM-xxxx.error.json` — the recorded evaluator error payload for the four
  evaluator-stop claims (`CLM-0341`, `CLM-0342`, `CLM-0344`, `CLM-0413`).
- `evaluation-manifests/BTCUSDT-*.json` and `EURUSD-*.json` — the five
  deterministic composed evaluation-bundle manifests.
- `cell-results.json` — the structured 150-cell summary. Each evaluated cell
  links to its committed raw claim result and records its verdict/outcome; the
  21 pre-outcome blocked cells retain their retired disposition and blocker
  reason.

The historical raw claim files were generated with the original 150-cell
evaluation alpha (`0.05/150 = 0.0003333333333333334`) recorded inside those
files; programme version 3 (migration `0041_programme_search_space_v3`)
reconciles the applied full recorded search-ledger correction to
`0.05/884 = 0.00005656108597285068`. All recorded development outcomes are
fail, insufficient/inconclusive, evaluator-stop, or pre-outcome blocked; the
stricter correction cannot create a pass. The raw files are preserved as
history rather than rewritten. The experiment ledger references these
repository-relative files. No `model_validation` or `model_confirmation`
partition was accessed, and no claim or baseline was accepted.
