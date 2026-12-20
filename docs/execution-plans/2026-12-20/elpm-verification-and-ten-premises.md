# ELPM Verification and Ten-Premise Model Campaign — Execution Plan

- Date: 2026-12-20 (UTC)
- Status: Verified (sequential same-agent verification; human acceptance and merge pending)
- Claim type: Behaviour Claim
- Workflows: [Execution Plan](../../workflows/execution-plan.md), [Model Research](../../workflows/model-research.md), [Improvement Workflow](../../workflows/improvement-workflow.md)
- Parent: [ELPM production integration](elpm-production-integration.md) (Verified); [ELPM development](elpm-development.md)
- AI log: [`docs/ai-transparency-log/2026-12-20/elpm-verification-and-ten-premises.md`](../../ai-transparency-log/2026-12-20/elpm-verification-and-ten-premises.md)
- Human approval: 2026-12-20 (UTC), instruction `aproved proceed fix everything now` after read-only preflight

## 1. Intent

Independently (within the available tooling, with sequential same-agent passes disclosed) verify that the ELPM production integration is completely implemented in code, docs, and tests; fix every defect found; and run a new bounded, pre-registered ten-premise exploratory model campaign on `model_dev`, recording the evidence without accepting any claim or baseline.

## 2. Current state

- `main` at `90084c93` contains the merged development baseline, ELPM production integration, and gap fixes.
- `docs/execution-plans/2026-12-20/elpm-production-integration.md` is `Verified`; focused governance and package tests pass on a fresh read-only pass.
- No accepted ELPM claim or baseline exists; `CLM-0448` is diagnostic and not accepted; `ELPM-CPR-001` Record B is incomplete.
- All prior model programmes are closed (150 premises resolved, 887 recorded opportunities; no accepted claim for those campaigns).
- The ELPM production artifact was generated from real `model_dev` source data in a local research directory for verification; the ELPM research-claim path remains governed by `ELPM-RD-001` and was not used for predictive claims.

## 3. Scope

### Included

- Re-run the plan's focused verification commands and the full workspace gate; fix any observed defect within the approved ELPM integration or test/doc consistency scope.
- Verify the registry, config v5, scoped computation, ELPM artifact/provenance/cache/digest, model-service bundle, shared report route, shell/browser parity, and strategy exclusion.
- Pre-register `PROGRAM-2026-12-20-01` with ten new-typed, non-overlapping model premises on `model_dev`, evaluate each once with `qr-governance improvement model-claim`, and record raw outputs, manifests, hashes, and limitations.
- Update the plan verification table, AI transparency log, changelog, and programme registry.

### Excluded

- Accepting any ELPM claim, model claim, or baseline; opening `ELPM-CPR-001` or confirmatory/validation data; strategy or portfolio research; changing model mathematics or the approved 15 model outputs.

## 4. Decisions

| ID | Decision | Consequence | Status |
|---|---|---|---|
| D1 | Run the ten-premise campaign as exploratory `model_dev` research only | No claim acceptance, no baseline, no strategy eligibility | Approved by the human instruction; new program is distinct from closed programmes |
| D2 | Use the cumulative recorded search ledger (887 prior + 10 new = 897 opportunities) for the corrected verdict | Stricter Bonferroni alpha; conservative against data snooping | Recorded before the first run in the programme manifest/charter |
| D3 | Keep ELPM predictive evaluation under `ELPM-RD-001`/Record B, not this ten-premise campaign | Avoids crossing the diagnostic/confirmatory boundary; the new premises exercise existing published 15-line outputs | Approved within the ELPM integration boundary |
| D4 | Any verification defect found in the ELPM integration is fixed with a regression test and docs update | Preserves existing 15-line outputs and accepted baseline | Within approved scope |

## 5. Work breakdown

1. **Verification pass.** Run `cargo run -q -p quantrule-governance -- check --all`, the focused model/app/service/gateway/shell tests, web checks, and `tools/gate.sh`; inspect the plan's PI rows and current code/docs for remaining gaps.
2. **Repair pass.** Fix any failure or contract gap found; add/adjust regression tests and update docs/changelog as required.
3. **Ten-premise campaign.** Freeze the charter and claims, run one evaluator pass per cell on the five archived full evaluation bundles, and record observed results and raw outputs under `docs/reports/2026-12-20/`.
4. **Quant validation and closure.** Reproduce the campaign evidence and ELPM verification sequentially (disclosed as not independent), update the plan table, AI log, changelog, and records; run the full gate last.

## 6. Acceptance criteria

- All ELPM production integration verification commands and the final `tools/gate.sh` pass; any defect found is fixed with a regression test and documentation updated.
- All ten premises are pre-registered in `config/research/PROGRAM-2026-12-20-01/claims.json` and evaluated exactly once on `model_dev`; results, raw JSON/Markdown claim outputs, and evaluation-manifest hashes are recorded.
- No claim is accepted, no baseline changes, no validation/confirmatory partition is accessed, and strategy selection still rejects ELPM.
- The plan verification table is complete and the AI log/changelog record actual work.

