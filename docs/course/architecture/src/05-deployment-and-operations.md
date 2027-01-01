# QuantRule — Deployment and Operations

## 1. Operator interface

```bash
make up          # create missing secrets/PKI, build, start, wait, print URL
make down        # stop, keep volumes
make logs        # follow logs
make ps          # status
make scale N=4   # scale model and backtest when active
make verify      # submit two fixture configs and print the canonical digest
make reset       # stop and delete volumes, with confirmation
make remote      # token-mode lab path; publish only :8080 behind a token
make backup      # dump the four databases and mirror objects
make restore FILE=...
```

`make up` waits for health and prints `QuantRule v2.6.0 ready → http://localhost:8080`
(the version follows the current release). Windows runs the same Compose file
after creating the secrets, PKI, and image id; `wsl` is optional but supported.
Fedora may use Docker Engine or Podman (`make up COMPOSE="podman compose"`).

## 2. Topology

| Container | Image | Published | Owns |
|---|---|---|---|
| `gateway` | `quantrule-server` | `8080` | `gateway` schema, static client, auth, proxy |
| `data` | `quantrule-server` | — | `catalog` schema; datasets, ladder, packs, artifacts |
| `model` | `quantrule-server` | — | model objects |
| `backtest` | `quantrule-server` | — | artifact objects; internal health/ready/metrics |
| `evidence` | `quantrule-server` | — | `runs`, `research`, `stage` schemas |
| `simulation` | `quantrule-server` | — | `simulation` schema; research objects |
| `strategy` | `quantrule-server` | — | signal objects; stateless |
| `postgres` | pinned Postgres image | — | four logical databases with per-service roles |
| `pki-init` / `db-bootstrap` / `*-migrate` | Postgres image / `quantrule-server`, one-shot | — | TLS staging, roles, forward-only ledgers |
| `minio` | pinned MinIO image | — | objects and internal TLS |
| `rabbitmq` | pinned RabbitMQ image | — | quorum queues, DLX, internal TLS |

One bridge network; services resolve each other by container name. Only the
gateway is published. The current stack is **seven services, seven binaries,
one image, ten long-running containers** plus one-shot setup/migration jobs.
The desktop distribution, SQLite profile, filesystem CAS, and in-process queue
are retired. Internal stores use TLS; only the gateway speaks plain HTTP
(behind an ingress or private network gate).

## 3. Configuration and secrets

Service configuration is environment variables only; no config file is required
to start. Repository configs are mounted read-only at `config/` and catalogued
beside uploads; every config receives a `config_hash`.

| Variable | Purpose |
|---|---|
| `QR_IMAGE_DIGEST` | Required for run/stage submission; reported by `/health` and written to provenance |
| `QR_INTERNAL_ONLY=1` | Internal HTTP services refuse a public or unspecified bind |
| `QR_DATABASE_URL_FILE` / `QR_DATABASE_OWNER_URL_FILE` | App role for a service / owner role for its one-shot migration job |
| `QR_DATA_URL` / `QR_MODEL_URL` / `QR_EVIDENCE_URL` / `QR_SIMULATION_URL` | Internal service clients |
| `QR_STRATEGY_URL` | Optional strategy probe; the v2 profile leaves it absent and still starts, while the single-host stack includes the strategy service |
| `QR_BACKTEST_HEALTH_URL` | Backtest internal readiness probe included in `/ready` |
| `QR_OBJECT_STORE_URL` / `QR_QUEUE_URL_FILE` | TLS endpoints for object store and queue |
| `QR_DATABASE_TLS_CA_PATH` / `QR_QUEUE_TLS_CA_PATH` / `QR_OBJECT_STORE_TLS_CA_PATH` | Internal CA bundles |
| `QR_OBJECT_STORE_ACCESS_KEY_FILE` / `QR_OBJECT_STORE_SECRET_KEY_FILE` | Explicit S3 credentials, no ambient AWS chain |
| `QR_LEADER_ID` | Evidence leader holder; the term is the fence |
| `QR_UPLOAD_LIMIT_BYTES` | Dataset upload cap (default 536870912; config bundle 4 MiB) |
| `QR_MODEL_COMPUTE_LIMIT` / `QR_STRATEGY_COMPUTE_LIMIT` | Positive concurrent compute admission limits |
| `QR_BEARER_TOKEN_FILE` | Optional token gate; re-read on `SIGHUP` or reload interval |
| `QR_STAGE_RETENTION_DAYS` | Diagnostic stage retention (default 30) |
| `QR_DRAIN_TIMEOUT_HTTP` / `QR_DRAIN_TIMEOUT_WORK` | SIGTERM drain grace (20/25 s; Compose 40 s) |
| `QR_LOG_FORMAT` / `QR_METRICS_BIND` | JSON logs / internal Prometheus listener |
| Store passwords | Random from `make secrets`; `FORCE=1` rotates deliberately |

