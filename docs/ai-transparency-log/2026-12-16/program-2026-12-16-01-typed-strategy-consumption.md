# Typed Strategy Consumption — AI Transparency Log

- Date: 2026-12-16 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `PROGRAM-2026-12-16-01` typed strategy consumption plan
- Claim type: strategy contract/tooling; no strategy run or edge claim

## Intent and boundary

The human approved the plan and then the `quantrule.strategy/v2` contract
proposal; the schema name was changed to `quantrule.strategy/v11` because the
repository legacy checker retires the `quantrule.strategy/v2`..`v10` labels.
The agent implemented typed consumption without changing `v1` outputs, model
formulas, execution, portfolio, or any baseline. No research run was submitted.

## Implemented and verified

| Item | Observed |
|---|---|
| Registry metadata | `quantrule-backtest` build generates immutable `ClaimMeta` values and measurement column projection from `docs/registry/validation.json` |
| Parser | `quantrule.strategy/v11` accepts accepted A/B claim references, measurement conditions, and direction event claims; named errors cover unregistered, ineligible, diagnostic-only, grade-D, subject, timeframe, operator, duplicate, and side-selector rejections |
| Projection | Model bundle projects only named published reading columns with claim metadata and availability bar; missing columns fail closed; model-run feed adds a read-only `reading_column` accessor |
| Side boundary | Engine and parser require a direction claim for side selection; magnitude/risk/context/state/measurement filters cannot select a side; diagnostics are rejected |
| Evidence | Typed decision evidence includes claim identity and measurement value/metadata/availability |
| Tests | 11 claim-engine tests, 12 v2 parser tests, 7 bundle tests, existing workspace tests pass; full `tools/gate.sh` passed |

## Learning

- The approved plan named `quantrule.strategy/v2`, but the repository's retired
  label list forbids v2..v10 in current code. The implementation uses the next
  non-retired schema `quantrule.strategy/v11` and the contract/ADR record the
  change.
- The current registry has no accepted direction claim, so no live strategy can
  select a side yet. Tests use an explicit test lookup for the direction claim
  while preserving the production fail-closed registry lookup.
- The type engine validates through the same lookup the parser used; a test-only
  constructor was avoided in production by exposing `new_with_lookup` for the
  parser.
