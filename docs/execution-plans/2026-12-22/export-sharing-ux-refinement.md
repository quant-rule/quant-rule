# Export & Sharing UX Refinement — Combined Mockup and Production Implementation Plan

- Date: 2026-12-22 (UTC)
- Status: In Progress
- Claim type: Problem Claim
- Workflow: [Requirements and Design](../../workflows/requirements-design.md), [Execution Plan](../../workflows/execution-plan.md), [Change Scope](../../workflows/change-scope.md), [Recordkeeping](../../workflows/recordkeeping.md)
- Assessment: [ASSESS-2026-12-22-04](../../assessments/2026-12-22/dossier/ASSESS-2026-12-22-04.md)
- Snapshot baseline: `b39c5531acf511b3d4a9be843d40b444792e3fd6`
- Human approval: 2026-12-22 UTC instruction `aprove proceed with the full implementation` approved the combined mockup + production refinement plan and proceeding through both phases.
- AI log: [export-sharing-ux-refinement.md](../../ai-transparency-log/2026-12-22/export-sharing-ux-refinement.md)
- Quant validation: not required — presentation/workflow only; no model, strategy, execution, portfolio, analytics, canonical digest, or evidence computation changes.

## 1. Intent

Improve the presentation and workflow of PDF export and email sharing without rewriting the deterministic PDF renderer, verification logic, attachment planner, or document-email infrastructure. Deliver a high-fidelity mockup and then implement it in the real Svelte client with responsive layout, readable email preview and attachment audit, compact structured receipts, actionable errors, clean print output, full test coverage, and composed/SMTP release-gate evidence.

## 2. Current state

- Backend at snapshot `b39c5531`: deterministic tagged server PDFs, three document endpoints, SHA-256/schema/media/filename verification, shell exports, preview and self-email for run report/research comparison/simulation review, attachment planner, 10 MiB cap, idempotency, hourly limit.
- Current UI: action groups under Export/Share; generic 36rem dialog; five-column attachment table; dense receipts; Print retains surrounding screen chrome; mobile actions wrap awkwardly.
- Contract: 111 commands, 161 views, 50 errors, 8 presentation-only entries, contract hash `sha256:eb12b79d8d1cd1977a5220c4fde45d88c5fca3860215492e8a718e85d9e17dff`.

## 3. Scope

Included: Phase 1 static responsive HTML/CSS/JS mockup with renders; Phase 2 shared `DocumentOutputActions.svelte`, redesigned wide preview dialog, dedicated attachment rows, compact receipts, errors/recovery, clean print CSS, responsive/accessibility tests, docs, changelog, AI log, opt-in live accounts/Mailpit delivery verification.

Excluded: backend/renderer/API/contract/command/view/error changes; attachment planner/idempotency/rate-limit changes; arbitrary recipients/share links/public links; analytics telemetry; deeper PDF accessibility work; release tag/deployment; test weakening.

## 4. Decisions

- D1: two phases with mockup review gate G1; human instruction `aprove proceed with the full implementation` authorized proceeding through both phases.
- D2: Phase 1 mockup is static HTML/CSS/JS + Chromium PNGs under `docs/design/2026-12-22/export-sharing-mockup/`.
- D3: Phase 2 adds one shared presentation component and preserves existing contract operations, test ids, and data fields where possible.
- D4: Dialog gets a backward-compatible wide variant; default dialogs stay 36rem.
- D5: Verified recipient display uses existing auth session email; no new API or recipient parameter.
- D6: Print cleanup marks action surface and non-document wrappers `no-print`; no change to Print command semantics.
- D7: Live delivery gate extends `apps/web/e2e/accounts-live.e2e.ts` using loopback accounts overlay/Mailpit; Blocked is recorded honestly if environment unavailable.
- D8: No commit push/PR/merge outside local authorized work; release/deploy/expert send remain gated.

## 5. Acceptance criteria

1. Mockup package complete: action surfaces for three documents, preview, receipts, errors, already-accepted, print, Paper sample, desktop 1440 and mobile 390/320, zero overflow, assertions, README.
2. Production action surface has `DOCUMENT OUTPUT`/`Verified workflow`, dominant Download PDF, separated Print, secondary Markdown/CSV only on run report, `Email a copy`, verified recipient, consistent across three docs.
3. Email preview wide (760–840px desktop), mobile safe, sticky footer, dedicated attachment rows with counts/right-aligned sizes/omission reasons/SHA details/message size/body/read-only copy.
4. PDF/email receipts compact and structured; checksum/evidence separated; accepted and already-accepted distinct; errors show stable code and recovery.
5. All controls visible at 1440/768/390/320, zero horizontal overflow, min 44px action target, keyboard and accessible names pass.
6. Print media hides action surface and surrounding chrome; printed header/content remain; charts light and table headers repeat.
7. No contract/backend/dependency/test weakening; existing test ids preserved or deliberately updated.
8. Web checks/build/e2e pass; Postgres/composed/SMTP gates pass or explicitly Blocked.

