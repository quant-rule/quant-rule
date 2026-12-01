# AI Transparency Log — Green-Criteria Scorecard

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1390
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Add a structured green-criteria schema and evaluate it against the candidate's
published numbers. The scorecard reports metric, operator, target, observed,
pass/fail, reason, and unit. Legacy free-form criteria remain accepted for
reproduction but are not scored. This is evaluation, not signal generation.

## Material assistance

- Added the `criteria` schema validation to the improvement manifest: metric,
  operator (`gte`, `lte`, `gt`, `lt`, `eq`), finite target, optional unit.
- Added `CriteriaResult` and the comparison fields `criteria` and
  `criteria_note`; added the evaluator for portfolio metrics and model metrics
  such as `1m.coverage_share`.
- Added the Research scorecard table and shell scorecard lines; split the API
  criteria code into `criteria.rs` after `improvement.rs` exceeded 1,000 lines.
- Updated the workflow/manual schema examples, changelog, plan, and fixtures.

## Verification and evidence

- `qr-governance contract check`: `contract ok: 73 commands, 89 views, 37 errors`.
- `qr-governance check --all`: `governance check ok`.
- `cargo test -p quantrule-api criteria`: 4 criteria tests passed.
- `cargo test -p quantrule-evidence-service --lib compare::tests`: 4 passed.
- `cargo test -p quantrule-shell --bin quantrule criteria`: 1 passed.
- `cd apps/web && bun test`: 246 passed.
- `cd apps/web && bun run e2e`: 93 passed (Chromium).
- `cd apps/web && bunx playwright test --project=firefox`: 93 passed.
- `tools/gate.sh`: `gate passed: full`.

## Quant Validator record (sequential)

- The evaluator reads the candidate's published `portfolio/metrics.json` or
  model report; it does not recompute a metric.
- Missing metrics fail with a reason; legacy manifests have no score.
- A criterion is a pre-registered threshold, not an edge claim.
- This was a sequential review by the implementing agent, not an independent
  model judgment.

## Learning and corrections

- `improvement.rs` exceeded the 1,000-line limit; criteria types, validation,
  and tests moved to `criteria.rs` rather than suppressing the size check.
- The first fixture comparison lacked the new fields; the shell/browser parity
  fixtures were updated with `criteria: []` and `criteria_note`.
