# Client Access

- Date: 2026-11-21 (UTC)
- Status: Current in v1.9.3
- Audience: operator, reviewer, agent
- Related: [Client](../architecture/client.md), [Deployment](../architecture/deployment.md), [Security](../architecture/security.md)

## 1. Goal

Reach one QuantRule server from a supported client on the same host without
installing a desktop application. A second-machine client is not supported.

## 2. Supported clients

| Client | Windows | Linux | macOS |
|---|---|---|---|
| Browser GUI | Yes | Yes | **No** |
| `quantrule` CLI | Yes | Yes | **No** |
| Desktop app | No | No | No |
| Installer | No | No | No |

macOS is unsupported in v1.9.3. It can return later as a separate decision.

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

The CLI is a headless client. The supported client runs on the same host as the
gateway; a second-machine client is not supported.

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

A remote HTTPS URL is a lab/reference path only, for the v3 ingress lab; the
supported client is single-host, and a second-machine client is not offered
([ADR-PC-001](../adr/2026-11-29/1230-programme-boundary.md)).
Run the CLI on the gateway host for the supported path.

The CLI has no installer. In accounts mode it stores a mode-600 session on Unix
(Windows uses the user-profile ACL) and the
default profile under `QUANTRULE_HOME`; in token mode the API URL and token come
from the environment or flags. It never opens a local database and never runs a
pipeline stage.

## 5. Server on a local machine

| Host | Server runtime |
|---|---|
| Linux | Docker or Podman Compose |
| Windows | Docker Desktop with WSL2 |
| macOS | Unsupported in v1.9.3 |

```bash
make up
```

There is no second-machine client; the supported client and gateway run on the
same host.

## 6. What this proves

- The browser client reaches the gateway on Windows and Linux.
- The CLI reaches the same gateway with the same token and profile.
- No desktop package is required.
- The server remains the Linux image with seven services in the single-host
  stack; the v2 multi-host shape and the v3 Swarm profile are lab/reference only.
- Permanent non-goals: multi-host production; Real HA; second-machine client.

## 7. Failure

| Symptom | Action |
|---|---|
| Browser shows `unreachable` | Check the gateway URL, token, and TLS |
| CLI says `QUANTRULE_API_URL` is invalid | Use an absolute HTTP(S) URL ending at `/api/v1` |
| CLI has no default profile | Pass `--profile` or run `profile use` |
| macOS client expected | Unsupported in v1.9.3 |
