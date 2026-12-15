# Assessment Records Dated Layout — AI Transparency Log

- Date: 2026-12-15 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/assessments/` dated layout
- Claim type: Behaviour Claim

## Intent and boundary

The human requested that `docs/assessments/` contain a UTC date folder holding
the dossier and diagnosis for the assessment. This pass moves the existing
`ASSESS-2026-12-14-01` records to `docs/assessments/2026-12-14/dossier/` and
`docs/assessments/2026-12-14/diagnosis/`, updates the assessment checker and
renderer path rules, and updates the layout documentation and links. It does
not change the dossier or diagnosis content, model, strategy, or runtime
behaviour.

## Verification and evidence

- Moved `docs/assessments/dossier/` and `docs/assessments/diagnosis/` to
  `docs/assessments/2026-12-14/` and updated manifest `briefing` and `outputs`
  paths to the dated dossier folder.
- Updated `crates/quantrule-governance/src/checks/assessments.rs` to require
  `docs/assessments/<YYYY-MM-DD>/dossier/` and `.../diagnosis/`, with the folder
  date matching the manifest ID/date.
- Updated `crates/quantrule-governance/src/assessment.rs` to allow rendered
  diagnosis PDFs only under `docs/assessments/<YYYY-MM-DD>/diagnosis/` unless
  `--allow-outside` is supplied; updated the structure check so top-level
  `dossier`/`diagnosis` folders are no longer allowed under `docs/assessments`.
- Updated tests and docs (`AGENTS.md`, assessment/workflow docs, templates,
  ADR, recordkeeping, active report/audit/plan links, changelog, and the
  assessment index).
- Verification: see the pull request verification table; no independent review
  or model judgment is claimed.

## Learning

The assessment checker now derives the expected path from the manifest date and
ID. Keeping the date folder equal to the `ASSESS-YYYY-MM-DD-NN` date prevents
the dossier and diagnosis from drifting into unrelated folders.
