# Assessment Dossiers 04–05 — AI Transparency Log

- Date: 2026-12-15 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/assessments/2026-12-15/dossier/ASSESS-2026-12-15-04.md` and `ASSESS-2026-12-15-05.md`
- Claim type: record-keeping; no model, strategy, or edge claim

## Intent and boundary

At the human's request, the agent assembled two frozen expert-assessment
dossiers from snapshot `9026f853f70098fffc99dcfc5588f1076eb6fad5`:

1. `ASSESS-2026-12-15-04` — all current model evidence since the 2026-12-12
   reset, including both `price-core` editions, the data gate, Phase 0,
   evaluator remediation, model-amplification, ten- and hundred-premise
   campaigns, one-shot validation, and accepted model baseline
   `MODEL-2026-12-15-01`.
2. `ASSESS-2026-12-15-05` — the first post-baseline strategy development
   (`strategy:rvol-expansion-follow@2026-12-15`) with all 15 primary and 15
   staged sensitivity cell configs, charter, hypothesis, result, feasibility
   context, baseline evidence, contracts, workflow gates, and relevant source/
   tests.

No code, model, strategy, data, or run behavior was changed. No expert
diagnosis was supplied or invented; both dossiers remain `draft` awaiting a
human-supplied diagnosis. `ASSESS-2026-12-15-03` was marked `superseded` by
`ASSESS-2026-12-15-04`.

## Implemented and verified

| Item | Observed |
|---|---|
| Briefings | `ASSESS-2026-12-15-04.briefing.md` and `ASSESS-2026-12-15-05.briefing.md` written with explicit Evidence sections, limitations, and expert questions |
| Manifests | Frozen snapshot `9026f853...`; 154 included files for model dossier and 272 for strategy dossier; every file read via `git show` from the snapshot commit; raw data, secrets, generated directories and `verification.json` exclusions documented |
| Build | `qr-governance assessment build` produced Markdown and PDF for both; 04 is 1,696 pages / 20 MB, 05 is 1,233 pages / 15 MB; manifests carry build hashes and page counts |
| Records | `docs/assessments/README.md`, `docs/assessments/2026-12-15/diagnosis/README.md`, `CHANGELOG.md`, and `ASSESS-2026-12-15-03.manifest.json` status updated |
| Checker | `qr-governance check --all` run after updates |

## Learning

- The two dossiers are deliberately separated: the model dossier assesses the
  complete model evidence and accepted magnitude baseline; the strategy dossier
  assesses whether the first directional rule built on that magnitude baseline
  was a fair test and what should happen next.
- The strategy dossier includes the failed 15-cell development result and the
  unrun 9 bps sensitivity configs so the expert can verify pre-registration and
  the stop rule without relying on local gateway state.
