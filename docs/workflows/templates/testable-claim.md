# Testable Claim and Test Selection

## Claim template

- Given: <initial state, inputs, configuration>
- When: <single action or computation>
- Then: <observable result, value, error code, or artifact>
- Oracle: <independent rule, contract, golden fixture, or reference calculation>
- Scope / not covered: <edges, platforms, or paths not claimed>

## Test-selection matrix

| Risk / behavior | Unit | Integration | Golden | Property / model | Negative / denied path | Manual / opt-in |
|---|---|---|---|---|---|---|
| Deterministic signal output | formula/edge | pipeline | checked-in fixture | determinism/causality | invalid input | cross-machine reviewer |
| Controller lifecycle | state invariant | service flow | n/a | exhaustive state model | stale lease / duplicate finalize | composed/host drill |
| Auth / ownership | hash/limiter | route/session | fixture config | exhaustive trace model | foreign profile / replay | accounts-live Mailpit |
| Persistence / schema | parser | Postgres conformance | compatibility fixture | roundtrip/idempotence | wrong schema / duplicate | opt-in Postgres |
| Security / supply chain | checker/guard | release contract test | SBOM/CVE fixture | n/a | secret/key/expired allowlist | release workflow |
| UI / client | component/store | contract binding | parity fixture | n/a | denied/error state | browser e2e |

Use an independent oracle: the expected result must come from a specification,
contract, reference calculation, or checked-in golden, not from the same rule
implemented twice by the same author. Keep the smallest test that proves the
claim; add a fail-before regression guard for fixed defects.
