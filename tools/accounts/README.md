# Accounts development harness

The disposable multi-user stack. It is loopback-only, uses reserved `.test`
addresses, and never touches the normal `make up` volumes.

## Identities

| Identity | Email | Profile | Purpose |
|---|---|---|---|
| legacy | `legacy@quantrule.test` | `default` after claim | legacy profile claim |
| alice | `alice@quantrule.test` | `alice-research` | user A |
| bob | `bob@quantrule.test` | `bob-research` | user B, opted out |
| carol | `carol@quantrule.test` | personal | outsider |
| agent-1 | `agent-1@quantrule.test` | `agent-1-lab` | agent without email |

The seed drives the real request/verify routes, reads the code from Mailpit
(or the file sink), writes one shell home per identity under `.dev/accounts/`,
and creates a named agent token at mode 600. It never inserts a database row.

## Commands

```bash
make accounts           # gateway :8081 + Mailpit :8025, separate volumes
make accounts-seed      # users, profiles, datasets, sessions, agent token
make accounts-seed ARGS=--with-runs  # also submit the verify-mini pair as alice
make accounts-smoke     # isolation, legacy, agent create/revoke checks
make accounts-e2e       # browser auth against a live stack
make accounts-down      # stop, keep volumes
make accounts-reset     # stop and delete the disposable volumes
```

`tools/accounts/mail.sh` polls the sink for a recipient and prints the code or
the link. It is the only reader of the mailbox in the harness; no product route
returns the latest email.

`admin@quantrule.test` is the release/evidence identity. Create it with the real
auth flow when a report must be emailed; it is not part of `make accounts-seed`.
Mailpit stores its database in the `mailpit` volume (`MP_DATABASE=/data/mailpit.db`),
so the inbox survives `make accounts-down`; `make accounts-reset` deletes it.
Export the raw `.eml` and commit the text report when the email is evidence of a
verification run.

## Safety

- The API URL must be loopback; a non-loopback URL is refused.
- `.dev/` is ignored; session and agent files are mode 600.
- Mailpit is a development sink and is not in the release image.
- The fixture is `tests/fixtures/accounts/`; the test addresses are unroutable.

## Cleanup

`make accounts-reset` deletes only the `quantrule-accounts` Compose volumes.
Remove `.dev/accounts/` to discard the local sessions and manifest.
