# ADR — Result Emails via a Gateway Consumer

- Date: 2026-12-04 (UTC)
- Status: Accepted (amended 2026-12-05)
- Owner: Human
- Claim type: ADR (Architecture Decision)
- Related: [`01`](01-email-accounts-user-owned-profiles.md)

## Context

A run and a research decision finish in the evidence service. The user asks to
receive the config, the published results, and the digest by email so the
evidence can be archived outside GitHub. The evidence service owns the terminal
state and the artifact bytes; the gateway owns the verified email address, the
session, and the mail transport.

The control plane already publishes ids-only events through a durable outbox and
RabbitMQ. The event must not carry a reading, a candle, a digest, or an artifact.

## Decision

| Concern | Decision |
|---|---|
| Event source | Evidence publishes `run.finalized` after a terminal finalize and `research.decided` after a decision. |
| Payload | `run_id`, `profile_id`, and a status code; or `improvement_id`, `profile_id`, and a decision code. Nothing else. |
| Transport | A dedicated `notifications.gateway` queue bound to both routing keys. |
| Consumer | The gateway consumes the queue only in accounts mode. |
| Identity | The gateway resolves `profile_id` to its owner and checks the owner's opt-in. |
| Content | The gateway fetches the run detail and published report through its existing evidence client; it never reads the evidence schema. |
| Idempotency | A unique `(user_id, kind, subject_id)` email-log row makes a redelivery a no-op. |
| Failure | A send failure is recorded and logged; it does not undo the run. Email is a convenience copy, not evidence. |
| Scope | Run succeeded, run failed, and research decision in v1. Stage and simulation emails may follow. |

The event carries only ids, so the queue still respects content-over-identity.
The gateway gains one background consumer; it can be extracted into a service if
it grows beyond notification delivery.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Evidence sends the email | It would copy identity/PII into evidence and give the evidence service a mail transport it does not own. |
| Gateway polls evidence | Adds latency and a polling loop; misses the existing event topology. |
| Explicit `run email` only | Does not deliver the requested “when it finishes” behavior. |
| Attach artifacts to the queue message | Violates content-over-identity and makes the broker a data path. |

## Consequences

- The gateway needs a queue URL and CA in accounts mode. If the broker is absent,
  login still works and result emails are disabled with a warning.
- Terminal events are best-effort; the run record remains authoritative.
- The first version emails the run owner (the first submitting profile). A shared
  run submitted by several profiles notifies the recorded owner only; sharing is
  out of scope.
- The queue declaration is a fifth `QueueKind`; all queue-owning services declare
  it, and the gateway consumes it.

## Addendum — 2026-12-05

The code and the contract now agree on a fan-out model. A terminal event carries
only the subject id and, when known, the submitting profile; the gateway resolves
the run's submitters and emails every submitting profile's owner who opted in.
The `(user_id, kind, subject_id)` log row still sends once per user. A send
failure is retried with the notification queue and the email-log cap of five; a
claim older than ten minutes is reclaimed. Sharing is therefore in scope as
fan-out to the profiles that submitted the run, not to arbitrary readers. The
"first submitting profile only" and "sharing is out of scope" clauses above are
superseded by this addendum.

## Verification

- One terminal run produces one email to each opted-in submitting profile owner.
- Opt-out sends nothing; a redelivery sends once.
- No other user's inbox receives the result.
- The canonical run digest is unchanged by accounts or notification code.
- The email carries config hash, data version, digest, and published metrics, and
  links to the run.