## 6. Work breakdown

- W0 plan/worktree/records; W1 mockup spec; W2 HTML/CSS/JS foundation; W3 action surface; W4 preview; W5 receipts/print; W6 renders/assertions; W7 README/evidence.
- W8 Phase 2 production integration; W9 shared action surface; W10 wide preview and attachment rows; W11 receipts/errors; W12 print cleanup; W13 tests/live delivery/docs/gates; W14 review/records/handoff.

## 7. Risks and recovery

Token drift — copy tokens and verify; overflow — assertions at 320/390; copy/test breakage — preserve ids and update tests deliberately; print hiding report content — targeted `no-print` and print e2e; recipient/privacy — existing session only; environment unavailable — record Blocked, never fake Pass; scope creep — stop before backend/contract/dependency changes.

## 8. Stop conditions

Stop if backend/contract change, new dependency, G1/human authorization missing where required, security/privacy overclaim, unsafe cleanup, or failing check requiring scope change.

## 9. Verification checklist

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | W0 plan | Plan recorded and committed before implementation | `git log -- docs/execution-plans/2026-12-22/export-sharing-ux-refinement.md` | Plan commit exists | Mockup and plan committed on `docs/export-sharing-mockup` | Pass | Implementer; sequential review | 2026-12-22 | Human approved full implementation |
| V02 | W0 worktree | Dedicated worktree/branch from snapshot; assessment worktree untouched | `git worktree list`; `git status` | Clean branch/base | Phase 1 worktree created; assessment worktree untouched | Pass | Implementer | 2026-12-22 | — |
| V03 | W1-W7 mockup | Static mockup, 19 PNG renders, assertions, README, manifest | `bun docs/design/2026-12-22/export-sharing-mockup/render.mjs` | Exit 0; all renders/assertions pass | See AI log and mockup README | Pass | Implementer; sequential review | 2026-12-22 | Fixture data illustrative |
| V04 | W9 action surface | Shared surface, dominant PDF, separated Print, secondary formats, Email a copy, recipient | Updated e2e suites + manual review | All three surfaces match | — | Pending | — | — | — |
| V05 | W10 preview/audit | Wide dialog, dedicated rows, omission reasons, SHA details, message size, body, sticky footer | `export-sharing.e2e.ts` + updated print/run-detail tests | All assertions pass | — | Pending | — | — | — |
| V06 | W11 receipts/errors | Compact verified PDF receipt; accepted/already email receipts; actionable errors | e2e + component review | Fields/test ids preserved; states distinct | — | Pending | — | — | — |
| V07 | W12 responsive/a11y | 1440/768/390/320 zero overflow, visible controls, 44px targets, keyboard/a11y pass | Playwright suites | All pass | — | Pending | — | — | — |
| V08 | W12 print | All three surfaces print clean with no chrome/actions leaking | Updated `print.e2e.ts` | No leaked selectors; headers/content visible | — | Pending | — | — | — |
| V09 | W13 tests | Web check/test/build, targeted Chromium + Firefox e2e, parity/contract checks pass | commands in AI log | Exit 0; contract unchanged | — | Pending | — | — | — |
| V10 | W13 release gates | Postgres composed, Compose composed, accounts/Mailpit live preview-send-repeat pass or Blocked | `tools/postgres_composed.sh`, `tools/test_tiers.sh composed`, `make accounts*` | Pass or explicit Blocked; no duplicate email; PDF attachment present | — | Pending | — | — | Release readiness |
| V11 | W13 docs/records | Manuals/architecture/README/changelog/AI log current | diff + `governance check --all` | Governance ok; docs match code | — | Pending | — | — | — |
| V12 | W14 scope/Git | No backend/contract/dependency changes; full diff reviewed; local commits; no push/PR/merge | `git diff --name-only`; `git log`; review | Scope exact; review findings resolved | — | Pending | — | — | Human acceptance pending |
| V13 | W14 cleanup | Worktrees/branches retained until human acceptance/merge; cleanup per worktree check | `git worktree list`; `qr-governance worktree check` | Pending gate reported honestly | — | Pending | — | — | Not merged |
