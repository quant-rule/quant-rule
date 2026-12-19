# Multi-Model Final Closure — Fresh-Context Re-Review

- Date: 2026-12-19 (UTC)
- Role: Fresh-context read-only re-review subagent (not an external human audit or external model validation)
- Worktree: `/home/zantgo/Proyectos/quant-rule--multi-model-final-closure`
- Branch / basis: `fix/multi-model-final-closure` at `3c589d8d`
- Scope: remediation of the initial audit findings plus G1–G8 closure, programme version 4 / ledger v2, and verification-record accuracy
- Claim type: review record; no model, strategy, baseline, release, or edge claim
- Verdict at re-review: **Findings — do not approve yet**

## 1. Independence and limitations

- This was a fresh-context subagent re-review, not an external human audit or
  external model validation. It did not modify tracked files, commit, or rerun
  Docker, Composed/multi-host, or a live migration.
- The re-review reproduced targeted Rust tests and `governance check --all`.

## 2. Findings

| ID | Severity | Finding | Remediation |
|---|---|---|---|
| M1 | Major | G1 remediation was incomplete: `validate_state_filter` still accepted state fields that non-consumer claim types ignore (indicator magnitude/risk, structure, direction, and missing-state context), so the direct evaluator could still evaluate unfiltered; no negative tests covered these claim types. | `validate_state_filter` now takes `claim_type`, rejects all state fields for non-consumer types matching the registry `reject_state_fields` matrix, requires a state filter for context claims, and keeps event/context validation. Direct-evaluator negative tests cover indicator magnitude/risk, structure, direction, and missing-state context in addition to the event/mixed cases. |
| M2 | Major | Verification records overstated pre-remediation evidence: `FIX-10`/`FIX-11` were `Pass` while `FIX-14` said the final gate was pending, gate/image/tier evidence was from an earlier commit, dossier/re-review wording was present tense before completion, and the review report still said working-tree remediations. | Plan `FIX-10`/`FIX-11` are pending until rerun on the final remediation commit; validation report and AI log name the exact pre-remediation commit and separate pending final rerun, dossier, and re-review; review/re-review status wording is truthful until those gates complete. |
| N1 | Minor | `docs/execution-plans/2026-12-17/trend-volatility-indicators.md` still had an unqualified pending validation-claims statement. | Added the same dated historical qualifier (“pending at the 2026-12-17 plan date; later evaluated and closed with no accepted claim”). |
| N2 | Minor | Ledger negative tests did not cover prior-cell reconciliation, malformed prior programme records, or malformed frozen legacy ledger. | Added negative fixtures for unknown/mismatched/missing prior cells, characterization claim/metric mismatch, malformed legacy version/entry count, and malformed prior programme records; ledger tests moved to `ledger/tests.rs` to keep file size bounded. |
| N3 | Minor | G2 integration was helper-tested but not driven through the `model-claim` CLI, and `model-prediction` draw resolution had no targeted test. | Added a `model-claim` CLI test with `--primary-cells 887 --random-draws 2000` asserting effective/requested draw fields, corrected alpha, `random_p`, and campaign verdict; added a `model-prediction` `resolved_control_draws` test for the corrected-alpha floor and disabled-control zero case. |

## 3. Verified non-issues at re-review

- A-01/G4 canonical symlink escape resolution is wired into both panel load and provenance hashing, with real symlink-escape tests in unit and report isolation suites; no bypass path found.
- A-03/G2 `control_draws` arithmetic and wiring in `model_claim`/`model_prediction` work; the `0.05/887` full-search control test passes.
- A-04 living contract docs and A-06 V-table qualification are correct; only N1 remained and is now qualified.
- A-07 ledger mechanics, A-08 fixture path, and A-09 typo are fixed.
- G5/G8 formula and timezone contracts reproduce in targeted tests.

## 4. Observed checks

- `cargo fmt --all -- --check` clean.
- `cargo test -p quantrule-governance --lib`: 411 passed at review time.
- `cargo test -p quantrule-app --lib config`: 140 passed.
- `cargo test -p quantrule-app --lib artifact::model_bundle`: 36 passed.
- `cargo test -p quantrule-app --test report_spec_isolation`: 3 passed.
- `cargo test -p quantrule-evidence-service` migration tests: 22 passed; migration contract: 5 passed.
- `cargo test -p quantrule-model --lib sessions`: 8 passed.
- `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.

## 5. Status

The five re-review findings are remediated in this work package. A final
fresh-context review then returned one Major dossier-wording finding and three
Minor findings, remediated in commit `68484ec6`, and a follow-up final review
returned two Minor verification-record wording findings, remediated in this
package; the final review record will be added before the dossier snapshot.
