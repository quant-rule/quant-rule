# Tutorial — Token Mode and Network Exposure

- Date: 2026-11-12
- Status: Current for token mode. Remote multi-user access uses accounts mode over HTTPS ([ADR-2026-12-07-01](../../adr/2026-12-07/remote-accounts-client-boundary.md)); token mode stays on the gateway host or lab/reference.
- Audience: operator
- Related: [`deployment.md`](../../architecture/deployment.md), [`security.md`](../../architecture/security.md), [client access](../../manual/13-client-access.md)

Token mode is the legacy shared-secret gate. It stays on the gateway host or in
the lab/reference profiles. For multiple users and clients on another machine,
use accounts mode over HTTPS.

## 1. On the gateway host

```bash
make remote
```

Expect the stack to start with only `:8080` published and a bearer token
required. The script checks the token matrix and writes `secrets/bearer_token` at
mode 600; it prints the token once.

Never expose `:8080` to the public internet. Keep the host on a private network
(WireGuard or Tailscale), or terminate TLS at a reverse proxy in front of the
gateway. The gateway serves plain HTTP, so a token sent over an untrusted
network without TLS is readable on the path.

## 2. Connect the browser

Open the gateway URL and choose **Connection**. Enter the printed token in the
**Gateway bearer token** field and press **Use token**. The badge must read
`connected` and show the server version.

The token is stored in this browser's `localStorage` and sent as
`Authorization: Bearer` on every API call. It is not part of the URL, the build,
or any page text. **Forget token** removes it.

On a gateway started by `make up` without a token, leave the field empty.

In token mode the client is on the gateway host or the lab/reference profile.
For a browser or CLI on another machine, use accounts mode over HTTPS; see
[client access](../../manual/13-client-access.md).

## 3. Connect the shell

On the gateway host the shell default is `http://127.0.0.1:8080/api/v1`:

```bash
export QUANTRULE_API_URL='http://127.0.0.1:8080/api/v1'
export QUANTRULE_TOKEN='<token printed by make remote>'
quantrule dataset list
quantrule health
```

`QUANTRULE_TOKEN` is read once per invocation. `--token <token>` selects a token
for one call and wins over the environment:

```bash
quantrule dataset list --token "$QUANTRULE_TOKEN"
```

The shell sends the header on every gateway request, never stores the token
beside the profile, and never prints it. `quantrule help` lists the flag and the
`QUANTRULE_TOKEN_FILE` alternative. `QUANTRULE_API_URL` names another host only
in the lab/reference profile for token mode; remote accounts use accounts mode.

## 4. Upload once

Upload candles. The `data_version` is computed by the server. This is the only
time the bytes cross the network; every later run references the hash.

## 5. Submit and disconnect

Submit a run. When it shows `queued`, close the browser.

The message is durable, the inputs are immutable, and the worker owns the run.

## 6. Return on the gateway host

Reopen the URL on the gateway host. The runs list is server state, not browser
state. Download the bundle or read the digest.

## 7. Adding capacity

```bash
make scale N=4
```

Four `model` containers and four `backtest` containers, each with its own address
on the container network. Output must not change:

```bash
make verify
```

## Rules

| Rule | Reason |
|---|---|
| One dataset crosses the network once | Runs reference a hash |
| The client never sends a server path | The server owns its filesystem |
| No result is cached in the browser | Stale evidence is worse than none |
| The token is a network gate, not an account | Token mode is single-principal; accounts mode uses the user boundary |
| The token stays out of the URL and the build | A shared secret is not page state |
| Use TLS or a private network with a token | Plain HTTP exposes the header |
| Token mode stays on the gateway host or lab/reference | Remote multi-user access uses accounts mode over HTTPS (ADR-2026-12-07-01) |

## What can go wrong

| Symptom | Cause |
|---|---|
| Browser badge `token required` | The token is missing, wrong, or rotated |
| Shell `error: auth.unauthorized` | `--token` / `QUANTRULE_TOKEN` is missing or wrong |
| `disconnected` | The port is not reachable, or the private network is down |
| Upload fails | Size limit, or the CSV schema |
| Run never starts | No worker capacity |
