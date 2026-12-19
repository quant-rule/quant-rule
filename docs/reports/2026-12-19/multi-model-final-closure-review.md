# Multi-Model Final Closure — Fresh-Context Audit

- Date: 2026-12-19 (UTC)
- Role: Fresh-context read-only audit subagent (not an external human audit or external model validation)
- Worktree: `/home/zantgo/Proyectos/quant-rule--multi-model-final-closure`
- Branch / basis: `fix/multi-model-final-closure` at `5da4ee1a` (closure code `0ce18d2d`)
- Scope: G1–G8 closure, programme version 4 / 129 prior cells / 887 opportunities, ledger v2, migration 0042, verification records, and dossier boundary
- Claim type: review record; no model, strategy, baseline, release, or edge claim
- Verdict at audit: **Findings — do not approve yet**

## 1. Independence and limitations

- This was a fresh-context subagent audit, not an external human audit or an
  independent external model validation.
- The audit was read-only against the committed tree; the findings below were
  returned before remediation.
- The subagent did not rerun Docker/Composed/multi-host tiers or a live
  migration; those were checked against the committed verification records and
  previous gate evidence.
- Human decisions and the approved plan are taken from the recorded governance
  records; the audit did not independently authenticate instruction authorship.

## 2. Findings

| ID | Severity | Finding | Remediation |
|---|---|---|---|
| A-01 | Major | G4 symlink escape was lexical only; a normal component that was a symlink to a file outside the spec directory was accepted and no symlink test existed. | `resolve_spec_path` now canonicalizes the spec directory and resolved source (including existing ancestors) and rejects targets outside it; `provenance` unit tests and `report_spec_isolation` add real symlink-escape negative tests. The stale shell fixture panel path was changed from `../state_m1.csv` to `state_m1.csv`. |
| A-02 | Major | G1 direct evaluator returned `Ok(())` for `state_all` when `state_column` was absent and accepted `state_all` on event claims and mixed `state_column` + `state_all`, so a malformed filter could evaluate unfiltered. | `validate_state_filter` is now claim-kind and claim-type aware: it rejects `state_all` on event claims, rejects mixed `state_column`/`state_all`, rejects state fields on claim types that do not consume them, and requires a state filter for context claims; negative evaluator tests cover these cases. |
| A-03 | Major | G2 campaign control could not pass at the corrected alpha: the plus-one p-value floor `1/(draws+1)` with 1,000/2,000 draws exceeded `0.05/887`; the new test used 100 draws and `corrected_alpha = 0.05`. | Added `research::eval::control_draws` (and `minimum_control_draws`) to raise positive requested draws to the resolution required by the corrected alpha while keeping zero disabled. `model-claim` and `model-prediction` use it and record effective/requested draws. A full-search test uses `0.05/887` and recorded 2,000 requested draws, asserting pass and fail magnitude verdicts plus a risk control. |
| A-04 | Major | G7 living contracts still said wave-one/two indicators had “pending” claims, and historical plans carried unqualified pending statements. | `model-portfolio.md`, `multi-model-contracts.md`, `programmes.md`, and the 2026-12-17 plans now state the closed/no-accepted-claim disposition with dated historical qualifiers; the stale statement in `reconcile-master-vr.md` is dated and cross-linked. |
| A-05 | Major | Verification records and AI log contained premature or unsupported claims: symlink rejection was claimed before implementation, the AI log claimed a fresh audit result was recorded before the report existed, and the validation header said verification was complete while FIX-13/14 were pending. | Validation header, G1–G4 rows, audit reference, AI log, and this report now distinguish observed evidence from pending re-review/dossier/gates; FIX-13/FIX-14 remain pending until completed. |
| A-06 | Minor | G6 residual contradiction: `reconcile-master-vr.md` still asserted no `V01–V40` table existed. | Qualified as a dated historical statement and linked to the later table at `multi-model-gap-closure.md:135`. |
| A-07 | Minor | Checker negative-test claim was overstated; `ledger.rs` had no tests and validated prior entries mainly by count/prefix/payload programme. | Added ledger negative tests for wrong count, duplicate/unknown prefix, missing legacy ledger, config-hash mismatch, malformed frozen legacy ledger, malformed prior programme records, and unknown/mismatched/missing prior cells; prior entries are now checked against prior programme/claims records and every expected prior cell. |
| A-08 | Minor | Stale shell fixture `spec-v2.json` still used `../state_m1.csv`. | Updated to the confined relative path `state_m1.csv`. |
| A-09 | Minor | AI-log typo said “126-vs-127” prior-cell count. | Corrected to “126-vs-129”. |

## 3. Remediation verification observed before re-review

| Command | Observed result |
|---|---|
| `cargo fmt --all` | Exit 0 |
| `cargo test -p quantrule-governance --lib` | 411 passed, 0 failed |
| `cargo test -p quantrule-app --lib config` | 140 passed, 0 failed |
| `cargo test -p quantrule-app --lib artifact::model_bundle` | 36 passed, 0 failed |
| `cargo test -p quantrule-app --test report_spec_isolation` | 3 passed, 0 failed |
| `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |

## 4. Status

The initial nine findings were remediated in commit `3c589d8d`. A fresh-context
re-review then returned five further findings (M1, M2, N1–N3), recorded in
[`multi-model-final-closure-re-review.md`](multi-model-final-closure-re-review.md);
those remediations are applied in this package. A final fresh-context review
then returned one Major dossier-wording finding and three Minor findings,
remediated in commit `68484ec6`, and a follow-up final review returned two
Minor verification-record wording findings, remediated in this package. The
final review record will be added before the dossier snapshot; the dossier
snapshot and merge/cleanup gates remain pending until that record and dossier
build complete.
