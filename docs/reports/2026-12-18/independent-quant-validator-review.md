# Independent Quant Validator Review — WP5 Final Closure Records

- Date: 2026-12-18 (UTC)
- Role: Fresh-context independent Quant Validator subagent (not an external human expert)
- Worktree: `/home/zantgo/Proyectos/quant-rule--wp5-final-closure`
- Branch/commit: `feat/wp5-final-closure` at `e7f7da3f` with the uncommitted WP5 final-closure changes and new reports
- Scope: `docs/execution-plans/2026-12-18/wp5-final-closure.md`, `docs/governance/2026-12-18/final-closure-decisions.md`, `docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md`, `docs/reports/2026-12-18/strategy-research-closure.md`, `docs/reports/2026-12-18/model-premise-remaining-waves.md`, `docs/reports/2026-12-18/wp5-review-remediation.md`, `config/research/PROGRAM-2026-12-17-01/claims.json`, the 14 remaining wave protocol files, `docs/registry/validation.json`, `docs/registry/claim-relationships.json`, and `crates/quantrule-governance/src/checks/model_contracts.rs` and its tests.

## 1. Independence and limitations

- This review is a fresh-context subagent review, not an external human expert audit. The work was performed independently of the authoring session, but it is not a separate human review or an independent external model validation.
- No code, claims, protocols, or existing documents were modified. The only file written is this review report.
- Underlying evaluator outcomes were not recomputed from raw data, and no backtest was re-run. The review verified record consistency, counts, schema, immutability relative to `main`, relationship-evidence fields and paths, checker behavior, and boundary claims against the repository.
- The local evaluation bundle directory `/home/zantgo/quant-rule-data/tmp/model-premise-2026-12-18/eval-all` exists with `readings.csv`, `events.csv`, and `evaluation-manifest.json` per instrument-year, but the `prediction.csv` files named in the evaluator-stop error messages are not present there or in the repository. Raw evaluator-stop errors therefore cannot be independently re-executed from the worktree.
- The human instruction recorded in `final-closure-decisions.md` (`aprove proceed`) was taken as the recorded approval; human authorship was not independently verified.
- This review occurred before the final commit/PR/merge. The AI transparency log (`docs/ai-transparency-log/2026-12-18/wp5-final-closure.md:18-24`) and the execution-plan verification table (FC-01..FC-04) are still marked `Pending`/`In Progress`, which is expected at this pre-freeze handoff point and not counted as a blocking evidence finding.

## 2. Verification commands and observed results

