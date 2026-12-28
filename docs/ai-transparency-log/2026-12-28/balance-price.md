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

- `cargo fmt --all` clean; `tools/gate.sh` returned
  `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--balance-price/target/gate`.
- `cargo run -q -p quantrule-governance -- check --all` returned
  `governance check ok`; the registry has 88 indicators, 174 events, 449 claims,
  and 152 parameters.
- Model tests passed, including `per_row_extended_indicators`,
  `extended_readings_golden`, `edge_cases`, and `domain_properties`; app bundle
  tests passed; model-service tests passed with updated identity/registry and
  golden oracle hash; the explainable strategy boundary test confirms `CLM-0449`
  is diagnostic and rejected as `ClaimIneligible`.
- Comparing the updated `extended_readings_golden.csv` against `HEAD` proved
  all 108 prior columns are unchanged and the new 109th column is
  `balance_price`.
- The sequential same-agent Quant Validator record is
  `docs/reports/2026-12-28/balance-price-validation.md`; the gate and test
  results are recorded there and the pass is disclosed as not independent.
- Historical `2026-12-25` contracts, the `MODEL-2026-12-25-01` migration, and
  accepted baseline records were not edited.
- PR #1844 passed CI (gate, rust, web, web-e2e, web-cross-browser) and merged
  as `1cfedb83`; the task worktree and local/remote `feat/balance-price`
  branches were removed after `qr-governance worktree check` reported clean.

## Learning

The working plan rejected a separate metrics layer and a cumulative-from-start
realized-price proxy; both were replaced by a single diagnostic volume-profile
median reading that reuses the frozen 96-bar/24-bin allocation. During
implementation the model test file crossed the 1,000-line cap, so the two
focused profile tests were moved into the existing `tests/balance_price.rs`
submodule and the domain artifact size warning was resolved by testing the
column in the existing all-domain slice loop instead of adding a large fixture.
The model-service and v5/worker golden digests changed intentionally with the
new model edition and were updated only after observing the deliberate output
change; the accepted baseline stayed untouched.
