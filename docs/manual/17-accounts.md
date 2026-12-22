# Accounts, Sessions, and Result Emails

- Status: Current in v2.4.1
- Part of: [`README.md`](README.md)
- Claim type: Behaviour Claim

## 1. Sign in

In accounts mode the gateway asks for an email address. It always answers the
same way for a valid address and sends a link and a short code. Open the link in
the browser and press **Continue with link**; the token is not consumed by the
page load alone. Or type the code in the terminal. There is no password.

```bash
quantrule auth login alice@quantrule.test
# open the email, then:
quantrule auth verify ABCD-EFGH
quantrule auth whoami
```

The CLI stores the session at `$QUANTRULE_HOME/session.json` with mode 600 on
Unix; on Windows it inherits the user-profile ACL (a dedicated ACL is a
follow-up). The
browser stores only an HttpOnly cookie. `auth logout` revokes the session and
removes the local file. A malformed or legacy `session.json` does not block
`auth login`, `auth verify`, `auth logout`, or `auth status`; sign in again or
log out to replace or clear it.

## 2. Profiles

Every user owns one or more profiles. A profile is a private research line, not
a tenant. `profile list` shows only the signed-in user's profiles; another
user's profile id is refused with `auth.required` or `profile.not_found`.
The first verified login creates a personal profile if none exists.

## 3. Agents

An agent should not need a mailbox. Create a named token once:

```bash
quantrule auth token create claude-desktop
```

Copy the token when it is printed. It is stored hashed and cannot be shown
again. The agent uses it through a token file:

```bash
QUANTRULE_API_URL=http://localhost:8081/api/v1 \
QUANTRULE_TOKEN_FILE=/secure/agent.token \
quantrule --profile alice-research dataset list
```

`auth token list` shows the label and expiry; `auth token revoke <id>` refuses
the token immediately. A token belongs to its user. If the agent must see only
one research line, create a separate user and profile; v1 has no arbitrary
sharing, and a shared run notifies every submitting profile owner.

## 4. Result emails

On the Account screen or with `account notify`, opt in to run success, run
failure, or research decisions:

```bash
quantrule account notify --run-succeeded on --run-failed on --research-decided on
account show
auth session list
auth session revoke <session-id>
```

The terminal run sends one email to each submitting profile's owner with the
config hash, data version, digest, published portfolio metrics, and a link. The
run record remains the canonical copy. A send failure is recorded in the email
log and retried up to five attempts; a claim older than ten minutes is reclaimed
after a gateway restart. A retry after the relay accepted a message can duplicate one email; the unique log and five-attempt cap bound the window. Stage and
simulation emails are not part of v1.

Mailpit is the loopback development sink. The accounts overlay keeps its
database in a named `mailpit` volume, so the inbox survives `make accounts-down`;
only `make accounts-reset` deletes it. The run record remains authoritative: for
evidence, export the raw message to the evidence workspace and commit the text
report rather than relying on the inbox alone.

## 5. Administration

There is no admin console. The operator owns the database and can disable a
user or rotate a token there. Account deletion and email change are follow-up
work. A production deployment supplies an SMTP relay, an HTTPS origin,
and the `QR_CODE_PEPPER_FILE` secret; rotating that pepper invalidates
outstanding codes, not links. A global one-minute request cap protects the mail
transport; a burst can delay every address briefly. See
[accounts config](../config/2026-12-04/accounts.md).