| Check | Command / method | Observed result |
|---|---|---|
| Working tree state | `git status --short --branch`, `git log --oneline -5`, `git worktree list` | On `feat/wp5-final-closure` at `e7f7da3f`; expected uncommitted protocol/claims/doc/checker changes and five untracked WP5 closure docs; main worktree clean at `e7f7da3f`. |
| Claims inventory | JSON reconciliation script over `config/research/PROGRAM-2026-12-17-01/claims.json` | 150 unique premises, 15 models × 10 cells (10 trend + 140 remaining). Statuses: `retired_no_edge` 110, `retired_inconclusive` 3, `retired_pre_outcome_blocker` 21, `retired_claim_mismatch` 10, `retired_overlapping_evidence` 2, `retired_evaluator_stop` 4. Development-resolved 113 (10 trend + 103 remaining = 110 + 3); human-approved retired outcomes 37 (21 pre-outcome + 12 mismatch/overlap + 4 stop). `human_decision` is present on exactly the 37 retired-outcome cells; no `blocked_*` statuses remain; top status is `closed_all_premises_resolved_no_accepted_claim`; closure/decision/strategy paths and `phase7_decision` are present. |
| Claims diff boundary | JSON diff of working `claims.json` vs `HEAD` | 80 field changes only: top status, 37 cell status renames, 37 added `human_decision` fields, updated `remaining_waves` summary, and added `final_closure`/`final_decisions`/`strategy_closure`/`phase7_decision`. No premise, target, type, or hypothesis was changed. |
| 14 remaining protocols | JSON reconciliation script over all `*-protocol.json` files | All 14 remaining wave protocols have exactly 10 unique cells and `outcome_summary` counts summing to 10. Keys/counts reconcile to `claims.json` final statuses and closure buckets, including reclassified mismatch/overlap/stop cells. All 14 have `final_closure`/`final_decisions` references that exist. Protocol diffs vs `HEAD` touch only status/resolution/`outcome_summary`/final-disposition/final-status metadata; frozen hypotheses, metrics, correction, cohorts, and definitions are unchanged. |
| Trend protocol observation | Inspect `trend-protocol.json` | Unchanged from `HEAD`; `status` remains `frozen_pending_development` and it has no `final_closure`/`final_decisions` fields (see minor finding M1). |
| Validation registry immutability | `git diff main -- docs/registry/validation.json`, `git diff -- docs/registry/validation.json` | Zero diff lines. 447 claim records unchanged from `main`. Programme-preregistered claims show historical retired states (`no_edge`/`inconclusive`) or registered `pending`/`not_accepted`; no programme pass was accepted. Existing accepted claims `CLM-0038`/`CLM-0172` are pre-existing `MODEL-2026-12-15-01` records unchanged from `main`. |
| Claim relationships structure | JSON validation script over `docs/registry/claim-relationships.json` | 447 unique entries, all matching the 447 `validation.json` claim IDs. Exactly 447 `evidence_dependence` entries, all parse as `scope=...;condition=...;evidence=...` with non-empty fields; 0 `pending:` placeholders; all 4 unique evidence paths exist as files in the worktree. Scope counts: 445 `model_dev`, 2 `model_dev+model_validation`. Condition counts: 296 `no_accepted_evidence_programme_closure_retired_or_untested`, 131 `development_screen_mechanical_outcome_retired_or_inconclusive`, 10 `human_approved_retired_claim_mismatch`, 2 `human_approved_retired_overlapping_evidence`, 4 `human_approved_retired_evaluator_stop`, 2 `accepted_baseline_model_validation`, 2 `superseded_claim_no_accepted_evidence`. |
| Relationship diff | JSON diff vs `git show HEAD:docs/registry/claim-relationships.json` | All 286 pending placeholders replaced; 161 previously non-pending colon-scoped entries normalized too (all 447 entries rewritten). Of those, 14 trend-specific references now point to the programme final-closure report (see minor finding M1). |
| Checker review | Inspect `crates/quantrule-governance/src/checks/model_contracts.rs:603-680,704-731` and diff | New `evidence_entry_error` requires semicolon-separated `scope`/`condition`/`evidence` fields, rejects `pending:`, empty/unknown/repeated/missing fields, and missing evidence files; called for every `evidence_dependence` string. Logic is correct for current records; minor hardening gap in M5. |
| Governance tests | `cargo test -q -p quantrule-governance model_contracts` | 2 passed, 0 failed (394 filtered). |
| Governance check | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok`. |
| Diff hygiene | `git diff --check`, `git diff --name-only main`, untracked list | No whitespace errors. Changed files are only docs/config JSON, the governance checker, and new WP5 reports/decision/plan/AI-log files; no model-engine, strategy, price-core, model-config, or formula files changed. |
| Closure boundaries | Read closure/governance/strategy docs and search diffs | Strategy research is formally closed as `no_eligible_baseline/no_edge` with no strategy run or confirmation access. Phase 7 decision explicitly keeps `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` frozen with no production migration, deployment, or release tag. No claim acceptance, baseline change, confirmation data access, variant re-run, or model formula/price-core change is claimed. |

## 3. Findings

### Blocking findings

None.

### Minor findings

- **M1 (Minor) — Stale trend evidence statement and trend-protocol status.** `docs/reports/2026-12-18/model-premise-trend-wave.md:109-110` states that the claim-relationship `evidence_dependence` scope references the trend report, but the 14 trend claims (`CLM-0237`, `CLM-0238`, `CLM-0289`..`CLM-0300`) now point to `docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md` with condition `no_accepted_evidence_programme_closure_retired_or_untested`. Relatedly, `config/research/PROGRAM-2026-12-17-01/trend-protocol.json:5` still says `"status": "frozen_pending_development"` and lacks the `final_status`/`final_closure`/`final_decisions` fields present in the 14 remaining protocols, although the trend report and `claims.json` record all ten trend premises retired. Counts and claim outcomes are unaffected; this is a record-specificity and metadata-consistency issue.
- **M2 (Minor) — Remaining-waves report wave summary lines are pre-remediation mechanical counts.** `docs/reports/2026-12-18/model-premise-remaining-waves.md:27,52,75,92,109,132,155,179,196,219,246,273,297,320` retain keys/counts such as `blocked_pre_outcome` and old mechanical error/fail buckets (for example, line 52 volatility shows `fail: 9, blocked_pre_outcome: 1`, while the protocol's final `outcome_summary` is `fail: 8, retired_pre_outcome_blocker: 1, retired_claim_mismatch: 1`; line 320 calendar shows `fail: 6, blocked_pre_outcome: 4` versus protocol `fail: 2, retired_pre_outcome_blocker: 4, retired_claim_mismatch: 4`). Section 4 (`:348`) carries the correct final counts and `:356` says mechanical outcome rows remain original observations, so this is not an acceptance/count contradiction, but the wave headers no longer match the updated protocol `outcome_summary` keys/counts.
- **M3 (Minor) — "147 registered claims" scope wording.** `docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md:15`, `docs/governance/2026-12-17/model-premise-campaign.md:5`, and `docs/execution-plans/2026-12-18/wp5-final-closure.md:27-28` state 147 mechanically observed registered claims in contexts that cover all 15 waves. The 147 total is the remaining-14-wave count (119 evaluated primaries + 28 support claims: 0 pass, 138 fail, 5 insufficient/inconclusive, 4 stop). The trend wave also has 14 registered claims (`CLM-0237`, `CLM-0238`, `CLM-0289`..`CLM-0300`) separately recorded as retired/failed in `model-premise-trend-wave.md:106-107`; qualifying the 147 figure as "remaining waves" would avoid a programme-wide count ambiguity. All 150 premise dispositions still reconcile.
- **M4 (Minor) — Remediation report still uses superseded status name and external absolute error paths.** `docs/reports/2026-12-18/wp5-review-remediation.md:46` says evaluator-stop cells are `blocked_evaluator_stop` in mutable inventory/protocol records, while final closure renamed them to `retired_evaluator_stop` in `claims.json` and protocol outcome summaries. Rows `:23-27` retain absolute `/home/zantgo/quant-rule-data/.../prediction.csv` error text; notice item 5 in the execution plan (`wp5-final-closure.md:34`) said to fix wording/paths "if needed" and this was not changed. No outcome or count is affected.
- **M5 (Minor) — Checker accepts non-repo-relative evidence paths and negative coverage is helper-only.** `crates/quantrule-governance/src/checks/model_contracts.rs:675-677` checks `root.join(evidence).is_file()`; an absolute path or `..` traversal that resolves to an existing file would pass even though `docs/model/2026-12-17/claim-contract.md:54-55` specifies a repo-relative evidence path. Current entries are clean. The new unit test (`:704-731`) tests `evidence_entry_error` directly rather than a full negative `check()` fixture, though the production data test passes. Non-blocking hardening only.

## 4. Verdict

The frozen WP5 final-closure evidence passes the required independent checks: all 150 premises have final dispositions and reconcile (10 trend + 140 remaining; 103 remaining development-resolved; 37 human-approved retired outcomes = 21 pre-outcome + 12 claim-mismatch/overlap + 4 evaluator stop); the 14 remaining protocols each total 10 cells with matching final `outcome_summary`; `validation.json` is unchanged from `main`; all 447 `claim-relationships.json` entries use structured `scope=...;condition=...;evidence=...` fields with no pending placeholders and existing evidence paths; the checker and tests pass; and no claim acceptance, baseline change, confirmation access, model formula/price-core change, variant re-run, or migration/release is claimed. Strategy research is formally closed as `no_eligible_baseline/no_edge`, and the Phase 7 decision remains on frozen `price-core` with no production migration or release.

The findings above are minor documentation/metadata consistency and checker-hardening items, not blocking defects in the closure records.

**Verdict: Approve**

## 5. 2026-12-19 Addendum (post-remediation snapshot)

The findings and snapshot above are historical: the review ran before the WP5
final-closure commit. The final state was committed as `51548554` and merged to
`main` at `3b32595a`. In that state all five minor findings were remediated
before merge (PR #1737); the original text above is retained as the review
record. Final reconciled counts are:

- `claim-relationships.json`: 447 entries parse as
  `scope=...;condition=...;evidence=...`; 5 unique evidence files exist; scope
  counts remain 445 `model_dev` and 2 `model_dev+model_validation`.
- Condition counts: 294 `no_accepted_evidence_programme_closure_retired_or_untested`
  (the earlier 296 included two entries later scoped to the trend report),
  131 `development_screen_mechanical_outcome_retired_or_inconclusive`,
  2 `development_screen_retired_no_edge` (`CLM-0237`, `CLM-0238`; evidence
  `model-premise-trend-wave.md`), 10 `human_approved_retired_claim_mismatch`,
  2 `human_approved_retired_overlapping_evidence`, 4
  `human_approved_retired_evaluator_stop`, 2
  `accepted_baseline_model_validation`, and 2
  `superseded_claim_no_accepted_evidence`.
- The WP5 final-readiness table reflects these remediated paths and statuses.
  The trend protocol carries final closure metadata; its per-cell
  `status`/`verdict`/`outcome`/`final_disposition` fields and `outcome_summary`
  (10 fail) were completed consistently with the other 14 protocols on
  2026-12-19.
