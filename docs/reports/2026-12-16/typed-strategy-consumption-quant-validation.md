# Typed Strategy Consumption — Sequential Quant Validator Record

- Date: 2026-12-16 (UTC)
- Status: Sequential Quant Validator pass; not an independent agent or human review
- Scope: `PROGRAM-2026-12-16-01` typed strategy consumption (contract, parser, projection, side boundary)
- Plan: [`typed strategy consumption`](../../execution-plans/2026-12-16/program-2026-12-16-01-typed-strategy-consumption.md)
- Claim type: Behaviour Claim; enforcement and interface, no strategy edge claim

## Boundary

This pass validates the typed consumption boundary and interface. It does not
run a strategy, open validation, or claim profitability. It is a sequential
same-agent pass, not an independent review.

## Checks and observations

| Check | Method | Observed |
|---|---|---|
| Claim eligibility | Parser tests with unregistered, legacy, superseded, subject, timeframe, operator, and duplicate cases | Named rejections; accepted A/B references resolve against the immutable registry |
| Side authorization | Engine and parser tests with magnitude event, measurement-only, and state-only entries | Non-direction side selectors rejected at both boundaries; direction claim + measurement filter enters |
| Measurement metadata | Engine tests for null, future availability, mismatched units; bundle projection tests | Unavailable, future, and mismatched values hold; missing reading column fails the bundle projection |
| Causality | Claim engine append test | Later events do not change an earlier decision |
| Compatibility | Existing workspace tests and `v1` parser tests | `v1` behavior and fixtures pass unchanged |
| Full gate | `tools/gate.sh` | Passed, including workspace tests, clippy, fmt, rustdoc, web tests, and governance |

## Residual risk

- No accepted direction claim exists in the current registry, so no production
  strategy can currently use `v11` side selection; tests use an explicit test
  lookup for the direction claim.
- `quantrule.strategy/v11` replaces the plan's recommended `v2` label because
  the repository retires v2..v10.
- Strategy pack/run-v5 integration uses the same parser but has not been
  exercised with a live v11 pack; no strategy run was authorized or submitted.
