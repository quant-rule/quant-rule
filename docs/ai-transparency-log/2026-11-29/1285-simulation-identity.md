# AI transparency log — 1285 simulation identity

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 3
  (Execution) under the approved whole-project remediation plan
  (`AUDIT-2026-11-29-whole-project`; plan
  `docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`). Claim
  type: Behaviour Claim.
- Intent: close `AUD-2026-11-29-06` and `-07` by making a simulation run record
  the bundle's data, model, and registry identity, and by confining its label,
  check, and bundle coverage to the declared `strategy_dev` 2018–2022 partition.
- Boundary: the change is limited to the simulation bundle producer, the pure
  simulation records, the simulation service's load/create/store path, one
  forward migration, the simulation and browser tests, the contracts, the
  changelog, and this log. No model, strategy, execution, portfolio, or
  strategy-result behavior changed.
- Issue: https://github.com/quant-rule/quant-rule/issues/1285

## Quant role passes (sequential, not independent)

- **Quant Researcher:** the invariant is that a simulation run reads only a
  recorded bundle whose identity is `M1.3`/`2026-11-10.2` and whose coverage
  stays inside `strategy_dev` 2018–2022. The label window is 2018–2019, the
  check window is 2020–2022, and 2023–2025 are never read. This is a
  provenance/partition gate, not a market hypothesis and not a profitability
  claim.
- **Quant Validator:** reproduced the identity refusal, the missing-registry
  refusal, the 2025-coverage refusal, the 2020 event exclusion from the label
  window, and the 2020–2022 check defaults; checked that no model, strategy,
  execution, portfolio, or analytics value changes. This was a sequential pass
  by the same agent, not an independent validator.

## What was read

- The audit findings `AUD-2026-11-29-06` and `-07`, their verification, and the
  approved plan P2.3/V06 rows; the simulation workflow entry conditions and the
  simulation bundle contract.
- The bundle producer, the pure simulation bundle/check/exit/review code, the
  service bundle loader, criteria resolver, create route, run records, memory
  and Postgres stores, simulation migrations, and the migration ledger.
- The simulation service isolation guard, which forbids a `quantrule-model`
  dependency in the service crate.

## Implemented

- The model-bundle producer writes `registry_version` beside the recorded
  `model_version`; the model identity remains the run config's `model_id`.
- The loader requires non-empty `data_version`, `model_version`, and
  `registry_version`. Create refuses a bundle whose identity is not
  `M1.3`/`2026-11-10.2`, and refuses coverage before 2018-01-01 or after
  2022-12-31.
- Prose criteria default the label selection to 2018-01-01..2019-12-31 and the
  check to 2020-01-01..2022-12-31; explicit dates outside those windows are
  refused.
- `NewSimulation`, `RunRecord`, and `SimulationDetail` carry `data_version`,
  `model_version`, `registry_version`, and `partition`. Simulation migration 17
  adds the columns with explicit `unknown`/`strategy_dev` defaults for existing
  rows; the migration is pinned in `deploy/postgres/migration-ledger.json`.
- Check, exit, and review documents read the model identity from the bundle
  instead of restating a constant; the check and exit also name the bundle
  registry.
- The browser run detail shows the recorded data version, model, registry, and
  partition.
- Added identity, partition-default, 2025-coverage, and detail tests, plus a
  Postgres identity-roundtrip test.

## Verification

- Fail-before basis: before this change the loader read only `data_version`,
  the create route applied no identity or coverage gate, the run records had no
  identity fields, and prose criteria left the label bounds unset and the check
  bounds at the bundle edges. The new tests assert those exact refusals and
  fields; a literal pre-fix build was not run.
- `cargo test -p quantrule-simulation -p quantrule-simulation-service -p
  quantrule-runtime`: all fast suites passed, including 78 pure simulation
  tests and 46 simulation-service tests; the simulation-service concurrency
  target is ignored in the fast gate.
- The ignored simulation concurrency target passed against a disposable
  Postgres database: 8 passed, 0 failed, including
  `the_postgres_row_keeps_the_identity`.
- `cargo test -p quantrule-app`: 360 unit tests and 32 integration tests
  passed, including the bundle provenance assertion.
- `cargo fmt --all -- --check` and `cargo clippy -p quantrule-simulation -p
  quantrule-simulation-service -p quantrule-app -p quantrule-model
  --all-targets -- -D warnings`: clean.
- `bun run check`: 0 errors, 0 warnings; `bun test`: 186 passed, 0 failed.
- `cargo run --quiet -p quantrule-governance -- check --all`: governance check
  ok.
- `tools/gate.sh`: `gate passed: full`; 3,501 passed, 0 failed, 38 ignored. The
  full gate does not run the browser suite; the browser check and unit tests
  above were run separately. No composed, multi-host, HA, or Windows tier was
  run for this change.

## Learning and corrections

- The service isolation guard rejects a `quantrule-model` dependency, so the
  accepted identity constants live in the simulation service's criteria module
  as the entry condition rather than being imported from the model crate. The
  producer still writes the model-owned registry version, and the run records
  use the bundle values.
- The port-parity fixture pins the review template's `M1.3` text. Rendering the
  review model from the bundle identity and giving the fixture bundle that
  identity kept the fixture byte-identical while removing the production
  constant.
- The new identity tests were split into `tests/simulation_identity.rs` because
  adding them to `tests/simulation.rs` crossed the 1,000-line file limit.
- A pre-identity bundle is refused for window/check work because the loader now
  requires the registry version; its run row and detail remain readable with
  the migration's explicit `unknown` marker.
