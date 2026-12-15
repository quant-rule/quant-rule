# Evaluator Remediation Planning — AI Transparency Log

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

- Verified the nine findings against baseline `f3899c12` with direct code
  references in `crates/quantrule-governance/src/improvement/model_claim.rs`,
  `model_claim/stats.rs`, `model_prediction.rs`,
  `model_prediction/eval_body.inc`, `crates/quantrule-model/src/spec/v2.rs`,
  and `docs/model/2026-12-14/typed-claims.md`.
- Recorded findings `AUD-2026-12-15-01..09` in
  `docs/audits/2026-12-15/expert-assessment-evaluator-audit.md`, with
  remediation options, recommendations, and verification expectations.
- Drafted the `Proposed` remediation plan with decisions pending human and
  Quant roles approval; no code/test changes were made and no independent
  review is claimed.

## Learning

The expert's evaluator findings reproduce directly in the current source.
Several defects share causes: catch-all metric fallback, one-sample cluster SE
reused for contrast bounds, and optional timestamps treated as unbounded. The
plan therefore groups fixes around shared evaluator primitives and requires
contract decisions (MFE/MAE direction, drawdown/tail-loss, `target_coverage`,
vote groups, gap policy) before implementation.
