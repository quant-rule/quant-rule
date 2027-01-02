# Security

- Status: Current; released as v0.9.0 on 2026-11-15 (prepared as v1.0.0); current in v2.7.0; multi-host overlay added 2026-11-20; internal TLS added 2026-11-23 (#1108); PLAT-002 ingress, PLAT-003 Patroni/etcd/HAProxy, PLAT-004 RabbitMQ, PLAT-005 MinIO object bootstrap/check rows/node-loss lab, PLAT-006 observability, PLAT-007 registry/signing/SBOM/CVE phases 1–2, and HA-013 phase 1a pgBackRest repository/age signal, phase 2 stage lease/outbox and queue rebuild, and phase 3 object archive/DR added 2026-11-24; approved 2026-11-12
- Part of: [`README.md`](README.md)
- Decision: [`ADR-2026-12-04-01`](../adr/2026-12-04/01-email-accounts-user-owned-profiles.md); supersedes `ADR-2026-11-12-03`
- Claim type: Behaviour Claim; living threat model: [threat-model.md](threat-model.md)

## 1. Trust boundary

The host and its container network are trusted. The public internet is not.

| Zone | Trusted | Exposure |
|---|---|---|
| Container network | yes | reachable only by services |
| Host | yes | operator's machine |
| LAN / internet | **no** | only the gateway port, and only behind a gate |

The default local stack is single-user and unauthenticated. A multi-user
deployment uses email accounts (a verified principal, HttpOnly cookie,
CLI/agent bearer token) and may serve clients on another machine over HTTPS.
The legacy shared token remains an optional `token`-mode gate with no user isolation.

## 2. Exposing the gateway is a network decision

A published gateway port without a gate is a misconfiguration. Exactly one of:

| Gate | Application change | Use |
|---|---|---|
| Private network (WireGuard, Tailscale) | none | **Recommended** for a single-user stack. The port never faces the internet. |
| Bearer token + TLS | token check in the gateway; both clients send it | Lab/reference HTTPS with one shared secret (`token` mode) |
| Email accounts + TLS | verified user, HttpOnly session cookie, CLI/agent bearer token | **Preferred** for a multi-user deployment, including clients on another machine over HTTPS; see [accounts config](../config/2026-12-04/accounts.md) |

`make token` prints a new 256-bit token. `make remote` reads
`QR_BEARER_TOKEN` or generates one, writes `secrets/bearer_token` at mode 600,
mounts it at `/run/secrets/bearer_token`, and binds `:8080` on all interfaces
(or the address in `QR_GATEWAY_BIND`). The local `make up` profile binds
`127.0.0.1:8080` only, because it is unauthenticated. The gateway reads
`QR_BEARER_TOKEN_FILE`; the value is never in its environment.

```bash
export QR_BEARER_TOKEN="$(./tools/token.sh)"
make remote
export QUANTRULE_TOKEN="$QR_BEARER_TOKEN"
QR_CLIENT_CONTRACT="$(curl -fsS http://localhost:8080/version | jq -r .client_contract)"
curl -fsS -H "Authorization: Bearer $QUANTRULE_TOKEN" -H "X-QuantRule-Client-Contract: $QR_CLIENT_CONTRACT" http://localhost:8080/profiles
```

| Request | Answer |
|---|---|
| API route without the token | `401 auth.unauthorized`, `WWW-Authenticate: Bearer` |
| API route with a wrong token | `401 auth.unauthorized` |
| API route with the configured token | the route's normal status |
| `/health`, `/version`, static client | `200` without the token |

In `token` mode, the browser keeps the token in that origin's `localStorage`;
the shell reads `--token`, `QUANTRULE_TOKEN` or `QUANTRULE_TOKEN_FILE` and
stores it in no file. In `accounts` mode, the browser uses an HttpOnly session
cookie; the shell stores `session.json` and `pending-login.json` under
`QUANTRULE_HOME` (mode 600 on Unix) and sends the stored session when no explicit
token is set. A corrupt session file never blocks an explicit token or auth recovery;
a rotated token is entered again; a short two-replica overlap accepts either token as a residual risk. Do not forward `:8080` to the public internet. Keep it on a private network, or
terminate TLS at a reverse proxy in front of the gateway; the gateway itself
serves plain HTTP. A reverse proxy that injects the token grants every visitor the same
principal, so it is a private-network tool, not an account system.
Rotate by replacing the staged token file and sending `SIGHUP` (or waiting
`QR_TOKEN_RELOAD_SECONDS`); an invalid edit keeps the last good token and every
client re-exports it. Never use `make up` after `make remote` on a reachable port.

Secrets are files under `/run/secrets` ([contract](../config/2026-11-23/secret-files.md));
accounts mode is documented in [accounts config](../config/2026-12-04/accounts.md).

### 2.1 Multi-host overlay

The multi-host profile keeps the same trust boundary. Its six services run on
several hosts, but `data`, `model`, `evidence`, `simulation`, and `backtest` are
reachable only over WireGuard, Tailscale, or a dedicated private VLAN. The
single-host Compose stack adds `strategy` on the same container network, and the
v3 Swarm profile (HA-012) places all seven; its [control plane](../config/2026-11-23/swarm-control.md) refuses secret drift. The services have
no application authentication. The gateway is the only public service; a LAN or
internet deployment requires one of the gates above, with accounts preferred.

`QR_INTERNAL_ONLY=1` makes an internal HTTP service fail at startup if its bind
is public, unspecified, or a hostname; the serve boundary rechecks it.
`qr-deploy validate` refuses the same placement before deployment. The v3 image
resolves an unspecified `QR_BIND`/`QR_METRICS_BIND` to the Swarm task address
and fails closed when none resolves. The overlay is the security boundary; a
published internal port is a defect, not a workaround. Postgres, MinIO, and
RabbitMQ bind only to the private overlay, use non-default credentials, and
require TLS; RabbitMQ's AMQP listener is TLS-only; its management/Prometheus
HTTP listeners stay on the overlay, its Erlang cookie is copied only to the three brokers, and definitions are stripped of users/permissions.
MinIO keeps root files on MinIO hosts only, gives the app a least-privilege
`qr_app` policy, never mounts root into an app, and is checked at the app path,
manifest hosts, and leaf; the lab proves one node loss keeps writes. The
pgBackRest passphrase and S3 credentials are mode-600 files read into the Patroni process or stdin, never a config/argument/log; the repository is off-host except the labelled lab. The archive source uses the fixed read-only `qr_archive_reader` (list/get only); target credentials are operator-owned. `deploy/v3/dr.sh --in-place` requires `--confirm`, the disposable lab, and a pre-restore backup. Prometheus, Alertmanager, Loki, Grafana, blackbox, node_exporter, and promtail stay on the overlay with no published port; Grafana is anonymous Viewer with no login,
Prometheus and Alertmanager sit on distinct hosts, and promtail's Docker socket,
Prometheus's root read of the Patroni password file, and MinIO's public metrics auth are read-only overlay paths. CA: [internal TLS](../config/2026-11-23/internal-tls.md).

Residual risks accepted for v1:

- Each database-owning service has its own owner and application role and
  cannot reach another database; the owner URL is confined to the migration
  job. v2 shares one Postgres password and the MinIO root/queue credentials, so
  a compromised host can read all four databases and the bucket.
- PostgreSQL and RabbitMQ do not request client certificates, so a peer with a
  credential and the CA bundle can connect; etcd uses mTLS, RabbitMQ's Erlang
  distribution is not TLS, and internal HTTP has no service authentication.
- The overlay encrypts and authenticates hosts, not services; route a client VPN peer to the gateway only. `/ready` and `/metrics` are unauthenticated, though `/ready` is network-gated and `/metrics` is internal.
- Email account compromise is account takeover; v1 has no second factor, and
  SMTP provider trust and deliverability are operational. A retry can duplicate
  one result email after an accepted send; the unique email log bounds it.

## 3. Input boundaries

| Input | Validation |
|---|---|
| CSV upload | Size limit, header schema, timestamp monotonicity, no path interpretation |
| Config JSON | Schema, cross-config rules, rejected with a stable code |
| Identifiers | Must match the documented grammar; never interpolated into a path |
| Timeframes | Must belong to the configured ladder |

Every rejection returns a code a client can act on and a message a human can read.
## 4. Data at rest

- Candle and artifact bytes live in object storage; metadata in Postgres; volumes
  are local; the Compose archive and the encrypted pgBackRest repository contain sensitive candle data.
- No secret is committed or logged; application secrets are files, never
  environment values. The PKI directory is Git-ignored; definitions are stored
  stripped of credentials, mode 600, never in Git.
- The local stack uses random store passwords from `make secrets`; `make remote`
  refuses a documented default and requires non-default values.
## 5. Data in transit

- PostgreSQL, RabbitMQ and MinIO use TLS (`verify-full`/`amqps`/`https`) with a private CA; the queue adapter builds its rustls store from only that CA, so a platform-root certificate cannot authenticate the broker; etcd mTLS, Patroni REST auth; stateful/queue rows prove SANs and TLS.
- Internal HTTP stays plaintext on the encrypted overlay; ingress TLS 1.2+ terminates at Traefik behind a keepalived VIP, port 80 is closed, and HSTS is set. `qr-deploy check` proves the cert SAN/expiry, headers, port-80 closure, and ingress mounts; the shell trusts the private CA with `QUANTRULE_CA_CERT`, the browser through its OS trust store.
  From a client, TLS terminates at the ingress or the private network provides
  transport security; a bearer token without TLS is readable on the path.
- The gateway never forwards a client path or header to a worker unchecked.

## 6. The user is the boundary; profiles are owned

In accounts mode a user is the security boundary. Every profile carries an
`owner_user_id`; the gateway refuses a profile header that names another user's
profile before it proxies the request. Profiles remain organisational scopes
inside a user and are never called tenants. The data services keep their
existing `profile_id` scoping; the gateway is the one ownership gate.

The ownership guarantee holds only while the gateway is the sole ingress and
the internal HTTP services stay on the private network. A user who can reach
`qr-data`, `qr-evidence`, or `qr-simulation` directly is outside the boundary.

## 7. Accounts, sessions, and residual risk

- Email possession is the only factor; a compromised mailbox is account takeover, and v1 has no second factor.
- A browser session is an `HttpOnly`, `SameSite=Lax`, `Secure`-on-HTTPS
  cookie; a CLI/agent token is mode 600 on Unix (Windows ACL) or the process
  environment, hashed at rest. Links and codes are single-use and time-limited.
- The gateway request log carries method, route, and status, not an email
  address; email addresses remain PII in the database and backups.
- Login requests and tokens live one day past use, sessions one day past
  expiry or revocation, and never-verified accounts thirty days; an hourly
  sweep deletes only `gateway.*` rows.
- SMTP delivery is an operational dependency; dev uses loopback Mailpit and production an authenticated relay.
## 8. What is explicitly not protected

- The open and token modes are single-principal modes; they do not isolate users.
- A stolen session or agent token grants that user's access until revoked.
- A deployment that exposes an internal service directly bypasses ownership.

## 9. Review triggers
Invoke the Security and Privacy Reviewer when a port becomes public, a token or CA is introduced or rotated, multi-tenancy appears, or candle data leaves the network.
