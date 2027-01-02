# Accounts, Sessions, and Result Emails

- Status: Current in v2.8.0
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

The browser sign-in screen presents two explicit steps without a password field:
**Your email address** (`Send sign-in email`) then **Verification code**
(`Verify and sign in`), with a collapsible `CLI equivalent` disclosure. After
submission it shows the enumeration-safe notice `If this address can be used,
you'll receive a sign-in link and verification code.` Opening a sign-in link
shows **Sign-in link ready** with **Continue with link** and **Use verification
code instead**; the link is not consumed on page load. The **Account** hub
separates **Account**, **Sessions**, **Agent access**, **Notifications**, and
**Research profiles**. Sessions show browser and command-line kinds with raw
ids as secondary details; agent tokens are created and revoked on **Agent
access** and are shown once, stored hashed, and never recoverable. The gateway
does not report which session belongs to the current browser, so no row is
marked current.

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
quantrule account show
quantrule auth session list
quantrule auth session revoke <session-id>
```

The terminal run sends one email to each submitting profile's owner with the
config hash, data version, digest, published portfolio metrics, and a link. A
succeeded notification also attaches the server-generated run report PDF
(`run-report.pdf`, considered first), then config files sorted by name, then
run artifacts in recorded order. Any omitted candidate carries an explicit
reason (`message_cap`, `unavailable`, or `hash_mismatch`), and a mandatory
`delivery-manifest.json` (`quantrule.email-delivery-manifest/v1`) lists every
candidate. The final encoded MIME message must fit the 10 MiB cap; the PDF and
a needed manifest fail closed when they cannot fit. A failed notification has
no PDF and says so in the body; research-decision emails remain text-only.

`quantrule run email <run_id>` and the **Email report to me** browser action,
`quantrule research email <improvement_id> [--baseline <id>]` and **Email
comparison to me**, and `quantrule simulation email <sim_id>` and **Email
review to me** return the same receipt shape: `sent` means the configured mail transport accepted
the message (not proof of delivery or read), with the recipient, email id,
send time, `message_bytes`, and a typed `attachments` array of included and
omitted candidates with reasons. A repeated request returns `sent: false` and
`reason: already_sent` without sending a second copy. The browser shows every
attachment candidate and omission reason; the repeat state does not imply zero
attachments were sent. The run report candidate set remains PDF → sorted
configs → run artifacts → manifest; research comparison and simulation review
emails attach their own PDF only. Comparison idempotency includes the resolved
baseline id, so a different baseline is a different email identity; the hourly
limit covers all on-demand document emails. Refusals keep the
standard non-2xx error envelope; there is no `relay_accepted` field.

The run record remains the canonical copy; the PDF and email are presentation
copies and never change the canonical digest. A send failure is recorded in
the email log and retried up to five attempts; a claim older than ten minutes
is reclaimed after a gateway restart. A retry after the relay accepted a
message can duplicate one email; the unique log and five-attempt cap bound the
window. Every document has a read-only preview operation (`run email preview`,
`research email preview`, `simulation email preview`; browser **Preview email** in the **Email a copy** group)
that uses the same attachment planner and ownership/mail checks without creating
a claim, writing the email log, or sending. It is not a delivery guarantee; the
send receipt is authoritative. If preview fails, the browser shows **Preview not
available** with the stable error and **Try preview again**. If sending fails,
the open preview keeps the failure **Email not accepted** inside the dialog with
nothing sent and leaves the send action available to retry; a direct send from
the action surface shows the same failure outside with **Try sending again**.
No failure shows an accepted receipt.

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
