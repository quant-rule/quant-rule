# ADR — Remote Accounts over HTTPS

- Date: 2026-12-07 (UTC)
- Status: Accepted (2026-12-07 UTC)
- Decision owner: Human
- Approval: human decision 2026-12-07: multi-user accounts are current and remote clients use HTTPS
- Related: [`ADR-2026-12-04-01`](../2026-12-04/01-email-accounts-user-owned-profiles.md), [`ADR-PC-001`](../2026-11-29/1230-programme-boundary.md), [accounts contract](../../config/2026-12-04/accounts.md)
- Amends: [`ADR-PC-001`](../2026-11-29/1230-programme-boundary.md) — the second-machine client non-goal applies to open and token mode only
- Claim type: ADR (Architecture Decision)

## Context

`v1.9.2` ships multi-user email accounts. Accounts mode supports an off-loopback
HTTPS origin with `QR_PUBLIC_URL`, so the browser and CLI can run on another
machine and sign in as a verified user. The 2026-11-29 programme boundary still
says "second-machine client" is a permanent non-goal, so the living docs
contradict the code and the accounts contract.

## Decision

1. Accounts mode supports the browser and the CLI on the gateway host or on
   another machine over HTTPS.
2. Open mode remains loopback-only and single-user. Token mode remains the
   legacy shared-bearer path for the gateway host or the lab/reference profiles.
3. The supported deployment remains the single-host Compose stack. The v2 and
   v3 multi-host profiles remain lab/reference.
4. A public CA and a public deployment are not claimed. Remote accounts use the
   operator's HTTPS certificate and the configured `QR_PUBLIC_URL`.
5. The gateway remains the only public surface. Remote access uses an account
   session; the shared bearer token is not the multi-user path.
6. The other permanent non-goals of `ADR-PC-001` are unchanged: signed image,
   Real HA, 72-hour soak, v3 production deployment, v3 rolling-update
   continuity, and service-to-service HTTP mTLS.

## Alternatives considered

| Alternative | Consequence | Rejected because |
|---|---|---|
| Keep same-host only | Consistent with the old boundary | The human decided multi-user is current; accounts mode already supports off-loopback HTTPS |
| Support a public deployment | Broader operational surface | No public-CA or public-deployment evidence is claimed |
| Use the shared token for remote users | No user isolation | Token mode is single-principal; accounts is the multi-user path |

## Consequences

- Living docs say "remote accounts over HTTPS"; the "second-machine client"
  non-goal is narrowed to open and token mode.
- The accounts contract owns the HTTPS, cookie, token, and profile-ownership
  rules.
- The deployment boundary stays single-host; multi-host remains lab/reference.
- Historical records keep their original text; this ADR is the current boundary.

## Invariants

- Only the gateway publishes a host port.
- Remote access is accounts-only; token mode is same-host or lab/reference.
- A public CA and a public deployment are not claimed.
- Real HA, signed image, 72-hour soak, v3 production, v3 rolling update, and
  service-to-service HTTP mTLS remain permanent non-goals.
- No document calls a profile a tenant.
