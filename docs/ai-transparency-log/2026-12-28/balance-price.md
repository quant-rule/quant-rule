# AI Transparency Log — Balance Price Diagnostic Reading

- Date: 2026-12-28 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Plan: [`balance-price.md`](../../execution-plans/2026-12-28/balance-price.md)
- Workflow: Model Change + Execution Plan
- Claim type: Behaviour Claim

## Intent and boundary

Implement the approved diagnostic `balance_price` reading in `price-core` from
the existing 96-bar/24-bin volume-profile allocation: role `diagnostic`, no
events, no strategy access, no realized-price proxy, and no metrics layer.
The model behavior change is limited to the new reading, its contract/registry
records, artifact columns, generated evidence, identity freeze
`model:price-core@2026-12-28` / registry `2026-12-28.1`, and the supporting
tests and documentation.

## Verification and evidence

Filled during execution with commands actually run and their observed results.