## 7. Risks and recovery

- Registry/version or ELPM artifact changes could affect existing model outputs; guarded by the full gate and digest/boundary tests. Stop if an existing artifact digest changes.
- Ten-premise search could overfit; guarded by the cumulative 897-opportunity correction and reported per-instrument/per-fold outputs; no promotion.
- Local research outputs are untracked; the durable evidence is the recorded command, hashes, and committed result files.

## 8. Stop conditions

- Any existing model artifact digest or accepted baseline changes unexpectedly.
- The ten-premise run would require a model/config/mathematics change or validation/confirmatory access.
- An ELPM defect cannot be repaired within the approved integration boundary.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| EV-01 | ELPM governance | Governance check passes | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` | `governance check ok` before and after the research records were added | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | No open doc/registry gap |
| EV-02 | ELPM focused tests | Registry, model, app, model-service, gateway, shell tests pass | `cargo test -q -p quantrule-governance registry` and `cargo test -q -p quantrule-model -p quantrule-app -p quantrule-model-service -p quantrule-gateway -p quantrule-shell` | all pass | Governance registry tests passed; model/app/model-service/gateway/shell suites passed with 0 failed (database/benchmark tests ignored by design) | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | Post-merge live run |
| EV-03 | ELPM implementation review | Registry/config/scoped compute/artifact/bundle/digest/report/strategy exclusion match the approved plan; defects fixed | source/docs review + tests | no open defect | Source review found no defect in approved scope; real-data ELPM artifacts for five instrument-years produced (available 8,631/8,669/8,701/6,083/6,015; 59 unavailable each; 0 partial) and BTCUSDT-2018 rerun was byte-identical for readings/events/provenance/distribution | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | No code change needed; evidence in `docs/reports/2026-12-20/elpm-production-reverification.md` |
| EV-04 | Web parity | Browser checks/tests pass | `cd apps/web && bun run check && bun test && bun run build` and Playwright visual/programme E2E | pass | `svelte-check` 0 errors/0 warnings; 336 tests passed across 54 files; Vite build succeeded; `programme.e2e.ts` 4 passed; visual snapshot refresh for stale ELPM Programme/Help baselines then `visual.e2e.ts` 18 passed | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | PR #1758 CI exposed stale visual baselines; four snapshots refreshed |
| EV-05 | Full gate | Full workspace gate passes last | `tools/gate.sh` | `gate passed: full` | `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--elpm-production-verification/target/gate`; fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance, bun check/test/build passed | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | Run after all code/docs changes |
| TC-01 | Programme charter | New programme and ten exact claims are frozen before outcome read | `config/research/PROGRAM-2026-12-20-01/{program.json,claims.json}`; `docs/governance/2026-12-20/model-verification-ten-premise-campaign.md` | valid manifest; 10 primary claims | `research program --check` returned `ok PROGRAM-2026-12-20-01 cells=10 primary=10 phase=dev retired`; 10 claims and 10 cell configs present | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | Claims hash `ce48b7fe...`; manifest hash `3e7838ca...` |
| TC-02 | Campaign execution | One evaluator pass per cell on `model_dev`, seed 0, horizon 20, 0 bps, 897-cell cumulative correction | ten `qr-governance improvement model-claim` outputs | 10 recorded results | 10 outputs recorded under `docs/reports/2026-12-20/model-verification-results/CELL-01`..`CELL-10`; all ten campaign verdicts `fail`; `CELL-04` nominal `pass` but campaign `fail`; all ten `retired_no_edge` | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | No claim accepted; no baseline changed; no validation data |
| TC-03 | Campaign evidence | Report records every result, controls, limitations, raw output hashes, and no acceptance/baseline | `docs/reports/2026-12-20/model-verification-premise-campaign.md` + committed result files | complete record | Report, `cell-results.json`, ten `claim.json`/`claim.md` pairs, five evaluation manifests, and hashes committed; `CELL-04` reproduce byte-identical | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | `CELL-04` SHA-256 `035defe7...` |
| CL-01 | Quant validation | Disclosed sequential reproduction of ELPM evidence and ten-premise results matches outputs | validation/reverification records | pass with disclosed limitations | `docs/reports/2026-12-20/model-verification-ten-premise-validation.md` records sequential same-agent verification of ELPM re-verification and ten-premise results; reproduction hashes match; no independent review claimed | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | Disclosure required |
| CL-02 | Documentation | AI log, changelog, programme registry, and plan table updated | doc review + governance check | complete | AI log, CHANGELOG entry, `docs/improvement/programmes.md` entry, charter, reports, and this table updated; `governance check --all` passed | Pass | Sequential same-agent verifier (not independent) | 2026-12-20 | Worktree/branch not merged; cleanup follows human acceptance |
