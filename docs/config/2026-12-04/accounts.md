# Email Accounts and Mail Configuration

- Status: Current in v2.0.7
- Part of: [`docs/config/README.md`](../../README.md)
- Decision: [`ADR-2026-12-04-01`](../../adr/2026-12-04/01-email-accounts-user-owned-profiles.md)
- Claim type: Behaviour Claim

## 1. Modes

| Mode | Gate | Use |
|---|---|---|
| `open` | None; the bind must be loopback | Local single-user `make up` |
| `token` | Shared `QR_BEARER_TOKEN_FILE` | Legacy shared-bearer mode; same-host or lab/reference |
| `accounts` | Email session | Multi-user deployment; clients on the gateway host or another machine over HTTPS |

`QR_AUTH_MODE` selects the mode. Without it, a configured bearer file implies
`token`; otherwise the mode is `open`. Accounts cannot be combined with a
bearer token file. Off loopback, accounts requires an `https` `QR_PUBLIC_URL`;
this is the supported remote accounts path. A public CA and a public deployment
are not claimed. The supported deployment remains single-host.

## 2. Variables

| Variable | Default | Meaning |
|---|---|---|
| `QR_AUTH_MODE` | inferred | `open`, `token`, or `accounts` |
| `QR_AUTH_PUBLIC_BIND` | `QR_BIND` | Host bind a container publishes; open mode checks it |
| `QR_PUBLIC_URL` | — | Origin in links and the cookie policy; required in accounts |
| `QR_REGISTRATION` | `closed` | `open` or `closed`; registration is closed unless explicitly opened |
| `QR_MAIL_MODE` | — | `smtp` or `file`; required in accounts |
| `QR_SMTP_URL_FILE` | — | Absolute secret file with the relay URL |
| `QR_SMTP_ALLOW_PLAINTEXT` | `0` | Allow plaintext SMTP off loopback (dev only) |
| `QR_MAIL_FROM` | `no-reply@quantrule.local` | Sender address |
| `QR_CODE_PEPPER_FILE` | — | Required pepper secret for the short-code hash |
| `QR_MAIL_DIR` | `target/mail` | File-mailer directory |
| `QR_LOGIN_TTL_SECONDS` | 900 | Link/code lifetime |
| `QR_SESSION_TTL_SECONDS` | 2592000 | Browser/CLI session lifetime |
| `QR_LOGIN_COOLDOWN_SECONDS` | 60 | Per-email request cooldown |
| `QR_LOGIN_GLOBAL_PER_MINUTE` | 60 | All-address request cap per minute |
| `QR_AGENT_TOKEN_TTL_DAYS` | 90 | Cap for a named agent token |
| `QR_LEGACY_OWNER_EMAIL` | — | Email that claims unowned profiles |

A code is verified with the address that received it; five wrong attempts
consume the sign-in row. The stored code hash uses the pepper file, so a copy of
the database alone cannot check a code offline. Accounts mode refuses to start
without the pepper. The global cap counts every address, so a burst can delay a
new request for up to one minute. Result email goes to each submitting
profile's owner and carries the run config and artifacts up to a 10 MiB cap,
then a manifest and the run link; a failed send is retried up to five times.

The SMTP URL is a secret file, never a plain environment value. It may carry
credentials. `smtp://` is accepted for a loopback sink; `smtps://` is the
implicit-TLS relay.

## 3. Development stack

```bash
make accounts          # gateway :8081, Mailpit :8025, separate volumes
make accounts-seed     # legacy, alice, bob, carol, agent-1
make accounts-smoke    # isolation, legacy claim, agent token
```

The identities use the reserved `.test` domain: `legacy@quantrule.test`,
`alice@quantrule.test`, `bob@quantrule.test`, `carol@quantrule.test`, and
`agent-1@quantrule.test`. Mailpit accepts them; never send them through a real
relay. Sessions and agent tokens are written under `.dev/accounts/` at mode 600.
The overlay is development-only and is not in the release image.

## 4. Agent operation

```bash
quantrule auth login agent-1@quantrule.test
quantrule auth verify <code>
export QUANTRULE_HOME=$PWD/.dev/accounts/agent-1
export QUANTRULE_TOKEN_FILE=$PWD/.dev/accounts/agent-1/agent.token
quantrule dataset list
quantrule auth status
quantrule auth whoami
quantrule auth token create agent-demo
quantrule auth token list
quantrule auth token revoke <session-id>
quantrule account show
quantrule account notify --run-succeeded on
quantrule auth logout
```

`auth token create <label>` prints the token once. The gateway stores its
SHA-256 and lists the token without the secret. A separate agent user sees only
its own profiles; the human's agent can use a token created for the human's user.
There is no arbitrary sharing in v1; a shared run notifies every submitting
profile owner.

## 5. Troubleshooting

| Symptom | Check |
|---|---|
| `mail.unavailable` | SMTP URL file, sender, Mailpit on 8025; `/ready` mail report |
| `auth.rate_limited` | Wait the per-address cooldown or the global minute; check `QR_LOGIN_GLOBAL_PER_MINUTE` |
| `auth.mode_disabled` | `QR_AUTH_MODE=accounts` and an accounts deployment |
| Cross-user 404 | Expected; the profile is not owned by the session |
| `auth.required` in the CLI | `auth login`, then `auth verify`; check `QUANTRULE_HOME` |
