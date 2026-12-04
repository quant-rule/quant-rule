# ADR — Email Accounts and User-Owned Profiles

- Date: 2026-12-04 (UTC)
- Status: Accepted
- Owner: Human
- Claim type: ADR (Architecture Decision)
- Supersedes: [`ADR-2026-11-12-03`](../2026-11-12/03-single-principal-no-accounts.md)
- Amends: [`ADR-2026-11-12-11`](../2026-11-12/11-profiles.md)

## Context

The released product is single-principal: one operator, no accounts, no user
isolation, and profiles are organisational scopes only. The human asked for
multiple individual users who register with an email, sign in without a
password, keep their research private, and let an agent operate without reading
email. Tenancy, teams, and sharing remain out of scope.

The data plane already scopes every catalog row, run, stage, research record,
and simulation by `profile_id`. The missing control is a verified user-to-profile
ownership check at the gateway.

## Decision

| Concern | Decision |
|---|---|
| Boundary | The **user** is the security boundary. A profile is organisational within the user, never a tenant. |
| Registration | An email address creates a pending identity; the first verified login activates it. |
| Login | A one-time link token and short code, both hashed at rest and single-use. No passwords. |
| Browser session | `HttpOnly`, `SameSite=Lax` cookie; `Secure` on HTTPS; revocable. |
| CLI/agent session | Opaque bearer token stored under `QUANTRULE_HOME` at mode 600, or a named agent token shown once. |
| Ownership | `gateway.profiles.owner_user_id`; every profile-scoped request checks it. |
| Modes | `open` (loopback, single user), `token` (legacy shared bearer), `accounts` (email accounts). |
| Legacy | `QR_LEGACY_OWNER_EMAIL` claims all unowned profiles at its first verified login. |
| Agent | A named token is user-scoped, hashed at rest, listed and revoked independently. |
| Email transport | SMTP behind a trait; file mailer and Mailpit for development. |

The gateway is the only public surface, so it performs the ownership check before
proxying. Internal services trust the injected profile header on the private
network; that trust boundary is unchanged.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| OIDC / Keycloak | A large identity service for a single-host research product; unnecessary operational load. |
| Passwords | Recovery, hashing, lockout, and reset flows for no product benefit. |
| Social login | Third-party identity and vendor coupling; not sovereign. |
| Token-only accounts | No registration, no recovery, no per-user audit. |
| Make profiles tenants now | Teams and sharing are a different product decision; the user model leaves room. |

## Consequences

- An email compromise is account takeover. There is no second factor in v1; this
  is recorded as residual risk.
- Every profile-scoped route must prove ownership. A missed check is a privacy
  defect, not a bug.
- Email addresses are PII in the gateway database and backups. Logs carry the
  user id, not the address.
- The legacy `default` profile remains unowned until the configured email
  verifies; without that configuration it stays inaccessible.
- Open and token modes keep working; accounts mode is additive.

## Revisit trigger

Revisit when teams, sharing, or tenant membership appear; when account deletion
or an email change is required; or when a second authentication factor is
warranted.

## Verification

- Two users cannot read each other's profile, dataset, run, research, stage, or
  simulation by id or header.
- A link or code works once, expires, and is rate-limited.
- The legacy owner alone claims `default`.
- An agent token operates without email and is refused after revocation.
- Every profile-scoped route is covered by the ownership matrix.
