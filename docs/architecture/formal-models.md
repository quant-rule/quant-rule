# Formal Lifecycle and Security Models

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`control-plane.md`](control-plane.md), [`data-plane.md`](data-plane.md), [`security.md`](security.md), [`tamarin-auth-model.md`](tamarin-auth-model.md)
- Claim type: Behaviour Claim

These are executable abstractions of QuantRule's concurrency and security state
machines. They are test-only models: they do not execute production code and
never feed model readings or strategy decisions. The Rust tests exhaust the
small abstract state spaces as the fast gate's traceable proof for the named
properties; the production integration tests remain the source of truth for
real persistence and transport behavior.

## 1. State variables and transition rules

### 1.1 Run lifecycle

Model: [`crates/quantrule-evidence-service/tests/formal_lifecycle_model.rs`](../../crates/quantrule-evidence-service/tests/formal_lifecycle_model.rs).
Mapped production paths: `src/postgres_runs/`, `src/leader.rs`, `src/outbox.rs`,
`src/reconcile.rs`, and the run actions route.

| Variable | Values | Meaning |
|---|---|---|
| `run` | queued, running, succeeded, failed, cancelled | terminal states are absorbing |
| `outbox_pending` | bool | queued work has not been published to the queue |
| `lease_term` | 0..3 | lease/fencing term, one per claim attempt |
| `lease_live` | bool | current term may finalize |
| `stage_active` | bool | a stage is still computing |
| `artifacts_complete` | bool | all stage artifacts are present |
| `manifest_verified` | bool | manifest and digest verified |
| `published` | bool | terminal artifact set visible |
| `finalized` | bool | run record reached succeeded |
| `attempts` | 0..3 | claims consumed, including the initial claim |
| `dead_lettered` | bool | exhausted delivery is terminal |

The attempt bound is the production `quantrule_service_api::MAX_ATTEMPTS` (3)
imported into the test; the model asserts the production constant matches its
bound. Transitions: `deliver_outbox` clears `outbox_pending`; `claim` enters
running only after delivery and consumes one attempt; `finish_stage` sets
`artifacts_complete`; `verify_manifest` requires complete artifacts; `finalize`
requires a live lease, verified manifest, no active stage and not already
finalized; lease expiry clears liveness and stale verification; reclaiming an
expired lease consumes an attempt; when no attempts remain the next claim or
expired lease reaches `dead_letter`; owner `cancel` reaches cancelled from any
non-terminal state.

### 1.2 Stage, outbox, and publication lifecycle

Model: [`crates/quantrule-backtest-service/tests/stage_lifecycle_model.rs`](../../crates/quantrule-backtest-service/tests/stage_lifecycle_model.rs).
Mapped production paths: `src/stage/` in the backtest and evidence services.

State tracks stage status (queued, claimed, running, computed, manifest written,
finalized, failed, cancelled), lease term/liveness, consumed claim attempts,
outbox delivery, manifest verification, and terminal stage publication.
Transitions mirror claim, heartbeat/expiry, compute result, write manifest,
finalize, retry/requeue, dead-letter, and cancel. The attempt bound is the
production `quantrule_service_api::MAX_ATTEMPTS` (3), counted at claim time; a
delivered queued stage at the attempt bound fails rather than remaining stuck.
The manifest is written only after computation; a stale term can never write or
finalize; retry exhaustion is terminal in the dead-letter state.

## 2. Safety, liveness, and assumptions

| ID | Property | Proof obligation |
|---|---|---|
| P1 | Succeeded runs have verified complete published artifacts and no live lease | every reachable `succeeded` state satisfies all flags |
| P2 | No partial artifact set is published | `published` implies verified complete artifacts and succeeded |
| P3 | A stale worker cannot finalize or publish | no reachable state transitions to published without a live lease; expired states have no finalization edge |
| P4 | Duplicate finalization is impossible | terminal states have no outgoing transitions and finalize requires `!finalized` |
| P5 | Cancellation requires ownership | non-owner cancel returns no transition; owner cancel reaches cancelled |
| P6 | Reclaim is bounded and idempotent | claim attempts never exceed the production bound; retry recomputation cannot bypass verification |
| P7 | Dead-letter and all terminal states are absorbing | exhausted attempts reach a terminal failed state with no outgoing edges |
| P8 | Every non-terminal state can reach a terminal state without owner cancellation | environment transitions (excluding owner cancel) always provide progress and a bounded path to a terminal state |

Assumptions: the abstraction uses the production finite attempt/lease bounds
(`MAX_ATTEMPTS = 3`; the auth code bound is `MAX_LOGIN_ATTEMPTS = 5`), omits
database row fields, message identity, timestamps, and cryptographic details.
The environment is assumed to schedule an enabled non-cancel transition; the
liveness check is graph reachability over environment transitions only, not a
bounded-time or fairness proof. These omissions are sound for the safety
properties checked; integration tests cover persistence, transport, and
concurrent PostgreSQL behavior. If a model diverges from implementation, the
integration tests and boundary guards are authoritative and this document must
be updated.

## 3. Authentication and session protocol

Model: [`crates/quantrule-gateway/tests/auth_protocol_model.rs`](../../crates/quantrule-gateway/tests/auth_protocol_model.rs).
Mapped production paths: `src/auth/{token.rs,middleware.rs,routes.rs,store.rs}`.

State variables: credential kind (`code` or `link`), credential state
(`issued`, `consumed`, `expired`), session state (`none`, `active`, `revoked`),
token state with rotation generation, attempt counter (0..`MAX_LOGIN_ATTEMPTS`,
imported from the production model), credential kind, profile ownership match,
and authentication flag. Transitions cover issue, wrong verification attempt,
correct single-use verification, expiry, session revocation, token revocation,
and token rotation.

| ID | Property | Proof obligation |
|---|---|---|
| A1 | Code/link credentials are single-use | a consumed credential has no verification transition |
| A2 | Expired credentials never authenticate | every accepting verification starts from issued and unexpired state |
| A3 | Replay fails | verify after consume returns no transition |
| A4 | Revoked sessions or tokens deny access | authorization requires active session and active current token |
| A5 | Ownership is checked before profile access | authorization requires matching owner and owned profile across every explored state |
| A6 | Failure handling is bounded | the production `MAX_LOGIN_ATTEMPTS` (five) failed attempts expire the credential; no success after limit |
| A7 | Token rotation does not resurrect revoked credentials | rotate only preserves an active token; revoked has no reactivation edge |

Cryptography, email transport, cookie attributes, request rate limits, and
wall-clock expiry details are abstracted and covered by gateway integration
tests (`auth_conformance`, `auth_rotation`, `account_cases/*`). The symbolic
protocol artifact and its limits are in
[`tamarin-auth-model.md`](tamarin-auth-model.md) and the optional rules file
[`auth-protocol.spthy`](auth-protocol.spthy).

## 4. Refinement ladder and limits

The models refine in three steps: (1) minimal run/stage/credential states and
invariants; (2) lease/term, retry/DLQ, outbox and cancellation; (3) full auth
credential/session/token/rotation and ownership relations. Each layer names the
new variables and property checked. Exploration is bounded exhaustive reachability
over finite abstractions, not an unbounded proof over production heap or SQL
state; Tamarin/PEPA are optional manual artifacts and not gate dependencies.
