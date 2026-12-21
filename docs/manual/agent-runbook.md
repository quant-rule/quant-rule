# Agent Runbook

- Date: 2026-11-21 (UTC)
- Status: Current
- Audience: a coding agent handed a client, remote-access, or operations task by the human
- Related: [AGENTS.md](../../AGENTS.md), [First run](01-first-run.md), [Operations](08-operations.md), [Client access](13-client-access.md), [Command reference](09-command-reference.md), [Deployment](../architecture/deployment.md), [Security](../architecture/security.md)

## 1. Read first

| Topic | Read |
|---|---|
| Product and boundaries | [AGENTS.md](../../AGENTS.md) |
| Client access | [Client access](13-client-access.md) |
| Operations | [Operations](08-operations.md) |
| Deployment | [Deployment](../architecture/deployment.md) |
| Security | [Security](../architecture/security.md) |

QuantRule has a browser GUI and a headless CLI. There is no desktop app, installer,
Tauri window, or macOS support in v2.3.0.

## 2. Guardrails

| Do not | Why |
|---|---|
| Install or search for an AppImage, NSIS, EXE, MSI, deb, rpm, or dmg | The desktop distribution is retired |
| Run a desktop supervisor or `qr-desktop` | It no longer exists |
| Assume macOS support | Unsupported in v2.3.0 |
| Delete a data directory without asking | It may hold the only local copy |
| Change a port or `QR_BIND` without asking | It changes the deployment contract |
| Run `make up` twice against the same host | It competes for `8080` |
| Start the stack from a linked worktree | It ties the host singleton to a disposable checkout; `make up` refuses unless `ALLOW_WORKTREE_STACK=1` |
| Remove a worktree while a stack from it runs | The containers keep bind mounts into the deleted checkout and cannot restart; `worktree check` blocks it |

## 3. Browser client

Open the gateway URL and enter the bearer token on the Connection screen.

```text
https://one-name/
```

The browser is the same SPA on Windows and Linux. It holds no engine and no local
data.

## 4. CLI client

The CLI is a headless client. The supported client and gateway run on the same
host. Build it there when the agent runs there:

```bash
cargo build --release -p quantrule-shell
```

```bash
export QUANTRULE_API_URL=http://localhost:8080/api/v1
export QUANTRULE_TOKEN=...
./target/release/quantrule health --json
```

Windows PowerShell:

```powershell
$env:QUANTRULE_API_URL = "http://localhost:8080/api/v1"
$env:QUANTRULE_TOKEN = "..."
.\target\release\quantrule.exe health --json
```

In accounts mode the agent may run on another machine over HTTPS; in open or
token mode install it on the gateway host. It is a client, not a service.

## 5. Server

| Host | Runtime |
|---|---|
| Linux | Docker or Podman Compose |
| Windows | Docker Desktop with WSL2 |
| macOS | Unsupported in v2.3.0 |

```bash
make up
```

A remote accounts gateway needs no local Docker.

## 6. Evidence to report

| Item | Evidence |
|---|---|
| Browser | URL, version, image digest, health |
| CLI | Command, exit code, JSON or text output |
| Server | `make ps`, `/health`, `/version` |
| Run | Run id, canonical digest, artifact list |
| Failure | Stable error code and the next action |

## 7. Troubleshooting

| Symptom | Action |
|---|---|
| Browser `unreachable` | Check the URL, token, and TLS |
| CLI `QUANTRULE_API_URL` invalid | Use an absolute HTTP(S) URL ending at `/api/v1` |
| CLI stored session invalid | Pass `--token`/`QUANTRULE_TOKEN`, or run `auth login`/`auth logout` to replace or clear it |
| CLI has no default profile | Pass `--profile` or run `profile use` |
| Port already in use | Stop the other stack; do not run two |
| Stack created from a removed worktree | `make down && make up`; the named volumes are kept |
| macOS package requested | Unsupported in v2.3.0 |

## 8. Related

- [Client access](13-client-access.md)
- [Operations](08-operations.md)
- [Command reference](09-command-reference.md)
- [Deployment](../architecture/deployment.md)
