# Tutorial — Multi-User Accounts on a Local Stack

- Date: 2026-12-04 (UTC)
- Status: Current in v1.9.3
- Audience: operator, agent
- Claim type: Behaviour Claim

## 1. Start the disposable stack

```bash
make accounts
```

This builds the same image, starts the seven services on a separate Compose
project, adds a loopback Mailpit sink, and binds the gateway on
`http://localhost:8081`. Mailpit is at `http://localhost:8025`. The existing
`make up` stack on `:8080` is untouched.

## 2. Seed real test identities

```bash
make accounts-seed
```

The script drives the real `POST /auth/request` and `POST /auth/verify` routes,
reads each code from Mailpit, and writes one session per identity under
`.dev/accounts/`:

| Email | Profile | Purpose |
|---|---|---|
| `alice@quantrule.test` | `alice-research` | User A |
| `bob@quantrule.test` | `bob-research` | User B |
| `carol@quantrule.test` | personal | Outsider |
| `agent-1@quantrule.test` | `agent-1-lab` | Independent agent |
| `legacy@quantrule.test` | `default` | Claims the unowned legacy profile |

The `.test` domain is reserved and never routable. The seed refuses a
non-loopback API URL.

## 3. Prove the boundary

```bash
make accounts-smoke
```

The smoke test proves each user sees only their own profiles, another user's
profile header is refused, the legacy owner alone sees `default`, the agent
token works without email, and a revoked token is refused.

## 4. Sign in from the browser

Open `http://localhost:8081`. Enter `alice@quantrule.test`, then open the
message in Mailpit and follow the link. The browser keeps an HttpOnly cookie.
The Account screen shows the email, sessions, agent tokens, and result-email
preferences; the Connection screen has no token field in accounts mode. The same
flow from the shell:

```bash
quantrule auth status
quantrule auth login alice@quantrule.test
quantrule auth verify ABCD-EFGH
quantrule auth whoami
quantrule auth session list
quantrule auth session revoke <session-id>
quantrule auth token create demo-agent
quantrule auth token list
quantrule auth token revoke <session-id>
quantrule account show
quantrule account notify --run-succeeded on --run-failed on
quantrule auth logout
```

## 5. Operate as an agent

The seed writes a named token at `.dev/accounts/agent-1/agent.token`. Use it
without email:

```bash
export QUANTRULE_API_URL=http://localhost:8081/api/v1
export QUANTRULE_HOME=$PWD/.dev/accounts/agent-1
export QUANTRULE_TOKEN_FILE=$PWD/.dev/accounts/agent-1/agent.token
quantrule overview
quantrule auth token list
```

The agent sees only `agent-1-lab`. To let a human's agent operate the human's
research, create a token for that human's user instead; a token has the user's
access.

## 6. Verify and clean up

```bash
make accounts-smoke
make accounts-down
```

`make accounts-reset` also deletes the disposable volumes after confirmation.
The local single-user `make up` stack is unchanged.
