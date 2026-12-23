# AI Transparency Log — Evaluator Statistical Validity Remediation Plan

- Date: 2026-12-23 (UTC)
- Work item: evaluator statistical-validity remediation plan (source audit `docs/audits/2026-12-23/evaluator-statistical-validity-audit.md`)
- Tool: OpenCode agent (AI-assisted)
- Intent: Complete Planner triage of the published evaluator audit and draft a Proposed remediation execution plan for human approval.
- Boundary: Planning and audit-status triage only; no evaluator source/test/contract/registry/data/baseline change; no claim/baseline acceptance; no validation/confirmation access; no Git commit/push/merge.
- Verification: Planner reproduced all seven findings against baseline `43813992e42d47cdb76b40784b0f371c40097849` and recorded triage in the audit; no finding stale or duplicate. Created `docs/execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md` (`Status: Proposed`) with decisions D1-D9, phases P0-P6, traceability, and 21 verification rows. `qr-governance check --all` and `git diff --check` results are recorded in the completion report.
- Learning and limits: Findings are confirmed but remediation method choices (estimator, null construction, bandwidth/block rule, schema versioning) are not approved; the plan is `Proposed` and implementation must wait for human approval and Quant methodology freeze. Historical evidence remains immutable; any rerun is a separate pre-registered research action.

## Implementation pass — 2026-12-23 (UTC)

- Date and tool: 2026-12-23 (UTC), OpenCode agent (AI-assisted).
- Intent: Implement the human-approved remediation for `AUD-2026-12-23-01`..`07` in the dedicated worktree without changing live model behavior or accepting claims/baselines.
- Boundary: Evaluator governance code, tests, contracts, methodology/advisory/report docs, changelog, and the human-authorized local commit. No registry/claim/baseline/data changes, no validation/confirmation access, no historical rewrite, and no push/PR/merge/tag.
- Verification: Added HAC dependence-aware bounds, moving-block risk bounds, block-preserving controls, fail-closed singleton clusters, replication enforcement including interaction, additive resolution fields, and deterministic calibration tests for both evaluator paths. Targeted and workspace verification results are recorded in the plan verification table and validation report; the audit replication probe rerun fails with `replication=1 < min_instruments=2` and explicit `--shuffle-draws` on reading claims is rejected.
- Learning: Calibration of the first implementation showed Bartlett bandwidth equal to the horizon still undercovered under strong AR(1) persistence (phi 0.95), because taper weights reduce long-lag covariance contributions. The frozen primary bandwidth was therefore set to `3H` with reported sensitivity at `H`/`2H`/`3H` before outcome evaluation; the replication probe also showed a near-zero positive per-instrument effect, so the per-instrument threshold now requires the declared practical effect (`min_effect`/`min_rank_ic` or strict sign), not merely `> 0`. The Quant Researcher, Quant Developer, and Quant Validator passes were sequential same-agent passes, not independent review.

## Sequential Quant Validator pass — 2026-12-23 (UTC)

- Date and tool: 2026-12-23 (UTC), OpenCode agent (AI-assisted).
- Intent: Check finding coverage, deterministic calibration, regression guards, schema compatibility, and gate results.
- Boundary: Read-only verification perspective on the implementation worktree; no independent model judgment and no claim/baseline acceptance or historical rewrite.
- Verification: Validation record `docs/reports/2026-12-23/evaluator-statistical-validity-validation.md` records the seven-finding mapping, observed commands, calibration results/tolerances, limitations, and pending closure gates. Final local `tools/gate.sh` returned `gate passed: full`; `qr-governance check --all` returned `governance check ok`; `git diff --check` was clean.
- Learning: The pass is explicitly sequential same-agent and must not be represented as independent verification. Reduced Monte Carlo replication counts and strong-persistence coverage below nominal are disclosed; full PR/merge/verifier closure remains pending human authorization.

## Closure (2026-12-23)

- PR #1830 merged to `main` at `4553223f` after remote CI passed (`plan_and_check`, `rust`, `Gate`, `sync`). Human instruction `aproved proceeed` accepted the verified result and authorized merge.
- Sequential same-agent Improvement Verifier pass on merged `main`/closure branch reran `model_claim` 58 passed, `model_prediction` 23 passed, governance lib 461 passed, audit replication probe `verdict=fail` with `replication=1 < min_instruments=2`, `qr-governance check --all` ok, and `git diff --check` clean; this is not independent-agent verification.
- Generated blockers (`apps/web/dist`, `apps/web/node_modules`, `crates/quantrule-app/target`) were removed; `qr-governance worktree check` reported `status: clean`, empty blockers/local_data, and no containers. Local/remote branch `docs/assess-2026-12-23-01` was deleted and the task worktree removed; closure branch cleanup completed after closure merge. No release, tag, deployment, or baseline/claim change occurred.
- Plan `evaluator-statistical-validity-remediation.md` is `Verified` with V01-V21 all `Pass`; audit findings `AUD-2026-12-23-01`..`07` are `Verified`.
