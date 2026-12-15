# Evaluator Remediation — AI Transparency Log

- Date: 2026-12-15 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md`
- Claim type: Behaviour Claim

## Intent and boundary

The human accepted the `ASSESS-2026-12-14-01` expert diagnosis and selected
verification and remediation planning for the evaluator findings. This pass was
read-only on code/tests and produced an audit document and a `Proposed`
execution plan for human approval. No implementation, test changes, issue
creation, dependency change, or model/strategy behavior change was made.

## Verification and evidence

Planning phase (read-only):

- Verified the nine findings against baseline `f3899c12` with direct code
  references in `crates/quantrule-governance/src/improvement/model_claim.rs`,
  `model_claim/stats.rs`, `model_prediction.rs`,
  `model_prediction/eval_body.inc`, `crates/quantrule-model/src/spec/v2.rs`,
  and `docs/model/2026-12-14/typed-claims.md`.
- Recorded findings `AUD-2026-12-15-01..09` in
  `docs/audits/2026-12-15/expert-assessment-evaluator-audit.md`.

Implementation phase after human approval (2026-12-15):

- Implemented D1-D2 outcome definitions in `model_claim/outcomes.rs`; D2-D3
  fail-closed split/continuity validation in `model_eval.rs`,
  `model_claim.rs`, `model_prediction.rs`, and `eval_body.inc`; D3 contrast
  uncertainty in `model_claim/stats.rs`; D4 risk calibration/inference in
  `model_claim.rs` and `stats.rs`; D5 replication/regime handling in
  `model_prediction.rs`/`eval_body.inc`; and D5 family voting in
  `quantrule-model/src/spec/v2.rs`.
- Added regression tests for all nine findings, updated `typed-claims.md`
  §§5.1-5.4, and recorded the sequential same-agent Quant Validator report
  `docs/reports/2026-12-15/evaluator-remediation-validation.md`.
- Observed: workspace `tools/gate.sh` passed full gate; governance 297 tests
  passed; `model_claim` 20 passed; `model_prediction` 10 passed; `spec::v2`
  17 passed; `cargo fmt`/clippy/rustdoc clean; `qr-governance check --all` ok.
- Recorded the evidence advisory in `docs/improvement/INVALIDATIONS.md` and as
  a dated addendum on the pilot report; no baseline was accepted or invalidated.
- All role passes were sequential same-agent passes, not independent agents
  or independent model judgments. No profitability or live strategy behavior
  claim is made.

Closure phase (2026-12-15, after PR #1697 merged at `d40542fb`):

- Reran the targeted evaluator tests and `qr-governance check --all` on merged
  `main`: `model_claim` 20 passed, `model_prediction` 10 passed, `model_eval` 3
  passed, `spec::v2` 17 passed, governance check ok.
- Updated the audit findings to `Verified`, the plan status to `Verified` with
  V19/V20 recorded, and the validation record with the merged closure section.
- Removed the implementation worktree and its local/remote branch after the
  worktree check reported clean; recorded the closure in a follow-up docs PR.
- This closure check was a sequential same-agent verifier pass, not an
  independent verifier or independent model judgment.

## Learning

The expert's evaluator findings reproduce directly in the current source.
Several defects share causes: catch-all metric fallback, one-sample cluster SE
reused for contrast bounds, and optional timestamps treated as unbounded. The
plan therefore groups fixes around shared evaluator primitives and requires
contract decisions (MFE/MAE direction, drawdown/tail-loss, `target_coverage`,
vote groups, gap policy) before implementation.
