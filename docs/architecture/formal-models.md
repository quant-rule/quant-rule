# Formal Lifecycle and Security Models

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`control-plane.md`](control-plane.md), [`data-plane.md`](data-plane.md), [`security.md`](security.md)
- Claim type: Behaviour Claim

These are executable abstractions of QuantRule's concurrency and security
state machines. They are test-only models: they do not execute production code
and never feed model readings or strategy decisions. The Rust tests exhaust the
small abstract state spaces; they are the fast gate's traceable proof for the
properties they name.

## 1. Run, stage, lease and publication model

The model is in
[`crates/quantrule-evidence-service/tests/formal_lifecycle_model.rs`](../../crates/quantrule-evidence-service/tests/formal_lifecycle_model.rs).
It models a run whose lifecycle is `queued -> running -> succeeded | failed |
cancelled`, with a stage active flag, lease term, lease liveness, completed
artifacts, manifest verification, publication and owner cancellation.

| Property | Meaning | Proof obligation |
|---|---|---|
| `P1` | A run becomes `succeeded` only after artifacts are complete and the manifest is verified | Every reachable state with `run == Succeeded` has `finalized`, `manifest_verified`, `artifacts_complete` and `published`; `finalized` implies the same and no live lease |
| `P2` | No partial artifact set is published | `published` implies `run == Succeeded`, `manifest_verified` and `artifacts_complete` |
| `P3` | A stale worker cannot finalize | `finalize` is enabled only while `lease_live`; the reachable-state check finds no finalized state without a live lease at the transition |
| `P4` | Terminal states are absorbing | `succeeded`, `failed` and `cancelled` have no outgoing transition in the transition function |
| `P5` | Cancellation requires ownership | The cancel operation is exposed only for the authorized owner; the non-owner call returns no transition |
| `P6` | Reclaim is idempotent at the abstract boundary | After lease expiry and reclaim, the finalization path reaches the same terminal publication flags; recomputation cannot bypass verification |

The abstraction deliberately omits queue message identity, database row fields,
and retry counters; those are exercised by the integration suite. The model
assumes a finite retry/lease-term bound so the state set is finite. If the
model and implementation diverge, the integration tests or the boundary guard
is the source of truth and this document must be revised.

## 2. Authentication and session protocol model

The model is in
[`crates/quantrule-gateway/tests/auth_protocol_model.rs`](../../crates/quantrule-gateway/tests/auth_protocol_model.rs).
It abstracts the passwordless email flow as request -> code/link issued ->
verified or expired, followed by session/token issuance and revocation, with
profile ownership and single-use replay checks.

| Property | Meaning | Proof obligation |
|---|---|---|
| `A1` | A code/link is single-use | A consumed credential has no successful verification transition |
| `A2` | Expired credentials never authenticate | Expiry precedes verification in every accepting trace |
| `A3` | Replay of a consumed credential fails | Every trace containing verify after consume is rejected |
| `A4` | Revoked sessions/tokens deny access | A revoked session/token has no authorized transition |
| `A5` | Ownership is checked before profile-scoped access | An authorized profile access requires matching owner identity |
| `A6` | Repeatable failure state is bounded | Incorrect attempts are counted/limited and cannot reach success after the limit |

The model is symbolic: cryptography, email transport and browser cookie
attributes are represented by abstract issue/verify/revoke actions and are
covered by the gateway integration tests (`auth_conformance`, `auth_rotation`,
`account_cases/*`). A Tamarin model can refine these traces later, but is not a
build dependency.

## 3. Refinement ladder and limits

The models follow a small-to-richer ladder: minimal state and transitions
first, then lease/reclaim/cancel, then security credentials/ownership. Every
refinement states the new state variables and the property it checks. The
model checking is bounded exhaustive exploration of the finite abstraction, not
an unbounded proof over production heap state. The plan records this limit
honestly; a future TLA+/Tamarin/Alloy artifact may extend it only after a
dependency and tooling decision.