Secrets are files under `/run/secrets`, not environment values; no secret is
committed or logged. A near-miss `QR_*` variable is a startup error.

## 4. Health, readiness, and observability

- `GET /health` is the local liveness probe; `GET /ready` is the routing
  authority and returns `503` when a dependency is down, an identity mismatches,
  or the process is draining. The gateway probes each upstream and includes
  backtest queue depth and worker count.
- Each service serves `/metrics` on `QR_METRICS_BIND` on the internal network
  only; the gateway never proxies it and no host port is published. Logs are one
  JSON object per line; every gateway response carries `x-request-id` and a W3C
  `traceparent` is forwarded.
- Run detail reports stage, provenance, canonical digest, and artifacts; the
  run record is the source of truth. A dead-lettered message appears as a failed
  run, not as a silent loss.
- Metrics, logs, and request ids are operational metadata and never enter a
  model reading, strategy decision, or canonical digest.

## 5. Backup and recovery

`make backup` writes one timestamped archive with a dump of the four databases,
a manifest, and mirrored objects plus a `.sha256` sidecar. Services stop during
the dump/mirror so both stores describe one instant; acknowledged queue messages
survive one broker loss, and a lost queue is rebuilt from run and stage rows.
`make restore FILE=…` verifies the sidecar, entry list, and payload hashes before
writing; it refuses a non-empty database or bucket without `--force` and a
non-interactive run without `--yes`.

| Incident | First response |
|---|---|
| Disk full | Stop workers, free object storage, restart |
| Database corruption | Restore the last archive or pgBackRest PITR; record the data-loss window |
| Migration job failed | Keep the old stack serving; read the log/ledger, re-run or correct forward; never edit an applied migration |
| Object store loss | Restore from backup; missing artifacts make runs unverifiable |
| Queue loss | Rebuild from `queued` rows; inspect dead letters, never replay them |
| Image regression | Roll back to the previous verified digest |

The backup contract and the measured in-place drill boundary are in
[`docs/config/2026-11-24/backup-restore.md`](../../../config/2026-11-24/backup-restore.md)
and [`docs/architecture/operations.md`](../../../architecture/operations.md).

## 6. Upgrade and rollback

1. Record the current image digest and the canonical digest from `make verify`;
   keep the previous image and volumes.
2. `make down`; SIGTERM drains in-flight work before the 40 s grace.
3. Load the new digest and `make up`; `pki-init`, `db-bootstrap`, and four
   one-shot migration jobs run before their services. A failed job stops its
   service; do not bypass it with `QR_MIGRATE=1`.
4. Run `make verify`; do not retire the previous image until the digest matches.
5. Roll back by starting the previous verified image **without its migration
   job**; the schema stays expanded and the previous image must tolerate it
   ([`docs/architecture/migrations.md`](../../../architecture/migrations.md) §5).
   A destructive contract migration closes the rollback window; recovery is the
   pgBackRest PITR or the last Compose archive.

The current release note records its concrete digest, previous release, SBOM,
CVE summary, and rollback addendum:
[`docs/releases/2026-12-31/v2.6.0.md`](../../../releases/2026-12-31/v2.6.0.md).

## 7. Remote exposure and security gates

A published gateway port needs one gate: a private network (WireGuard,
Tailscale), a bearer token with TLS (lab/reference `make remote`), or email
accounts with TLS (preferred for multi-user deployment, including clients on
another machine over HTTPS). The local `make up` profile binds `127.0.0.1:8080`
only; `make remote` refuses a documented default and publishes only `:8080`.
Never expose `:8080` directly to the public internet; see
[`docs/architecture/security.md`](../../../architecture/security.md).

## 8. What operations does not provide

Autoscaling, Real HA/failover, a signed image, a public CA/public deployment, a
production v3 deployment, v3 rolling-update continuity, service-to-service HTTP
mTLS, and a second-machine client in open/token mode are explicit non-goals
([`ADR-PC-001`](../../../adr/2026-11-29/1230-programme-boundary.md)). The v3
Swarm profile is lab/reference only; the maximum evidence is `Simulated HA`.

## 9. Release

A release is an annotated `vMAJOR.MINOR.PATCH` tag, an image digest, a release
note, a changelog section, a full gate, and the release workflow gates (CLI
Linux/Windows, browser plus e2e/Firefox, image contract/no-Python, composed tier,
staging digest, SBOM, CVE gate, `/health` digest check). The image is unsigned
by design; SBOM and the CVE report are the supply-chain evidence. Distribution
is the image and GitHub Release assets; the static download page and desktop
asset are retired.
