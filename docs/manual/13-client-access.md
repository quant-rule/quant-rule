# Client Access

- Date: 2026-11-21 (UTC)
- Status: Current in v2.5.2
- Audience: operator, reviewer, agent
- Related: [Client](../architecture/client.md), [Deployment](../architecture/deployment.md), [Security](../architecture/security.md)

## 1. Goal

Reach one QuantRule server from a supported client without installing a desktop
application. In accounts mode the client may run on another machine over HTTPS;
in open or token mode it runs on the gateway host or the lab/reference profile.

## 2. Supported clients

| Client | Windows | Linux | macOS |
|---|---|---|---|
| Browser GUI | Yes | Yes | **No** |
| `quantrule` CLI | Yes | Yes | **No** |
| Desktop app | No | No | No |
| Installer | No | No | No |

macOS is unsupported in v2.5.2. It can return later as a separate decision.

## 3. Browser

Open the gateway URL:

```text
https://one-name/
```

In accounts mode, enter an email address, then the one-time link or code; a
link asks for confirmation before it is consumed, and the gateway sets an
HttpOnly session cookie. In token mode, enter the bearer token on the Connection
screen. The browser client is the same SPA on Windows and
Linux; it holds no engine and no local data.

No AppImage, NSIS, EXE, MSI, deb, rpm, or dmg exists. There is no desktop window.

## 4. CLI

The CLI is a headless client. In accounts mode it may run on another machine
over HTTPS; in open or token mode it runs on the gateway host or the
lab/reference profile.

```bash
cargo build --release -p quantrule-shell
```

```bash
export QUANTRULE_API_URL=http://localhost:8080/api/v1
./target/release/quantrule auth login alice@quantrule.test
./target/release/quantrule auth verify <code>
./target/release/quantrule health --json
```

In legacy token mode, set `QUANTRULE_TOKEN` or `QUANTRULE_TOKEN_FILE` instead of
the stored session.

Windows PowerShell:

```powershell
$env:QUANTRULE_API_URL = "http://localhost:8080/api/v1"
$env:QUANTRULE_TOKEN = "..."
.\target\release\quantrule.exe health --json
```

A remote HTTPS URL is supported in accounts mode; in token mode it is a
lab/reference path for the v3 ingress lab. A public CA and a public deployment
are not claimed. Run the CLI on the gateway host for open or token mode, or on a
supported machine over HTTPS in accounts mode
([ADR-2026-12-07-01](../adr/2026-12-07/remote-accounts-client-boundary.md)).

The CLI has no installer. In accounts mode it stores a mode-600 session on Unix
(Windows uses the user-profile ACL) and the
default profile under `QUANTRULE_HOME`; in token mode the API URL and token come
from the environment or flags. It never opens a local database and never runs a
pipeline stage. `QUANTRULE_API_URL` must be an absolute `http` or `https` URL; an
invalid value is a usage error before any request. A malformed `session.json`
does not block `--token`, `QUANTRULE_TOKEN`, `auth login`, `auth verify`,
`auth logout`, or `auth status`, so the session can be replaced or cleared from
the CLI.

## 5. Server runtime

| Host | Server runtime |
|---|---|
| Linux | Docker or Podman Compose |
| Windows | Docker Desktop with WSL2 |
| macOS | Unsupported in v2.5.2 |

```bash
make up
```

The supported deployment is single-host; accounts mode supports clients on
another machine over HTTPS.

## 6. What this proves

- The browser client reaches the gateway on Windows and Linux.
- The CLI reaches the same gateway with the same session or token and profile.
- No desktop package is required.
- The server remains the Linux image with seven services in the single-host
  stack; the multi-host deployment profile and the v3 Swarm profile are lab/reference only.
- Permanent non-goals: multi-host production; Real HA; a public CA or public deployment; second-machine client in open or token mode; accounts mode supports remote clients over HTTPS.

## 7. Failure

| Symptom | Action |
|---|---|
| Browser shows `unreachable` | Check the gateway URL, session or token, and TLS |
| CLI says `QUANTRULE_API_URL` is invalid | Use an absolute HTTP(S) URL ending at `/api/v1` |
| CLI has no default profile | Pass `--profile` or run `profile use` |
| TLS certificate not trusted | Install the operator CA or use the configured HTTPS origin |
| macOS client expected | Unsupported in v2.5.2 |
